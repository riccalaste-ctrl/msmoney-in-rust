#![allow(dead_code, unused_variables, unused_mut, unreachable_code, unused_parens)]
use crate::translated::pcode_runtime::*;

/// Raw P-Code di Unwind@29927a61 a 29927a61.
pub fn fn_29927a61(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927a69 a 29927a69.
pub fn fn_29927a69(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffc64, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2990910e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29927a74 a 29927a74.
pub fn fn_29927a74(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927a7c a 29927a7c.
pub fn fn_29927a7c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927a84 a 29927a84.
pub fn fn_29927a84(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927a96 a 29927a96.
pub fn fn_29927a96(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29927a9e, 4))?;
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

/// Raw P-Code di Unwind@29927aaa a 29927aaa.
pub fn fn_29927aaa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ab2 a 29927ab2.
pub fn fn_29927ab2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ac4 a 29927ac4.
pub fn fn_29927ac4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ad6 a 29927ad6.
pub fn fn_29927ad6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ae8 a 29927ae8.
pub fn fn_29927ae8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927afa a 29927afa.
pub fn fn_29927afa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b0c a 29927b0c.
pub fn fn_29927b0c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b1e a 29927b1e.
pub fn fn_29927b1e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b30 a 29927b30.
pub fn fn_29927b30(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b42 a 29927b42.
pub fn fn_29927b42(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b54 a 29927b54.
pub fn fn_29927b54(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b66 a 29927b66.
pub fn fn_29927b66(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b78 a 29927b78.
pub fn fn_29927b78(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b8a a 29927b8a.
pub fn fn_29927b8a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927b9c a 29927b9c.
pub fn fn_29927b9c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927bae a 29927bae.
pub fn fn_29927bae(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927bc0 a 29927bc0.
pub fn fn_29927bc0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927bd2 a 29927bd2.
pub fn fn_29927bd2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927be4 a 29927be4.
pub fn fn_29927be4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927bf6 a 29927bf6.
pub fn fn_29927bf6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c08 a 29927c08.
pub fn fn_29927c08(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c1a a 29927c1a.
pub fn fn_29927c1a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c2c a 29927c2c.
pub fn fn_29927c2c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c3e a 29927c3e.
pub fn fn_29927c3e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c50 a 29927c50.
pub fn fn_29927c50(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c62 a 29927c62.
pub fn fn_29927c62(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c74 a 29927c74.
pub fn fn_29927c74(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c86 a 29927c86.
pub fn fn_29927c86(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927c98 a 29927c98.
pub fn fn_29927c98(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927caa a 29927caa.
pub fn fn_29927caa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927cbc a 29927cbc.
pub fn fn_29927cbc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927cce a 29927cce.
pub fn fn_29927cce(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ce0 a 29927ce0.
pub fn fn_29927ce0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927cf2 a 29927cf2.
pub fn fn_29927cf2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d04 a 29927d04.
pub fn fn_29927d04(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d16 a 29927d16.
pub fn fn_29927d16(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d28 a 29927d28.
pub fn fn_29927d28(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d3a a 29927d3a.
pub fn fn_29927d3a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d42 a 29927d42.
pub fn fn_29927d42(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d4a a 29927d4a.
pub fn fn_29927d4a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d5c a 29927d5c.
pub fn fn_29927d5c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d6e a 29927d6e.
pub fn fn_29927d6e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d80 a 29927d80.
pub fn fn_29927d80(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927d92 a 29927d92.
pub fn fn_29927d92(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927da4 a 29927da4.
pub fn fn_29927da4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927dac a 29927dac.
pub fn fn_29927dac(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927dbe a 29927dbe.
pub fn fn_29927dbe(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927dd0 a 29927dd0.
pub fn fn_29927dd0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927de2 a 29927de2.
pub fn fn_29927de2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927df4 a 29927df4.
pub fn fn_29927df4(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29927dfc, 4))?;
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

/// Raw P-Code di Unwind@29927e08 a 29927e08.
pub fn fn_29927e08(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29927e10 a 29927e10.
pub fn fn_29927e10(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927e22 a 29927e22.
pub fn fn_29927e22(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927e34 a 29927e34.
pub fn fn_29927e34(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927e46 a 29927e46.
pub fn fn_29927e46(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927e58 a 29927e58.
pub fn fn_29927e58(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927e6a a 29927e6a.
pub fn fn_29927e6a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927e7c a 29927e7c.
pub fn fn_29927e7c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927e8e a 29927e8e.
pub fn fn_29927e8e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ea0 a 29927ea0.
pub fn fn_29927ea0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927eb2 a 29927eb2.
pub fn fn_29927eb2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ec4 a 29927ec4.
pub fn fn_29927ec4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ed6 a 29927ed6.
pub fn fn_29927ed6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ede a 29927ede.
pub fn fn_29927ede(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ee6 a 29927ee6.
pub fn fn_29927ee6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ef8 a 29927ef8.
pub fn fn_29927ef8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f0a a 29927f0a.
pub fn fn_29927f0a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f1c a 29927f1c.
pub fn fn_29927f1c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f2e a 29927f2e.
pub fn fn_29927f2e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f40 a 29927f40.
pub fn fn_29927f40(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f52 a 29927f52.
pub fn fn_29927f52(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f64 a 29927f64.
pub fn fn_29927f64(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f6c a 29927f6c.
pub fn fn_29927f6c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f7e a 29927f7e.
pub fn fn_29927f7e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927f86 a 29927f86.
pub fn fn_29927f86(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffec, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29927f8e a 29927f8e.
pub fn fn_29927f8e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29808590, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29927f96 a 29927f96.
pub fn fn_29927f96(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29927fa8 a 29927fa8.
pub fn fn_29927fa8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927fba a 29927fba.
pub fn fn_29927fba(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927fcc a 29927fcc.
pub fn fn_29927fcc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927fde a 29927fde.
pub fn fn_29927fde(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29927ff0 a 29927ff0.
pub fn fn_29927ff0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928002 a 29928002.
pub fn fn_29928002(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928014 a 29928014.
pub fn fn_29928014(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928026 a 29928026.
pub fn fn_29928026(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928038 a 29928038.
pub fn fn_29928038(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992804c a 2992804c.
pub fn fn_2992804c(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29928054, 4))?;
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

/// Raw P-Code di Unwind@29928060 a 29928060.
pub fn fn_29928060(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928068 a 29928068.
pub fn fn_29928068(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928070 a 29928070.
pub fn fn_29928070(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928078 a 29928078.
pub fn fn_29928078(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992808a a 2992808a.
pub fn fn_2992808a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992809c a 2992809c.
pub fn fn_2992809c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299280ae a 299280ae.
pub fn fn_299280ae(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299280c0 a 299280c0.
pub fn fn_299280c0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299280d2 a 299280d2.
pub fn fn_299280d2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299280e4 a 299280e4.
pub fn fn_299280e4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299280f6 a 299280f6.
pub fn fn_299280f6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928108 a 29928108.
pub fn fn_29928108(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992811a a 2992811a.
pub fn fn_2992811a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992812c a 2992812c.
pub fn fn_2992812c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992813e a 2992813e.
pub fn fn_2992813e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928150 a 29928150.
pub fn fn_29928150(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928162 a 29928162.
pub fn fn_29928162(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928174 a 29928174.
pub fn fn_29928174(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928186 a 29928186.
pub fn fn_29928186(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928198 a 29928198.
pub fn fn_29928198(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299281aa a 299281aa.
pub fn fn_299281aa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299281bc a 299281bc.
pub fn fn_299281bc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299281c4 a 299281c4.
pub fn fn_299281c4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299281d6 a 299281d6.
pub fn fn_299281d6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299281e8 a 299281e8.
pub fn fn_299281e8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299281fa a 299281fa.
pub fn fn_299281fa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992820c a 2992820c.
pub fn fn_2992820c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992821e a 2992821e.
pub fn fn_2992821e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928230 a 29928230.
pub fn fn_29928230(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928242 a 29928242.
pub fn fn_29928242(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928254 a 29928254.
pub fn fn_29928254(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928266 a 29928266.
pub fn fn_29928266(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928278 a 29928278.
pub fn fn_29928278(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29928280, 4))?;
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

/// Raw P-Code di Unwind@2992828c a 2992828c.
pub fn fn_2992828c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992829e a 2992829e.
pub fn fn_2992829e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299282b0 a 299282b0.
pub fn fn_299282b0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299282c2 a 299282c2.
pub fn fn_299282c2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299282d4 a 299282d4.
pub fn fn_299282d4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299282e6 a 299282e6.
pub fn fn_299282e6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299282f8 a 299282f8.
pub fn fn_299282f8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992830a a 2992830a.
pub fn fn_2992830a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992831c a 2992831c.
pub fn fn_2992831c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992832e a 2992832e.
pub fn fn_2992832e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928336 a 29928336.
pub fn fn_29928336(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992833e a 2992833e.
pub fn fn_2992833e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928350 a 29928350.
pub fn fn_29928350(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928362 a 29928362.
pub fn fn_29928362(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928374 a 29928374.
pub fn fn_29928374(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928386 a 29928386.
pub fn fn_29928386(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928398 a 29928398.
pub fn fn_29928398(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299283aa a 299283aa.
pub fn fn_299283aa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299283bc a 299283bc.
pub fn fn_299283bc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299283ce a 299283ce.
pub fn fn_299283ce(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299283e0 a 299283e0.
pub fn fn_299283e0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299283f2 a 299283f2.
pub fn fn_299283f2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928404 a 29928404.
pub fn fn_29928404(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928416 a 29928416.
pub fn fn_29928416(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928428 a 29928428.
pub fn fn_29928428(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992843a a 2992843a.
pub fn fn_2992843a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992844c a 2992844c.
pub fn fn_2992844c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992845e a 2992845e.
pub fn fn_2992845e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928470 a 29928470.
pub fn fn_29928470(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928482 a 29928482.
pub fn fn_29928482(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992848a, 4))?;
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

/// Raw P-Code di Unwind@29928496 a 29928496.
pub fn fn_29928496(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992849e a 2992849e.
pub fn fn_2992849e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299284b0 a 299284b0.
pub fn fn_299284b0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299284c2 a 299284c2.
pub fn fn_299284c2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299284d4 a 299284d4.
pub fn fn_299284d4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299284e6 a 299284e6.
pub fn fn_299284e6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299284f8 a 299284f8.
pub fn fn_299284f8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992850a a 2992850a.
pub fn fn_2992850a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992851c a 2992851c.
pub fn fn_2992851c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992852e a 2992852e.
pub fn fn_2992852e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928540 a 29928540.
pub fn fn_29928540(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928552 a 29928552.
pub fn fn_29928552(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928564 a 29928564.
pub fn fn_29928564(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928576 a 29928576.
pub fn fn_29928576(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928588 a 29928588.
pub fn fn_29928588(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992859a a 2992859a.
pub fn fn_2992859a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299285ac a 299285ac.
pub fn fn_299285ac(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299285be a 299285be.
pub fn fn_299285be(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299285d0 a 299285d0.
pub fn fn_299285d0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299285e2 a 299285e2.
pub fn fn_299285e2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299285f4 a 299285f4.
pub fn fn_299285f4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928606 a 29928606.
pub fn fn_29928606(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928618 a 29928618.
pub fn fn_29928618(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992862a a 2992862a.
pub fn fn_2992862a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992863c a 2992863c.
pub fn fn_2992863c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992864e a 2992864e.
pub fn fn_2992864e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928660 a 29928660.
pub fn fn_29928660(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928672 a 29928672.
pub fn fn_29928672(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928684 a 29928684.
pub fn fn_29928684(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928696 a 29928696.
pub fn fn_29928696(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299286a8 a 299286a8.
pub fn fn_299286a8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299286ba a 299286ba.
pub fn fn_299286ba(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299286cc a 299286cc.
pub fn fn_299286cc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299286de a 299286de.
pub fn fn_299286de(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299286f0 a 299286f0.
pub fn fn_299286f0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928702 a 29928702.
pub fn fn_29928702(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928714 a 29928714.
pub fn fn_29928714(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992871c a 2992871c.
pub fn fn_2992871c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928724 a 29928724.
pub fn fn_29928724(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928736 a 29928736.
pub fn fn_29928736(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928748 a 29928748.
pub fn fn_29928748(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992875a a 2992875a.
pub fn fn_2992875a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992876c a 2992876c.
pub fn fn_2992876c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992877e a 2992877e.
pub fn fn_2992877e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928790 a 29928790.
pub fn fn_29928790(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299287a2 a 299287a2.
pub fn fn_299287a2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299287b4 a 299287b4.
pub fn fn_299287b4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299287c8 a 299287c8.
pub fn fn_299287c8(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x299287d0, 4))?;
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

/// Raw P-Code di Unwind@299287dc a 299287dc.
pub fn fn_299287dc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299287ee a 299287ee.
pub fn fn_299287ee(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928800 a 29928800.
pub fn fn_29928800(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928812 a 29928812.
pub fn fn_29928812(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928824 a 29928824.
pub fn fn_29928824(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928836 a 29928836.
pub fn fn_29928836(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928848 a 29928848.
pub fn fn_29928848(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992885a a 2992885a.
pub fn fn_2992885a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992886c a 2992886c.
pub fn fn_2992886c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992887e a 2992887e.
pub fn fn_2992887e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928890 a 29928890.
pub fn fn_29928890(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299288a2 a 299288a2.
pub fn fn_299288a2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299288b4 a 299288b4.
pub fn fn_299288b4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299288c6 a 299288c6.
pub fn fn_299288c6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299288d8 a 299288d8.
pub fn fn_299288d8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299288ea a 299288ea.
pub fn fn_299288ea(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299288fc a 299288fc.
pub fn fn_299288fc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992890e a 2992890e.
pub fn fn_2992890e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928916 a 29928916.
pub fn fn_29928916(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992891e a 2992891e.
pub fn fn_2992891e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2990502e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29928926 a 29928926.
pub fn fn_29928926(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992892e a 2992892e.
pub fn fn_2992892e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928940 a 29928940.
pub fn fn_29928940(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928948 a 29928948.
pub fn fn_29928948(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992895a a 2992895a.
pub fn fn_2992895a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992896c a 2992896c.
pub fn fn_2992896c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992897e a 2992897e.
pub fn fn_2992897e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928990 a 29928990.
pub fn fn_29928990(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299289a2 a 299289a2.
pub fn fn_299289a2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299289b4 a 299289b4.
pub fn fn_299289b4(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x299289bc, 4))?;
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

/// Raw P-Code di Unwind@299289c8 a 299289c8.
pub fn fn_299289c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29808590, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299289d0 a 299289d0.
pub fn fn_299289d0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299289d8 a 299289d8.
pub fn fn_299289d8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299289e0 a 299289e0.
pub fn fn_299289e0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299289e8 a 299289e8.
pub fn fn_299289e8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299289f0 a 299289f0.
pub fn fn_299289f0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299289f8 a 299289f8.
pub fn fn_299289f8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928a00 a 29928a00.
pub fn fn_29928a00(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29928a08 a 29928a08.
pub fn fn_29928a08(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff94, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@29928a1a a 29928a1a.
pub fn fn_29928a1a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928a2c a 29928a2c.
pub fn fn_29928a2c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928a3e a 29928a3e.
pub fn fn_29928a3e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928a50 a 29928a50.
pub fn fn_29928a50(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928a62 a 29928a62.
pub fn fn_29928a62(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928a74 a 29928a74.
pub fn fn_29928a74(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928a86 a 29928a86.
pub fn fn_29928a86(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928a98 a 29928a98.
pub fn fn_29928a98(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928aaa a 29928aaa.
pub fn fn_29928aaa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928abc a 29928abc.
pub fn fn_29928abc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ac4 a 29928ac4.
pub fn fn_29928ac4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928acc a 29928acc.
pub fn fn_29928acc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ade a 29928ade.
pub fn fn_29928ade(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928af0 a 29928af0.
pub fn fn_29928af0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b02 a 29928b02.
pub fn fn_29928b02(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b14 a 29928b14.
pub fn fn_29928b14(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b26 a 29928b26.
pub fn fn_29928b26(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b38 a 29928b38.
pub fn fn_29928b38(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b4a a 29928b4a.
pub fn fn_29928b4a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b5c a 29928b5c.
pub fn fn_29928b5c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b6e a 29928b6e.
pub fn fn_29928b6e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b80 a 29928b80.
pub fn fn_29928b80(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928b92 a 29928b92.
pub fn fn_29928b92(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ba4 a 29928ba4.
pub fn fn_29928ba4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928bb6 a 29928bb6.
pub fn fn_29928bb6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928bc8 a 29928bc8.
pub fn fn_29928bc8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928bda a 29928bda.
pub fn fn_29928bda(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928bec a 29928bec.
pub fn fn_29928bec(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928bfe a 29928bfe.
pub fn fn_29928bfe(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928c10 a 29928c10.
pub fn fn_29928c10(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29928c18, 4))?;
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

/// Raw P-Code di Unwind@29928c24 a 29928c24.
pub fn fn_29928c24(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928c2c a 29928c2c.
pub fn fn_29928c2c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928c3e a 29928c3e.
pub fn fn_29928c3e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928c50 a 29928c50.
pub fn fn_29928c50(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928c62 a 29928c62.
pub fn fn_29928c62(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928c74 a 29928c74.
pub fn fn_29928c74(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928c86 a 29928c86.
pub fn fn_29928c86(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928c98 a 29928c98.
pub fn fn_29928c98(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928caa a 29928caa.
pub fn fn_29928caa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928cbc a 29928cbc.
pub fn fn_29928cbc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928cce a 29928cce.
pub fn fn_29928cce(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ce0 a 29928ce0.
pub fn fn_29928ce0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928cf2 a 29928cf2.
pub fn fn_29928cf2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d04 a 29928d04.
pub fn fn_29928d04(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d16 a 29928d16.
pub fn fn_29928d16(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d28 a 29928d28.
pub fn fn_29928d28(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d3a a 29928d3a.
pub fn fn_29928d3a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d4c a 29928d4c.
pub fn fn_29928d4c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d5e a 29928d5e.
pub fn fn_29928d5e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d70 a 29928d70.
pub fn fn_29928d70(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d82 a 29928d82.
pub fn fn_29928d82(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928d94 a 29928d94.
pub fn fn_29928d94(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928da6 a 29928da6.
pub fn fn_29928da6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928db8 a 29928db8.
pub fn fn_29928db8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928dca a 29928dca.
pub fn fn_29928dca(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ddc a 29928ddc.
pub fn fn_29928ddc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928dee a 29928dee.
pub fn fn_29928dee(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e00 a 29928e00.
pub fn fn_29928e00(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e12 a 29928e12.
pub fn fn_29928e12(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e24 a 29928e24.
pub fn fn_29928e24(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e36 a 29928e36.
pub fn fn_29928e36(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e48 a 29928e48.
pub fn fn_29928e48(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e5a a 29928e5a.
pub fn fn_29928e5a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e6c a 29928e6c.
pub fn fn_29928e6c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e7e a 29928e7e.
pub fn fn_29928e7e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928e90 a 29928e90.
pub fn fn_29928e90(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ea2 a 29928ea2.
pub fn fn_29928ea2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928eb4 a 29928eb4.
pub fn fn_29928eb4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ebc a 29928ebc.
pub fn fn_29928ebc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ec4 a 29928ec4.
pub fn fn_29928ec4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ed6 a 29928ed6.
pub fn fn_29928ed6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ee8 a 29928ee8.
pub fn fn_29928ee8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928efa a 29928efa.
pub fn fn_29928efa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928f0c a 29928f0c.
pub fn fn_29928f0c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928f1e a 29928f1e.
pub fn fn_29928f1e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928f30 a 29928f30.
pub fn fn_29928f30(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928f42 a 29928f42.
pub fn fn_29928f42(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928f54 a 29928f54.
pub fn fn_29928f54(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928f68 a 29928f68.
pub fn fn_29928f68(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29928f70, 4))?;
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

/// Raw P-Code di Unwind@29928f7c a 29928f7c.
pub fn fn_29928f7c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928f8e a 29928f8e.
pub fn fn_29928f8e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928fa0 a 29928fa0.
pub fn fn_29928fa0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928fb2 a 29928fb2.
pub fn fn_29928fb2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928fc4 a 29928fc4.
pub fn fn_29928fc4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928fd6 a 29928fd6.
pub fn fn_29928fd6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928fe8 a 29928fe8.
pub fn fn_29928fe8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29928ffa a 29928ffa.
pub fn fn_29928ffa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992900c a 2992900c.
pub fn fn_2992900c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992901e a 2992901e.
pub fn fn_2992901e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929030 a 29929030.
pub fn fn_29929030(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929042 a 29929042.
pub fn fn_29929042(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929054 a 29929054.
pub fn fn_29929054(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929066 a 29929066.
pub fn fn_29929066(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929078 a 29929078.
pub fn fn_29929078(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992908a a 2992908a.
pub fn fn_2992908a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992909c a 2992909c.
pub fn fn_2992909c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299290ae a 299290ae.
pub fn fn_299290ae(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299290b6 a 299290b6.
pub fn fn_299290b6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299290be a 299290be.
pub fn fn_299290be(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2990502e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@299290c6 a 299290c6.
pub fn fn_299290c6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299290ce a 299290ce.
pub fn fn_299290ce(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299290e0 a 299290e0.
pub fn fn_299290e0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299290e8 a 299290e8.
pub fn fn_299290e8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299290fa a 299290fa.
pub fn fn_299290fa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992910c a 2992910c.
pub fn fn_2992910c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992911e a 2992911e.
pub fn fn_2992911e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929130 a 29929130.
pub fn fn_29929130(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929142 a 29929142.
pub fn fn_29929142(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929154 a 29929154.
pub fn fn_29929154(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992915c, 4))?;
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

/// Raw P-Code di Unwind@29929168 a 29929168.
pub fn fn_29929168(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992917a a 2992917a.
pub fn fn_2992917a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992918c a 2992918c.
pub fn fn_2992918c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992919e a 2992919e.
pub fn fn_2992919e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299291b0 a 299291b0.
pub fn fn_299291b0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299291c2 a 299291c2.
pub fn fn_299291c2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299291d4 a 299291d4.
pub fn fn_299291d4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299291e6 a 299291e6.
pub fn fn_299291e6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299291f8 a 299291f8.
pub fn fn_299291f8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992920a a 2992920a.
pub fn fn_2992920a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929212 a 29929212.
pub fn fn_29929212(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992921a a 2992921a.
pub fn fn_2992921a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992922c a 2992922c.
pub fn fn_2992922c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992923e a 2992923e.
pub fn fn_2992923e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929250 a 29929250.
pub fn fn_29929250(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929262 a 29929262.
pub fn fn_29929262(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929274 a 29929274.
pub fn fn_29929274(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929286 a 29929286.
pub fn fn_29929286(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929298 a 29929298.
pub fn fn_29929298(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299292aa a 299292aa.
pub fn fn_299292aa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299292bc a 299292bc.
pub fn fn_299292bc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299292ce a 299292ce.
pub fn fn_299292ce(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299292e0 a 299292e0.
pub fn fn_299292e0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299292f2 a 299292f2.
pub fn fn_299292f2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929304 a 29929304.
pub fn fn_29929304(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929316 a 29929316.
pub fn fn_29929316(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929328 a 29929328.
pub fn fn_29929328(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992933a a 2992933a.
pub fn fn_2992933a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992934c a 2992934c.
pub fn fn_2992934c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992935e a 2992935e.
pub fn fn_2992935e(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29929366, 4))?;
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

/// Raw P-Code di Unwind@29929372 a 29929372.
pub fn fn_29929372(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992937a a 2992937a.
pub fn fn_2992937a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992938c a 2992938c.
pub fn fn_2992938c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992939e a 2992939e.
pub fn fn_2992939e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299293b0 a 299293b0.
pub fn fn_299293b0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299293c2 a 299293c2.
pub fn fn_299293c2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299293d4 a 299293d4.
pub fn fn_299293d4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299293e6 a 299293e6.
pub fn fn_299293e6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299293f8 a 299293f8.
pub fn fn_299293f8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992940a a 2992940a.
pub fn fn_2992940a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992941c a 2992941c.
pub fn fn_2992941c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992942e a 2992942e.
pub fn fn_2992942e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929440 a 29929440.
pub fn fn_29929440(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929452 a 29929452.
pub fn fn_29929452(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929464 a 29929464.
pub fn fn_29929464(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929476 a 29929476.
pub fn fn_29929476(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929488 a 29929488.
pub fn fn_29929488(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992949a a 2992949a.
pub fn fn_2992949a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299294ac a 299294ac.
pub fn fn_299294ac(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299294be a 299294be.
pub fn fn_299294be(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299294d0 a 299294d0.
pub fn fn_299294d0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299294e2 a 299294e2.
pub fn fn_299294e2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299294f4 a 299294f4.
pub fn fn_299294f4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929506 a 29929506.
pub fn fn_29929506(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929518 a 29929518.
pub fn fn_29929518(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992952a a 2992952a.
pub fn fn_2992952a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992953c a 2992953c.
pub fn fn_2992953c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992954e a 2992954e.
pub fn fn_2992954e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929560 a 29929560.
pub fn fn_29929560(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929572 a 29929572.
pub fn fn_29929572(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929584 a 29929584.
pub fn fn_29929584(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929596 a 29929596.
pub fn fn_29929596(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299295a8 a 299295a8.
pub fn fn_299295a8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299295ba a 299295ba.
pub fn fn_299295ba(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299295cc a 299295cc.
pub fn fn_299295cc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299295de a 299295de.
pub fn fn_299295de(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299295f0 a 299295f0.
pub fn fn_299295f0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299295f8 a 299295f8.
pub fn fn_299295f8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929600 a 29929600.
pub fn fn_29929600(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929612 a 29929612.
pub fn fn_29929612(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929624 a 29929624.
pub fn fn_29929624(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929636 a 29929636.
pub fn fn_29929636(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929648 a 29929648.
pub fn fn_29929648(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992965a a 2992965a.
pub fn fn_2992965a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992966c a 2992966c.
pub fn fn_2992966c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992967e a 2992967e.
pub fn fn_2992967e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929690 a 29929690.
pub fn fn_29929690(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299296a4 a 299296a4.
pub fn fn_299296a4(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x299296ac, 4))?;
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

/// Raw P-Code di Unwind@299296b8 a 299296b8.
pub fn fn_299296b8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299296ca a 299296ca.
pub fn fn_299296ca(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299296dc a 299296dc.
pub fn fn_299296dc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299296ee a 299296ee.
pub fn fn_299296ee(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929700 a 29929700.
pub fn fn_29929700(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929712 a 29929712.
pub fn fn_29929712(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929724 a 29929724.
pub fn fn_29929724(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929736 a 29929736.
pub fn fn_29929736(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929748 a 29929748.
pub fn fn_29929748(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992975a a 2992975a.
pub fn fn_2992975a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992976c a 2992976c.
pub fn fn_2992976c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992977e a 2992977e.
pub fn fn_2992977e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929790 a 29929790.
pub fn fn_29929790(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299297a2 a 299297a2.
pub fn fn_299297a2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299297b4 a 299297b4.
pub fn fn_299297b4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299297c6 a 299297c6.
pub fn fn_299297c6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299297d8 a 299297d8.
pub fn fn_299297d8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299297ea a 299297ea.
pub fn fn_299297ea(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299297f2 a 299297f2.
pub fn fn_299297f2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929804 a 29929804.
pub fn fn_29929804(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929816 a 29929816.
pub fn fn_29929816(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929828 a 29929828.
pub fn fn_29929828(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992983a a 2992983a.
pub fn fn_2992983a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992984c a 2992984c.
pub fn fn_2992984c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992985e a 2992985e.
pub fn fn_2992985e(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29929866, 4))?;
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

/// Raw P-Code di Unwind@29929872 a 29929872.
pub fn fn_29929872(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992987a a 2992987a.
pub fn fn_2992987a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929882 a 29929882.
pub fn fn_29929882(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929894 a 29929894.
pub fn fn_29929894(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299298a6 a 299298a6.
pub fn fn_299298a6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299298b8 a 299298b8.
pub fn fn_299298b8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299298ca a 299298ca.
pub fn fn_299298ca(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299298dc a 299298dc.
pub fn fn_299298dc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299298ee a 299298ee.
pub fn fn_299298ee(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929900 a 29929900.
pub fn fn_29929900(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929912 a 29929912.
pub fn fn_29929912(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929924 a 29929924.
pub fn fn_29929924(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992992c a 2992992c.
pub fn fn_2992992c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929934 a 29929934.
pub fn fn_29929934(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929946 a 29929946.
pub fn fn_29929946(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929958 a 29929958.
pub fn fn_29929958(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992996a a 2992996a.
pub fn fn_2992996a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992997c a 2992997c.
pub fn fn_2992997c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992998e a 2992998e.
pub fn fn_2992998e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299299a0 a 299299a0.
pub fn fn_299299a0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299299b2 a 299299b2.
pub fn fn_299299b2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299299c4 a 299299c4.
pub fn fn_299299c4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299299d6 a 299299d6.
pub fn fn_299299d6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299299e8 a 299299e8.
pub fn fn_299299e8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@299299fa a 299299fa.
pub fn fn_299299fa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929a0c a 29929a0c.
pub fn fn_29929a0c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929a1e a 29929a1e.
pub fn fn_29929a1e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929a30 a 29929a30.
pub fn fn_29929a30(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929a42 a 29929a42.
pub fn fn_29929a42(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929a54 a 29929a54.
pub fn fn_29929a54(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929a66 a 29929a66.
pub fn fn_29929a66(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929a78 a 29929a78.
pub fn fn_29929a78(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x29929a80, 4))?;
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

/// Raw P-Code di Unwind@29929a8c a 29929a8c.
pub fn fn_29929a8c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929a94 a 29929a94.
pub fn fn_29929a94(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929aa6 a 29929aa6.
pub fn fn_29929aa6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929ab8 a 29929ab8.
pub fn fn_29929ab8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929aca a 29929aca.
pub fn fn_29929aca(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929adc a 29929adc.
pub fn fn_29929adc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929aee a 29929aee.
pub fn fn_29929aee(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929b00 a 29929b00.
pub fn fn_29929b00(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929b12 a 29929b12.
pub fn fn_29929b12(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929b24 a 29929b24.
pub fn fn_29929b24(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929b36 a 29929b36.
pub fn fn_29929b36(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929b48 a 29929b48.
pub fn fn_29929b48(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@29929b5a a 29929b5a.
pub fn fn_29929b5a(st: &mut State) -> Result<()> {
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


pub static FUNCTIONS: &[(u64, fn(&mut State) -> Result<()>)] = &[
    (0x29927a61u64, fn_29927a61),
    (0x29927a69u64, fn_29927a69),
    (0x29927a74u64, fn_29927a74),
    (0x29927a7cu64, fn_29927a7c),
    (0x29927a84u64, fn_29927a84),
    (0x29927a96u64, fn_29927a96),
    (0x29927aaau64, fn_29927aaa),
    (0x29927ab2u64, fn_29927ab2),
    (0x29927ac4u64, fn_29927ac4),
    (0x29927ad6u64, fn_29927ad6),
    (0x29927ae8u64, fn_29927ae8),
    (0x29927afau64, fn_29927afa),
    (0x29927b0cu64, fn_29927b0c),
    (0x29927b1eu64, fn_29927b1e),
    (0x29927b30u64, fn_29927b30),
    (0x29927b42u64, fn_29927b42),
    (0x29927b54u64, fn_29927b54),
    (0x29927b66u64, fn_29927b66),
    (0x29927b78u64, fn_29927b78),
    (0x29927b8au64, fn_29927b8a),
    (0x29927b9cu64, fn_29927b9c),
    (0x29927baeu64, fn_29927bae),
    (0x29927bc0u64, fn_29927bc0),
    (0x29927bd2u64, fn_29927bd2),
    (0x29927be4u64, fn_29927be4),
    (0x29927bf6u64, fn_29927bf6),
    (0x29927c08u64, fn_29927c08),
    (0x29927c1au64, fn_29927c1a),
    (0x29927c2cu64, fn_29927c2c),
    (0x29927c3eu64, fn_29927c3e),
    (0x29927c50u64, fn_29927c50),
    (0x29927c62u64, fn_29927c62),
    (0x29927c74u64, fn_29927c74),
    (0x29927c86u64, fn_29927c86),
    (0x29927c98u64, fn_29927c98),
    (0x29927caau64, fn_29927caa),
    (0x29927cbcu64, fn_29927cbc),
    (0x29927cceu64, fn_29927cce),
    (0x29927ce0u64, fn_29927ce0),
    (0x29927cf2u64, fn_29927cf2),
    (0x29927d04u64, fn_29927d04),
    (0x29927d16u64, fn_29927d16),
    (0x29927d28u64, fn_29927d28),
    (0x29927d3au64, fn_29927d3a),
    (0x29927d42u64, fn_29927d42),
    (0x29927d4au64, fn_29927d4a),
    (0x29927d5cu64, fn_29927d5c),
    (0x29927d6eu64, fn_29927d6e),
    (0x29927d80u64, fn_29927d80),
    (0x29927d92u64, fn_29927d92),
    (0x29927da4u64, fn_29927da4),
    (0x29927dacu64, fn_29927dac),
    (0x29927dbeu64, fn_29927dbe),
    (0x29927dd0u64, fn_29927dd0),
    (0x29927de2u64, fn_29927de2),
    (0x29927df4u64, fn_29927df4),
    (0x29927e08u64, fn_29927e08),
    (0x29927e10u64, fn_29927e10),
    (0x29927e22u64, fn_29927e22),
    (0x29927e34u64, fn_29927e34),
    (0x29927e46u64, fn_29927e46),
    (0x29927e58u64, fn_29927e58),
    (0x29927e6au64, fn_29927e6a),
    (0x29927e7cu64, fn_29927e7c),
    (0x29927e8eu64, fn_29927e8e),
    (0x29927ea0u64, fn_29927ea0),
    (0x29927eb2u64, fn_29927eb2),
    (0x29927ec4u64, fn_29927ec4),
    (0x29927ed6u64, fn_29927ed6),
    (0x29927edeu64, fn_29927ede),
    (0x29927ee6u64, fn_29927ee6),
    (0x29927ef8u64, fn_29927ef8),
    (0x29927f0au64, fn_29927f0a),
    (0x29927f1cu64, fn_29927f1c),
    (0x29927f2eu64, fn_29927f2e),
    (0x29927f40u64, fn_29927f40),
    (0x29927f52u64, fn_29927f52),
    (0x29927f64u64, fn_29927f64),
    (0x29927f6cu64, fn_29927f6c),
    (0x29927f7eu64, fn_29927f7e),
    (0x29927f86u64, fn_29927f86),
    (0x29927f8eu64, fn_29927f8e),
    (0x29927f96u64, fn_29927f96),
    (0x29927fa8u64, fn_29927fa8),
    (0x29927fbau64, fn_29927fba),
    (0x29927fccu64, fn_29927fcc),
    (0x29927fdeu64, fn_29927fde),
    (0x29927ff0u64, fn_29927ff0),
    (0x29928002u64, fn_29928002),
    (0x29928014u64, fn_29928014),
    (0x29928026u64, fn_29928026),
    (0x29928038u64, fn_29928038),
    (0x2992804cu64, fn_2992804c),
    (0x29928060u64, fn_29928060),
    (0x29928068u64, fn_29928068),
    (0x29928070u64, fn_29928070),
    (0x29928078u64, fn_29928078),
    (0x2992808au64, fn_2992808a),
    (0x2992809cu64, fn_2992809c),
    (0x299280aeu64, fn_299280ae),
    (0x299280c0u64, fn_299280c0),
    (0x299280d2u64, fn_299280d2),
    (0x299280e4u64, fn_299280e4),
    (0x299280f6u64, fn_299280f6),
    (0x29928108u64, fn_29928108),
    (0x2992811au64, fn_2992811a),
    (0x2992812cu64, fn_2992812c),
    (0x2992813eu64, fn_2992813e),
    (0x29928150u64, fn_29928150),
    (0x29928162u64, fn_29928162),
    (0x29928174u64, fn_29928174),
    (0x29928186u64, fn_29928186),
    (0x29928198u64, fn_29928198),
    (0x299281aau64, fn_299281aa),
    (0x299281bcu64, fn_299281bc),
    (0x299281c4u64, fn_299281c4),
    (0x299281d6u64, fn_299281d6),
    (0x299281e8u64, fn_299281e8),
    (0x299281fau64, fn_299281fa),
    (0x2992820cu64, fn_2992820c),
    (0x2992821eu64, fn_2992821e),
    (0x29928230u64, fn_29928230),
    (0x29928242u64, fn_29928242),
    (0x29928254u64, fn_29928254),
    (0x29928266u64, fn_29928266),
    (0x29928278u64, fn_29928278),
    (0x2992828cu64, fn_2992828c),
    (0x2992829eu64, fn_2992829e),
    (0x299282b0u64, fn_299282b0),
    (0x299282c2u64, fn_299282c2),
    (0x299282d4u64, fn_299282d4),
    (0x299282e6u64, fn_299282e6),
    (0x299282f8u64, fn_299282f8),
    (0x2992830au64, fn_2992830a),
    (0x2992831cu64, fn_2992831c),
    (0x2992832eu64, fn_2992832e),
    (0x29928336u64, fn_29928336),
    (0x2992833eu64, fn_2992833e),
    (0x29928350u64, fn_29928350),
    (0x29928362u64, fn_29928362),
    (0x29928374u64, fn_29928374),
    (0x29928386u64, fn_29928386),
    (0x29928398u64, fn_29928398),
    (0x299283aau64, fn_299283aa),
    (0x299283bcu64, fn_299283bc),
    (0x299283ceu64, fn_299283ce),
    (0x299283e0u64, fn_299283e0),
    (0x299283f2u64, fn_299283f2),
    (0x29928404u64, fn_29928404),
    (0x29928416u64, fn_29928416),
    (0x29928428u64, fn_29928428),
    (0x2992843au64, fn_2992843a),
    (0x2992844cu64, fn_2992844c),
    (0x2992845eu64, fn_2992845e),
    (0x29928470u64, fn_29928470),
    (0x29928482u64, fn_29928482),
    (0x29928496u64, fn_29928496),
    (0x2992849eu64, fn_2992849e),
    (0x299284b0u64, fn_299284b0),
    (0x299284c2u64, fn_299284c2),
    (0x299284d4u64, fn_299284d4),
    (0x299284e6u64, fn_299284e6),
    (0x299284f8u64, fn_299284f8),
    (0x2992850au64, fn_2992850a),
    (0x2992851cu64, fn_2992851c),
    (0x2992852eu64, fn_2992852e),
    (0x29928540u64, fn_29928540),
    (0x29928552u64, fn_29928552),
    (0x29928564u64, fn_29928564),
    (0x29928576u64, fn_29928576),
    (0x29928588u64, fn_29928588),
    (0x2992859au64, fn_2992859a),
    (0x299285acu64, fn_299285ac),
    (0x299285beu64, fn_299285be),
    (0x299285d0u64, fn_299285d0),
    (0x299285e2u64, fn_299285e2),
    (0x299285f4u64, fn_299285f4),
    (0x29928606u64, fn_29928606),
    (0x29928618u64, fn_29928618),
    (0x2992862au64, fn_2992862a),
    (0x2992863cu64, fn_2992863c),
    (0x2992864eu64, fn_2992864e),
    (0x29928660u64, fn_29928660),
    (0x29928672u64, fn_29928672),
    (0x29928684u64, fn_29928684),
    (0x29928696u64, fn_29928696),
    (0x299286a8u64, fn_299286a8),
    (0x299286bau64, fn_299286ba),
    (0x299286ccu64, fn_299286cc),
    (0x299286deu64, fn_299286de),
    (0x299286f0u64, fn_299286f0),
    (0x29928702u64, fn_29928702),
    (0x29928714u64, fn_29928714),
    (0x2992871cu64, fn_2992871c),
    (0x29928724u64, fn_29928724),
    (0x29928736u64, fn_29928736),
    (0x29928748u64, fn_29928748),
    (0x2992875au64, fn_2992875a),
    (0x2992876cu64, fn_2992876c),
    (0x2992877eu64, fn_2992877e),
    (0x29928790u64, fn_29928790),
    (0x299287a2u64, fn_299287a2),
    (0x299287b4u64, fn_299287b4),
    (0x299287c8u64, fn_299287c8),
    (0x299287dcu64, fn_299287dc),
    (0x299287eeu64, fn_299287ee),
    (0x29928800u64, fn_29928800),
    (0x29928812u64, fn_29928812),
    (0x29928824u64, fn_29928824),
    (0x29928836u64, fn_29928836),
    (0x29928848u64, fn_29928848),
    (0x2992885au64, fn_2992885a),
    (0x2992886cu64, fn_2992886c),
    (0x2992887eu64, fn_2992887e),
    (0x29928890u64, fn_29928890),
    (0x299288a2u64, fn_299288a2),
    (0x299288b4u64, fn_299288b4),
    (0x299288c6u64, fn_299288c6),
    (0x299288d8u64, fn_299288d8),
    (0x299288eau64, fn_299288ea),
    (0x299288fcu64, fn_299288fc),
    (0x2992890eu64, fn_2992890e),
    (0x29928916u64, fn_29928916),
    (0x2992891eu64, fn_2992891e),
    (0x29928926u64, fn_29928926),
    (0x2992892eu64, fn_2992892e),
    (0x29928940u64, fn_29928940),
    (0x29928948u64, fn_29928948),
    (0x2992895au64, fn_2992895a),
    (0x2992896cu64, fn_2992896c),
    (0x2992897eu64, fn_2992897e),
    (0x29928990u64, fn_29928990),
    (0x299289a2u64, fn_299289a2),
    (0x299289b4u64, fn_299289b4),
    (0x299289c8u64, fn_299289c8),
    (0x299289d0u64, fn_299289d0),
    (0x299289d8u64, fn_299289d8),
    (0x299289e0u64, fn_299289e0),
    (0x299289e8u64, fn_299289e8),
    (0x299289f0u64, fn_299289f0),
    (0x299289f8u64, fn_299289f8),
    (0x29928a00u64, fn_29928a00),
    (0x29928a08u64, fn_29928a08),
    (0x29928a1au64, fn_29928a1a),
    (0x29928a2cu64, fn_29928a2c),
    (0x29928a3eu64, fn_29928a3e),
    (0x29928a50u64, fn_29928a50),
    (0x29928a62u64, fn_29928a62),
    (0x29928a74u64, fn_29928a74),
    (0x29928a86u64, fn_29928a86),
    (0x29928a98u64, fn_29928a98),
    (0x29928aaau64, fn_29928aaa),
    (0x29928abcu64, fn_29928abc),
    (0x29928ac4u64, fn_29928ac4),
    (0x29928accu64, fn_29928acc),
    (0x29928adeu64, fn_29928ade),
    (0x29928af0u64, fn_29928af0),
    (0x29928b02u64, fn_29928b02),
    (0x29928b14u64, fn_29928b14),
    (0x29928b26u64, fn_29928b26),
    (0x29928b38u64, fn_29928b38),
    (0x29928b4au64, fn_29928b4a),
    (0x29928b5cu64, fn_29928b5c),
    (0x29928b6eu64, fn_29928b6e),
    (0x29928b80u64, fn_29928b80),
    (0x29928b92u64, fn_29928b92),
    (0x29928ba4u64, fn_29928ba4),
    (0x29928bb6u64, fn_29928bb6),
    (0x29928bc8u64, fn_29928bc8),
    (0x29928bdau64, fn_29928bda),
    (0x29928becu64, fn_29928bec),
    (0x29928bfeu64, fn_29928bfe),
    (0x29928c10u64, fn_29928c10),
    (0x29928c24u64, fn_29928c24),
    (0x29928c2cu64, fn_29928c2c),
    (0x29928c3eu64, fn_29928c3e),
    (0x29928c50u64, fn_29928c50),
    (0x29928c62u64, fn_29928c62),
    (0x29928c74u64, fn_29928c74),
    (0x29928c86u64, fn_29928c86),
    (0x29928c98u64, fn_29928c98),
    (0x29928caau64, fn_29928caa),
    (0x29928cbcu64, fn_29928cbc),
    (0x29928cceu64, fn_29928cce),
    (0x29928ce0u64, fn_29928ce0),
    (0x29928cf2u64, fn_29928cf2),
    (0x29928d04u64, fn_29928d04),
    (0x29928d16u64, fn_29928d16),
    (0x29928d28u64, fn_29928d28),
    (0x29928d3au64, fn_29928d3a),
    (0x29928d4cu64, fn_29928d4c),
    (0x29928d5eu64, fn_29928d5e),
    (0x29928d70u64, fn_29928d70),
    (0x29928d82u64, fn_29928d82),
    (0x29928d94u64, fn_29928d94),
    (0x29928da6u64, fn_29928da6),
    (0x29928db8u64, fn_29928db8),
    (0x29928dcau64, fn_29928dca),
    (0x29928ddcu64, fn_29928ddc),
    (0x29928deeu64, fn_29928dee),
    (0x29928e00u64, fn_29928e00),
    (0x29928e12u64, fn_29928e12),
    (0x29928e24u64, fn_29928e24),
    (0x29928e36u64, fn_29928e36),
    (0x29928e48u64, fn_29928e48),
    (0x29928e5au64, fn_29928e5a),
    (0x29928e6cu64, fn_29928e6c),
    (0x29928e7eu64, fn_29928e7e),
    (0x29928e90u64, fn_29928e90),
    (0x29928ea2u64, fn_29928ea2),
    (0x29928eb4u64, fn_29928eb4),
    (0x29928ebcu64, fn_29928ebc),
    (0x29928ec4u64, fn_29928ec4),
    (0x29928ed6u64, fn_29928ed6),
    (0x29928ee8u64, fn_29928ee8),
    (0x29928efau64, fn_29928efa),
    (0x29928f0cu64, fn_29928f0c),
    (0x29928f1eu64, fn_29928f1e),
    (0x29928f30u64, fn_29928f30),
    (0x29928f42u64, fn_29928f42),
    (0x29928f54u64, fn_29928f54),
    (0x29928f68u64, fn_29928f68),
    (0x29928f7cu64, fn_29928f7c),
    (0x29928f8eu64, fn_29928f8e),
    (0x29928fa0u64, fn_29928fa0),
    (0x29928fb2u64, fn_29928fb2),
    (0x29928fc4u64, fn_29928fc4),
    (0x29928fd6u64, fn_29928fd6),
    (0x29928fe8u64, fn_29928fe8),
    (0x29928ffau64, fn_29928ffa),
    (0x2992900cu64, fn_2992900c),
    (0x2992901eu64, fn_2992901e),
    (0x29929030u64, fn_29929030),
    (0x29929042u64, fn_29929042),
    (0x29929054u64, fn_29929054),
    (0x29929066u64, fn_29929066),
    (0x29929078u64, fn_29929078),
    (0x2992908au64, fn_2992908a),
    (0x2992909cu64, fn_2992909c),
    (0x299290aeu64, fn_299290ae),
    (0x299290b6u64, fn_299290b6),
    (0x299290beu64, fn_299290be),
    (0x299290c6u64, fn_299290c6),
    (0x299290ceu64, fn_299290ce),
    (0x299290e0u64, fn_299290e0),
    (0x299290e8u64, fn_299290e8),
    (0x299290fau64, fn_299290fa),
    (0x2992910cu64, fn_2992910c),
    (0x2992911eu64, fn_2992911e),
    (0x29929130u64, fn_29929130),
    (0x29929142u64, fn_29929142),
    (0x29929154u64, fn_29929154),
    (0x29929168u64, fn_29929168),
    (0x2992917au64, fn_2992917a),
    (0x2992918cu64, fn_2992918c),
    (0x2992919eu64, fn_2992919e),
    (0x299291b0u64, fn_299291b0),
    (0x299291c2u64, fn_299291c2),
    (0x299291d4u64, fn_299291d4),
    (0x299291e6u64, fn_299291e6),
    (0x299291f8u64, fn_299291f8),
    (0x2992920au64, fn_2992920a),
    (0x29929212u64, fn_29929212),
    (0x2992921au64, fn_2992921a),
    (0x2992922cu64, fn_2992922c),
    (0x2992923eu64, fn_2992923e),
    (0x29929250u64, fn_29929250),
    (0x29929262u64, fn_29929262),
    (0x29929274u64, fn_29929274),
    (0x29929286u64, fn_29929286),
    (0x29929298u64, fn_29929298),
    (0x299292aau64, fn_299292aa),
    (0x299292bcu64, fn_299292bc),
    (0x299292ceu64, fn_299292ce),
    (0x299292e0u64, fn_299292e0),
    (0x299292f2u64, fn_299292f2),
    (0x29929304u64, fn_29929304),
    (0x29929316u64, fn_29929316),
    (0x29929328u64, fn_29929328),
    (0x2992933au64, fn_2992933a),
    (0x2992934cu64, fn_2992934c),
    (0x2992935eu64, fn_2992935e),
    (0x29929372u64, fn_29929372),
    (0x2992937au64, fn_2992937a),
    (0x2992938cu64, fn_2992938c),
    (0x2992939eu64, fn_2992939e),
    (0x299293b0u64, fn_299293b0),
    (0x299293c2u64, fn_299293c2),
    (0x299293d4u64, fn_299293d4),
    (0x299293e6u64, fn_299293e6),
    (0x299293f8u64, fn_299293f8),
    (0x2992940au64, fn_2992940a),
    (0x2992941cu64, fn_2992941c),
    (0x2992942eu64, fn_2992942e),
    (0x29929440u64, fn_29929440),
    (0x29929452u64, fn_29929452),
    (0x29929464u64, fn_29929464),
    (0x29929476u64, fn_29929476),
    (0x29929488u64, fn_29929488),
    (0x2992949au64, fn_2992949a),
    (0x299294acu64, fn_299294ac),
    (0x299294beu64, fn_299294be),
    (0x299294d0u64, fn_299294d0),
    (0x299294e2u64, fn_299294e2),
    (0x299294f4u64, fn_299294f4),
    (0x29929506u64, fn_29929506),
    (0x29929518u64, fn_29929518),
    (0x2992952au64, fn_2992952a),
    (0x2992953cu64, fn_2992953c),
    (0x2992954eu64, fn_2992954e),
    (0x29929560u64, fn_29929560),
    (0x29929572u64, fn_29929572),
    (0x29929584u64, fn_29929584),
    (0x29929596u64, fn_29929596),
    (0x299295a8u64, fn_299295a8),
    (0x299295bau64, fn_299295ba),
    (0x299295ccu64, fn_299295cc),
    (0x299295deu64, fn_299295de),
    (0x299295f0u64, fn_299295f0),
    (0x299295f8u64, fn_299295f8),
    (0x29929600u64, fn_29929600),
    (0x29929612u64, fn_29929612),
    (0x29929624u64, fn_29929624),
    (0x29929636u64, fn_29929636),
    (0x29929648u64, fn_29929648),
    (0x2992965au64, fn_2992965a),
    (0x2992966cu64, fn_2992966c),
    (0x2992967eu64, fn_2992967e),
    (0x29929690u64, fn_29929690),
    (0x299296a4u64, fn_299296a4),
    (0x299296b8u64, fn_299296b8),
    (0x299296cau64, fn_299296ca),
    (0x299296dcu64, fn_299296dc),
    (0x299296eeu64, fn_299296ee),
    (0x29929700u64, fn_29929700),
    (0x29929712u64, fn_29929712),
    (0x29929724u64, fn_29929724),
    (0x29929736u64, fn_29929736),
    (0x29929748u64, fn_29929748),
    (0x2992975au64, fn_2992975a),
    (0x2992976cu64, fn_2992976c),
    (0x2992977eu64, fn_2992977e),
    (0x29929790u64, fn_29929790),
    (0x299297a2u64, fn_299297a2),
    (0x299297b4u64, fn_299297b4),
    (0x299297c6u64, fn_299297c6),
    (0x299297d8u64, fn_299297d8),
    (0x299297eau64, fn_299297ea),
    (0x299297f2u64, fn_299297f2),
    (0x29929804u64, fn_29929804),
    (0x29929816u64, fn_29929816),
    (0x29929828u64, fn_29929828),
    (0x2992983au64, fn_2992983a),
    (0x2992984cu64, fn_2992984c),
    (0x2992985eu64, fn_2992985e),
    (0x29929872u64, fn_29929872),
    (0x2992987au64, fn_2992987a),
    (0x29929882u64, fn_29929882),
    (0x29929894u64, fn_29929894),
    (0x299298a6u64, fn_299298a6),
    (0x299298b8u64, fn_299298b8),
    (0x299298cau64, fn_299298ca),
    (0x299298dcu64, fn_299298dc),
    (0x299298eeu64, fn_299298ee),
    (0x29929900u64, fn_29929900),
    (0x29929912u64, fn_29929912),
    (0x29929924u64, fn_29929924),
    (0x2992992cu64, fn_2992992c),
    (0x29929934u64, fn_29929934),
    (0x29929946u64, fn_29929946),
    (0x29929958u64, fn_29929958),
    (0x2992996au64, fn_2992996a),
    (0x2992997cu64, fn_2992997c),
    (0x2992998eu64, fn_2992998e),
    (0x299299a0u64, fn_299299a0),
    (0x299299b2u64, fn_299299b2),
    (0x299299c4u64, fn_299299c4),
    (0x299299d6u64, fn_299299d6),
    (0x299299e8u64, fn_299299e8),
    (0x299299fau64, fn_299299fa),
    (0x29929a0cu64, fn_29929a0c),
    (0x29929a1eu64, fn_29929a1e),
    (0x29929a30u64, fn_29929a30),
    (0x29929a42u64, fn_29929a42),
    (0x29929a54u64, fn_29929a54),
    (0x29929a66u64, fn_29929a66),
    (0x29929a78u64, fn_29929a78),
    (0x29929a8cu64, fn_29929a8c),
    (0x29929a94u64, fn_29929a94),
    (0x29929aa6u64, fn_29929aa6),
    (0x29929ab8u64, fn_29929ab8),
    (0x29929acau64, fn_29929aca),
    (0x29929adcu64, fn_29929adc),
    (0x29929aeeu64, fn_29929aee),
    (0x29929b00u64, fn_29929b00),
    (0x29929b12u64, fn_29929b12),
    (0x29929b24u64, fn_29929b24),
    (0x29929b36u64, fn_29929b36),
    (0x29929b48u64, fn_29929b48),
    (0x29929b5au64, fn_29929b5a),
];

pub fn lookup(entry: u64) -> Option<fn(&mut State) -> Result<()>> {
    FUNCTIONS.binary_search_by_key(&entry, |x| x.0)
        .ok()
        .map(|i| FUNCTIONS[i].1)
}