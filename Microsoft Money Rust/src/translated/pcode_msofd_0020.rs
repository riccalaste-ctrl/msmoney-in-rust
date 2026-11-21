#![allow(dead_code, unused_variables, unused_mut, unreachable_code, unused_parens)]
use crate::translated::pcode_runtime::*;

/// Raw P-Code di Unwind@2992f7a3 a 2992f7a3.
pub fn fn_2992f7a3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f7b5 a 2992f7b5.
pub fn fn_2992f7b5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f7c7 a 2992f7c7.
pub fn fn_2992f7c7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f7d9 a 2992f7d9.
pub fn fn_2992f7d9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f7eb a 2992f7eb.
pub fn fn_2992f7eb(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f7fd a 2992f7fd.
pub fn fn_2992f7fd(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f80f a 2992f80f.
pub fn fn_2992f80f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f821 a 2992f821.
pub fn fn_2992f821(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992f829, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f835 a 2992f835.
pub fn fn_2992f835(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f83d a 2992f83d.
pub fn fn_2992f83d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f84f a 2992f84f.
pub fn fn_2992f84f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f861 a 2992f861.
pub fn fn_2992f861(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f873 a 2992f873.
pub fn fn_2992f873(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f885 a 2992f885.
pub fn fn_2992f885(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f897 a 2992f897.
pub fn fn_2992f897(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f8a9 a 2992f8a9.
pub fn fn_2992f8a9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f8bb a 2992f8bb.
pub fn fn_2992f8bb(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f8cd a 2992f8cd.
pub fn fn_2992f8cd(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f8df a 2992f8df.
pub fn fn_2992f8df(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f8f1 a 2992f8f1.
pub fn fn_2992f8f1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f903 a 2992f903.
pub fn fn_2992f903(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f915 a 2992f915.
pub fn fn_2992f915(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f927 a 2992f927.
pub fn fn_2992f927(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f939 a 2992f939.
pub fn fn_2992f939(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f94b a 2992f94b.
pub fn fn_2992f94b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f95d a 2992f95d.
pub fn fn_2992f95d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f96f a 2992f96f.
pub fn fn_2992f96f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f981 a 2992f981.
pub fn fn_2992f981(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f993 a 2992f993.
pub fn fn_2992f993(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f9a5 a 2992f9a5.
pub fn fn_2992f9a5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f9b7 a 2992f9b7.
pub fn fn_2992f9b7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f9c9 a 2992f9c9.
pub fn fn_2992f9c9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f9db a 2992f9db.
pub fn fn_2992f9db(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f9ed a 2992f9ed.
pub fn fn_2992f9ed(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992f9ff a 2992f9ff.
pub fn fn_2992f9ff(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fa11 a 2992fa11.
pub fn fn_2992fa11(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fa23 a 2992fa23.
pub fn fn_2992fa23(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fa35 a 2992fa35.
pub fn fn_2992fa35(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fa47 a 2992fa47.
pub fn fn_2992fa47(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fa59 a 2992fa59.
pub fn fn_2992fa59(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fa6b a 2992fa6b.
pub fn fn_2992fa6b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fa7d a 2992fa7d.
pub fn fn_2992fa7d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fa8f a 2992fa8f.
pub fn fn_2992fa8f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992faa1 a 2992faa1.
pub fn fn_2992faa1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fab3 a 2992fab3.
pub fn fn_2992fab3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fac5 a 2992fac5.
pub fn fn_2992fac5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992facd a 2992facd.
pub fn fn_2992facd(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fad5 a 2992fad5.
pub fn fn_2992fad5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fae7 a 2992fae7.
pub fn fn_2992fae7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992faf9 a 2992faf9.
pub fn fn_2992faf9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb0b a 2992fb0b.
pub fn fn_2992fb0b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb1d a 2992fb1d.
pub fn fn_2992fb1d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb2f a 2992fb2f.
pub fn fn_2992fb2f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb41 a 2992fb41.
pub fn fn_2992fb41(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb53 a 2992fb53.
pub fn fn_2992fb53(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb65 a 2992fb65.
pub fn fn_2992fb65(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb78 a 2992fb78.
pub fn fn_2992fb78(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb80 a 2992fb80.
pub fn fn_2992fb80(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb88 a 2992fb88.
pub fn fn_2992fb88(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb90 a 2992fb90.
pub fn fn_2992fb90(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff70, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fb9b a 2992fb9b.
pub fn fn_2992fb9b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff60, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fba6 a 2992fba6.
pub fn fn_2992fba6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff80, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbae a 2992fbae.
pub fn fn_2992fbae(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff38, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x29807f01, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbb9 a 2992fbb9.
pub fn fn_2992fbb9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff50, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbc4 a 2992fbc4.
pub fn fn_2992fbc4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbcc a 2992fbcc.
pub fn fn_2992fbcc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbde a 2992fbde.
pub fn fn_2992fbde(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbe6 a 2992fbe6.
pub fn fn_2992fbe6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807f01, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbee a 2992fbee.
pub fn fn_2992fbee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbf6 a 2992fbf6.
pub fn fn_2992fbf6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fbfe a 2992fbfe.
pub fn fn_2992fbfe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc06 a 2992fc06.
pub fn fn_2992fc06(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc0e a 2992fc0e.
pub fn fn_2992fc0e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc20 a 2992fc20.
pub fn fn_2992fc20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992fc28, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc34 a 2992fc34.
pub fn fn_2992fc34(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc46 a 2992fc46.
pub fn fn_2992fc46(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc58 a 2992fc58.
pub fn fn_2992fc58(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc6a a 2992fc6a.
pub fn fn_2992fc6a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc7c a 2992fc7c.
pub fn fn_2992fc7c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fc8e a 2992fc8e.
pub fn fn_2992fc8e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fca0 a 2992fca0.
pub fn fn_2992fca0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fcb2 a 2992fcb2.
pub fn fn_2992fcb2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fcc4 a 2992fcc4.
pub fn fn_2992fcc4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fcd6 a 2992fcd6.
pub fn fn_2992fcd6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fce8 a 2992fce8.
pub fn fn_2992fce8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fcfa a 2992fcfa.
pub fn fn_2992fcfa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd0c a 2992fd0c.
pub fn fn_2992fd0c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd1e a 2992fd1e.
pub fn fn_2992fd1e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd30 a 2992fd30.
pub fn fn_2992fd30(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd42 a 2992fd42.
pub fn fn_2992fd42(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd54 a 2992fd54.
pub fn fn_2992fd54(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd66 a 2992fd66.
pub fn fn_2992fd66(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd78 a 2992fd78.
pub fn fn_2992fd78(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd8a a 2992fd8a.
pub fn fn_2992fd8a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fd92 a 2992fd92.
pub fn fn_2992fd92(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fda4 a 2992fda4.
pub fn fn_2992fda4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fdac a 2992fdac.
pub fn fn_2992fdac(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fdbe a 2992fdbe.
pub fn fn_2992fdbe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fdc6 a 2992fdc6.
pub fn fn_2992fdc6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2990502e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fdd8 a 2992fdd8.
pub fn fn_2992fdd8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fdea a 2992fdea.
pub fn fn_2992fdea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fdfc a 2992fdfc.
pub fn fn_2992fdfc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe0e a 2992fe0e.
pub fn fn_2992fe0e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe20 a 2992fe20.
pub fn fn_2992fe20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe32 a 2992fe32.
pub fn fn_2992fe32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992fe3a, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe46 a 2992fe46.
pub fn fn_2992fe46(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe4e a 2992fe4e.
pub fn fn_2992fe4e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe60 a 2992fe60.
pub fn fn_2992fe60(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe72 a 2992fe72.
pub fn fn_2992fe72(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe84 a 2992fe84.
pub fn fn_2992fe84(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fe96 a 2992fe96.
pub fn fn_2992fe96(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fea8 a 2992fea8.
pub fn fn_2992fea8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992feba a 2992feba.
pub fn fn_2992feba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fecc a 2992fecc.
pub fn fn_2992fecc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fede a 2992fede.
pub fn fn_2992fede(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fef0 a 2992fef0.
pub fn fn_2992fef0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fef8 a 2992fef8.
pub fn fn_2992fef8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff00 a 2992ff00.
pub fn fn_2992ff00(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff12 a 2992ff12.
pub fn fn_2992ff12(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff24 a 2992ff24.
pub fn fn_2992ff24(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff36 a 2992ff36.
pub fn fn_2992ff36(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff48 a 2992ff48.
pub fn fn_2992ff48(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff5a a 2992ff5a.
pub fn fn_2992ff5a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff6c a 2992ff6c.
pub fn fn_2992ff6c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff7e a 2992ff7e.
pub fn fn_2992ff7e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ff90 a 2992ff90.
pub fn fn_2992ff90(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ffa2 a 2992ffa2.
pub fn fn_2992ffa2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ffb4 a 2992ffb4.
pub fn fn_2992ffb4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ffc6 a 2992ffc6.
pub fn fn_2992ffc6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ffd8 a 2992ffd8.
pub fn fn_2992ffd8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ffea a 2992ffea.
pub fn fn_2992ffea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992fffc a 2992fffc.
pub fn fn_2992fffc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993000e a 2993000e.
pub fn fn_2993000e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930020 a 29930020.
pub fn fn_29930020(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930032 a 29930032.
pub fn fn_29930032(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930044 a 29930044.
pub fn fn_29930044(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930056 a 29930056.
pub fn fn_29930056(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930068 a 29930068.
pub fn fn_29930068(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x298010a9, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993007a a 2993007a.
pub fn fn_2993007a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29930082, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993008e a 2993008e.
pub fn fn_2993008e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930096 a 29930096.
pub fn fn_29930096(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299300a8 a 299300a8.
pub fn fn_299300a8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299300ba a 299300ba.
pub fn fn_299300ba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299300cc a 299300cc.
pub fn fn_299300cc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299300de a 299300de.
pub fn fn_299300de(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299300f0 a 299300f0.
pub fn fn_299300f0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930102 a 29930102.
pub fn fn_29930102(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930114 a 29930114.
pub fn fn_29930114(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930126 a 29930126.
pub fn fn_29930126(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930138 a 29930138.
pub fn fn_29930138(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993014a a 2993014a.
pub fn fn_2993014a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993015c a 2993015c.
pub fn fn_2993015c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993016e a 2993016e.
pub fn fn_2993016e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930180 a 29930180.
pub fn fn_29930180(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930192 a 29930192.
pub fn fn_29930192(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299301a4 a 299301a4.
pub fn fn_299301a4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299301b6 a 299301b6.
pub fn fn_299301b6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299301c8 a 299301c8.
pub fn fn_299301c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299301da a 299301da.
pub fn fn_299301da(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299301ec a 299301ec.
pub fn fn_299301ec(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299301fe a 299301fe.
pub fn fn_299301fe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930210 a 29930210.
pub fn fn_29930210(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930222 a 29930222.
pub fn fn_29930222(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930234 a 29930234.
pub fn fn_29930234(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930246 a 29930246.
pub fn fn_29930246(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930258 a 29930258.
pub fn fn_29930258(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993026a a 2993026a.
pub fn fn_2993026a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993027c a 2993027c.
pub fn fn_2993027c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993028e a 2993028e.
pub fn fn_2993028e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299302a0 a 299302a0.
pub fn fn_299302a0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299302b2 a 299302b2.
pub fn fn_299302b2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299302c4 a 299302c4.
pub fn fn_299302c4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299302d6 a 299302d6.
pub fn fn_299302d6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299302e8 a 299302e8.
pub fn fn_299302e8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299302fa a 299302fa.
pub fn fn_299302fa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993030c a 2993030c.
pub fn fn_2993030c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930314 a 29930314.
pub fn fn_29930314(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993031c a 2993031c.
pub fn fn_2993031c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993032e a 2993032e.
pub fn fn_2993032e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930340 a 29930340.
pub fn fn_29930340(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930352 a 29930352.
pub fn fn_29930352(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930364 a 29930364.
pub fn fn_29930364(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930376 a 29930376.
pub fn fn_29930376(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993037e a 2993037e.
pub fn fn_2993037e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930390 a 29930390.
pub fn fn_29930390(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299303a2 a 299303a2.
pub fn fn_299303a2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299303b4 a 299303b4.
pub fn fn_299303b4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299303c6 a 299303c6.
pub fn fn_299303c6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x29872baf, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299303d8 a 299303d8.
pub fn fn_299303d8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299303f4 a 299303f4.
pub fn fn_299303f4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299303fc a 299303fc.
pub fn fn_299303fc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930404 a 29930404.
pub fn fn_29930404(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993040c a 2993040c.
pub fn fn_2993040c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930414 a 29930414.
pub fn fn_29930414(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993041c a 2993041c.
pub fn fn_2993041c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993042e a 2993042e.
pub fn fn_2993042e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29930436, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930442 a 29930442.
pub fn fn_29930442(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993044a a 2993044a.
pub fn fn_2993044a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807f01, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993045c a 2993045c.
pub fn fn_2993045c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930464 a 29930464.
pub fn fn_29930464(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffc2c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2990910e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993046f a 2993046f.
pub fn fn_2993046f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff7c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x29807f01, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993047a a 2993047a.
pub fn fn_2993047a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930482 a 29930482.
pub fn fn_29930482(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930494 a 29930494.
pub fn fn_29930494(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299304a6 a 299304a6.
pub fn fn_299304a6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299304b8 a 299304b8.
pub fn fn_299304b8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299304ca a 299304ca.
pub fn fn_299304ca(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299304dc a 299304dc.
pub fn fn_299304dc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299304ee a 299304ee.
pub fn fn_299304ee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930500 a 29930500.
pub fn fn_29930500(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930512 a 29930512.
pub fn fn_29930512(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930524 a 29930524.
pub fn fn_29930524(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930536 a 29930536.
pub fn fn_29930536(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930548 a 29930548.
pub fn fn_29930548(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993055a a 2993055a.
pub fn fn_2993055a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993056c a 2993056c.
pub fn fn_2993056c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993057e a 2993057e.
pub fn fn_2993057e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930590 a 29930590.
pub fn fn_29930590(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299305a2 a 299305a2.
pub fn fn_299305a2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299305b4 a 299305b4.
pub fn fn_299305b4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299305c6 a 299305c6.
pub fn fn_299305c6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299305d8 a 299305d8.
pub fn fn_299305d8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299305ea a 299305ea.
pub fn fn_299305ea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299305fc a 299305fc.
pub fn fn_299305fc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993060e a 2993060e.
pub fn fn_2993060e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930620 a 29930620.
pub fn fn_29930620(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930632 a 29930632.
pub fn fn_29930632(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930644 a 29930644.
pub fn fn_29930644(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930656 a 29930656.
pub fn fn_29930656(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930668 a 29930668.
pub fn fn_29930668(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993067a a 2993067a.
pub fn fn_2993067a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993068c a 2993068c.
pub fn fn_2993068c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993069e a 2993069e.
pub fn fn_2993069e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299306b0 a 299306b0.
pub fn fn_299306b0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299306c2 a 299306c2.
pub fn fn_299306c2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299306d4 a 299306d4.
pub fn fn_299306d4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299306e6 a 299306e6.
pub fn fn_299306e6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299306f8 a 299306f8.
pub fn fn_299306f8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930700 a 29930700.
pub fn fn_29930700(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930712 a 29930712.
pub fn fn_29930712(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930724 a 29930724.
pub fn fn_29930724(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993072c a 2993072c.
pub fn fn_2993072c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffe54, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x298c9016, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930741 a 29930741.
pub fn fn_29930741(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930753 a 29930753.
pub fn fn_29930753(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930765 a 29930765.
pub fn fn_29930765(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930777 a 29930777.
pub fn fn_29930777(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930789 a 29930789.
pub fn fn_29930789(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993079b a 2993079b.
pub fn fn_2993079b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299307b0 a 299307b0.
pub fn fn_299307b0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffdac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2980885d, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299307c8 a 299307c8.
pub fn fn_299307c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffdac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2980885d, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299307e0 a 299307e0.
pub fn fn_299307e0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffdac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2980885d, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299307f8 a 299307f8.
pub fn fn_299307f8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x29808290, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993080c a 2993080c.
pub fn fn_2993080c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29930817, 4))?;
                st.call(vn(417, 0x298092af, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930824 a 29930824.
pub fn fn_29930824(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2993082c, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930838 a 29930838.
pub fn fn_29930838(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993084a a 2993084a.
pub fn fn_2993084a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993085c a 2993085c.
pub fn fn_2993085c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993086e a 2993086e.
pub fn fn_2993086e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930880 a 29930880.
pub fn fn_29930880(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930892 a 29930892.
pub fn fn_29930892(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299308a4 a 299308a4.
pub fn fn_299308a4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299308b6 a 299308b6.
pub fn fn_299308b6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299308c8 a 299308c8.
pub fn fn_299308c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299308d0 a 299308d0.
pub fn fn_299308d0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299308d8 a 299308d8.
pub fn fn_299308d8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299308e0 a 299308e0.
pub fn fn_299308e0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299308e8 a 299308e8.
pub fn fn_299308e8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299308f0 a 299308f0.
pub fn fn_299308f0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930902 a 29930902.
pub fn fn_29930902(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930914 a 29930914.
pub fn fn_29930914(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930926 a 29930926.
pub fn fn_29930926(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930938 a 29930938.
pub fn fn_29930938(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993094a a 2993094a.
pub fn fn_2993094a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993095c a 2993095c.
pub fn fn_2993095c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993096e a 2993096e.
pub fn fn_2993096e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930980 a 29930980.
pub fn fn_29930980(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930992 a 29930992.
pub fn fn_29930992(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299309a4 a 299309a4.
pub fn fn_299309a4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299309b6 a 299309b6.
pub fn fn_299309b6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299309c8 a 299309c8.
pub fn fn_299309c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299309da a 299309da.
pub fn fn_299309da(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299309ec a 299309ec.
pub fn fn_299309ec(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299309fe a 299309fe.
pub fn fn_299309fe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930a10 a 29930a10.
pub fn fn_29930a10(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930a22 a 29930a22.
pub fn fn_29930a22(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930a34 a 29930a34.
pub fn fn_29930a34(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29930a3c, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930a48 a 29930a48.
pub fn fn_29930a48(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930a5a a 29930a5a.
pub fn fn_29930a5a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930a6c a 29930a6c.
pub fn fn_29930a6c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930a7e a 29930a7e.
pub fn fn_29930a7e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930a90 a 29930a90.
pub fn fn_29930a90(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930aa2 a 29930aa2.
pub fn fn_29930aa2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930ab4 a 29930ab4.
pub fn fn_29930ab4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930ac6 a 29930ac6.
pub fn fn_29930ac6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930ad8 a 29930ad8.
pub fn fn_29930ad8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930aea a 29930aea.
pub fn fn_29930aea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930afc a 29930afc.
pub fn fn_29930afc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b0e a 29930b0e.
pub fn fn_29930b0e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b20 a 29930b20.
pub fn fn_29930b20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b32 a 29930b32.
pub fn fn_29930b32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b44 a 29930b44.
pub fn fn_29930b44(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b56 a 29930b56.
pub fn fn_29930b56(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b68 a 29930b68.
pub fn fn_29930b68(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b7a a 29930b7a.
pub fn fn_29930b7a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b82 a 29930b82.
pub fn fn_29930b82(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2990502e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930b94 a 29930b94.
pub fn fn_29930b94(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930ba6 a 29930ba6.
pub fn fn_29930ba6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930bb8 a 29930bb8.
pub fn fn_29930bb8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930bca a 29930bca.
pub fn fn_29930bca(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930bdc a 29930bdc.
pub fn fn_29930bdc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930bee a 29930bee.
pub fn fn_29930bee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29930bf6, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c02 a 29930c02.
pub fn fn_29930c02(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c14 a 29930c14.
pub fn fn_29930c14(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c26 a 29930c26.
pub fn fn_29930c26(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c38 a 29930c38.
pub fn fn_29930c38(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c4a a 29930c4a.
pub fn fn_29930c4a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c5c a 29930c5c.
pub fn fn_29930c5c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c6e a 29930c6e.
pub fn fn_29930c6e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c80 a 29930c80.
pub fn fn_29930c80(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c92 a 29930c92.
pub fn fn_29930c92(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930c9a a 29930c9a.
pub fn fn_29930c9a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930ca2 a 29930ca2.
pub fn fn_29930ca2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930cb4 a 29930cb4.
pub fn fn_29930cb4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930cc6 a 29930cc6.
pub fn fn_29930cc6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930cd8 a 29930cd8.
pub fn fn_29930cd8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930cea a 29930cea.
pub fn fn_29930cea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930cfc a 29930cfc.
pub fn fn_29930cfc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d0e a 29930d0e.
pub fn fn_29930d0e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d20 a 29930d20.
pub fn fn_29930d20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d32 a 29930d32.
pub fn fn_29930d32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d44 a 29930d44.
pub fn fn_29930d44(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d56 a 29930d56.
pub fn fn_29930d56(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d68 a 29930d68.
pub fn fn_29930d68(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d7a a 29930d7a.
pub fn fn_29930d7a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d8c a 29930d8c.
pub fn fn_29930d8c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930d9e a 29930d9e.
pub fn fn_29930d9e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930db0 a 29930db0.
pub fn fn_29930db0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930dc2 a 29930dc2.
pub fn fn_29930dc2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930dd4 a 29930dd4.
pub fn fn_29930dd4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930de6 a 29930de6.
pub fn fn_29930de6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29930dee, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930dfa a 29930dfa.
pub fn fn_29930dfa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e02 a 29930e02.
pub fn fn_29930e02(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e14 a 29930e14.
pub fn fn_29930e14(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e26 a 29930e26.
pub fn fn_29930e26(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e38 a 29930e38.
pub fn fn_29930e38(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e4a a 29930e4a.
pub fn fn_29930e4a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e5c a 29930e5c.
pub fn fn_29930e5c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e6e a 29930e6e.
pub fn fn_29930e6e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e80 a 29930e80.
pub fn fn_29930e80(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930e92 a 29930e92.
pub fn fn_29930e92(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930ea4 a 29930ea4.
pub fn fn_29930ea4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930eb6 a 29930eb6.
pub fn fn_29930eb6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930ec8 a 29930ec8.
pub fn fn_29930ec8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930eda a 29930eda.
pub fn fn_29930eda(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930eec a 29930eec.
pub fn fn_29930eec(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930efe a 29930efe.
pub fn fn_29930efe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930f10 a 29930f10.
pub fn fn_29930f10(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930f22 a 29930f22.
pub fn fn_29930f22(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930f34 a 29930f34.
pub fn fn_29930f34(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930f46 a 29930f46.
pub fn fn_29930f46(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930f58 a 29930f58.
pub fn fn_29930f58(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930f6a a 29930f6a.
pub fn fn_29930f6a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930f7c a 29930f7c.
pub fn fn_29930f7c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930f8e a 29930f8e.
pub fn fn_29930f8e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930fa0 a 29930fa0.
pub fn fn_29930fa0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930fb2 a 29930fb2.
pub fn fn_29930fb2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930fc4 a 29930fc4.
pub fn fn_29930fc4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930fd6 a 29930fd6.
pub fn fn_29930fd6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930fe8 a 29930fe8.
pub fn fn_29930fe8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29930ffa a 29930ffa.
pub fn fn_29930ffa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993100c a 2993100c.
pub fn fn_2993100c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993101e a 2993101e.
pub fn fn_2993101e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931030 a 29931030.
pub fn fn_29931030(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931042 a 29931042.
pub fn fn_29931042(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931054 a 29931054.
pub fn fn_29931054(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931066 a 29931066.
pub fn fn_29931066(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931078 a 29931078.
pub fn fn_29931078(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931080 a 29931080.
pub fn fn_29931080(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931088 a 29931088.
pub fn fn_29931088(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993109a a 2993109a.
pub fn fn_2993109a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299310ac a 299310ac.
pub fn fn_299310ac(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299310be a 299310be.
pub fn fn_299310be(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299310d0 a 299310d0.
pub fn fn_299310d0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299310e2 a 299310e2.
pub fn fn_299310e2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299310f4 a 299310f4.
pub fn fn_299310f4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931106 a 29931106.
pub fn fn_29931106(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931118 a 29931118.
pub fn fn_29931118(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993112c a 2993112c.
pub fn fn_2993112c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29931134, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931140 a 29931140.
pub fn fn_29931140(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931148 a 29931148.
pub fn fn_29931148(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29813942, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931150 a 29931150.
pub fn fn_29931150(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931158 a 29931158.
pub fn fn_29931158(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff80, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29808590, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931160 a 29931160.
pub fn fn_29931160(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931168 a 29931168.
pub fn fn_29931168(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931170 a 29931170.
pub fn fn_29931170(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff80, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931182 a 29931182.
pub fn fn_29931182(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993118a a 2993118a.
pub fn fn_2993118a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993119c a 2993119c.
pub fn fn_2993119c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311a4 a 299311a4.
pub fn fn_299311a4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311ac a 299311ac.
pub fn fn_299311ac(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311b4 a 299311b4.
pub fn fn_299311b4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311bc a 299311bc.
pub fn fn_299311bc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311c4 a 299311c4.
pub fn fn_299311c4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff9c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311d6 a 299311d6.
pub fn fn_299311d6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311de a 299311de.
pub fn fn_299311de(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311e6 a 299311e6.
pub fn fn_299311e6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff84, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311ee a 299311ee.
pub fn fn_299311ee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311f6 a 299311f6.
pub fn fn_299311f6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299311fe a 299311fe.
pub fn fn_299311fe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931206 a 29931206.
pub fn fn_29931206(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931218 a 29931218.
pub fn fn_29931218(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993122a a 2993122a.
pub fn fn_2993122a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993123c a 2993123c.
pub fn fn_2993123c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993124e a 2993124e.
pub fn fn_2993124e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931260 a 29931260.
pub fn fn_29931260(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931272 a 29931272.
pub fn fn_29931272(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931284 a 29931284.
pub fn fn_29931284(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931296 a 29931296.
pub fn fn_29931296(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299312a8 a 299312a8.
pub fn fn_299312a8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299312ba a 299312ba.
pub fn fn_299312ba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299312cc a 299312cc.
pub fn fn_299312cc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299312de a 299312de.
pub fn fn_299312de(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299312f0 a 299312f0.
pub fn fn_299312f0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931302 a 29931302.
pub fn fn_29931302(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931314 a 29931314.
pub fn fn_29931314(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931326 a 29931326.
pub fn fn_29931326(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931338 a 29931338.
pub fn fn_29931338(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993134a a 2993134a.
pub fn fn_2993134a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931352 a 29931352.
pub fn fn_29931352(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2990502e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993135a a 2993135a.
pub fn fn_2993135a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931362 a 29931362.
pub fn fn_29931362(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993136a a 2993136a.
pub fn fn_2993136a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993137c a 2993137c.
pub fn fn_2993137c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931384 a 29931384.
pub fn fn_29931384(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2990502e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931396 a 29931396.
pub fn fn_29931396(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299313a8 a 299313a8.
pub fn fn_299313a8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299313ba a 299313ba.
pub fn fn_299313ba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299313cc a 299313cc.
pub fn fn_299313cc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299313de a 299313de.
pub fn fn_299313de(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299313f0 a 299313f0.
pub fn fn_299313f0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931402 a 29931402.
pub fn fn_29931402(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2993140a, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931416 a 29931416.
pub fn fn_29931416(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931428 a 29931428.
pub fn fn_29931428(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931430 a 29931430.
pub fn fn_29931430(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807f01, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931442 a 29931442.
pub fn fn_29931442(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931454 a 29931454.
pub fn fn_29931454(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993145c a 2993145c.
pub fn fn_2993145c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931464 a 29931464.
pub fn fn_29931464(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993146c a 2993146c.
pub fn fn_2993146c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993147e a 2993147e.
pub fn fn_2993147e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931490 a 29931490.
pub fn fn_29931490(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299314a2 a 299314a2.
pub fn fn_299314a2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299314b4 a 299314b4.
pub fn fn_299314b4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299314c6 a 299314c6.
pub fn fn_299314c6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299314d8 a 299314d8.
pub fn fn_299314d8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299314ea a 299314ea.
pub fn fn_299314ea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299314fc a 299314fc.
pub fn fn_299314fc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993150e a 2993150e.
pub fn fn_2993150e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931516 a 29931516.
pub fn fn_29931516(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931528 a 29931528.
pub fn fn_29931528(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931530 a 29931530.
pub fn fn_29931530(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931538 a 29931538.
pub fn fn_29931538(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931540 a 29931540.
pub fn fn_29931540(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931552 a 29931552.
pub fn fn_29931552(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931564 a 29931564.
pub fn fn_29931564(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931576 a 29931576.
pub fn fn_29931576(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931588 a 29931588.
pub fn fn_29931588(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993159a a 2993159a.
pub fn fn_2993159a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299315ac a 299315ac.
pub fn fn_299315ac(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299315be a 299315be.
pub fn fn_299315be(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299315d0 a 299315d0.
pub fn fn_299315d0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299315e2 a 299315e2.
pub fn fn_299315e2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299315ea a 299315ea.
pub fn fn_299315ea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299315f2 a 299315f2.
pub fn fn_299315f2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29813942, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299315fa a 299315fa.
pub fn fn_299315fa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993160c a 2993160c.
pub fn fn_2993160c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993161e a 2993161e.
pub fn fn_2993161e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931630 a 29931630.
pub fn fn_29931630(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931642 a 29931642.
pub fn fn_29931642(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931654 a 29931654.
pub fn fn_29931654(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931666 a 29931666.
pub fn fn_29931666(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931678 a 29931678.
pub fn fn_29931678(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993168a a 2993168a.
pub fn fn_2993168a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993169c a 2993169c.
pub fn fn_2993169c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299316a4 a 299316a4.
pub fn fn_299316a4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299316b6 a 299316b6.
pub fn fn_299316b6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299316be a 299316be.
pub fn fn_299316be(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299316d0 a 299316d0.
pub fn fn_299316d0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299316e2 a 299316e2.
pub fn fn_299316e2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299316ea a 299316ea.
pub fn fn_299316ea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299316fc a 299316fc.
pub fn fn_299316fc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993170e a 2993170e.
pub fn fn_2993170e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29931716, 4))?;
                st.call(vn(417, 0x29904b62, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931722 a 29931722.
pub fn fn_29931722(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993172a a 2993172a.
pub fn fn_2993172a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993173c a 2993173c.
pub fn fn_2993173c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2993174e a 2993174e.
pub fn fn_2993174e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931760 a 29931760.
pub fn fn_29931760(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931772 a 29931772.
pub fn fn_29931772(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931784 a 29931784.
pub fn fn_29931784(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29931796 a 29931796.
pub fn fn_29931796(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}


pub static FUNCTIONS: &[(u64, fn(&mut State) -> Result<()>)] = &[
    (0x2992f7a3u64, fn_2992f7a3),
    (0x2992f7b5u64, fn_2992f7b5),
    (0x2992f7c7u64, fn_2992f7c7),
    (0x2992f7d9u64, fn_2992f7d9),
    (0x2992f7ebu64, fn_2992f7eb),
    (0x2992f7fdu64, fn_2992f7fd),
    (0x2992f80fu64, fn_2992f80f),
    (0x2992f821u64, fn_2992f821),
    (0x2992f835u64, fn_2992f835),
    (0x2992f83du64, fn_2992f83d),
    (0x2992f84fu64, fn_2992f84f),
    (0x2992f861u64, fn_2992f861),
    (0x2992f873u64, fn_2992f873),
    (0x2992f885u64, fn_2992f885),
    (0x2992f897u64, fn_2992f897),
    (0x2992f8a9u64, fn_2992f8a9),
    (0x2992f8bbu64, fn_2992f8bb),
    (0x2992f8cdu64, fn_2992f8cd),
    (0x2992f8dfu64, fn_2992f8df),
    (0x2992f8f1u64, fn_2992f8f1),
    (0x2992f903u64, fn_2992f903),
    (0x2992f915u64, fn_2992f915),
    (0x2992f927u64, fn_2992f927),
    (0x2992f939u64, fn_2992f939),
    (0x2992f94bu64, fn_2992f94b),
    (0x2992f95du64, fn_2992f95d),
    (0x2992f96fu64, fn_2992f96f),
    (0x2992f981u64, fn_2992f981),
    (0x2992f993u64, fn_2992f993),
    (0x2992f9a5u64, fn_2992f9a5),
    (0x2992f9b7u64, fn_2992f9b7),
    (0x2992f9c9u64, fn_2992f9c9),
    (0x2992f9dbu64, fn_2992f9db),
    (0x2992f9edu64, fn_2992f9ed),
    (0x2992f9ffu64, fn_2992f9ff),
    (0x2992fa11u64, fn_2992fa11),
    (0x2992fa23u64, fn_2992fa23),
    (0x2992fa35u64, fn_2992fa35),
    (0x2992fa47u64, fn_2992fa47),
    (0x2992fa59u64, fn_2992fa59),
    (0x2992fa6bu64, fn_2992fa6b),
    (0x2992fa7du64, fn_2992fa7d),
    (0x2992fa8fu64, fn_2992fa8f),
    (0x2992faa1u64, fn_2992faa1),
    (0x2992fab3u64, fn_2992fab3),
    (0x2992fac5u64, fn_2992fac5),
    (0x2992facdu64, fn_2992facd),
    (0x2992fad5u64, fn_2992fad5),
    (0x2992fae7u64, fn_2992fae7),
    (0x2992faf9u64, fn_2992faf9),
    (0x2992fb0bu64, fn_2992fb0b),
    (0x2992fb1du64, fn_2992fb1d),
    (0x2992fb2fu64, fn_2992fb2f),
    (0x2992fb41u64, fn_2992fb41),
    (0x2992fb53u64, fn_2992fb53),
    (0x2992fb65u64, fn_2992fb65),
    (0x2992fb78u64, fn_2992fb78),
    (0x2992fb80u64, fn_2992fb80),
    (0x2992fb88u64, fn_2992fb88),
    (0x2992fb90u64, fn_2992fb90),
    (0x2992fb9bu64, fn_2992fb9b),
    (0x2992fba6u64, fn_2992fba6),
    (0x2992fbaeu64, fn_2992fbae),
    (0x2992fbb9u64, fn_2992fbb9),
    (0x2992fbc4u64, fn_2992fbc4),
    (0x2992fbccu64, fn_2992fbcc),
    (0x2992fbdeu64, fn_2992fbde),
    (0x2992fbe6u64, fn_2992fbe6),
    (0x2992fbeeu64, fn_2992fbee),
    (0x2992fbf6u64, fn_2992fbf6),
    (0x2992fbfeu64, fn_2992fbfe),
    (0x2992fc06u64, fn_2992fc06),
    (0x2992fc0eu64, fn_2992fc0e),
    (0x2992fc20u64, fn_2992fc20),
    (0x2992fc34u64, fn_2992fc34),
    (0x2992fc46u64, fn_2992fc46),
    (0x2992fc58u64, fn_2992fc58),
    (0x2992fc6au64, fn_2992fc6a),
    (0x2992fc7cu64, fn_2992fc7c),
    (0x2992fc8eu64, fn_2992fc8e),
    (0x2992fca0u64, fn_2992fca0),
    (0x2992fcb2u64, fn_2992fcb2),
    (0x2992fcc4u64, fn_2992fcc4),
    (0x2992fcd6u64, fn_2992fcd6),
    (0x2992fce8u64, fn_2992fce8),
    (0x2992fcfau64, fn_2992fcfa),
    (0x2992fd0cu64, fn_2992fd0c),
    (0x2992fd1eu64, fn_2992fd1e),
    (0x2992fd30u64, fn_2992fd30),
    (0x2992fd42u64, fn_2992fd42),
    (0x2992fd54u64, fn_2992fd54),
    (0x2992fd66u64, fn_2992fd66),
    (0x2992fd78u64, fn_2992fd78),
    (0x2992fd8au64, fn_2992fd8a),
    (0x2992fd92u64, fn_2992fd92),
    (0x2992fda4u64, fn_2992fda4),
    (0x2992fdacu64, fn_2992fdac),
    (0x2992fdbeu64, fn_2992fdbe),
    (0x2992fdc6u64, fn_2992fdc6),
    (0x2992fdd8u64, fn_2992fdd8),
    (0x2992fdeau64, fn_2992fdea),
    (0x2992fdfcu64, fn_2992fdfc),
    (0x2992fe0eu64, fn_2992fe0e),
    (0x2992fe20u64, fn_2992fe20),
    (0x2992fe32u64, fn_2992fe32),
    (0x2992fe46u64, fn_2992fe46),
    (0x2992fe4eu64, fn_2992fe4e),
    (0x2992fe60u64, fn_2992fe60),
    (0x2992fe72u64, fn_2992fe72),
    (0x2992fe84u64, fn_2992fe84),
    (0x2992fe96u64, fn_2992fe96),
    (0x2992fea8u64, fn_2992fea8),
    (0x2992febau64, fn_2992feba),
    (0x2992feccu64, fn_2992fecc),
    (0x2992fedeu64, fn_2992fede),
    (0x2992fef0u64, fn_2992fef0),
    (0x2992fef8u64, fn_2992fef8),
    (0x2992ff00u64, fn_2992ff00),
    (0x2992ff12u64, fn_2992ff12),
    (0x2992ff24u64, fn_2992ff24),
    (0x2992ff36u64, fn_2992ff36),
    (0x2992ff48u64, fn_2992ff48),
    (0x2992ff5au64, fn_2992ff5a),
    (0x2992ff6cu64, fn_2992ff6c),
    (0x2992ff7eu64, fn_2992ff7e),
    (0x2992ff90u64, fn_2992ff90),
    (0x2992ffa2u64, fn_2992ffa2),
    (0x2992ffb4u64, fn_2992ffb4),
    (0x2992ffc6u64, fn_2992ffc6),
    (0x2992ffd8u64, fn_2992ffd8),
    (0x2992ffeau64, fn_2992ffea),
    (0x2992fffcu64, fn_2992fffc),
    (0x2993000eu64, fn_2993000e),
    (0x29930020u64, fn_29930020),
    (0x29930032u64, fn_29930032),
    (0x29930044u64, fn_29930044),
    (0x29930056u64, fn_29930056),
    (0x29930068u64, fn_29930068),
    (0x2993007au64, fn_2993007a),
    (0x2993008eu64, fn_2993008e),
    (0x29930096u64, fn_29930096),
    (0x299300a8u64, fn_299300a8),
    (0x299300bau64, fn_299300ba),
    (0x299300ccu64, fn_299300cc),
    (0x299300deu64, fn_299300de),
    (0x299300f0u64, fn_299300f0),
    (0x29930102u64, fn_29930102),
    (0x29930114u64, fn_29930114),
    (0x29930126u64, fn_29930126),
    (0x29930138u64, fn_29930138),
    (0x2993014au64, fn_2993014a),
    (0x2993015cu64, fn_2993015c),
    (0x2993016eu64, fn_2993016e),
    (0x29930180u64, fn_29930180),
    (0x29930192u64, fn_29930192),
    (0x299301a4u64, fn_299301a4),
    (0x299301b6u64, fn_299301b6),
    (0x299301c8u64, fn_299301c8),
    (0x299301dau64, fn_299301da),
    (0x299301ecu64, fn_299301ec),
    (0x299301feu64, fn_299301fe),
    (0x29930210u64, fn_29930210),
    (0x29930222u64, fn_29930222),
    (0x29930234u64, fn_29930234),
    (0x29930246u64, fn_29930246),
    (0x29930258u64, fn_29930258),
    (0x2993026au64, fn_2993026a),
    (0x2993027cu64, fn_2993027c),
    (0x2993028eu64, fn_2993028e),
    (0x299302a0u64, fn_299302a0),
    (0x299302b2u64, fn_299302b2),
    (0x299302c4u64, fn_299302c4),
    (0x299302d6u64, fn_299302d6),
    (0x299302e8u64, fn_299302e8),
    (0x299302fau64, fn_299302fa),
    (0x2993030cu64, fn_2993030c),
    (0x29930314u64, fn_29930314),
    (0x2993031cu64, fn_2993031c),
    (0x2993032eu64, fn_2993032e),
    (0x29930340u64, fn_29930340),
    (0x29930352u64, fn_29930352),
    (0x29930364u64, fn_29930364),
    (0x29930376u64, fn_29930376),
    (0x2993037eu64, fn_2993037e),
    (0x29930390u64, fn_29930390),
    (0x299303a2u64, fn_299303a2),
    (0x299303b4u64, fn_299303b4),
    (0x299303c6u64, fn_299303c6),
    (0x299303d8u64, fn_299303d8),
    (0x299303f4u64, fn_299303f4),
    (0x299303fcu64, fn_299303fc),
    (0x29930404u64, fn_29930404),
    (0x2993040cu64, fn_2993040c),
    (0x29930414u64, fn_29930414),
    (0x2993041cu64, fn_2993041c),
    (0x2993042eu64, fn_2993042e),
    (0x29930442u64, fn_29930442),
    (0x2993044au64, fn_2993044a),
    (0x2993045cu64, fn_2993045c),
    (0x29930464u64, fn_29930464),
    (0x2993046fu64, fn_2993046f),
    (0x2993047au64, fn_2993047a),
    (0x29930482u64, fn_29930482),
    (0x29930494u64, fn_29930494),
    (0x299304a6u64, fn_299304a6),
    (0x299304b8u64, fn_299304b8),
    (0x299304cau64, fn_299304ca),
    (0x299304dcu64, fn_299304dc),
    (0x299304eeu64, fn_299304ee),
    (0x29930500u64, fn_29930500),
    (0x29930512u64, fn_29930512),
    (0x29930524u64, fn_29930524),
    (0x29930536u64, fn_29930536),
    (0x29930548u64, fn_29930548),
    (0x2993055au64, fn_2993055a),
    (0x2993056cu64, fn_2993056c),
    (0x2993057eu64, fn_2993057e),
    (0x29930590u64, fn_29930590),
    (0x299305a2u64, fn_299305a2),
    (0x299305b4u64, fn_299305b4),
    (0x299305c6u64, fn_299305c6),
    (0x299305d8u64, fn_299305d8),
    (0x299305eau64, fn_299305ea),
    (0x299305fcu64, fn_299305fc),
    (0x2993060eu64, fn_2993060e),
    (0x29930620u64, fn_29930620),
    (0x29930632u64, fn_29930632),
    (0x29930644u64, fn_29930644),
    (0x29930656u64, fn_29930656),
    (0x29930668u64, fn_29930668),
    (0x2993067au64, fn_2993067a),
    (0x2993068cu64, fn_2993068c),
    (0x2993069eu64, fn_2993069e),
    (0x299306b0u64, fn_299306b0),
    (0x299306c2u64, fn_299306c2),
    (0x299306d4u64, fn_299306d4),
    (0x299306e6u64, fn_299306e6),
    (0x299306f8u64, fn_299306f8),
    (0x29930700u64, fn_29930700),
    (0x29930712u64, fn_29930712),
    (0x29930724u64, fn_29930724),
    (0x2993072cu64, fn_2993072c),
    (0x29930741u64, fn_29930741),
    (0x29930753u64, fn_29930753),
    (0x29930765u64, fn_29930765),
    (0x29930777u64, fn_29930777),
    (0x29930789u64, fn_29930789),
    (0x2993079bu64, fn_2993079b),
    (0x299307b0u64, fn_299307b0),
    (0x299307c8u64, fn_299307c8),
    (0x299307e0u64, fn_299307e0),
    (0x299307f8u64, fn_299307f8),
    (0x2993080cu64, fn_2993080c),
    (0x29930824u64, fn_29930824),
    (0x29930838u64, fn_29930838),
    (0x2993084au64, fn_2993084a),
    (0x2993085cu64, fn_2993085c),
    (0x2993086eu64, fn_2993086e),
    (0x29930880u64, fn_29930880),
    (0x29930892u64, fn_29930892),
    (0x299308a4u64, fn_299308a4),
    (0x299308b6u64, fn_299308b6),
    (0x299308c8u64, fn_299308c8),
    (0x299308d0u64, fn_299308d0),
    (0x299308d8u64, fn_299308d8),
    (0x299308e0u64, fn_299308e0),
    (0x299308e8u64, fn_299308e8),
    (0x299308f0u64, fn_299308f0),
    (0x29930902u64, fn_29930902),
    (0x29930914u64, fn_29930914),
    (0x29930926u64, fn_29930926),
    (0x29930938u64, fn_29930938),
    (0x2993094au64, fn_2993094a),
    (0x2993095cu64, fn_2993095c),
    (0x2993096eu64, fn_2993096e),
    (0x29930980u64, fn_29930980),
    (0x29930992u64, fn_29930992),
    (0x299309a4u64, fn_299309a4),
    (0x299309b6u64, fn_299309b6),
    (0x299309c8u64, fn_299309c8),
    (0x299309dau64, fn_299309da),
    (0x299309ecu64, fn_299309ec),
    (0x299309feu64, fn_299309fe),
    (0x29930a10u64, fn_29930a10),
    (0x29930a22u64, fn_29930a22),
    (0x29930a34u64, fn_29930a34),
    (0x29930a48u64, fn_29930a48),
    (0x29930a5au64, fn_29930a5a),
    (0x29930a6cu64, fn_29930a6c),
    (0x29930a7eu64, fn_29930a7e),
    (0x29930a90u64, fn_29930a90),
    (0x29930aa2u64, fn_29930aa2),
    (0x29930ab4u64, fn_29930ab4),
    (0x29930ac6u64, fn_29930ac6),
    (0x29930ad8u64, fn_29930ad8),
    (0x29930aeau64, fn_29930aea),
    (0x29930afcu64, fn_29930afc),
    (0x29930b0eu64, fn_29930b0e),
    (0x29930b20u64, fn_29930b20),
    (0x29930b32u64, fn_29930b32),
    (0x29930b44u64, fn_29930b44),
    (0x29930b56u64, fn_29930b56),
    (0x29930b68u64, fn_29930b68),
    (0x29930b7au64, fn_29930b7a),
    (0x29930b82u64, fn_29930b82),
    (0x29930b94u64, fn_29930b94),
    (0x29930ba6u64, fn_29930ba6),
    (0x29930bb8u64, fn_29930bb8),
    (0x29930bcau64, fn_29930bca),
    (0x29930bdcu64, fn_29930bdc),
    (0x29930beeu64, fn_29930bee),
    (0x29930c02u64, fn_29930c02),
    (0x29930c14u64, fn_29930c14),
    (0x29930c26u64, fn_29930c26),
    (0x29930c38u64, fn_29930c38),
    (0x29930c4au64, fn_29930c4a),
    (0x29930c5cu64, fn_29930c5c),
    (0x29930c6eu64, fn_29930c6e),
    (0x29930c80u64, fn_29930c80),
    (0x29930c92u64, fn_29930c92),
    (0x29930c9au64, fn_29930c9a),
    (0x29930ca2u64, fn_29930ca2),
    (0x29930cb4u64, fn_29930cb4),
    (0x29930cc6u64, fn_29930cc6),
    (0x29930cd8u64, fn_29930cd8),
    (0x29930ceau64, fn_29930cea),
    (0x29930cfcu64, fn_29930cfc),
    (0x29930d0eu64, fn_29930d0e),
    (0x29930d20u64, fn_29930d20),
    (0x29930d32u64, fn_29930d32),
    (0x29930d44u64, fn_29930d44),
    (0x29930d56u64, fn_29930d56),
    (0x29930d68u64, fn_29930d68),
    (0x29930d7au64, fn_29930d7a),
    (0x29930d8cu64, fn_29930d8c),
    (0x29930d9eu64, fn_29930d9e),
    (0x29930db0u64, fn_29930db0),
    (0x29930dc2u64, fn_29930dc2),
    (0x29930dd4u64, fn_29930dd4),
    (0x29930de6u64, fn_29930de6),
    (0x29930dfau64, fn_29930dfa),
    (0x29930e02u64, fn_29930e02),
    (0x29930e14u64, fn_29930e14),
    (0x29930e26u64, fn_29930e26),
    (0x29930e38u64, fn_29930e38),
    (0x29930e4au64, fn_29930e4a),
    (0x29930e5cu64, fn_29930e5c),
    (0x29930e6eu64, fn_29930e6e),
    (0x29930e80u64, fn_29930e80),
    (0x29930e92u64, fn_29930e92),
    (0x29930ea4u64, fn_29930ea4),
    (0x29930eb6u64, fn_29930eb6),
    (0x29930ec8u64, fn_29930ec8),
    (0x29930edau64, fn_29930eda),
    (0x29930eecu64, fn_29930eec),
    (0x29930efeu64, fn_29930efe),
    (0x29930f10u64, fn_29930f10),
    (0x29930f22u64, fn_29930f22),
    (0x29930f34u64, fn_29930f34),
    (0x29930f46u64, fn_29930f46),
    (0x29930f58u64, fn_29930f58),
    (0x29930f6au64, fn_29930f6a),
    (0x29930f7cu64, fn_29930f7c),
    (0x29930f8eu64, fn_29930f8e),
    (0x29930fa0u64, fn_29930fa0),
    (0x29930fb2u64, fn_29930fb2),
    (0x29930fc4u64, fn_29930fc4),
    (0x29930fd6u64, fn_29930fd6),
    (0x29930fe8u64, fn_29930fe8),
    (0x29930ffau64, fn_29930ffa),
    (0x2993100cu64, fn_2993100c),
    (0x2993101eu64, fn_2993101e),
    (0x29931030u64, fn_29931030),
    (0x29931042u64, fn_29931042),
    (0x29931054u64, fn_29931054),
    (0x29931066u64, fn_29931066),
    (0x29931078u64, fn_29931078),
    (0x29931080u64, fn_29931080),
    (0x29931088u64, fn_29931088),
    (0x2993109au64, fn_2993109a),
    (0x299310acu64, fn_299310ac),
    (0x299310beu64, fn_299310be),
    (0x299310d0u64, fn_299310d0),
    (0x299310e2u64, fn_299310e2),
    (0x299310f4u64, fn_299310f4),
    (0x29931106u64, fn_29931106),
    (0x29931118u64, fn_29931118),
    (0x2993112cu64, fn_2993112c),
    (0x29931140u64, fn_29931140),
    (0x29931148u64, fn_29931148),
    (0x29931150u64, fn_29931150),
    (0x29931158u64, fn_29931158),
    (0x29931160u64, fn_29931160),
    (0x29931168u64, fn_29931168),
    (0x29931170u64, fn_29931170),
    (0x29931182u64, fn_29931182),
    (0x2993118au64, fn_2993118a),
    (0x2993119cu64, fn_2993119c),
    (0x299311a4u64, fn_299311a4),
    (0x299311acu64, fn_299311ac),
    (0x299311b4u64, fn_299311b4),
    (0x299311bcu64, fn_299311bc),
    (0x299311c4u64, fn_299311c4),
    (0x299311d6u64, fn_299311d6),
    (0x299311deu64, fn_299311de),
    (0x299311e6u64, fn_299311e6),
    (0x299311eeu64, fn_299311ee),
    (0x299311f6u64, fn_299311f6),
    (0x299311feu64, fn_299311fe),
    (0x29931206u64, fn_29931206),
    (0x29931218u64, fn_29931218),
    (0x2993122au64, fn_2993122a),
    (0x2993123cu64, fn_2993123c),
    (0x2993124eu64, fn_2993124e),
    (0x29931260u64, fn_29931260),
    (0x29931272u64, fn_29931272),
    (0x29931284u64, fn_29931284),
    (0x29931296u64, fn_29931296),
    (0x299312a8u64, fn_299312a8),
    (0x299312bau64, fn_299312ba),
    (0x299312ccu64, fn_299312cc),
    (0x299312deu64, fn_299312de),
    (0x299312f0u64, fn_299312f0),
    (0x29931302u64, fn_29931302),
    (0x29931314u64, fn_29931314),
    (0x29931326u64, fn_29931326),
    (0x29931338u64, fn_29931338),
    (0x2993134au64, fn_2993134a),
    (0x29931352u64, fn_29931352),
    (0x2993135au64, fn_2993135a),
    (0x29931362u64, fn_29931362),
    (0x2993136au64, fn_2993136a),
    (0x2993137cu64, fn_2993137c),
    (0x29931384u64, fn_29931384),
    (0x29931396u64, fn_29931396),
    (0x299313a8u64, fn_299313a8),
    (0x299313bau64, fn_299313ba),
    (0x299313ccu64, fn_299313cc),
    (0x299313deu64, fn_299313de),
    (0x299313f0u64, fn_299313f0),
    (0x29931402u64, fn_29931402),
    (0x29931416u64, fn_29931416),
    (0x29931428u64, fn_29931428),
    (0x29931430u64, fn_29931430),
    (0x29931442u64, fn_29931442),
    (0x29931454u64, fn_29931454),
    (0x2993145cu64, fn_2993145c),
    (0x29931464u64, fn_29931464),
    (0x2993146cu64, fn_2993146c),
    (0x2993147eu64, fn_2993147e),
    (0x29931490u64, fn_29931490),
    (0x299314a2u64, fn_299314a2),
    (0x299314b4u64, fn_299314b4),
    (0x299314c6u64, fn_299314c6),
    (0x299314d8u64, fn_299314d8),
    (0x299314eau64, fn_299314ea),
    (0x299314fcu64, fn_299314fc),
    (0x2993150eu64, fn_2993150e),
    (0x29931516u64, fn_29931516),
    (0x29931528u64, fn_29931528),
    (0x29931530u64, fn_29931530),
    (0x29931538u64, fn_29931538),
    (0x29931540u64, fn_29931540),
    (0x29931552u64, fn_29931552),
    (0x29931564u64, fn_29931564),
    (0x29931576u64, fn_29931576),
    (0x29931588u64, fn_29931588),
    (0x2993159au64, fn_2993159a),
    (0x299315acu64, fn_299315ac),
    (0x299315beu64, fn_299315be),
    (0x299315d0u64, fn_299315d0),
    (0x299315e2u64, fn_299315e2),
    (0x299315eau64, fn_299315ea),
    (0x299315f2u64, fn_299315f2),
    (0x299315fau64, fn_299315fa),
    (0x2993160cu64, fn_2993160c),
    (0x2993161eu64, fn_2993161e),
    (0x29931630u64, fn_29931630),
    (0x29931642u64, fn_29931642),
    (0x29931654u64, fn_29931654),
    (0x29931666u64, fn_29931666),
    (0x29931678u64, fn_29931678),
    (0x2993168au64, fn_2993168a),
    (0x2993169cu64, fn_2993169c),
    (0x299316a4u64, fn_299316a4),
    (0x299316b6u64, fn_299316b6),
    (0x299316beu64, fn_299316be),
    (0x299316d0u64, fn_299316d0),
    (0x299316e2u64, fn_299316e2),
    (0x299316eau64, fn_299316ea),
    (0x299316fcu64, fn_299316fc),
    (0x2993170eu64, fn_2993170e),
    (0x29931722u64, fn_29931722),
    (0x2993172au64, fn_2993172a),
    (0x2993173cu64, fn_2993173c),
    (0x2993174eu64, fn_2993174e),
    (0x29931760u64, fn_29931760),
    (0x29931772u64, fn_29931772),
    (0x29931784u64, fn_29931784),
    (0x29931796u64, fn_29931796),
];

pub fn lookup(entry: u64) -> Option<fn(&mut State) -> Result<()>> {
    FUNCTIONS.binary_search_by_key(&entry, |x| x.0)
        .ok()
        .map(|i| FUNCTIONS[i].1)
}