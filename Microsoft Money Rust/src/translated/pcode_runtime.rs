
pub const CONST_SPACE: u32 = 48;
pub const REG_SPACE: u32 = 548;
pub const RAM_SPACE: u32 = 417;
use std::collections::{HashMap, HashSet};

pub type Result<T> = std::result::Result<T, PcodeError>;

#[derive(Debug, Clone, Copy)]
pub enum PcodeError {
    Unsupported(&'static str),
    BadBlock(u32),
    WriteConst,
    OutOfBounds,
    DivideByZero,
    UnresolvedTarget(u64),
    CallDepthExceeded,
    BadFloatSize(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Vn {
    pub space: u32,
    pub offset: u64,
    pub size: u8,
}

pub const fn vn(space: u32, offset: u64, size: u8) -> Vn {
    Vn { space, offset, size }
}

pub struct State {
    const_space: u32,
    values: HashMap<Vn, u64>,
    pub mem: Vec<u8>,
    call_depth: u32,
    max_call_depth: u32,
    import_stubs: HashSet<u64>,
}

impl State {
    pub fn new(const_space: u32, mem_size: usize) -> Self {
        Self {
            const_space,
            values: HashMap::new(),
            mem: vec![0; mem_size],
            call_depth: 0,
            max_call_depth: 64,
            import_stubs: HashSet::new(),
        }
    }

    pub fn set_import_stubs(&mut self, addresses: &[u64]) {
        self.import_stubs.clear();
        self.import_stubs.extend(addresses.iter().copied());
    }

    fn mask(&self, value: u64, size: u8) -> u64 {
        if size == 0 {
            0
        } else if size >= 8 {
            value
        } else {
            value & ((1u64 << (size as u32 * 8)) - 1)
        }
    }

    fn signed(&self, value: u64, size: u8) -> i128 {
        if size == 0 || size >= 8 {
            value as i64 as i128
        } else {
            let bits = size as u32 * 8;
            let sign = 1u64 << (bits - 1);
            if value & sign != 0 {
                (value | (!0u64 << bits)) as i64 as i128
            } else {
                value as i128
            }
        }
    }

    fn low_mask(&self, size: u8) -> u64 {
        self.mask(!0, size)
    }

    fn read_mem(&self, addr: u64, size: u8) -> Result<u64> {
        let a = addr as usize;
        let n = size as usize;
        if a.checked_add(n).map_or(true, |end| end > self.mem.len()) {
            return Err(PcodeError::OutOfBounds);
        }
        let mut v = 0u64;
        for i in 0..n {
            v |= (self.mem[a + i] as u64) << (8 * i);
        }
        Ok(v)
    }

    fn write_mem(&mut self, addr: u64, size: u8, value: u64) -> Result<()> {
        let a = addr as usize;
        let n = size as usize;
        if a.checked_add(n).map_or(true, |end| end > self.mem.len()) {
            return Err(PcodeError::OutOfBounds);
        }
        for i in 0..n {
            self.mem[a + i] = ((value >> (8 * i)) & 0xff) as u8;
        }
        Ok(())
    }

    pub fn get(&self, v: Vn) -> Result<u64> {
        if v.space == self.const_space {
            return Ok(self.mask(v.offset, v.size));
        }
        if v.space == RAM_SPACE {
            return self.read_mem(v.offset, v.size);
        }
        if v.space == REG_SPACE {
            if let Some(x) = self.values.get(&v) {
                return Ok(*x);
            }
            let mut acc = 0u64;
            let mut found = false;
            for (k, value) in self.values.iter() {
                if k.space != v.space || k.offset != v.offset {
                    continue;
                }
                found = true;
                let take = if k.size < v.size { k.size } else { v.size };
                acc |= *value & self.low_mask(take);
            }
            return Ok(self.mask(if found { acc } else { 0 }, v.size));
        }
        Ok(*self.values.get(&v).unwrap_or(&0))
    }

    pub fn set(&mut self, v: Vn, value: u64) -> Result<()> {
        if v.space == self.const_space {
            return Err(PcodeError::WriteConst);
        }
        let value = self.mask(value, v.size);
        if v.space == RAM_SPACE {
            return self.write_mem(v.offset, v.size, value);
        }
        if v.space == REG_SPACE {
            let vm = self.low_mask(v.size);
            let updates: Vec<(Vn, u64)> = self
                .values
                .iter()
                .filter(|(k, _)| k.space == v.space && k.offset == v.offset)
                .map(|(k, old)| {
                    let next = if k.size == v.size {
                        value
                    } else if k.size > v.size {
                        (*old & !vm) | (value & vm)
                    } else {
                        value & self.low_mask(k.size)
                    };
                    (*k, next)
                })
                .collect();
            for (k, next) in updates {
                self.values.insert(k, next);
            }
        }
        self.values.insert(v, value);
        Ok(())
    }

    pub fn copy(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, v)
    }

    pub fn add(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_add(y))
    }

    pub fn sub(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_sub(y))
    }

    pub fn mul(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_mul(y))
    }

    pub fn and(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x & y)
    }

    pub fn or(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x | y)
    }

    pub fn xor(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x ^ y)
    }

    pub fn shl(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_shl((y & 63) as u32))
    }

    pub fn shr(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_shr((y & 63) as u32))
    }

    pub fn sar(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        let v = self.signed(x, a.size) >> ((y & 63) as u32);
        self.set(out, v as u64)
    }

    pub fn less(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (x < y) as u64)
    }

    pub fn less_equal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (x <= y) as u64)
    }

    pub fn less_s(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (self.signed(x, a.size) < self.signed(y, b.size)) as u64)
    }

    pub fn less_equal_s(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (self.signed(x, a.size) <= self.signed(y, b.size)) as u64)
    }

    pub fn equal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (x == y) as u64)
    }

    pub fn not_equal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (x != y) as u64)
    }

    pub fn carry(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        let sum = x as u128 + y as u128;
        let bits = out.size as u32 * 8;
        self.set(out, ((sum >> bits) & 1) as u64)
    }

    pub fn scarry(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        let bits = out.size as u32 * 8;
        let sum = self.signed(x, a.size) + self.signed(y, b.size);
        let min = -(1i128 << (bits - 1));
        let max = (1i128 << (bits - 1)) - 1;
        self.set(out, (sum < min || sum > max) as u64)
    }

    pub fn sborrow(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        let bits = out.size as u32 * 8;
        let diff = self.signed(x, a.size) - self.signed(y, b.size);
        let min = -(1i128 << (bits - 1));
        let max = (1i128 << (bits - 1)) - 1;
        self.set(out, (diff < min || diff > max) as u64)
    }

    pub fn div(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        if y == 0 { return Err(PcodeError::DivideByZero); }
        self.set(out, x / y)
    }

    pub fn sdiv(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        if y == 0 { return Err(PcodeError::DivideByZero); }
        self.set(out, (self.signed(x, a.size) / self.signed(y, b.size)) as u64)
    }

    pub fn rem(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        if y == 0 { return Err(PcodeError::DivideByZero); }
        self.set(out, x % y)
    }

    pub fn srem(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        if y == 0 { return Err(PcodeError::DivideByZero); }
        self.set(out, (self.signed(x, a.size) % self.signed(y, b.size)) as u64)
    }

    pub fn zext(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, v)
    }

    pub fn sext(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, self.signed(v, a.size) as u64)
    }

    pub fn neg(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, v.wrapping_neg())
    }

    pub fn not(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, !v)
    }

    pub fn bool_negate(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, (v == 0) as u64)
    }

    pub fn bool_and(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, ((x != 0) && (y != 0)) as u64)
    }

    pub fn bool_or(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, ((x != 0) || (y != 0)) as u64)
    }

    pub fn bool_xor(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, ((x != 0) ^ (y != 0)) as u64)
    }

    pub fn popcount(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, v.count_ones() as u64)
    }

    pub fn piece(&mut self, out: Vn, hi: Vn, lo: Vn) -> Result<()> {
        let (h, l) = (self.get(hi)?, self.get(lo)?);
        let shift = (lo.size as u32 * 8).min(63);
        self.set(out, (h << shift) | l)
    }

    pub fn subpiece(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (v, off) = (self.get(a)?, self.get(b)?);
        let shift = (off as u32 * 8).min(63);
        self.set(out, v >> shift)
    }

    pub fn load(&mut self, out: Vn, space: Vn, addr: Vn) -> Result<()> {
        let _space = self.get(space)?;
        let a = self.get(addr)?;
        let v = self.read_mem(a, out.size)?;
        self.set(out, v)
    }

    pub fn store(&mut self, space: Vn, addr: Vn, value: Vn) -> Result<()> {
        let _space = self.get(space)?;
        let a = self.get(addr)?;
        let v = self.get(value)?;
        self.write_mem(a, value.size, v)
    }

    fn invoke(&mut self, addr: u64) -> Result<()> {
        if self.call_depth >= self.max_call_depth {
            return Err(PcodeError::CallDepthExceeded);
        }
        if let Some(f) = crate::translated::pcode_lookup::lookup(addr) {
            self.call_depth += 1;
            let result = f(self);
            self.call_depth -= 1;
            return result;
        }
        if self.import_stubs.contains(&addr) {
            // Stub deterministico: mov eax, 0; ret. Non altera i flag.
            self.set(vn(REG_SPACE, 0, 4), 0)?;
            return Ok(());
        }
        Err(PcodeError::UnresolvedTarget(addr))
    }

    fn call_addr(&mut self, addr: u64, _tail: bool) -> Result<()> {
        // Il P-Code CALL/CALLIND contiene gia' lo store del return address
        // (e il LOAD/ADD di ripristino nel chiamante): un push/pop qui
        // duplicherebbe la gestione dello stack.
        self.invoke(addr)
    }

    pub fn call(&mut self, target: Vn) -> Result<()> {
        // Per un CALL diretto il varnode e' l'indirizzo costante del target,
        // non un puntatore da dereferenziare.
        self.call_addr(target.offset, false)
    }

    pub fn call_indirect(&mut self, target: Vn) -> Result<()> {
        let addr = self.get(target)?;
        self.call_addr(addr, false)
    }

    pub fn call_tail(&mut self, target: Vn) -> Result<()> {
        self.call_addr(target.offset, true)
    }

    pub fn branch_indirect(&mut self, target: Vn) -> Result<()> {
        let addr = self.get(target)?;
        self.invoke(addr)
    }

    pub fn call_other(&mut self, out: Option<Vn>, _userop: Vn, args: &[Vn]) -> Result<()> {
        if let Some(out_vn) = out {
            let val = if let Some(arg) = args.first() {
                self.get(*arg)?
            } else {
                0
            };
            self.set(out_vn, val)?;
        }
        Ok(())
    }

    fn get_f32(&self, v: Vn) -> Result<f32> {
        if v.size != 4 {
            return Err(PcodeError::BadFloatSize(v.size));
        }
        Ok(f32::from_bits(self.get(v)? as u32))
    }

    fn get_f64(&self, v: Vn) -> Result<f64> {
        if v.size != 8 {
            return Err(PcodeError::BadFloatSize(v.size));
        }
        Ok(f64::from_bits(self.get(v)?))
    }

    fn set_f32(&mut self, v: Vn, value: f32) -> Result<()> {
        self.set(v, value.to_bits() as u64)
    }

    fn set_f64(&mut self, v: Vn, value: f64) -> Result<()> {
        self.set(v, value.to_bits())
    }

    fn float_binary(
        &mut self,
        out: Vn,
        a: Vn,
        b: Vn,
        op32: fn(f32, f32) -> f32,
        op64: fn(f64, f64) -> f64,
    ) -> Result<()> {
        if out.size == 4 {
            let x = self.get_f32(a)?;
            let y = self.get_f32(b)?;
            self.set_f32(out, op32(x, y))
        } else if out.size == 8 {
            let x = self.get_f64(a)?;
            let y = self.get_f64(b)?;
            self.set_f64(out, op64(x, y))
        } else {
            Err(PcodeError::BadFloatSize(out.size))
        }
    }

    fn float_compare(
        &mut self,
        out: Vn,
        a: Vn,
        b: Vn,
        op32: fn(f32, f32) -> bool,
        op64: fn(f64, f64) -> bool,
    ) -> Result<()> {
        let result = if a.size == 4 {
            op32(self.get_f32(a)?, self.get_f32(b)?)
        } else if a.size == 8 {
            op64(self.get_f64(a)?, self.get_f64(b)?)
        } else {
            return Err(PcodeError::BadFloatSize(a.size));
        };
        self.set(out, result as u64)
    }

    fn float_unary(
        &mut self,
        out: Vn,
        a: Vn,
        op32: fn(f32) -> f32,
        op64: fn(f64) -> f64,
    ) -> Result<()> {
        if a.size == 4 {
            let x = self.get_f32(a)?;
            self.set_f32(out, op32(x))
        } else if a.size == 8 {
            let x = self.get_f64(a)?;
            self.set_f64(out, op64(x))
        } else {
            Err(PcodeError::BadFloatSize(a.size))
        }
    }

    pub fn fadd(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_binary(out, a, b, |x, y| x + y, |x, y| x + y)
    }

    pub fn fsub(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_binary(out, a, b, |x, y| x - y, |x, y| x - y)
    }

    pub fn fmul(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_binary(out, a, b, |x, y| x * y, |x, y| x * y)
    }

    pub fn fdiv(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_binary(out, a, b, |x, y| x / y, |x, y| x / y)
    }

    pub fn fequal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_compare(out, a, b, |x, y| x == y, |x, y| x == y)
    }

    pub fn fnotequal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_compare(out, a, b, |x, y| x != y, |x, y| x != y)
    }

    pub fn fless(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_compare(out, a, b, |x, y| x < y, |x, y| x < y)
    }

    pub fn flesseq(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_compare(out, a, b, |x, y| x <= y, |x, y| x <= y)
    }

    pub fn fneg(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| -x, |x| -x)
    }

    pub fn fabs(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| x.abs(), |x| x.abs())
    }

    pub fn fsqrt(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| x.sqrt(), |x| x.sqrt())
    }

    pub fn fceil(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| x.ceil(), |x| x.ceil())
    }

    pub fn ffloor(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| x.floor(), |x| x.floor())
    }

    fn round_half_up32(x: f32) -> f32 {
        if x == 0.0 { return 0.0; }
        let floor = x.floor();
        if x - floor < 0.5 { floor } else { floor + 1.0 }
    }

    fn round_half_up64(x: f64) -> f64 {
        if x == 0.0 { return 0.0; }
        let floor = x.floor();
        if x - floor < 0.5 { floor } else { floor + 1.0 }
    }

    pub fn fround(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, Self::round_half_up32, Self::round_half_up64)
    }

    pub fn fnan(&mut self, out: Vn, a: Vn) -> Result<()> {
        let result = if a.size == 4 {
            self.get_f32(a)?.is_nan()
        } else if a.size == 8 {
            self.get_f64(a)?.is_nan()
        } else {
            return Err(PcodeError::BadFloatSize(a.size));
        };
        self.set(out, result as u64)
    }

    pub fn i2f(&mut self, out: Vn, a: Vn) -> Result<()> {
        let value = self.get(a)?;
        let signed = self.signed(value, a.size);
        if out.size == 4 {
            self.set_f32(out, signed as f32)
        } else if out.size == 8 {
            self.set_f64(out, signed as f64)
        } else {
            Err(PcodeError::BadFloatSize(out.size))
        }
    }

    pub fn f2f(&mut self, out: Vn, a: Vn) -> Result<()> {
        if out.size == a.size {
            let value = self.get(a)?;
            self.set(out, value)
        } else if a.size == 4 && out.size == 8 {
            let value = self.get_f32(a)?;
            self.set_f64(out, value as f64)
        } else if a.size == 8 && out.size == 4 {
            let value = self.get_f64(a)?;
            self.set_f32(out, value as f32)
        } else {
            Err(PcodeError::BadFloatSize(a.size))
        }
    }

    pub fn ftrunc(&mut self, out: Vn, a: Vn) -> Result<()> {
        let value = if a.size == 4 {
            self.get_f32(a)? as f64
        } else if a.size == 8 {
            self.get_f64(a)?
        } else {
            return Err(PcodeError::BadFloatSize(a.size));
        };
        self.set(out, value.trunc() as i128 as u64)
    }
}
