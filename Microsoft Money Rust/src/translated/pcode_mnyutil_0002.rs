#![allow(dead_code, unused_variables, unused_mut, unreachable_code, unused_parens)]
use crate::translated::pcode_runtime::*;

/// Raw P-Code di SetTszAlias a 27119b26.
pub fn fn_27119b26(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di TszNameGet a 27119b29.
pub fn fn_27119b29(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(417, 0x27138058, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711ea50, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119b40, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di SetTszName a 27119b47.
pub fn fn_27119b47(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(417, 0x27138058, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711eab8, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119b57, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FCheckedGet a 27119b5a.
pub fn fn_27119b5a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(417, 0x2713805c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711eaf0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119b66, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di SetChecked a 27119b67.
pub fn fn_27119b67(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(417, 0x2713805c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711eae0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119b77, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di SetTszEvent a 27119b7a.
pub fn fn_27119b7a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(417, 0x27138060, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711eab8, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119b8a, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di DtGet a 27119b8d.
pub fn fn_27119b8d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x10, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x41500, 4), vn(417, 0x27138064, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711ea94, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119ba3, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711ea98, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119bad, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di SetDt a 27119bb4.
pub fn fn_27119bb4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(417, 0x27138064, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711eabc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119bc4, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di DtLastTrgrdGet a 27119bc7.
pub fn fn_27119bc7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x10, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x41500, 4), vn(417, 0x27138068, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711ea94, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119bdd, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711ea98, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119be7, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di SetDtLastTrgrd a 27119bee.
pub fn fn_27119bee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(417, 0x27138068, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711eabc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119bfe, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di CDateTrgrData a 27119c01.
pub fn fn_27119c01(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(48, 0x2711d8dc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119c0b, 4))?;
                st.call(vn(417, 0x2711b040, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.or(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0xffffffff, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x2711ed08, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(417, 0x2711ec4c, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6800, 4), vn(548, 0x18, 4), vn(48, 0x110, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119c33, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6800, 4), vn(548, 0x18, 4), vn(48, 0x11c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119c3b, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa100, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa100, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 1), vn(291, 0xa100, 1), vn(48, 0xff, 1))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 1))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x271213b0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di CDateTrgrData a 27119c59.
pub fn fn_27119c59(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(48, 0x2711d8f0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119c63, 4))?;
                st.call(vn(417, 0x2711b040, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.or(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0xffffffff, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x2711ed08, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(417, 0x2711ec4c, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6800, 4), vn(548, 0x18, 4), vn(48, 0x110, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119c8b, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6800, 4), vn(548, 0x18, 4), vn(48, 0x11c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119c93, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa100, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa100, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 1), vn(291, 0xa100, 1), vn(48, 0xff, 1))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 1))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x271213b0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119cab, 4))?;
                st.call(vn(417, 0x27101f6b, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di CDateTrgrData a 27119cbd.
pub fn fn_27119cbd(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(48, 0x2711d904, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119cc7, 4))?;
                st.call(vn(417, 0x2711b040, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.or(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0xffffffff, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x2711ed08, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(417, 0x2711ec4c, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6800, 4), vn(548, 0x18, 4), vn(48, 0x110, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119cef, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6800, 4), vn(548, 0x18, 4), vn(48, 0x11c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119cf7, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa100, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa100, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa100, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa100, 1), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 1), vn(291, 0xa100, 1), vn(48, 0xff, 1))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 1))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x271213b0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119d0f, 4))?;
                st.call(vn(417, 0x27102004, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di SetSzEvent a 27119d21.
pub fn fn_27119d21(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0xc, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x8, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.or(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xffffffff, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.xor(vn(548, 0x0, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.equal(vn(291, 0x19b00, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di CSecTrgrData a 27119d4c.
pub fn fn_27119d4c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(48, 0x2711d918, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119d56, 4))?;
                st.call(vn(417, 0x2711b040, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.or(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0xffffffff, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x2711ed08, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(417, 0x2711ea48, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0xc, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119d7e, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x20, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119d83, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x2c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119d88, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(417, 0x2711ea4c, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x1c, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119d97, 4))?;
                st.i2f(vn(291, 0xb0900, 10), vn(48, 0x0, 4))?;
                st.copy(vn(548, 0x1170, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1100, 10))?;
                st.copy(vn(548, 0x1100, 10), vn(291, 0xb0900, 10))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x2c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x2711ed40, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119da3, 4))?;
                st.f2f(vn(291, 0xaa00, 8), vn(548, 0x1100, 10))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x10, 4), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x1100, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119da8, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x0, 4), vn(417, 0x2711ec34, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0xc, 4))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119db1, 4))?;
                st.copy(vn(291, 0x4e300, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(548, 0x1170, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1100, 10))?;
                st.copy(vn(548, 0x1100, 10), vn(291, 0x4e300, 10))?;
                st.load(vn(291, 0xaa00, 8), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.f2f(vn(548, 0x1100, 10), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119db3, 4))?;
                st.f2f(vn(291, 0xaa00, 8), vn(548, 0x1100, 10))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x10, 4), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x1100, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119db8, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x0, 4), vn(417, 0x2711ec34, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x20, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119dc2, 4))?;
                st.copy(vn(291, 0x4e300, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(548, 0x1170, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1100, 10))?;
                st.copy(vn(548, 0x1100, 10), vn(291, 0x4e300, 10))?;
                st.load(vn(291, 0xaa00, 8), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.f2f(vn(548, 0x1100, 10), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119dc4, 4))?;
                st.f2f(vn(291, 0xaa00, 8), vn(548, 0x1100, 10))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x10, 4), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x1100, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119dc9, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x84300, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di CSecTrgrData a 27119dda.
pub fn fn_27119dda(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(48, 0x2711d92c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119de4, 4))?;
                st.call(vn(417, 0x2711b040, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.or(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0xffffffff, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x2711ed08, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(417, 0x2711ea48, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0xc, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119e0c, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x20, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119e11, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x2c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119e16, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(417, 0x2711ea4c, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x1c, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119e25, 4))?;
                st.i2f(vn(291, 0xb0900, 10), vn(48, 0x0, 4))?;
                st.copy(vn(548, 0x1170, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1100, 10))?;
                st.copy(vn(548, 0x1100, 10), vn(291, 0xb0900, 10))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x2c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x2711ed40, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119e31, 4))?;
                st.f2f(vn(291, 0xaa00, 8), vn(548, 0x1100, 10))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x10, 4), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x1100, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119e36, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x0, 4), vn(417, 0x2711ec34, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0xc, 4))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119e3f, 4))?;
                st.copy(vn(291, 0x4e300, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(548, 0x1170, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1100, 10))?;
                st.copy(vn(548, 0x1100, 10), vn(291, 0x4e300, 10))?;
                st.load(vn(291, 0xaa00, 8), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.f2f(vn(548, 0x1100, 10), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119e41, 4))?;
                st.f2f(vn(291, 0xaa00, 8), vn(548, 0x1100, 10))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x10, 4), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x1100, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119e46, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x0, 4), vn(417, 0x2711ec34, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x20, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119e50, 4))?;
                st.copy(vn(291, 0x4e300, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(548, 0x1170, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1100, 10))?;
                st.copy(vn(548, 0x1100, 10), vn(291, 0x4e300, 10))?;
                st.load(vn(291, 0xaa00, 8), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.f2f(vn(548, 0x1100, 10), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x10ac, 4), vn(48, 0x27119e52, 4))?;
                st.f2f(vn(291, 0xaa00, 8), vn(548, 0x1100, 10))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x10, 4), vn(291, 0xaa00, 8))?;
                st.copy(vn(548, 0x1100, 10), vn(548, 0x1110, 10))?;
                st.copy(vn(548, 0x1110, 10), vn(548, 0x1120, 10))?;
                st.copy(vn(548, 0x1120, 10), vn(548, 0x1130, 10))?;
                st.copy(vn(548, 0x1130, 10), vn(548, 0x1140, 10))?;
                st.copy(vn(548, 0x1140, 10), vn(548, 0x1150, 10))?;
                st.copy(vn(548, 0x1150, 10), vn(548, 0x1160, 10))?;
                st.copy(vn(548, 0x1160, 10), vn(548, 0x1170, 10))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119e57, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119e61, 4))?;
                st.call(vn(417, 0x27102608, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x84300, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di StrMCSyncSerVerRootGet a 27119e74.
pub fn fn_27119e74(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2713a47c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119e89, 4))?;
                st.call(vn(417, 0x2711ab64, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di operator= a 27119e8e.
pub fn fn_27119e8e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(548, 0x4, 4))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x0, 4), vn(291, 0xa300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di CDIBAnimateCtrl a 27119e9b.
pub fn fn_27119e9b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119ea3, 4))?;
                st.call(vn(417, 0x2711abac, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x27120cd0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Open a 27119ead.
pub fn fn_27119ead(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x10, 4), vn(48, 0x10, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x10, 4), vn(48, 0x10, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x10, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x10, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x889f, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e538, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119edf, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x10, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Play a 27119ee3.
pub fn fn_27119ee3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x10, 4), vn(48, 0x14, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x10, 4), vn(48, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x14, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x10, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x18, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x88a0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e538, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119f1b, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x14, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Stop a 27119f1f.
pub fn fn_27119f1f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0x8, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x88a1, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e538, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119f33, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Seek a 27119f36.
pub fn fn_27119f36(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x10, 4), vn(48, 0x14, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x10, 4), vn(48, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x14, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x10, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x84300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff8, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x88a0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e538, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119f66, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di SetBkColor a 27119f6a.
pub fn fn_27119f6a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0x8, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x889e, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e538, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119f7e, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di GetDib a 27119f81.
pub fn fn_27119f81(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x88a2, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e538, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x27119f93, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Sz a 27119f94.
pub fn fn_27119f94(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.call_tail(vn(417, 0x2710c44c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di operator= a 27119f99.
pub fn fn_27119f99(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(548, 0x4, 4))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x0, 4), vn(291, 0xa300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711adea a 2711adea.
pub fn fn_2711adea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x4, 4), vn(48, 0x2713a5c8, 4))?;
                b = 1;
            }
            1 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x600, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2711ae48, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ae08, 4))?;
                st.call(vn(417, 0x2711b6c8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x27123674, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x18, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711ae12 a 2711ae12.
pub fn fn_2711ae12(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ae1a, 4))?;
                st.call(vn(417, 0x2711ae2d, 4))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0x8, 4), vn(548, 0x10, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0x17000, 1), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.and(vn(291, 0xa3c00, 1), vn(291, 0x17000, 1), vn(48, 0x1, 1))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa3c00, 1), vn(48, 0x0, 1))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa3c00, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0x49800, 1), vn(291, 0xa3c00, 1), vn(48, 0xff, 1))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 1))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 2 } else { 1 };
            }
            1 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ae27, 4))?;
                st.call(vn(417, 0x2711b6ce, 4))?;
                b = 2;
            }
            2 => {
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711ae32 a 2711ae32.
pub fn fn_2711ae32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2711ae3e, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ae3c, 4))?;
                st.call(vn(417, 0x2711b18a, 4))?;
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

/// Raw P-Code di FUN_2711ae48 a 2711ae48.
pub fn fn_2711ae48(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(48, 0x2711d940, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ae52, 4))?;
                st.call(vn(417, 0x2711b040, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2713a5c8, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ae61, 4))?;
                st.call(vn(417, 0x2711abf4, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ae76, 4))?;
                st.call(vn(417, 0x2711b6da, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x8, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x8, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x10, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711ae8d a 2711ae8d.
pub fn fn_2711ae8d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(548, 0x0, 4), vn(48, 0x2713a5c8, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711ae93 a 2711ae93.
pub fn fn_2711ae93(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(291, 0x17200, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 10 } else { 1 };
            }
            1 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.xor(vn(548, 0x1c, 4), vn(548, 0x1c, 4), vn(548, 0x1c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x1c, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x1c, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x1c, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x1c, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711aeaf, 4))?;
                st.call(vn(417, 0x2711b71c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711aeb4, 4))?;
                st.call(vn(417, 0x2711b716, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x27123678, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x0, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711aec8, 4))?;
                st.call(vn(417, 0x2711b710, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 5 } else { 2 };
            }
            2 => {
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711aed1, 4))?;
                st.call(vn(417, 0x2711abdc, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x1c, 4), vn(548, 0x1c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 6 } else { 3 };
            }
            3 => {
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x1c, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0x1c, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x58, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711aedf, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 6 } else { 4 };
            }
            4 => {
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x1c, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0x1c, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x70, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711aeea, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                b = 5;
            }
            5 => {
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711aeef, 4))?;
                st.call(vn(417, 0x2711b70a, 4))?;
                b = 9;
            }
            6 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(48, 0x2713b658, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0xc, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af02, 4))?;
                st.call(vn(417, 0x2711b704, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x40, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af09, 4))?;
                st.call(vn(417, 0x2711ab52, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 8 } else { 7 };
            }
            7 => {
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af18, 4))?;
                st.call(vn(417, 0x2711b6fe, 4))?;
                b = 8;
            }
            8 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x1, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                b = 9;
            }
            9 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0xc, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af27, 4))?;
                st.call(vn(417, 0x2711b716, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af2f, 4))?;
                st.call(vn(417, 0x2711b6f8, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x84300, 4))?;
                b = 17;
            }
            10 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(291, 0x17200, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 14 } else { 11 };
            }
            11 => {
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2713a5c8, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af46, 4))?;
                st.call(vn(417, 0x2711b6f8, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af4d, 4))?;
                st.call(vn(417, 0x2711b716, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af55, 4))?;
                st.call(vn(417, 0x2711abdc, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 13 } else { 12 };
            }
            12 => {
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.copy(vn(548, 0x8, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x4, 4), vn(548, 0x0, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x8, 4), vn(48, 0x70, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af63, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                b = 13;
            }
            13 => {
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af68, 4))?;
                st.call(vn(417, 0x2711b6f2, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0xffffffff, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af6f, 4))?;
                st.call(vn(417, 0x2711b6ec, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af74, 4))?;
                st.call(vn(417, 0x2711b70a, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2713b658, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af80, 4))?;
                st.call(vn(417, 0x2711b6e6, 4))?;
                b = 16;
            }
            14 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(291, 0x17200, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x3, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x3, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x3, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 16 } else { 15 };
            }
            15 => {
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2713a5c8, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af95, 4))?;
                st.call(vn(417, 0x2711abf4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711af9a, 4))?;
                st.call(vn(417, 0x2711b6f2, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0xffffffff, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711afa1, 4))?;
                st.call(vn(417, 0x2711b6ec, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711afa9, 4))?;
                st.call(vn(417, 0x2711b6e0, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x4, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                b = 16;
            }
            16 => {
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x84300, 4))?;
                b = 17;
            }
            17 => {
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711afba a 2711afba.
pub fn fn_2711afba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x8, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(291, 0x17200, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 3 } else { 1 };
            }
            1 => {
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2000, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e06c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711afce, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 6 } else { 2 };
            }
            2 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e070, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711afda, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711afdf, 4))?;
                st.call(vn(417, 0x2711b716, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2713a5c8, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711afeb, 4))?;
                st.call(vn(417, 0x2711b6f8, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x18, 4), vn(48, 0x8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                b = 5;
            }
            3 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x8, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(291, 0x17200, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 5 } else { 4 };
            }
            4 => {
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711affd, 4))?;
                st.call(vn(417, 0x2711b716, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b005, 4))?;
                st.call(vn(417, 0x2711b6f8, 4))?;
                b = 5;
            }
            5 => {
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x84300, 4))?;
                b = 6;
            }
            6 => {
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711b016 a 2711b016.
pub fn fn_2711b016(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x18, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b01e, 4))?;
                st.call(vn(417, 0x2711b3f8, 4))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0x8, 4), vn(548, 0x10, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0x17000, 1), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.and(vn(291, 0xa3c00, 1), vn(291, 0x17000, 1), vn(48, 0x1, 1))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa3c00, 1), vn(48, 0x0, 1))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa3c00, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0x49800, 1), vn(291, 0xa3c00, 1), vn(48, 0xff, 1))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 1))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 2 } else { 1 };
            }
            1 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b02b, 4))?;
                st.call(vn(417, 0x2711a98a, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                b = 2;
            }
            2 => {
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711b06a a 2711b06a.
pub fn fn_2711b06a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0xffffffff, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x271236f8, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2711b3fe, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x12000, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x12100, 4), vn(48, 0x1a1, 4), vn(291, 0x12000, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x12100, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x10, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x10, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x18, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.sext(vn(291, 0x74b00, 8), vn(548, 0x0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sext(vn(291, 0x74c00, 8), vn(291, 0x17200, 4))?;
                st.mul(vn(291, 0x74e00, 8), vn(291, 0x74b00, 8), vn(291, 0x74c00, 8))?;
                st.subpiece(vn(548, 0x0, 4), vn(291, 0x74e00, 8), vn(48, 0x0, 4))?;
                st.subpiece(vn(291, 0x75100, 4), vn(291, 0x74e00, 8), vn(48, 0x4, 4))?;
                st.sext(vn(291, 0x4b700, 8), vn(548, 0x0, 4))?;
                st.not_equal(vn(548, 0x200, 1), vn(291, 0x4b700, 8), vn(291, 0x74e00, 8))?;
                st.copy(vn(548, 0x20b, 1), vn(548, 0x200, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.carry(vn(548, 0x200, 1), vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.add(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 1;
            }
            1 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0xa300, 4), vn(48, 0x1, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sub(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x1, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x207, 1))?;
                b = if c != 0 { 3 } else { 2 };
            }
            2 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sub(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(548, 0x18, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b0af, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                b = 1;
            }
            3 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(48, 0x1, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.or(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0xffffffff, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b0c1, 4))?;
                st.call(vn(417, 0x2711b0d2, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x10, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711b0d2 a 2711b0d2.
pub fn fn_2711b0d2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(291, 0x17200, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 2 } else { 1 };
            }
            1 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b0e9, 4))?;
                st.call(vn(417, 0x2711b0ea, 4))?;
                b = 2;
            }
            2 => {
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711b0ea a 2711b0ea.
pub fn fn_2711b0ea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.copy(vn(291, 0x84b00, 4), vn(48, 0xffffffff, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x27123708, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2711b3fe, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x12000, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x12100, 4), vn(48, 0x1a1, 4), vn(291, 0x12000, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x12100, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x10, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x10, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 1;
            }
            1 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0xa300, 4), vn(48, 0x1, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sub(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x1, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x207, 1))?;
                b = if c != 0 { 3 } else { 2 };
            }
            2 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.sub(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b124, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                b = 1;
            }
            3 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.or(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0xffffffff, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x9d00, 4), vn(548, 0x110, 4), vn(48, 0x0, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x9d00, 4), vn(291, 0xa300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x14, 4))?;
                st.load(vn(548, 0x14, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x10, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711b15e a 2711b15e.
pub fn fn_2711b15e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x61b00, 4), vn(417, 0x2713b6a0, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0xffffffff, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0xffffffff, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0xffffffff, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 2 } else { 1 };
            }
            1 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e4d4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b171, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            2 => {
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2713b69c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x2713b6a0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0xc, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b186, 4))?;
                st.call(vn(417, 0x2711b40a, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x10, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x10, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711b18a a 2711b18a.
pub fn fn_2711b18a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x4, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b193, 4))?;
                st.call(vn(417, 0x2711b15e, 4))?;
                st.not_equal(vn(548, 0x200, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(48, 0x0, 4), vn(548, 0x0, 4))?;
                st.neg(vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.zext(vn(291, 0x48c00, 4), vn(548, 0x200, 1))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.sub(vn(291, 0x49000, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less(vn(291, 0x49100, 1), vn(291, 0x49000, 4), vn(291, 0x48c00, 4))?;
                st.bool_or(vn(548, 0x200, 1), vn(548, 0x200, 1), vn(291, 0x49100, 1))?;
                st.sborrow(vn(291, 0x49300, 1), vn(291, 0x49000, 4), vn(291, 0x48c00, 4))?;
                st.bool_xor(vn(548, 0x20b, 1), vn(548, 0x20b, 1), vn(291, 0x49300, 1))?;
                st.sub(vn(548, 0x0, 4), vn(291, 0x49000, 4), vn(291, 0x48c00, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.not_equal(vn(548, 0x200, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(48, 0x0, 4), vn(548, 0x0, 4))?;
                st.neg(vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x0, 4), vn(48, 0x1, 4))?;
                st.sub(vn(548, 0x0, 4), vn(548, 0x0, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711b280 a 2711b280.
pub fn fn_2711b280(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.sub(vn(291, 0x60e00, 4), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x60e00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x60e00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x60e00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x7600, 4), vn(48, 0x8, 4), vn(548, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x7600, 4))?;
                let c = st.get(vn(548, 0x200, 1))?;
                b = if c != 0 { 2 } else { 1 };
            }
            1 => {
                st.less(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x1000, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x1000, 4))?;
                st.sub(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x1000, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.sub(vn(548, 0x0, 4), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x4, 4))?;
                st.and(vn(291, 0xa4600, 4), vn(291, 0x17200, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.sub(vn(291, 0x60e00, 4), vn(548, 0x0, 4), vn(48, 0x1000, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x60e00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x60e00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x60e00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17a00, 1), vn(548, 0x200, 1))?;
                let c = st.get(vn(291, 0x17a00, 1))?;
                b = if c != 0 { 1 } else { 2 };
            }
            2 => {
                st.less(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(548, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x0, 4), vn(548, 0x10, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x4, 4))?;
                st.and(vn(291, 0xa4600, 4), vn(291, 0x17200, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x10, 4), vn(548, 0x4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x0, 4), vn(48, 0x4, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di FUN_2711b2af a 2711b2af.
pub fn fn_2711b2af(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x7600, 4), vn(48, 0x8, 4), vn(548, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x7600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 3 } else { 1 };
            }
            1 => {
                st.copy(vn(291, 0x62400, 4), vn(417, 0x2713b690, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x62400, 4), vn(548, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x62400, 4), vn(548, 0x0, 4))?;
                st.sub(vn(291, 0x62600, 4), vn(291, 0x62400, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x62600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x62600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x62600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.not_equal(vn(291, 0x18a00, 1), vn(548, 0x20b, 1), vn(548, 0x207, 1))?;
                st.bool_or(vn(291, 0x18c00, 1), vn(548, 0x206, 1), vn(291, 0x18a00, 1))?;
                let c = st.get(vn(291, 0x18c00, 1))?;
                b = if c != 0 { 5 } else { 2 };
            }
            2 => {
                st.sborrow(vn(548, 0x20b, 1), vn(417, 0x2713b690, 4), vn(48, 0x1, 4))?;
                st.sub(vn(417, 0x2713b690, 4), vn(417, 0x2713b690, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(417, 0x2713b690, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(417, 0x2713b690, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(417, 0x2713b690, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 3;
            }
            3 => {
                st.copy(vn(548, 0x4, 4), vn(417, 0x2711e4e0, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(548, 0x0, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(417, 0x2713b698, 4), vn(548, 0x4, 4))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 7 } else { 4 };
            }
            4 => {
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x80, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e43c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b2e3, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(417, 0x2713b6a0, 4), vn(548, 0x0, 4))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 6 } else { 5 };
            }
            5 => {
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.xor(vn(548, 0x0, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 16;
            }
            6 => {
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(548, 0x0, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(548, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x0, 4), vn(417, 0x2713b6a0, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x27138020, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(291, 0x84f00, 4), vn(48, 0x27138000, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84f00, 4))?;
                st.copy(vn(417, 0x2713b69c, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b30d, 4))?;
                st.call(vn(417, 0x2711b410, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(417, 0x2713b690, 4), vn(48, 0x1, 4))?;
                st.add(vn(417, 0x2713b690, 4), vn(417, 0x2713b690, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(417, 0x2713b690, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(417, 0x2713b690, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(417, 0x2713b690, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                b = 15;
            }
            7 => {
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 15 } else { 8 };
            }
            8 => {
                st.copy(vn(548, 0x0, 4), vn(417, 0x2713b6a0, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 15 } else { 9 };
            }
            9 => {
                st.copy(vn(548, 0x4, 4), vn(417, 0x2713b69c, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x4, 4), vn(48, 0xfffffffc, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x6600, 4))?;
                b = 10;
            }
            10 => {
                st.copy(vn(291, 0x62d00, 4), vn(548, 0x0, 4))?;
                st.less(vn(548, 0x200, 1), vn(548, 0x18, 4), vn(291, 0x62d00, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x18, 4), vn(291, 0x62d00, 4))?;
                st.sub(vn(291, 0x62f00, 4), vn(548, 0x18, 4), vn(291, 0x62d00, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x62f00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x62f00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x62f00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x200, 1))?;
                b = if c != 0 { 14 } else { 11 };
            }
            11 => {
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(548, 0x18, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x4, 4), vn(548, 0x4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 13 } else { 12 };
            }
            12 => {
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b33a, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x0, 4), vn(417, 0x2713b6a0, 4))?;
                b = 13;
            }
            13 => {
                st.less(vn(548, 0x200, 1), vn(548, 0x18, 4), vn(48, 0x4, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(548, 0x18, 4), vn(48, 0x4, 4))?;
                st.sub(vn(548, 0x18, 4), vn(548, 0x18, 4), vn(48, 0x4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x18, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x18, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x18, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 10;
            }
            14 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711e440, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b34b, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(417, 0x2713b6a0, 4), vn(417, 0x2713b6a0, 4), vn(48, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(417, 0x2713b6a0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(417, 0x2713b6a0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(417, 0x2713b6a0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                b = 15;
            }
            15 => {
                st.copy(vn(291, 0x84b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x84b00, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x84300, 4))?;
                b = 16;
            }
            16 => {
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di entry a 2711b35a.
pub fn fn_2711b35a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x14, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(548, 0x14, 4), vn(548, 0x10, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x18, 4), vn(548, 0x18, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 2 } else { 1 };
            }
            1 => {
                st.copy(vn(291, 0x61b00, 4), vn(417, 0x2713b690, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 7;
            }
            2 => {
                st.copy(vn(291, 0x61b00, 4), vn(548, 0x18, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 4 } else { 3 };
            }
            3 => {
                st.copy(vn(291, 0x61b00, 4), vn(548, 0x18, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x2, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x2, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x2, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 9 } else { 4 };
            }
            4 => {
                st.copy(vn(548, 0x0, 4), vn(417, 0x271395e8, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 6 } else { 5 };
            }
            5 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b38e, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 8 } else { 6 };
            }
            6 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b39a, 4))?;
                st.call(vn(417, 0x2711b2af, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 7;
            }
            7 => {
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 9 } else { 8 };
            }
            8 => {
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.xor(vn(548, 0x0, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 20;
            }
            9 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b3aa, 4))?;
                st.call(vn(417, 0x2711ae93, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(548, 0x18, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 12 } else { 10 };
            }
            10 => {
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 19 } else { 11 };
            }
            11 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b3be, 4))?;
                st.call(vn(417, 0x2711b2af, 4))?;
                b = 12;
            }
            12 => {
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x18, 4), vn(548, 0x18, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 14 } else { 13 };
            }
            13 => {
                st.copy(vn(291, 0x61b00, 4), vn(548, 0x18, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x3, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x3, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x3, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 19 } else { 14 };
            }
            14 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b3cf, 4))?;
                st.call(vn(417, 0x2711b2af, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.bool_negate(vn(291, 0x17c00, 1), vn(548, 0x206, 1))?;
                let c = st.get(vn(291, 0x17c00, 1))?;
                b = if c != 0 { 16 } else { 15 };
            }
            15 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0xa300, 4), vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0xa300, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa300, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                b = 16;
            }
            16 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x61b00, 4), vn(291, 0x17200, 4))?;
                st.less(vn(548, 0x200, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sborrow(vn(548, 0x20b, 1), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.sub(vn(291, 0x61d00, 4), vn(291, 0x61b00, 4), vn(48, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0x61d00, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0x61d00, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 19 } else { 17 };
            }
            17 => {
                st.copy(vn(548, 0x0, 4), vn(417, 0x271395e8, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 19 } else { 18 };
            }
            18 => {
                st.copy(vn(291, 0x41500, 4), vn(548, 0x1c, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0x18, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(548, 0xc, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(548, 0x0, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b3ea, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(291, 0xa300, 4), vn(548, 0x0, 4))?;
                st.store(vn(48, 0x1a1, 4), vn(291, 0x6600, 4), vn(291, 0xa300, 4))?;
                b = 19;
            }
            19 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                b = 20;
            }
            20 => {
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x1c, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x18, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0xc, 4), vn(291, 0x84300, 4))?;
                st.copy(vn(291, 0x84300, 4), vn(48, 0x0, 4))?;
                st.load(vn(291, 0x84300, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.copy(vn(548, 0x14, 4), vn(291, 0x84300, 4))?;
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0xc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b724 a 2711b724.
pub fn fn_2711b724(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102bdc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b736 a 2711b736.
pub fn fn_2711b736(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb70, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b73f a 2711b73f.
pub fn fn_2711b73f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb6c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b752 a 2711b752.
pub fn fn_2711b752(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb88, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b75b a 2711b75b.
pub fn fn_2711b75b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b764 a 2711b764.
pub fn fn_2711b764(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b777 a 2711b777.
pub fn fn_2711b777(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb48, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b780 a 2711b780.
pub fn fn_2711b780(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb4c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b789 a 2711b789.
pub fn fn_2711b789(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x0, 4), vn(291, 0x17200, 4))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(548, 0x0, 4), vn(548, 0x0, 4), vn(48, 0x1, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x0, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x0, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x200, 1), vn(48, 0x0, 1))?;
                st.copy(vn(548, 0x20b, 1), vn(48, 0x0, 1))?;
                st.and(vn(291, 0xa4600, 4), vn(548, 0x0, 4), vn(548, 0x0, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(291, 0xa4600, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(291, 0xa4600, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                let c = st.get(vn(548, 0x206, 1))?;
                b = if c != 0 { 2 } else { 1 };
            }
            1 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711eb48, 4))?;
                return Ok(());
            }
            2 => {
                st.load(vn(548, 0x284, 4), vn(48, 0x1a1, 8), vn(548, 0x10, 4))?;
                st.add(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b7b5 a 2711b7b5.
pub fn fn_2711b7b5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b7c8 a 2711b7c8.
pub fn fn_2711b7c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b7d1 a 2711b7d1.
pub fn fn_2711b7d1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b7ee a 2711b7ee.
pub fn fn_2711b7ee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b7f7 a 2711b7f7.
pub fn fn_2711b7f7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b80a a 2711b80a.
pub fn fn_2711b80a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb70, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b81d a 2711b81d.
pub fn fn_2711b81d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb6c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b826 a 2711b826.
pub fn fn_2711b826(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb70, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b843 a 2711b843.
pub fn fn_2711b843(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb6c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b84c a 2711b84c.
pub fn fn_2711b84c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb70, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b869 a 2711b869.
pub fn fn_2711b869(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102b02, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b87b a 2711b87b.
pub fn fn_2711b87b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eab0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b884 a 2711b884.
pub fn fn_2711b884(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eab0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b897 a 2711b897.
pub fn fn_2711b897(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102b02, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b89f a 2711b89f.
pub fn fn_2711b89f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102bdc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b8b1 a 2711b8b1.
pub fn fn_2711b8b1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b8c4 a 2711b8c4.
pub fn fn_2711b8c4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102b02, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b8cc a 2711b8cc.
pub fn fn_2711b8cc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102bdc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b8d4 a 2711b8d4.
pub fn fn_2711b8d4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102b02, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b8dc a 2711b8dc.
pub fn fn_2711b8dc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102bdc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b8e4 a 2711b8e4.
pub fn fn_2711b8e4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102b02, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b8ec a 2711b8ec.
pub fn fn_2711b8ec(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102bdc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b8fe a 2711b8fe.
pub fn fn_2711b8fe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea88, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b911 a 2711b911.
pub fn fn_2711b911(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea80, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b91a a 2711b91a.
pub fn fn_2711b91a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea88, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b937 a 2711b937.
pub fn fn_2711b937(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea80, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b940 a 2711b940.
pub fn fn_2711b940(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea88, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b953 a 2711b953.
pub fn fn_2711b953(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea88, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b95c a 2711b95c.
pub fn fn_2711b95c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea64, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b965 a 2711b965.
pub fn fn_2711b965(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea80, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b96e a 2711b96e.
pub fn fn_2711b96e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff74, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27102cb8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b979 a 2711b979.
pub fn fn_2711b979(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb48, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b98c a 2711b98c.
pub fn fn_2711b98c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x27101370, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b9a0 a 2711b9a0.
pub fn fn_2711b9a0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff98, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27102fe3, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b9b2 a 2711b9b2.
pub fn fn_2711b9b2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e680, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b9c5 a 2711b9c5.
pub fn fn_2711b9c5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.copy(vn(291, 0x5ef00, 4), vn(417, 0x2711ebc4, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711b9ce, 4))?;
                st.call_indirect(vn(291, 0x5ef00, 4))?;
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

/// Raw P-Code di Unwind@2711b9da a 2711b9da.
pub fn fn_2711b9da(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27104bca, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b9e2 a 2711b9e2.
pub fn fn_2711b9e2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27104b8a, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b9ea a 2711b9ea.
pub fn fn_2711b9ea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27104b8a, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711b9fc a 2711b9fc.
pub fn fn_2711b9fc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x27104b8a, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba10 a 2711ba10.
pub fn fn_2711ba10(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba19 a 2711ba19.
pub fn fn_2711ba19(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba22 a 2711ba22.
pub fn fn_2711ba22(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba2b a 2711ba2b.
pub fn fn_2711ba2b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba34 a 2711ba34.
pub fn fn_2711ba34(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba3d a 2711ba3d.
pub fn fn_2711ba3d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba46 a 2711ba46.
pub fn fn_2711ba46(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba4f a 2711ba4f.
pub fn fn_2711ba4f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba58 a 2711ba58.
pub fn fn_2711ba58(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba6b a 2711ba6b.
pub fn fn_2711ba6b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba74 a 2711ba74.
pub fn fn_2711ba74(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff98, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba7d a 2711ba7d.
pub fn fn_2711ba7d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba86 a 2711ba86.
pub fn fn_2711ba86(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba8f a 2711ba8f.
pub fn fn_2711ba8f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ba98 a 2711ba98.
pub fn fn_2711ba98(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711baa1 a 2711baa1.
pub fn fn_2711baa1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711baaa a 2711baaa.
pub fn fn_2711baaa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bab3 a 2711bab3.
pub fn fn_2711bab3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711babc a 2711babc.
pub fn fn_2711babc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bac5 a 2711bac5.
pub fn fn_2711bac5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bace a 2711bace.
pub fn fn_2711bace(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bad7 a 2711bad7.
pub fn fn_2711bad7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bae0 a 2711bae0.
pub fn fn_2711bae0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bae9 a 2711bae9.
pub fn fn_2711bae9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711baf2 a 2711baf2.
pub fn fn_2711baf2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb05 a 2711bb05.
pub fn fn_2711bb05(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb0e a 2711bb0e.
pub fn fn_2711bb0e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb17 a 2711bb17.
pub fn fn_2711bb17(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb20 a 2711bb20.
pub fn fn_2711bb20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb29 a 2711bb29.
pub fn fn_2711bb29(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb32 a 2711bb32.
pub fn fn_2711bb32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb3b a 2711bb3b.
pub fn fn_2711bb3b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb4e a 2711bb4e.
pub fn fn_2711bb4e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9b0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb57 a 2711bb57.
pub fn fn_2711bb57(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb60 a 2711bb60.
pub fn fn_2711bb60(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb69 a 2711bb69.
pub fn fn_2711bb69(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb72 a 2711bb72.
pub fn fn_2711bb72(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9b0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb7b a 2711bb7b.
pub fn fn_2711bb7b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb84 a 2711bb84.
pub fn fn_2711bb84(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bb97 a 2711bb97.
pub fn fn_2711bb97(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9a0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bba0 a 2711bba0.
pub fn fn_2711bba0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bba9 a 2711bba9.
pub fn fn_2711bba9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bbb2 a 2711bbb2.
pub fn fn_2711bbb2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9a0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bbbb a 2711bbbb.
pub fn fn_2711bbbb(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bbc4 a 2711bbc4.
pub fn fn_2711bbc4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bbcd a 2711bbcd.
pub fn fn_2711bbcd(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bbd6 a 2711bbd6.
pub fn fn_2711bbd6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bbe9 a 2711bbe9.
pub fn fn_2711bbe9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea64, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bbf2 a 2711bbf2.
pub fn fn_2711bbf2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea64, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc05 a 2711bc05.
pub fn fn_2711bc05(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc0e a 2711bc0e.
pub fn fn_2711bc0e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc17 a 2711bc17.
pub fn fn_2711bc17(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc20 a 2711bc20.
pub fn fn_2711bc20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e980, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc29 a 2711bc29.
pub fn fn_2711bc29(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc32 a 2711bc32.
pub fn fn_2711bc32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc3b a 2711bc3b.
pub fn fn_2711bc3b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc44 a 2711bc44.
pub fn fn_2711bc44(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc4d a 2711bc4d.
pub fn fn_2711bc4d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc56 a 2711bc56.
pub fn fn_2711bc56(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc5f a 2711bc5f.
pub fn fn_2711bc5f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc68 a 2711bc68.
pub fn fn_2711bc68(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e984, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc71 a 2711bc71.
pub fn fn_2711bc71(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e980, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc84 a 2711bc84.
pub fn fn_2711bc84(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc8d a 2711bc8d.
pub fn fn_2711bc8d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc96 a 2711bc96.
pub fn fn_2711bc96(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bc9f a 2711bc9f.
pub fn fn_2711bc9f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff9c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bca8 a 2711bca8.
pub fn fn_2711bca8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bcb1 a 2711bcb1.
pub fn fn_2711bcb1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bcba a 2711bcba.
pub fn fn_2711bcba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bcc3 a 2711bcc3.
pub fn fn_2711bcc3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bccc a 2711bccc.
pub fn fn_2711bccc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bcd5 a 2711bcd5.
pub fn fn_2711bcd5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff90, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bcde a 2711bcde.
pub fn fn_2711bcde(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bce7 a 2711bce7.
pub fn fn_2711bce7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff90, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bcfa a 2711bcfa.
pub fn fn_2711bcfa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd03 a 2711bd03.
pub fn fn_2711bd03(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff98, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd0c a 2711bd0c.
pub fn fn_2711bd0c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd15 a 2711bd15.
pub fn fn_2711bd15(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd1e a 2711bd1e.
pub fn fn_2711bd1e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd27 a 2711bd27.
pub fn fn_2711bd27(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd30 a 2711bd30.
pub fn fn_2711bd30(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd39 a 2711bd39.
pub fn fn_2711bd39(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd42 a 2711bd42.
pub fn fn_2711bd42(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd4b a 2711bd4b.
pub fn fn_2711bd4b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd54 a 2711bd54.
pub fn fn_2711bd54(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd5d a 2711bd5d.
pub fn fn_2711bd5d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd66 a 2711bd66.
pub fn fn_2711bd66(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd6f a 2711bd6f.
pub fn fn_2711bd6f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd78 a 2711bd78.
pub fn fn_2711bd78(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd81 a 2711bd81.
pub fn fn_2711bd81(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd94 a 2711bd94.
pub fn fn_2711bd94(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bd9c a 2711bd9c.
pub fn fn_2711bd9c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bda4 a 2711bda4.
pub fn fn_2711bda4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bdac a 2711bdac.
pub fn fn_2711bdac(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bdb4 a 2711bdb4.
pub fn fn_2711bdb4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bdbc a 2711bdbc.
pub fn fn_2711bdbc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bdc4 a 2711bdc4.
pub fn fn_2711bdc4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bdcc a 2711bdcc.
pub fn fn_2711bdcc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bdd4 a 2711bdd4.
pub fn fn_2711bdd4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bddc a 2711bddc.
pub fn fn_2711bddc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bde4 a 2711bde4.
pub fn fn_2711bde4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bdf6 a 2711bdf6.
pub fn fn_2711bdf6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x27107c86, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be08 a 2711be08.
pub fn fn_2711be08(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x27107c86, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be1a a 2711be1a.
pub fn fn_2711be1a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e66c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be23 a 2711be23.
pub fn fn_2711be23(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aaf2, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be2b a 2711be2b.
pub fn fn_2711be2b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff74, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be40 a 2711be40.
pub fn fn_2711be40(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be48 a 2711be48.
pub fn fn_2711be48(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be50 a 2711be50.
pub fn fn_2711be50(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be58 a 2711be58.
pub fn fn_2711be58(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be6a a 2711be6a.
pub fn fn_2711be6a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be7c a 2711be7c.
pub fn fn_2711be7c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be8e a 2711be8e.
pub fn fn_2711be8e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be96 a 2711be96.
pub fn fn_2711be96(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711be9e a 2711be9e.
pub fn fn_2711be9e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711beb0 a 2711beb0.
pub fn fn_2711beb0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711beb8 a 2711beb8.
pub fn fn_2711beb8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bec0 a 2711bec0.
pub fn fn_2711bec0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bec8 a 2711bec8.
pub fn fn_2711bec8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffe44, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bed3 a 2711bed3.
pub fn fn_2711bed3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bedb a 2711bedb.
pub fn fn_2711bedb(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff0c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bee6 a 2711bee6.
pub fn fn_2711bee6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffea8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bef1 a 2711bef1.
pub fn fn_2711bef1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff0c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711befc a 2711befc.
pub fn fn_2711befc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff70, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf07 a 2711bf07.
pub fn fn_2711bf07(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff0c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf12 a 2711bf12.
pub fn fn_2711bf12(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff70, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf1d a 2711bf1d.
pub fn fn_2711bf1d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffde0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf32 a 2711bf32.
pub fn fn_2711bf32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf44 a 2711bf44.
pub fn fn_2711bf44(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff28, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf59 a 2711bf59.
pub fn fn_2711bf59(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff24, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x27107ac7, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf70 a 2711bf70.
pub fn fn_2711bf70(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf78 a 2711bf78.
pub fn fn_2711bf78(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf83 a 2711bf83.
pub fn fn_2711bf83(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf8e a 2711bf8e.
pub fn fn_2711bf8e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bf99 a 2711bf99.
pub fn fn_2711bf99(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bfa4 a 2711bfa4.
pub fn fn_2711bfa4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bfaf a 2711bfaf.
pub fn fn_2711bfaf(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bfba a 2711bfba.
pub fn fn_2711bfba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bfc5 a 2711bfc5.
pub fn fn_2711bfc5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bfd0 a 2711bfd0.
pub fn fn_2711bfd0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bfdb a 2711bfdb.
pub fn fn_2711bfdb(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x40, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x40, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x40, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bff0 a 2711bff0.
pub fn fn_2711bff0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711bff8 a 2711bff8.
pub fn fn_2711bff8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c003 a 2711c003.
pub fn fn_2711c003(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c00e a 2711c00e.
pub fn fn_2711c00e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c019 a 2711c019.
pub fn fn_2711c019(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c024 a 2711c024.
pub fn fn_2711c024(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c02f a 2711c02f.
pub fn fn_2711c02f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c03a a 2711c03a.
pub fn fn_2711c03a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c045 a 2711c045.
pub fn fn_2711c045(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c050 a 2711c050.
pub fn fn_2711c050(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c068 a 2711c068.
pub fn fn_2711c068(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x27104b8a, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c07c a 2711c07c.
pub fn fn_2711c07c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c084 a 2711c084.
pub fn fn_2711c084(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c08f a 2711c08f.
pub fn fn_2711c08f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c09a a 2711c09a.
pub fn fn_2711c09a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x1c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c0a5 a 2711c0a5.
pub fn fn_2711c0a5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x20, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c0b0 a 2711c0b0.
pub fn fn_2711c0b0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c0bb a 2711c0bb.
pub fn fn_2711c0bb(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x28, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c0c6 a 2711c0c6.
pub fn fn_2711c0c6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x2c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c0d1 a 2711c0d1.
pub fn fn_2711c0d1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x38, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c0dc a 2711c0dc.
pub fn fn_2711c0dc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x3c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c0e7 a 2711c0e7.
pub fn fn_2711c0e7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x40, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x40, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x40, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c0fc a 2711c0fc.
pub fn fn_2711c0fc(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711c107, 4))?;
                st.call(vn(417, 0x2710804c, 4))?;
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

/// Raw P-Code di Unwind@2711c114 a 2711c114.
pub fn fn_2711c114(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2711aba0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c126 a 2711c126.
pub fn fn_2711c126(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2711aba0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c142 a 2711c142.
pub fn fn_2711c142(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c5e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c154 a 2711c154.
pub fn fn_2711c154(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c166 a 2711c166.
pub fn fn_2711c166(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c178 a 2711c178.
pub fn fn_2711c178(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c18a a 2711c18a.
pub fn fn_2711c18a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c19c a 2711c19c.
pub fn fn_2711c19c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c1ae a 2711c1ae.
pub fn fn_2711c1ae(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c1c0 a 2711c1c0.
pub fn fn_2711c1c0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c1d2 a 2711c1d2.
pub fn fn_2711c1d2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c1e4 a 2711c1e4.
pub fn fn_2711c1e4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c1f6 a 2711c1f6.
pub fn fn_2711c1f6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c208 a 2711c208.
pub fn fn_2711c208(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c21a a 2711c21a.
pub fn fn_2711c21a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c22c a 2711c22c.
pub fn fn_2711c22c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c23e a 2711c23e.
pub fn fn_2711c23e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c250 a 2711c250.
pub fn fn_2711c250(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c262 a 2711c262.
pub fn fn_2711c262(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c274 a 2711c274.
pub fn fn_2711c274(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c286 a 2711c286.
pub fn fn_2711c286(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c298 a 2711c298.
pub fn fn_2711c298(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c2aa a 2711c2aa.
pub fn fn_2711c2aa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c2bc a 2711c2bc.
pub fn fn_2711c2bc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c2ce a 2711c2ce.
pub fn fn_2711c2ce(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c2e0 a 2711c2e0.
pub fn fn_2711c2e0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c2f2 a 2711c2f2.
pub fn fn_2711c2f2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c304 a 2711c304.
pub fn fn_2711c304(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c316 a 2711c316.
pub fn fn_2711c316(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c328 a 2711c328.
pub fn fn_2711c328(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c33a a 2711c33a.
pub fn fn_2711c33a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c34c a 2711c34c.
pub fn fn_2711c34c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c35e a 2711c35e.
pub fn fn_2711c35e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c370 a 2711c370.
pub fn fn_2711c370(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c382 a 2711c382.
pub fn fn_2711c382(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c394 a 2711c394.
pub fn fn_2711c394(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c3a6 a 2711c3a6.
pub fn fn_2711c3a6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c3b8 a 2711c3b8.
pub fn fn_2711c3b8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c3ca a 2711c3ca.
pub fn fn_2711c3ca(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c3dc a 2711c3dc.
pub fn fn_2711c3dc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c3ee a 2711c3ee.
pub fn fn_2711c3ee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c400 a 2711c400.
pub fn fn_2711c400(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2711ac1e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c408 a 2711c408.
pub fn fn_2711c408(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x27109cc9, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c413 a 2711c413.
pub fn fn_2711c413(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x868, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x868, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x868, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2710819a, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c421 a 2711c421.
pub fn fn_2711c421(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x86c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x86c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x86c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x271081c1, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c42f a 2711c42f.
pub fn fn_2711c42f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x870, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x870, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x870, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x27110475, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c447 a 2711c447.
pub fn fn_2711c447(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2711ac1e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c44f a 2711c44f.
pub fn fn_2711c44f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x27109cc9, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c45a a 2711c45a.
pub fn fn_2711c45a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x868, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x868, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x868, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2710819a, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c468 a 2711c468.
pub fn fn_2711c468(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x86c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x86c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x86c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x271081c1, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c476 a 2711c476.
pub fn fn_2711c476(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x870, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x870, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x870, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x27110475, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c48e a 2711c48e.
pub fn fn_2711c48e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c4a0 a 2711c4a0.
pub fn fn_2711c4a0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c4b2 a 2711c4b2.
pub fn fn_2711c4b2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c4c4 a 2711c4c4.
pub fn fn_2711c4c4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c4d6 a 2711c4d6.
pub fn fn_2711c4d6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c4e8 a 2711c4e8.
pub fn fn_2711c4e8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c4fa a 2711c4fa.
pub fn fn_2711c4fa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c50c a 2711c50c.
pub fn fn_2711c50c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c520 a 2711c520.
pub fn fn_2711c520(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2711aba0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c532 a 2711c532.
pub fn fn_2711c532(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e680, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c53b a 2711c53b.
pub fn fn_2711c53b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xd8, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xd8, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xd8, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x27108290, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c549 a 2711c549.
pub fn fn_2711c549(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x170, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x170, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x170, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2710a9aa, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c557 a 2711c557.
pub fn fn_2711c557(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x1b4, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x1b4, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x1b4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711ac3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c565 a 2711c565.
pub fn fn_2711c565(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x1fc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x1fc, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x1fc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711e964, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c57e a 2711c57e.
pub fn fn_2711c57e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e680, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c587 a 2711c587.
pub fn fn_2711c587(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xd8, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xd8, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xd8, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x27108290, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c595 a 2711c595.
pub fn fn_2711c595(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x170, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x170, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x170, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2710a9aa, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c5a3 a 2711c5a3.
pub fn fn_2711c5a3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x1b4, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x1b4, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x1b4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711ac3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c5b1 a 2711c5b1.
pub fn fn_2711c5b1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x1fc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x1fc, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x1fc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711e964, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c5cc a 2711c5cc.
pub fn fn_2711c5cc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ecb0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c5d5 a 2711c5d5.
pub fn fn_2711c5d5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ecbc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c5de a 2711c5de.
pub fn fn_2711c5de(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ecb0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c5e7 a 2711c5e7.
pub fn fn_2711c5e7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ecbc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c5f0 a 2711c5f0.
pub fn fn_2711c5f0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ecb8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c5f9 a 2711c5f9.
pub fn fn_2711c5f9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ecb8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c602 a 2711c602.
pub fn fn_2711c602(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ecb8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c618 a 2711c618.
pub fn fn_2711c618(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x2710c0ff, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c636 a 2711c636.
pub fn fn_2711c636(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c63f a 2711c63f.
pub fn fn_2711c63f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c648 a 2711c648.
pub fn fn_2711c648(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c651 a 2711c651.
pub fn fn_2711c651(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c65a a 2711c65a.
pub fn fn_2711c65a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c670 a 2711c670.
pub fn fn_2711c670(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e680, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c684 a 2711c684.
pub fn fn_2711c684(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e680, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c698 a 2711c698.
pub fn fn_2711c698(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e94c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6a1 a 2711c6a1.
pub fn fn_2711c6a1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e950, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6aa a 2711c6aa.
pub fn fn_2711c6aa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6b3 a 2711c6b3.
pub fn fn_2711c6b3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e950, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6c6 a 2711c6c6.
pub fn fn_2711c6c6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff14, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2710cd38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6db a 2711c6db.
pub fn fn_2711c6db(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6e4 a 2711c6e4.
pub fn fn_2711c6e4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e92c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6ed a 2711c6ed.
pub fn fn_2711c6ed(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6f6 a 2711c6f6.
pub fn fn_2711c6f6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c6ff a 2711c6ff.
pub fn fn_2711c6ff(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c712 a 2711c712.
pub fn fn_2711c712(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c71b a 2711c71b.
pub fn fn_2711c71b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e92c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c724 a 2711c724.
pub fn fn_2711c724(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c72d a 2711c72d.
pub fn fn_2711c72d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c736 a 2711c736.
pub fn fn_2711c736(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c74c a 2711c74c.
pub fn fn_2711c74c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e678, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c755 a 2711c755.
pub fn fn_2711c755(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c764 a 2711c764.
pub fn fn_2711c764(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xd4, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xd4, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xd4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c773 a 2711c773.
pub fn fn_2711c773(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xdc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xdc, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xdc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c78c a 2711c78c.
pub fn fn_2711c78c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c794 a 2711c794.
pub fn fn_2711c794(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x10, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c79c a 2711c79c.
pub fn fn_2711c79c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7a5 a 2711c7a5.
pub fn fn_2711c7a5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7ae a 2711c7ae.
pub fn fn_2711c7ae(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7c1 a 2711c7c1.
pub fn fn_2711c7c1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7ca a 2711c7ca.
pub fn fn_2711c7ca(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7d3 a 2711c7d3.
pub fn fn_2711c7d3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7dc a 2711c7dc.
pub fn fn_2711c7dc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7e5 a 2711c7e5.
pub fn fn_2711c7e5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7ee a 2711c7ee.
pub fn fn_2711c7ee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e8f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c7f7 a 2711c7f7.
pub fn fn_2711c7f7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c800 a 2711c800.
pub fn fn_2711c800(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c813 a 2711c813.
pub fn fn_2711c813(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c81c a 2711c81c.
pub fn fn_2711c81c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c825 a 2711c825.
pub fn fn_2711c825(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c82e a 2711c82e.
pub fn fn_2711c82e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c837 a 2711c837.
pub fn fn_2711c837(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c840 a 2711c840.
pub fn fn_2711c840(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c849 a 2711c849.
pub fn fn_2711c849(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c852 a 2711c852.
pub fn fn_2711c852(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c865 a 2711c865.
pub fn fn_2711c865(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c878 a 2711c878.
pub fn fn_2711c878(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c880 a 2711c880.
pub fn fn_2711c880(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c888 a 2711c888.
pub fn fn_2711c888(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8a4 a 2711c8a4.
pub fn fn_2711c8a4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8ad a 2711c8ad.
pub fn fn_2711c8ad(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8b6 a 2711c8b6.
pub fn fn_2711c8b6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8bf a 2711c8bf.
pub fn fn_2711c8bf(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8c8 a 2711c8c8.
pub fn fn_2711c8c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e8f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8d1 a 2711c8d1.
pub fn fn_2711c8d1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8da a 2711c8da.
pub fn fn_2711c8da(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8e3 a 2711c8e3.
pub fn fn_2711c8e3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8ec a 2711c8ec.
pub fn fn_2711c8ec(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e8f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8f5 a 2711c8f5.
pub fn fn_2711c8f5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c8fe a 2711c8fe.
pub fn fn_2711c8fe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c907 a 2711c907.
pub fn fn_2711c907(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c910 a 2711c910.
pub fn fn_2711c910(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e8d4, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c919 a 2711c919.
pub fn fn_2711c919(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c922 a 2711c922.
pub fn fn_2711c922(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c92b a 2711c92b.
pub fn fn_2711c92b(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c934 a 2711c934.
pub fn fn_2711c934(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff98, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c93d a 2711c93d.
pub fn fn_2711c93d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e8f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c946 a 2711c946.
pub fn fn_2711c946(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c94f a 2711c94f.
pub fn fn_2711c94f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff90, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c958 a 2711c958.
pub fn fn_2711c958(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c961 a 2711c961.
pub fn fn_2711c961(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff90, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e8f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c974 a 2711c974.
pub fn fn_2711c974(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c97c a 2711c97c.
pub fn fn_2711c97c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c98e a 2711c98e.
pub fn fn_2711c98e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c996 a 2711c996.
pub fn fn_2711c996(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c99e a 2711c99e.
pub fn fn_2711c99e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c9b0 a 2711c9b0.
pub fn fn_2711c9b0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c9b9 a 2711c9b9.
pub fn fn_2711c9b9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c9c2 a 2711c9c2.
pub fn fn_2711c9c2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c9d5 a 2711c9d5.
pub fn fn_2711c9d5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c9de a 2711c9de.
pub fn fn_2711c9de(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c9e7 a 2711c9e7.
pub fn fn_2711c9e7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c9f0 a 2711c9f0.
pub fn fn_2711c9f0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711c9f9 a 2711c9f9.
pub fn fn_2711c9f9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca0c a 2711ca0c.
pub fn fn_2711ca0c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca1e a 2711ca1e.
pub fn fn_2711ca1e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca27 a 2711ca27.
pub fn fn_2711ca27(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca30 a 2711ca30.
pub fn fn_2711ca30(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca43 a 2711ca43.
pub fn fn_2711ca43(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca4c a 2711ca4c.
pub fn fn_2711ca4c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca55 a 2711ca55.
pub fn fn_2711ca55(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff7c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca61 a 2711ca61.
pub fn fn_2711ca61(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca6a a 2711ca6a.
pub fn fn_2711ca6a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca73 a 2711ca73.
pub fn fn_2711ca73(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca7c a 2711ca7c.
pub fn fn_2711ca7c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca85 a 2711ca85.
pub fn fn_2711ca85(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e8f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca8e a 2711ca8e.
pub fn fn_2711ca8e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ca97 a 2711ca97.
pub fn fn_2711ca97(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711caa0 a 2711caa0.
pub fn fn_2711caa0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711caa9 a 2711caa9.
pub fn fn_2711caa9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cab2 a 2711cab2.
pub fn fn_2711cab2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff7c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.branch_indirect(vn(417, 0x2711ea34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cabe a 2711cabe.
pub fn fn_2711cabe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e9f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cac7 a 2711cac7.
pub fn fn_2711cac7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff88, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cad0 a 2711cad0.
pub fn fn_2711cad0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x28, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cad9 a 2711cad9.
pub fn fn_2711cad9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea38, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cae2 a 2711cae2.
pub fn fn_2711cae2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x18, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711caeb a 2711caeb.
pub fn fn_2711caeb(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x1c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711caf4 a 2711caf4.
pub fn fn_2711caf4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb07 a 2711cb07.
pub fn fn_2711cb07(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffcec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2710f2f8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb12 a 2711cb12.
pub fn fn_2711cb12(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb28 a 2711cb28.
pub fn fn_2711cb28(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e678, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb31 a 2711cb31.
pub fn fn_2711cb31(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb40 a 2711cb40.
pub fn fn_2711cb40(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xd4, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xd4, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xd4, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb4f a 2711cb4f.
pub fn fn_2711cb4f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xdc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xdc, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xdc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711ea44, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb68 a 2711cb68.
pub fn fn_2711cb68(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eafc, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb71 a 2711cb71.
pub fn fn_2711cb71(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711eb0c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cb84 a 2711cb84.
pub fn fn_2711cb84(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cba1 a 2711cba1.
pub fn fn_2711cba1(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cbdc a 2711cbdc.
pub fn fn_2711cbdc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cbe5 a 2711cbe5.
pub fn fn_2711cbe5(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cbee a 2711cbee.
pub fn fn_2711cbee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc01 a 2711cc01.
pub fn fn_2711cc01(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc0a a 2711cc0a.
pub fn fn_2711cc0a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc13 a 2711cc13.
pub fn fn_2711cc13(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e928, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc1c a 2711cc1c.
pub fn fn_2711cc1c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc2f a 2711cc2f.
pub fn fn_2711cc2f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc38 a 2711cc38.
pub fn fn_2711cc38(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc41 a 2711cc41.
pub fn fn_2711cc41(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc4a a 2711cc4a.
pub fn fn_2711cc4a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc53 a 2711cc53.
pub fn fn_2711cc53(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc66 a 2711cc66.
pub fn fn_2711cc66(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e848, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc6f a 2711cc6f.
pub fn fn_2711cc6f(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e92c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc78 a 2711cc78.
pub fn fn_2711cc78(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e868, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc81 a 2711cc81.
pub fn fn_2711cc81(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e984, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc8a a 2711cc8a.
pub fn fn_2711cc8a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e930, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc93 a 2711cc93.
pub fn fn_2711cc93(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711ea3c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cc9c a 2711cc9c.
pub fn fn_2711cc9c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.branch_indirect(vn(417, 0x2711e848, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ccaf a 2711ccaf.
pub fn fn_2711ccaf(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffedc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2711018e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ccc4 a 2711ccc4.
pub fn fn_2711ccc4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e678, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cccd a 2711cccd.
pub fn fn_2711cccd(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711ad7a, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ccdb a 2711ccdb.
pub fn fn_2711ccdb(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x10c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x10c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x10c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cce9 a 2711cce9.
pub fn fn_2711cce9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x110, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x110, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x110, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ccf7 a 2711ccf7.
pub fn fn_2711ccf7(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x114, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x114, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x114, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cd10 a 2711cd10.
pub fn fn_2711cd10(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e678, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cd19 a 2711cd19.
pub fn fn_2711cd19(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0xcc, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711ad7a, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cd27 a 2711cd27.
pub fn fn_2711cd27(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x10c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x10c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x10c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cd35 a 2711cd35.
pub fn fn_2711cd35(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x110, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x110, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x110, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cd50 a 2711cd50.
pub fn fn_2711cd50(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e678, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cd63 a 2711cd63.
pub fn fn_2711cd63(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711e678, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cd76 a 2711cd76.
pub fn fn_2711cd76(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x27109c52, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cd88 a 2711cd88.
pub fn fn_2711cd88(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x918, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x918, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x918, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x27110288, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cda0 a 2711cda0.
pub fn fn_2711cda0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x918, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x918, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x918, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x27110288, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cdb8 a 2711cdb8.
pub fn fn_2711cdb8(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711cdc0, 4))?;
                st.call(vn(417, 0x2711a98a, 4))?;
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

/// Raw P-Code di Unwind@2711cdcc a 2711cdcc.
pub fn fn_2711cdcc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cdd4 a 2711cdd4.
pub fn fn_2711cdd4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cddc a 2711cddc.
pub fn fn_2711cddc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cde4 a 2711cde4.
pub fn fn_2711cde4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2711aac8, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711cdf8 a 2711cdf8.
pub fn fn_2711cdf8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ce00, 4))?;
                st.call(vn(417, 0x2711a98a, 4))?;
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

/// Raw P-Code di Unwind@2711ce0c a 2711ce0c.
pub fn fn_2711ce0c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2711ce14, 4))?;
                st.call(vn(417, 0x2711a98a, 4))?;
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

/// Raw P-Code di Unwind@2711ce20 a 2711ce20.
pub fn fn_2711ce20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.branch_indirect(vn(417, 0x2711ea40, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ce29 a 2711ce29.
pub fn fn_2711ce29(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x8, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x8, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x8, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711e94c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ce35 a 2711ce35.
pub fn fn_2711ce35(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x10, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x10, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x10, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711eb34, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ce41 a 2711ce41.
pub fn fn_2711ce41(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x18, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711ea90, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2711ce4d a 2711ce4d.
pub fn fn_2711ce4d(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x24, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.branch_indirect(vn(417, 0x2711e9b0, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}


pub static FUNCTIONS: &[(u64, fn(&mut State) -> Result<()>)] = &[
    (0x27119b26u64, fn_27119b26),
    (0x27119b29u64, fn_27119b29),
    (0x27119b47u64, fn_27119b47),
    (0x27119b5au64, fn_27119b5a),
    (0x27119b67u64, fn_27119b67),
    (0x27119b7au64, fn_27119b7a),
    (0x27119b8du64, fn_27119b8d),
    (0x27119bb4u64, fn_27119bb4),
    (0x27119bc7u64, fn_27119bc7),
    (0x27119beeu64, fn_27119bee),
    (0x27119c01u64, fn_27119c01),
    (0x27119c59u64, fn_27119c59),
    (0x27119cbdu64, fn_27119cbd),
    (0x27119d21u64, fn_27119d21),
    (0x27119d4cu64, fn_27119d4c),
    (0x27119ddau64, fn_27119dda),
    (0x27119e74u64, fn_27119e74),
    (0x27119e8eu64, fn_27119e8e),
    (0x27119e9bu64, fn_27119e9b),
    (0x27119eadu64, fn_27119ead),
    (0x27119ee3u64, fn_27119ee3),
    (0x27119f1fu64, fn_27119f1f),
    (0x27119f36u64, fn_27119f36),
    (0x27119f6au64, fn_27119f6a),
    (0x27119f81u64, fn_27119f81),
    (0x27119f94u64, fn_27119f94),
    (0x27119f99u64, fn_27119f99),
    (0x2711adeau64, fn_2711adea),
    (0x2711ae12u64, fn_2711ae12),
    (0x2711ae32u64, fn_2711ae32),
    (0x2711ae48u64, fn_2711ae48),
    (0x2711ae8du64, fn_2711ae8d),
    (0x2711ae93u64, fn_2711ae93),
    (0x2711afbau64, fn_2711afba),
    (0x2711b016u64, fn_2711b016),
    (0x2711b06au64, fn_2711b06a),
    (0x2711b0d2u64, fn_2711b0d2),
    (0x2711b0eau64, fn_2711b0ea),
    (0x2711b15eu64, fn_2711b15e),
    (0x2711b18au64, fn_2711b18a),
    (0x2711b280u64, fn_2711b280),
    (0x2711b2afu64, fn_2711b2af),
    (0x2711b35au64, fn_2711b35a),
    (0x2711b724u64, fn_2711b724),
    (0x2711b736u64, fn_2711b736),
    (0x2711b73fu64, fn_2711b73f),
    (0x2711b752u64, fn_2711b752),
    (0x2711b75bu64, fn_2711b75b),
    (0x2711b764u64, fn_2711b764),
    (0x2711b777u64, fn_2711b777),
    (0x2711b780u64, fn_2711b780),
    (0x2711b789u64, fn_2711b789),
    (0x2711b7b5u64, fn_2711b7b5),
    (0x2711b7c8u64, fn_2711b7c8),
    (0x2711b7d1u64, fn_2711b7d1),
    (0x2711b7eeu64, fn_2711b7ee),
    (0x2711b7f7u64, fn_2711b7f7),
    (0x2711b80au64, fn_2711b80a),
    (0x2711b81du64, fn_2711b81d),
    (0x2711b826u64, fn_2711b826),
    (0x2711b843u64, fn_2711b843),
    (0x2711b84cu64, fn_2711b84c),
    (0x2711b869u64, fn_2711b869),
    (0x2711b87bu64, fn_2711b87b),
    (0x2711b884u64, fn_2711b884),
    (0x2711b897u64, fn_2711b897),
    (0x2711b89fu64, fn_2711b89f),
    (0x2711b8b1u64, fn_2711b8b1),
    (0x2711b8c4u64, fn_2711b8c4),
    (0x2711b8ccu64, fn_2711b8cc),
    (0x2711b8d4u64, fn_2711b8d4),
    (0x2711b8dcu64, fn_2711b8dc),
    (0x2711b8e4u64, fn_2711b8e4),
    (0x2711b8ecu64, fn_2711b8ec),
    (0x2711b8feu64, fn_2711b8fe),
    (0x2711b911u64, fn_2711b911),
    (0x2711b91au64, fn_2711b91a),
    (0x2711b937u64, fn_2711b937),
    (0x2711b940u64, fn_2711b940),
    (0x2711b953u64, fn_2711b953),
    (0x2711b95cu64, fn_2711b95c),
    (0x2711b965u64, fn_2711b965),
    (0x2711b96eu64, fn_2711b96e),
    (0x2711b979u64, fn_2711b979),
    (0x2711b98cu64, fn_2711b98c),
    (0x2711b9a0u64, fn_2711b9a0),
    (0x2711b9b2u64, fn_2711b9b2),
    (0x2711b9c5u64, fn_2711b9c5),
    (0x2711b9dau64, fn_2711b9da),
    (0x2711b9e2u64, fn_2711b9e2),
    (0x2711b9eau64, fn_2711b9ea),
    (0x2711b9fcu64, fn_2711b9fc),
    (0x2711ba10u64, fn_2711ba10),
    (0x2711ba19u64, fn_2711ba19),
    (0x2711ba22u64, fn_2711ba22),
    (0x2711ba2bu64, fn_2711ba2b),
    (0x2711ba34u64, fn_2711ba34),
    (0x2711ba3du64, fn_2711ba3d),
    (0x2711ba46u64, fn_2711ba46),
    (0x2711ba4fu64, fn_2711ba4f),
    (0x2711ba58u64, fn_2711ba58),
    (0x2711ba6bu64, fn_2711ba6b),
    (0x2711ba74u64, fn_2711ba74),
    (0x2711ba7du64, fn_2711ba7d),
    (0x2711ba86u64, fn_2711ba86),
    (0x2711ba8fu64, fn_2711ba8f),
    (0x2711ba98u64, fn_2711ba98),
    (0x2711baa1u64, fn_2711baa1),
    (0x2711baaau64, fn_2711baaa),
    (0x2711bab3u64, fn_2711bab3),
    (0x2711babcu64, fn_2711babc),
    (0x2711bac5u64, fn_2711bac5),
    (0x2711baceu64, fn_2711bace),
    (0x2711bad7u64, fn_2711bad7),
    (0x2711bae0u64, fn_2711bae0),
    (0x2711bae9u64, fn_2711bae9),
    (0x2711baf2u64, fn_2711baf2),
    (0x2711bb05u64, fn_2711bb05),
    (0x2711bb0eu64, fn_2711bb0e),
    (0x2711bb17u64, fn_2711bb17),
    (0x2711bb20u64, fn_2711bb20),
    (0x2711bb29u64, fn_2711bb29),
    (0x2711bb32u64, fn_2711bb32),
    (0x2711bb3bu64, fn_2711bb3b),
    (0x2711bb4eu64, fn_2711bb4e),
    (0x2711bb57u64, fn_2711bb57),
    (0x2711bb60u64, fn_2711bb60),
    (0x2711bb69u64, fn_2711bb69),
    (0x2711bb72u64, fn_2711bb72),
    (0x2711bb7bu64, fn_2711bb7b),
    (0x2711bb84u64, fn_2711bb84),
    (0x2711bb97u64, fn_2711bb97),
    (0x2711bba0u64, fn_2711bba0),
    (0x2711bba9u64, fn_2711bba9),
    (0x2711bbb2u64, fn_2711bbb2),
    (0x2711bbbbu64, fn_2711bbbb),
    (0x2711bbc4u64, fn_2711bbc4),
    (0x2711bbcdu64, fn_2711bbcd),
    (0x2711bbd6u64, fn_2711bbd6),
    (0x2711bbe9u64, fn_2711bbe9),
    (0x2711bbf2u64, fn_2711bbf2),
    (0x2711bc05u64, fn_2711bc05),
    (0x2711bc0eu64, fn_2711bc0e),
    (0x2711bc17u64, fn_2711bc17),
    (0x2711bc20u64, fn_2711bc20),
    (0x2711bc29u64, fn_2711bc29),
    (0x2711bc32u64, fn_2711bc32),
    (0x2711bc3bu64, fn_2711bc3b),
    (0x2711bc44u64, fn_2711bc44),
    (0x2711bc4du64, fn_2711bc4d),
    (0x2711bc56u64, fn_2711bc56),
    (0x2711bc5fu64, fn_2711bc5f),
    (0x2711bc68u64, fn_2711bc68),
    (0x2711bc71u64, fn_2711bc71),
    (0x2711bc84u64, fn_2711bc84),
    (0x2711bc8du64, fn_2711bc8d),
    (0x2711bc96u64, fn_2711bc96),
    (0x2711bc9fu64, fn_2711bc9f),
    (0x2711bca8u64, fn_2711bca8),
    (0x2711bcb1u64, fn_2711bcb1),
    (0x2711bcbau64, fn_2711bcba),
    (0x2711bcc3u64, fn_2711bcc3),
    (0x2711bcccu64, fn_2711bccc),
    (0x2711bcd5u64, fn_2711bcd5),
    (0x2711bcdeu64, fn_2711bcde),
    (0x2711bce7u64, fn_2711bce7),
    (0x2711bcfau64, fn_2711bcfa),
    (0x2711bd03u64, fn_2711bd03),
    (0x2711bd0cu64, fn_2711bd0c),
    (0x2711bd15u64, fn_2711bd15),
    (0x2711bd1eu64, fn_2711bd1e),
    (0x2711bd27u64, fn_2711bd27),
    (0x2711bd30u64, fn_2711bd30),
    (0x2711bd39u64, fn_2711bd39),
    (0x2711bd42u64, fn_2711bd42),
    (0x2711bd4bu64, fn_2711bd4b),
    (0x2711bd54u64, fn_2711bd54),
    (0x2711bd5du64, fn_2711bd5d),
    (0x2711bd66u64, fn_2711bd66),
    (0x2711bd6fu64, fn_2711bd6f),
    (0x2711bd78u64, fn_2711bd78),
    (0x2711bd81u64, fn_2711bd81),
    (0x2711bd94u64, fn_2711bd94),
    (0x2711bd9cu64, fn_2711bd9c),
    (0x2711bda4u64, fn_2711bda4),
    (0x2711bdacu64, fn_2711bdac),
    (0x2711bdb4u64, fn_2711bdb4),
    (0x2711bdbcu64, fn_2711bdbc),
    (0x2711bdc4u64, fn_2711bdc4),
    (0x2711bdccu64, fn_2711bdcc),
    (0x2711bdd4u64, fn_2711bdd4),
    (0x2711bddcu64, fn_2711bddc),
    (0x2711bde4u64, fn_2711bde4),
    (0x2711bdf6u64, fn_2711bdf6),
    (0x2711be08u64, fn_2711be08),
    (0x2711be1au64, fn_2711be1a),
    (0x2711be23u64, fn_2711be23),
    (0x2711be2bu64, fn_2711be2b),
    (0x2711be40u64, fn_2711be40),
    (0x2711be48u64, fn_2711be48),
    (0x2711be50u64, fn_2711be50),
    (0x2711be58u64, fn_2711be58),
    (0x2711be6au64, fn_2711be6a),
    (0x2711be7cu64, fn_2711be7c),
    (0x2711be8eu64, fn_2711be8e),
    (0x2711be96u64, fn_2711be96),
    (0x2711be9eu64, fn_2711be9e),
    (0x2711beb0u64, fn_2711beb0),
    (0x2711beb8u64, fn_2711beb8),
    (0x2711bec0u64, fn_2711bec0),
    (0x2711bec8u64, fn_2711bec8),
    (0x2711bed3u64, fn_2711bed3),
    (0x2711bedbu64, fn_2711bedb),
    (0x2711bee6u64, fn_2711bee6),
    (0x2711bef1u64, fn_2711bef1),
    (0x2711befcu64, fn_2711befc),
    (0x2711bf07u64, fn_2711bf07),
    (0x2711bf12u64, fn_2711bf12),
    (0x2711bf1du64, fn_2711bf1d),
    (0x2711bf32u64, fn_2711bf32),
    (0x2711bf44u64, fn_2711bf44),
    (0x2711bf59u64, fn_2711bf59),
    (0x2711bf70u64, fn_2711bf70),
    (0x2711bf78u64, fn_2711bf78),
    (0x2711bf83u64, fn_2711bf83),
    (0x2711bf8eu64, fn_2711bf8e),
    (0x2711bf99u64, fn_2711bf99),
    (0x2711bfa4u64, fn_2711bfa4),
    (0x2711bfafu64, fn_2711bfaf),
    (0x2711bfbau64, fn_2711bfba),
    (0x2711bfc5u64, fn_2711bfc5),
    (0x2711bfd0u64, fn_2711bfd0),
    (0x2711bfdbu64, fn_2711bfdb),
    (0x2711bff0u64, fn_2711bff0),
    (0x2711bff8u64, fn_2711bff8),
    (0x2711c003u64, fn_2711c003),
    (0x2711c00eu64, fn_2711c00e),
    (0x2711c019u64, fn_2711c019),
    (0x2711c024u64, fn_2711c024),
    (0x2711c02fu64, fn_2711c02f),
    (0x2711c03au64, fn_2711c03a),
    (0x2711c045u64, fn_2711c045),
    (0x2711c050u64, fn_2711c050),
    (0x2711c068u64, fn_2711c068),
    (0x2711c07cu64, fn_2711c07c),
    (0x2711c084u64, fn_2711c084),
    (0x2711c08fu64, fn_2711c08f),
    (0x2711c09au64, fn_2711c09a),
    (0x2711c0a5u64, fn_2711c0a5),
    (0x2711c0b0u64, fn_2711c0b0),
    (0x2711c0bbu64, fn_2711c0bb),
    (0x2711c0c6u64, fn_2711c0c6),
    (0x2711c0d1u64, fn_2711c0d1),
    (0x2711c0dcu64, fn_2711c0dc),
    (0x2711c0e7u64, fn_2711c0e7),
    (0x2711c0fcu64, fn_2711c0fc),
    (0x2711c114u64, fn_2711c114),
    (0x2711c126u64, fn_2711c126),
    (0x2711c142u64, fn_2711c142),
    (0x2711c154u64, fn_2711c154),
    (0x2711c166u64, fn_2711c166),
    (0x2711c178u64, fn_2711c178),
    (0x2711c18au64, fn_2711c18a),
    (0x2711c19cu64, fn_2711c19c),
    (0x2711c1aeu64, fn_2711c1ae),
    (0x2711c1c0u64, fn_2711c1c0),
    (0x2711c1d2u64, fn_2711c1d2),
    (0x2711c1e4u64, fn_2711c1e4),
    (0x2711c1f6u64, fn_2711c1f6),
    (0x2711c208u64, fn_2711c208),
    (0x2711c21au64, fn_2711c21a),
    (0x2711c22cu64, fn_2711c22c),
    (0x2711c23eu64, fn_2711c23e),
    (0x2711c250u64, fn_2711c250),
    (0x2711c262u64, fn_2711c262),
    (0x2711c274u64, fn_2711c274),
    (0x2711c286u64, fn_2711c286),
    (0x2711c298u64, fn_2711c298),
    (0x2711c2aau64, fn_2711c2aa),
    (0x2711c2bcu64, fn_2711c2bc),
    (0x2711c2ceu64, fn_2711c2ce),
    (0x2711c2e0u64, fn_2711c2e0),
    (0x2711c2f2u64, fn_2711c2f2),
    (0x2711c304u64, fn_2711c304),
    (0x2711c316u64, fn_2711c316),
    (0x2711c328u64, fn_2711c328),
    (0x2711c33au64, fn_2711c33a),
    (0x2711c34cu64, fn_2711c34c),
    (0x2711c35eu64, fn_2711c35e),
    (0x2711c370u64, fn_2711c370),
    (0x2711c382u64, fn_2711c382),
    (0x2711c394u64, fn_2711c394),
    (0x2711c3a6u64, fn_2711c3a6),
    (0x2711c3b8u64, fn_2711c3b8),
    (0x2711c3cau64, fn_2711c3ca),
    (0x2711c3dcu64, fn_2711c3dc),
    (0x2711c3eeu64, fn_2711c3ee),
    (0x2711c400u64, fn_2711c400),
    (0x2711c408u64, fn_2711c408),
    (0x2711c413u64, fn_2711c413),
    (0x2711c421u64, fn_2711c421),
    (0x2711c42fu64, fn_2711c42f),
    (0x2711c447u64, fn_2711c447),
    (0x2711c44fu64, fn_2711c44f),
    (0x2711c45au64, fn_2711c45a),
    (0x2711c468u64, fn_2711c468),
    (0x2711c476u64, fn_2711c476),
    (0x2711c48eu64, fn_2711c48e),
    (0x2711c4a0u64, fn_2711c4a0),
    (0x2711c4b2u64, fn_2711c4b2),
    (0x2711c4c4u64, fn_2711c4c4),
    (0x2711c4d6u64, fn_2711c4d6),
    (0x2711c4e8u64, fn_2711c4e8),
    (0x2711c4fau64, fn_2711c4fa),
    (0x2711c50cu64, fn_2711c50c),
    (0x2711c520u64, fn_2711c520),
    (0x2711c532u64, fn_2711c532),
    (0x2711c53bu64, fn_2711c53b),
    (0x2711c549u64, fn_2711c549),
    (0x2711c557u64, fn_2711c557),
    (0x2711c565u64, fn_2711c565),
    (0x2711c57eu64, fn_2711c57e),
    (0x2711c587u64, fn_2711c587),
    (0x2711c595u64, fn_2711c595),
    (0x2711c5a3u64, fn_2711c5a3),
    (0x2711c5b1u64, fn_2711c5b1),
    (0x2711c5ccu64, fn_2711c5cc),
    (0x2711c5d5u64, fn_2711c5d5),
    (0x2711c5deu64, fn_2711c5de),
    (0x2711c5e7u64, fn_2711c5e7),
    (0x2711c5f0u64, fn_2711c5f0),
    (0x2711c5f9u64, fn_2711c5f9),
    (0x2711c602u64, fn_2711c602),
    (0x2711c618u64, fn_2711c618),
    (0x2711c636u64, fn_2711c636),
    (0x2711c63fu64, fn_2711c63f),
    (0x2711c648u64, fn_2711c648),
    (0x2711c651u64, fn_2711c651),
    (0x2711c65au64, fn_2711c65a),
    (0x2711c670u64, fn_2711c670),
    (0x2711c684u64, fn_2711c684),
    (0x2711c698u64, fn_2711c698),
    (0x2711c6a1u64, fn_2711c6a1),
    (0x2711c6aau64, fn_2711c6aa),
    (0x2711c6b3u64, fn_2711c6b3),
    (0x2711c6c6u64, fn_2711c6c6),
    (0x2711c6dbu64, fn_2711c6db),
    (0x2711c6e4u64, fn_2711c6e4),
    (0x2711c6edu64, fn_2711c6ed),
    (0x2711c6f6u64, fn_2711c6f6),
    (0x2711c6ffu64, fn_2711c6ff),
    (0x2711c712u64, fn_2711c712),
    (0x2711c71bu64, fn_2711c71b),
    (0x2711c724u64, fn_2711c724),
    (0x2711c72du64, fn_2711c72d),
    (0x2711c736u64, fn_2711c736),
    (0x2711c74cu64, fn_2711c74c),
    (0x2711c755u64, fn_2711c755),
    (0x2711c764u64, fn_2711c764),
    (0x2711c773u64, fn_2711c773),
    (0x2711c78cu64, fn_2711c78c),
    (0x2711c794u64, fn_2711c794),
    (0x2711c79cu64, fn_2711c79c),
    (0x2711c7a5u64, fn_2711c7a5),
    (0x2711c7aeu64, fn_2711c7ae),
    (0x2711c7c1u64, fn_2711c7c1),
    (0x2711c7cau64, fn_2711c7ca),
    (0x2711c7d3u64, fn_2711c7d3),
    (0x2711c7dcu64, fn_2711c7dc),
    (0x2711c7e5u64, fn_2711c7e5),
    (0x2711c7eeu64, fn_2711c7ee),
    (0x2711c7f7u64, fn_2711c7f7),
    (0x2711c800u64, fn_2711c800),
    (0x2711c813u64, fn_2711c813),
    (0x2711c81cu64, fn_2711c81c),
    (0x2711c825u64, fn_2711c825),
    (0x2711c82eu64, fn_2711c82e),
    (0x2711c837u64, fn_2711c837),
    (0x2711c840u64, fn_2711c840),
    (0x2711c849u64, fn_2711c849),
    (0x2711c852u64, fn_2711c852),
    (0x2711c865u64, fn_2711c865),
    (0x2711c878u64, fn_2711c878),
    (0x2711c880u64, fn_2711c880),
    (0x2711c888u64, fn_2711c888),
    (0x2711c8a4u64, fn_2711c8a4),
    (0x2711c8adu64, fn_2711c8ad),
    (0x2711c8b6u64, fn_2711c8b6),
    (0x2711c8bfu64, fn_2711c8bf),
    (0x2711c8c8u64, fn_2711c8c8),
    (0x2711c8d1u64, fn_2711c8d1),
    (0x2711c8dau64, fn_2711c8da),
    (0x2711c8e3u64, fn_2711c8e3),
    (0x2711c8ecu64, fn_2711c8ec),
    (0x2711c8f5u64, fn_2711c8f5),
    (0x2711c8feu64, fn_2711c8fe),
    (0x2711c907u64, fn_2711c907),
    (0x2711c910u64, fn_2711c910),
    (0x2711c919u64, fn_2711c919),
    (0x2711c922u64, fn_2711c922),
    (0x2711c92bu64, fn_2711c92b),
    (0x2711c934u64, fn_2711c934),
    (0x2711c93du64, fn_2711c93d),
    (0x2711c946u64, fn_2711c946),
    (0x2711c94fu64, fn_2711c94f),
    (0x2711c958u64, fn_2711c958),
    (0x2711c961u64, fn_2711c961),
    (0x2711c974u64, fn_2711c974),
    (0x2711c97cu64, fn_2711c97c),
    (0x2711c98eu64, fn_2711c98e),
    (0x2711c996u64, fn_2711c996),
    (0x2711c99eu64, fn_2711c99e),
    (0x2711c9b0u64, fn_2711c9b0),
    (0x2711c9b9u64, fn_2711c9b9),
    (0x2711c9c2u64, fn_2711c9c2),
    (0x2711c9d5u64, fn_2711c9d5),
    (0x2711c9deu64, fn_2711c9de),
    (0x2711c9e7u64, fn_2711c9e7),
    (0x2711c9f0u64, fn_2711c9f0),
    (0x2711c9f9u64, fn_2711c9f9),
    (0x2711ca0cu64, fn_2711ca0c),
    (0x2711ca1eu64, fn_2711ca1e),
    (0x2711ca27u64, fn_2711ca27),
    (0x2711ca30u64, fn_2711ca30),
    (0x2711ca43u64, fn_2711ca43),
    (0x2711ca4cu64, fn_2711ca4c),
    (0x2711ca55u64, fn_2711ca55),
    (0x2711ca61u64, fn_2711ca61),
    (0x2711ca6au64, fn_2711ca6a),
    (0x2711ca73u64, fn_2711ca73),
    (0x2711ca7cu64, fn_2711ca7c),
    (0x2711ca85u64, fn_2711ca85),
    (0x2711ca8eu64, fn_2711ca8e),
    (0x2711ca97u64, fn_2711ca97),
    (0x2711caa0u64, fn_2711caa0),
    (0x2711caa9u64, fn_2711caa9),
    (0x2711cab2u64, fn_2711cab2),
    (0x2711cabeu64, fn_2711cabe),
    (0x2711cac7u64, fn_2711cac7),
    (0x2711cad0u64, fn_2711cad0),
    (0x2711cad9u64, fn_2711cad9),
    (0x2711cae2u64, fn_2711cae2),
    (0x2711caebu64, fn_2711caeb),
    (0x2711caf4u64, fn_2711caf4),
    (0x2711cb07u64, fn_2711cb07),
    (0x2711cb12u64, fn_2711cb12),
    (0x2711cb28u64, fn_2711cb28),
    (0x2711cb31u64, fn_2711cb31),
    (0x2711cb40u64, fn_2711cb40),
    (0x2711cb4fu64, fn_2711cb4f),
    (0x2711cb68u64, fn_2711cb68),
    (0x2711cb71u64, fn_2711cb71),
    (0x2711cb84u64, fn_2711cb84),
    (0x2711cba1u64, fn_2711cba1),
    (0x2711cbdcu64, fn_2711cbdc),
    (0x2711cbe5u64, fn_2711cbe5),
    (0x2711cbeeu64, fn_2711cbee),
    (0x2711cc01u64, fn_2711cc01),
    (0x2711cc0au64, fn_2711cc0a),
    (0x2711cc13u64, fn_2711cc13),
    (0x2711cc1cu64, fn_2711cc1c),
    (0x2711cc2fu64, fn_2711cc2f),
    (0x2711cc38u64, fn_2711cc38),
    (0x2711cc41u64, fn_2711cc41),
    (0x2711cc4au64, fn_2711cc4a),
    (0x2711cc53u64, fn_2711cc53),
    (0x2711cc66u64, fn_2711cc66),
    (0x2711cc6fu64, fn_2711cc6f),
    (0x2711cc78u64, fn_2711cc78),
    (0x2711cc81u64, fn_2711cc81),
    (0x2711cc8au64, fn_2711cc8a),
    (0x2711cc93u64, fn_2711cc93),
    (0x2711cc9cu64, fn_2711cc9c),
    (0x2711ccafu64, fn_2711ccaf),
    (0x2711ccc4u64, fn_2711ccc4),
    (0x2711cccdu64, fn_2711cccd),
    (0x2711ccdbu64, fn_2711ccdb),
    (0x2711cce9u64, fn_2711cce9),
    (0x2711ccf7u64, fn_2711ccf7),
    (0x2711cd10u64, fn_2711cd10),
    (0x2711cd19u64, fn_2711cd19),
    (0x2711cd27u64, fn_2711cd27),
    (0x2711cd35u64, fn_2711cd35),
    (0x2711cd50u64, fn_2711cd50),
    (0x2711cd63u64, fn_2711cd63),
    (0x2711cd76u64, fn_2711cd76),
    (0x2711cd88u64, fn_2711cd88),
    (0x2711cda0u64, fn_2711cda0),
    (0x2711cdb8u64, fn_2711cdb8),
    (0x2711cdccu64, fn_2711cdcc),
    (0x2711cdd4u64, fn_2711cdd4),
    (0x2711cddcu64, fn_2711cddc),
    (0x2711cde4u64, fn_2711cde4),
    (0x2711cdf8u64, fn_2711cdf8),
    (0x2711ce0cu64, fn_2711ce0c),
    (0x2711ce20u64, fn_2711ce20),
    (0x2711ce29u64, fn_2711ce29),
    (0x2711ce35u64, fn_2711ce35),
    (0x2711ce41u64, fn_2711ce41),
    (0x2711ce4du64, fn_2711ce4d),
];

pub fn lookup(entry: u64) -> Option<fn(&mut State) -> Result<()>> {
    FUNCTIONS.binary_search_by_key(&entry, |x| x.0)
        .ok()
        .map(|i| FUNCTIONS[i].1)
}