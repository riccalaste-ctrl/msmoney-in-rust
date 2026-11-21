#![allow(dead_code, unused_variables, unused_mut, unreachable_code, unused_parens)]
use crate::translated::pcode_runtime::*;

/// Raw P-Code di Unwind@2992b94c a 2992b94c.
pub fn fn_2992b94c(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992b954, 4))?;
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

/// Raw P-Code di Unwind@2992b960 a 2992b960.
pub fn fn_2992b960(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b968 a 2992b968.
pub fn fn_2992b968(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b970 a 2992b970.
pub fn fn_2992b970(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b978 a 2992b978.
pub fn fn_2992b978(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b980 a 2992b980.
pub fn fn_2992b980(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b992 a 2992b992.
pub fn fn_2992b992(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b99a a 2992b99a.
pub fn fn_2992b99a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b9ac a 2992b9ac.
pub fn fn_2992b9ac(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b9b4 a 2992b9b4.
pub fn fn_2992b9b4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b9c6 a 2992b9c6.
pub fn fn_2992b9c6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b9d1 a 2992b9d1.
pub fn fn_2992b9d1(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b9d9 a 2992b9d9.
pub fn fn_2992b9d9(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b9e1 a 2992b9e1.
pub fn fn_2992b9e1(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b9ec a 2992b9ec.
pub fn fn_2992b9ec(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29813942, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992b9f4 a 2992b9f4.
pub fn fn_2992b9f4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992b9fc a 2992b9fc.
pub fn fn_2992b9fc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffbc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29813942, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ba04 a 2992ba04.
pub fn fn_2992ba04(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff38, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x29808590, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ba0f a 2992ba0f.
pub fn fn_2992ba0f(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ba17 a 2992ba17.
pub fn fn_2992ba17(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x14, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ba1f a 2992ba1f.
pub fn fn_2992ba1f(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ba27 a 2992ba27.
pub fn fn_2992ba27(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff38, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ba32 a 2992ba32.
pub fn fn_2992ba32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xfffffbc8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x2990910e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ba3d a 2992ba3d.
pub fn fn_2992ba3d(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ba45 a 2992ba45.
pub fn fn_2992ba45(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffac, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29813942, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ba4d a 2992ba4d.
pub fn fn_2992ba4d(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ba58 a 2992ba58.
pub fn fn_2992ba58(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ba60 a 2992ba60.
pub fn fn_2992ba60(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffcc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ba68 a 2992ba68.
pub fn fn_2992ba68(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ba70 a 2992ba70.
pub fn fn_2992ba70(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ba78 a 2992ba78.
pub fn fn_2992ba78(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ba8a a 2992ba8a.
pub fn fn_2992ba8a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ba9c a 2992ba9c.
pub fn fn_2992ba9c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992baae a 2992baae.
pub fn fn_2992baae(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bac0 a 2992bac0.
pub fn fn_2992bac0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bad2 a 2992bad2.
pub fn fn_2992bad2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bae4 a 2992bae4.
pub fn fn_2992bae4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992baf6 a 2992baf6.
pub fn fn_2992baf6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bb08 a 2992bb08.
pub fn fn_2992bb08(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bb1a a 2992bb1a.
pub fn fn_2992bb1a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bb22 a 2992bb22.
pub fn fn_2992bb22(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bb2a a 2992bb2a.
pub fn fn_2992bb2a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bb3c a 2992bb3c.
pub fn fn_2992bb3c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bb4e a 2992bb4e.
pub fn fn_2992bb4e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bb60 a 2992bb60.
pub fn fn_2992bb60(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bb72 a 2992bb72.
pub fn fn_2992bb72(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bb84 a 2992bb84.
pub fn fn_2992bb84(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bb96 a 2992bb96.
pub fn fn_2992bb96(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bba8 a 2992bba8.
pub fn fn_2992bba8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bbba a 2992bbba.
pub fn fn_2992bbba(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bbcc a 2992bbcc.
pub fn fn_2992bbcc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bbde a 2992bbde.
pub fn fn_2992bbde(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bbf0 a 2992bbf0.
pub fn fn_2992bbf0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bbf8 a 2992bbf8.
pub fn fn_2992bbf8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bc00 a 2992bc00.
pub fn fn_2992bc00(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29808590, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bc08 a 2992bc08.
pub fn fn_2992bc08(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff8c, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bc1a a 2992bc1a.
pub fn fn_2992bc1a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bc2c a 2992bc2c.
pub fn fn_2992bc2c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bc3e a 2992bc3e.
pub fn fn_2992bc3e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bc50 a 2992bc50.
pub fn fn_2992bc50(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bc62 a 2992bc62.
pub fn fn_2992bc62(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bc74 a 2992bc74.
pub fn fn_2992bc74(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bc86 a 2992bc86.
pub fn fn_2992bc86(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bc98 a 2992bc98.
pub fn fn_2992bc98(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bcaa a 2992bcaa.
pub fn fn_2992bcaa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bcbc a 2992bcbc.
pub fn fn_2992bcbc(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992bcc4, 4))?;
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

/// Raw P-Code di Unwind@2992bcd0 a 2992bcd0.
pub fn fn_2992bcd0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bcd8 a 2992bcd8.
pub fn fn_2992bcd8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bcea a 2992bcea.
pub fn fn_2992bcea(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bcfc a 2992bcfc.
pub fn fn_2992bcfc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd0e a 2992bd0e.
pub fn fn_2992bd0e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd20 a 2992bd20.
pub fn fn_2992bd20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd32 a 2992bd32.
pub fn fn_2992bd32(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd44 a 2992bd44.
pub fn fn_2992bd44(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd56 a 2992bd56.
pub fn fn_2992bd56(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd68 a 2992bd68.
pub fn fn_2992bd68(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd7a a 2992bd7a.
pub fn fn_2992bd7a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd8c a 2992bd8c.
pub fn fn_2992bd8c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bd9e a 2992bd9e.
pub fn fn_2992bd9e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bdb0 a 2992bdb0.
pub fn fn_2992bdb0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bdc2 a 2992bdc2.
pub fn fn_2992bdc2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bdd4 a 2992bdd4.
pub fn fn_2992bdd4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bde6 a 2992bde6.
pub fn fn_2992bde6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bdf8 a 2992bdf8.
pub fn fn_2992bdf8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992be0a a 2992be0a.
pub fn fn_2992be0a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992be1c a 2992be1c.
pub fn fn_2992be1c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992be2e a 2992be2e.
pub fn fn_2992be2e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992be40 a 2992be40.
pub fn fn_2992be40(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992be52 a 2992be52.
pub fn fn_2992be52(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992be64 a 2992be64.
pub fn fn_2992be64(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992be76 a 2992be76.
pub fn fn_2992be76(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992be88 a 2992be88.
pub fn fn_2992be88(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992be9a a 2992be9a.
pub fn fn_2992be9a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992beac a 2992beac.
pub fn fn_2992beac(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bebe a 2992bebe.
pub fn fn_2992bebe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bed0 a 2992bed0.
pub fn fn_2992bed0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bee2 a 2992bee2.
pub fn fn_2992bee2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bef4 a 2992bef4.
pub fn fn_2992bef4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bf06 a 2992bf06.
pub fn fn_2992bf06(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bf18 a 2992bf18.
pub fn fn_2992bf18(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bf2a a 2992bf2a.
pub fn fn_2992bf2a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bf3c a 2992bf3c.
pub fn fn_2992bf3c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bf4e a 2992bf4e.
pub fn fn_2992bf4e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bf60 a 2992bf60.
pub fn fn_2992bf60(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bf72 a 2992bf72.
pub fn fn_2992bf72(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bf84 a 2992bf84.
pub fn fn_2992bf84(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bf8c a 2992bf8c.
pub fn fn_2992bf8c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bf94 a 2992bf94.
pub fn fn_2992bf94(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bfa6 a 2992bfa6.
pub fn fn_2992bfa6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bfb8 a 2992bfb8.
pub fn fn_2992bfb8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992bfca a 2992bfca.
pub fn fn_2992bfca(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bfdc a 2992bfdc.
pub fn fn_2992bfdc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992bfee a 2992bfee.
pub fn fn_2992bfee(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c000 a 2992c000.
pub fn fn_2992c000(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c012 a 2992c012.
pub fn fn_2992c012(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c024 a 2992c024.
pub fn fn_2992c024(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c038 a 2992c038.
pub fn fn_2992c038(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992c040, 4))?;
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

/// Raw P-Code di Unwind@2992c04c a 2992c04c.
pub fn fn_2992c04c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c05e a 2992c05e.
pub fn fn_2992c05e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c066 a 2992c066.
pub fn fn_2992c066(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c078 a 2992c078.
pub fn fn_2992c078(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c08a a 2992c08a.
pub fn fn_2992c08a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c09c a 2992c09c.
pub fn fn_2992c09c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c0ae a 2992c0ae.
pub fn fn_2992c0ae(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c0c0 a 2992c0c0.
pub fn fn_2992c0c0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c0d2 a 2992c0d2.
pub fn fn_2992c0d2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c0da a 2992c0da.
pub fn fn_2992c0da(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c0e2 a 2992c0e2.
pub fn fn_2992c0e2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c0ea a 2992c0ea.
pub fn fn_2992c0ea(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c0f2 a 2992c0f2.
pub fn fn_2992c0f2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c104 a 2992c104.
pub fn fn_2992c104(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c116 a 2992c116.
pub fn fn_2992c116(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c128 a 2992c128.
pub fn fn_2992c128(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c13a a 2992c13a.
pub fn fn_2992c13a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c14c a 2992c14c.
pub fn fn_2992c14c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c15e a 2992c15e.
pub fn fn_2992c15e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c170 a 2992c170.
pub fn fn_2992c170(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c182 a 2992c182.
pub fn fn_2992c182(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c194 a 2992c194.
pub fn fn_2992c194(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c1a6 a 2992c1a6.
pub fn fn_2992c1a6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c1b8 a 2992c1b8.
pub fn fn_2992c1b8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c1ca a 2992c1ca.
pub fn fn_2992c1ca(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c1dc a 2992c1dc.
pub fn fn_2992c1dc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c1ee a 2992c1ee.
pub fn fn_2992c1ee(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c1f6 a 2992c1f6.
pub fn fn_2992c1f6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c208 a 2992c208.
pub fn fn_2992c208(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c21a a 2992c21a.
pub fn fn_2992c21a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c22c a 2992c22c.
pub fn fn_2992c22c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c23e a 2992c23e.
pub fn fn_2992c23e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c250 a 2992c250.
pub fn fn_2992c250(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c262 a 2992c262.
pub fn fn_2992c262(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992c26a, 4))?;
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

/// Raw P-Code di Unwind@2992c276 a 2992c276.
pub fn fn_2992c276(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c288 a 2992c288.
pub fn fn_2992c288(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807f01, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c290 a 2992c290.
pub fn fn_2992c290(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c298 a 2992c298.
pub fn fn_2992c298(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c2aa a 2992c2aa.
pub fn fn_2992c2aa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffc0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807f01, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c2b2 a 2992c2b2.
pub fn fn_2992c2b2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c2c4 a 2992c2c4.
pub fn fn_2992c2c4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c2d6 a 2992c2d6.
pub fn fn_2992c2d6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c2e8 a 2992c2e8.
pub fn fn_2992c2e8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c2fa a 2992c2fa.
pub fn fn_2992c2fa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c30c a 2992c30c.
pub fn fn_2992c30c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c31e a 2992c31e.
pub fn fn_2992c31e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c330 a 2992c330.
pub fn fn_2992c330(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c342 a 2992c342.
pub fn fn_2992c342(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c354 a 2992c354.
pub fn fn_2992c354(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c35c a 2992c35c.
pub fn fn_2992c35c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c364 a 2992c364.
pub fn fn_2992c364(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c376 a 2992c376.
pub fn fn_2992c376(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c388 a 2992c388.
pub fn fn_2992c388(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c39a a 2992c39a.
pub fn fn_2992c39a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c3ac a 2992c3ac.
pub fn fn_2992c3ac(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c3be a 2992c3be.
pub fn fn_2992c3be(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c3d0 a 2992c3d0.
pub fn fn_2992c3d0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c3e2 a 2992c3e2.
pub fn fn_2992c3e2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c3f4 a 2992c3f4.
pub fn fn_2992c3f4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c406 a 2992c406.
pub fn fn_2992c406(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c40e a 2992c40e.
pub fn fn_2992c40e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c416 a 2992c416.
pub fn fn_2992c416(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c41e a 2992c41e.
pub fn fn_2992c41e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c430 a 2992c430.
pub fn fn_2992c430(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c442 a 2992c442.
pub fn fn_2992c442(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c44a a 2992c44a.
pub fn fn_2992c44a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29813942, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c452 a 2992c452.
pub fn fn_2992c452(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c45a a 2992c45a.
pub fn fn_2992c45a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c462 a 2992c462.
pub fn fn_2992c462(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29808590, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c46a a 2992c46a.
pub fn fn_2992c46a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298fc46c, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c472 a 2992c472.
pub fn fn_2992c472(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2980854e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c484 a 2992c484.
pub fn fn_2992c484(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c496 a 2992c496.
pub fn fn_2992c496(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c4a8 a 2992c4a8.
pub fn fn_2992c4a8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c4ba a 2992c4ba.
pub fn fn_2992c4ba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c4cc a 2992c4cc.
pub fn fn_2992c4cc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c4de a 2992c4de.
pub fn fn_2992c4de(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c4f0 a 2992c4f0.
pub fn fn_2992c4f0(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992c4f8, 4))?;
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

/// Raw P-Code di Unwind@2992c504 a 2992c504.
pub fn fn_2992c504(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c50c a 2992c50c.
pub fn fn_2992c50c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c51e a 2992c51e.
pub fn fn_2992c51e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c530 a 2992c530.
pub fn fn_2992c530(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c542 a 2992c542.
pub fn fn_2992c542(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c554 a 2992c554.
pub fn fn_2992c554(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c566 a 2992c566.
pub fn fn_2992c566(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c578 a 2992c578.
pub fn fn_2992c578(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c58a a 2992c58a.
pub fn fn_2992c58a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c59c a 2992c59c.
pub fn fn_2992c59c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c5ae a 2992c5ae.
pub fn fn_2992c5ae(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c5c0 a 2992c5c0.
pub fn fn_2992c5c0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c5d2 a 2992c5d2.
pub fn fn_2992c5d2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c5e4 a 2992c5e4.
pub fn fn_2992c5e4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c5f6 a 2992c5f6.
pub fn fn_2992c5f6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c608 a 2992c608.
pub fn fn_2992c608(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c61a a 2992c61a.
pub fn fn_2992c61a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c62c a 2992c62c.
pub fn fn_2992c62c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c63e a 2992c63e.
pub fn fn_2992c63e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c650 a 2992c650.
pub fn fn_2992c650(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c662 a 2992c662.
pub fn fn_2992c662(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c674 a 2992c674.
pub fn fn_2992c674(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c686 a 2992c686.
pub fn fn_2992c686(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c698 a 2992c698.
pub fn fn_2992c698(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c6aa a 2992c6aa.
pub fn fn_2992c6aa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c6bc a 2992c6bc.
pub fn fn_2992c6bc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c6ce a 2992c6ce.
pub fn fn_2992c6ce(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c6e0 a 2992c6e0.
pub fn fn_2992c6e0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c6f2 a 2992c6f2.
pub fn fn_2992c6f2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c704 a 2992c704.
pub fn fn_2992c704(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c716 a 2992c716.
pub fn fn_2992c716(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c728 a 2992c728.
pub fn fn_2992c728(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c73a a 2992c73a.
pub fn fn_2992c73a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c74c a 2992c74c.
pub fn fn_2992c74c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c75e a 2992c75e.
pub fn fn_2992c75e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c770 a 2992c770.
pub fn fn_2992c770(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c782 a 2992c782.
pub fn fn_2992c782(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c794 a 2992c794.
pub fn fn_2992c794(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c79c a 2992c79c.
pub fn fn_2992c79c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c7a4 a 2992c7a4.
pub fn fn_2992c7a4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c7b6 a 2992c7b6.
pub fn fn_2992c7b6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c7c8 a 2992c7c8.
pub fn fn_2992c7c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c7da a 2992c7da.
pub fn fn_2992c7da(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c7ec a 2992c7ec.
pub fn fn_2992c7ec(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c7fe a 2992c7fe.
pub fn fn_2992c7fe(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c810 a 2992c810.
pub fn fn_2992c810(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c822 a 2992c822.
pub fn fn_2992c822(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c834 a 2992c834.
pub fn fn_2992c834(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c848 a 2992c848.
pub fn fn_2992c848(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c864 a 2992c864.
pub fn fn_2992c864(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298134b1, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c86c a 2992c86c.
pub fn fn_2992c86c(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992c874, 4))?;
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

/// Raw P-Code di Unwind@2992c880 a 2992c880.
pub fn fn_2992c880(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c892 a 2992c892.
pub fn fn_2992c892(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c8a4 a 2992c8a4.
pub fn fn_2992c8a4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c8b6 a 2992c8b6.
pub fn fn_2992c8b6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c8c8 a 2992c8c8.
pub fn fn_2992c8c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c8da a 2992c8da.
pub fn fn_2992c8da(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c8ec a 2992c8ec.
pub fn fn_2992c8ec(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c8fe a 2992c8fe.
pub fn fn_2992c8fe(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c910 a 2992c910.
pub fn fn_2992c910(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c922 a 2992c922.
pub fn fn_2992c922(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c934 a 2992c934.
pub fn fn_2992c934(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c946 a 2992c946.
pub fn fn_2992c946(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c958 a 2992c958.
pub fn fn_2992c958(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c96a a 2992c96a.
pub fn fn_2992c96a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c97c a 2992c97c.
pub fn fn_2992c97c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c98e a 2992c98e.
pub fn fn_2992c98e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c9a0 a 2992c9a0.
pub fn fn_2992c9a0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c9a8 a 2992c9a8.
pub fn fn_2992c9a8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c9b0 a 2992c9b0.
pub fn fn_2992c9b0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x2990502e, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c9b8 a 2992c9b8.
pub fn fn_2992c9b8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c9c0 a 2992c9c0.
pub fn fn_2992c9c0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffb0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c9c8 a 2992c9c8.
pub fn fn_2992c9c8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffa0, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c9da a 2992c9da.
pub fn fn_2992c9da(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c9e2 a 2992c9e2.
pub fn fn_2992c9e2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992c9f4 a 2992c9f4.
pub fn fn_2992c9f4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992c9fc a 2992c9fc.
pub fn fn_2992c9fc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ca0e a 2992ca0e.
pub fn fn_2992ca0e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ca20 a 2992ca20.
pub fn fn_2992ca20(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ca32 a 2992ca32.
pub fn fn_2992ca32(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ca44 a 2992ca44.
pub fn fn_2992ca44(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ca56 a 2992ca56.
pub fn fn_2992ca56(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ca68 a 2992ca68.
pub fn fn_2992ca68(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992ca70, 4))?;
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

/// Raw P-Code di Unwind@2992ca7c a 2992ca7c.
pub fn fn_2992ca7c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ca8e a 2992ca8e.
pub fn fn_2992ca8e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992caa0 a 2992caa0.
pub fn fn_2992caa0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cab2 a 2992cab2.
pub fn fn_2992cab2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cac4 a 2992cac4.
pub fn fn_2992cac4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cad6 a 2992cad6.
pub fn fn_2992cad6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cae8 a 2992cae8.
pub fn fn_2992cae8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cafa a 2992cafa.
pub fn fn_2992cafa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cb0c a 2992cb0c.
pub fn fn_2992cb0c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cb1e a 2992cb1e.
pub fn fn_2992cb1e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cb26 a 2992cb26.
pub fn fn_2992cb26(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cb2e a 2992cb2e.
pub fn fn_2992cb2e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cb40 a 2992cb40.
pub fn fn_2992cb40(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cb52 a 2992cb52.
pub fn fn_2992cb52(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cb64 a 2992cb64.
pub fn fn_2992cb64(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cb76 a 2992cb76.
pub fn fn_2992cb76(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cb88 a 2992cb88.
pub fn fn_2992cb88(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cb9a a 2992cb9a.
pub fn fn_2992cb9a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cbac a 2992cbac.
pub fn fn_2992cbac(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cbbe a 2992cbbe.
pub fn fn_2992cbbe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cbd0 a 2992cbd0.
pub fn fn_2992cbd0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cbe2 a 2992cbe2.
pub fn fn_2992cbe2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cbf4 a 2992cbf4.
pub fn fn_2992cbf4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cc06 a 2992cc06.
pub fn fn_2992cc06(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cc18 a 2992cc18.
pub fn fn_2992cc18(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cc2a a 2992cc2a.
pub fn fn_2992cc2a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cc3c a 2992cc3c.
pub fn fn_2992cc3c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cc4e a 2992cc4e.
pub fn fn_2992cc4e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cc60 a 2992cc60.
pub fn fn_2992cc60(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cc72 a 2992cc72.
pub fn fn_2992cc72(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992cc7a, 4))?;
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

/// Raw P-Code di Unwind@2992cc86 a 2992cc86.
pub fn fn_2992cc86(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffd4, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x298134b1, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cc8e a 2992cc8e.
pub fn fn_2992cc8e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cc96 a 2992cc96.
pub fn fn_2992cc96(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cca8 a 2992cca8.
pub fn fn_2992cca8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ccba a 2992ccba.
pub fn fn_2992ccba(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cccc a 2992cccc.
pub fn fn_2992cccc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ccde a 2992ccde.
pub fn fn_2992ccde(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ccf0 a 2992ccf0.
pub fn fn_2992ccf0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cd02 a 2992cd02.
pub fn fn_2992cd02(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cd14 a 2992cd14.
pub fn fn_2992cd14(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cd26 a 2992cd26.
pub fn fn_2992cd26(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cd38 a 2992cd38.
pub fn fn_2992cd38(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cd4a a 2992cd4a.
pub fn fn_2992cd4a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cd5c a 2992cd5c.
pub fn fn_2992cd5c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cd6e a 2992cd6e.
pub fn fn_2992cd6e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cd80 a 2992cd80.
pub fn fn_2992cd80(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cd92 a 2992cd92.
pub fn fn_2992cd92(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cda4 a 2992cda4.
pub fn fn_2992cda4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cdb6 a 2992cdb6.
pub fn fn_2992cdb6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cdc8 a 2992cdc8.
pub fn fn_2992cdc8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cdda a 2992cdda.
pub fn fn_2992cdda(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cdec a 2992cdec.
pub fn fn_2992cdec(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cdfe a 2992cdfe.
pub fn fn_2992cdfe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ce10 a 2992ce10.
pub fn fn_2992ce10(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ce22 a 2992ce22.
pub fn fn_2992ce22(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ce34 a 2992ce34.
pub fn fn_2992ce34(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ce46 a 2992ce46.
pub fn fn_2992ce46(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ce58 a 2992ce58.
pub fn fn_2992ce58(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ce6a a 2992ce6a.
pub fn fn_2992ce6a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ce7c a 2992ce7c.
pub fn fn_2992ce7c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ce8e a 2992ce8e.
pub fn fn_2992ce8e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cea0 a 2992cea0.
pub fn fn_2992cea0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992ceb2 a 2992ceb2.
pub fn fn_2992ceb2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cec4 a 2992cec4.
pub fn fn_2992cec4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992ced6 a 2992ced6.
pub fn fn_2992ced6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cee8 a 2992cee8.
pub fn fn_2992cee8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cefa a 2992cefa.
pub fn fn_2992cefa(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cf0c a 2992cf0c.
pub fn fn_2992cf0c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cf1e a 2992cf1e.
pub fn fn_2992cf1e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cf26 a 2992cf26.
pub fn fn_2992cf26(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cf2e a 2992cf2e.
pub fn fn_2992cf2e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cf40 a 2992cf40.
pub fn fn_2992cf40(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cf52 a 2992cf52.
pub fn fn_2992cf52(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cf64 a 2992cf64.
pub fn fn_2992cf64(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cf76 a 2992cf76.
pub fn fn_2992cf76(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cf88 a 2992cf88.
pub fn fn_2992cf88(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cf9a a 2992cf9a.
pub fn fn_2992cf9a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cfac a 2992cfac.
pub fn fn_2992cfac(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cfbe a 2992cfbe.
pub fn fn_2992cfbe(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992cfd0 a 2992cfd0.
pub fn fn_2992cfd0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x29817eeb, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992cfe2 a 2992cfe2.
pub fn fn_2992cfe2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffe8, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992cfea, 4))?;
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

/// Raw P-Code di Unwind@2992cff6 a 2992cff6.
pub fn fn_2992cff6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d008 a 2992d008.
pub fn fn_2992d008(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d01a a 2992d01a.
pub fn fn_2992d01a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d02c a 2992d02c.
pub fn fn_2992d02c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d03e a 2992d03e.
pub fn fn_2992d03e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d050 a 2992d050.
pub fn fn_2992d050(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d062 a 2992d062.
pub fn fn_2992d062(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d074 a 2992d074.
pub fn fn_2992d074(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x29817eeb, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d07c a 2992d07c.
pub fn fn_2992d07c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.carry(vn(548, 0x200, 1), vn(548, 0x4, 4), vn(48, 0x5c, 4))?;
                st.scarry(vn(548, 0x20b, 1), vn(548, 0x4, 4), vn(48, 0x5c, 4))?;
                st.add(vn(548, 0x4, 4), vn(548, 0x4, 4), vn(48, 0x5c, 4))?;
                st.less_s(vn(548, 0x207, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.equal(vn(548, 0x206, 1), vn(548, 0x4, 4), vn(48, 0x0, 4))?;
                st.and(vn(291, 0x49800, 4), vn(548, 0x4, 4), vn(48, 0xff, 4))?;
                st.popcount(vn(291, 0x49900, 1), vn(291, 0x49800, 4))?;
                st.and(vn(291, 0x49a00, 1), vn(291, 0x49900, 1), vn(48, 0x1, 1))?;
                st.equal(vn(548, 0x202, 1), vn(291, 0x49a00, 1), vn(48, 0x0, 1))?;
                st.call_tail(vn(417, 0x29856cfb, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d091 a 2992d091.
pub fn fn_2992d091(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xfffffff0, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x17200, 4))?;
                st.call_tail(vn(417, 0x29817eeb, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d0a3 a 2992d0a3.
pub fn fn_2992d0a3(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xc, 4))?;
                st.load(vn(291, 0x17200, 4), vn(48, 0x1a1, 4), vn(291, 0x6600, 4))?;
                st.copy(vn(291, 0x41500, 4), vn(291, 0x17200, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(291, 0x41500, 4))?;
                st.sub(vn(548, 0x10, 4), vn(548, 0x10, 4), vn(48, 0x4, 4))?;
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992d0ab, 4))?;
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

/// Raw P-Code di Unwind@2992d0b7 a 2992d0b7.
pub fn fn_2992d0b7(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d0bf a 2992d0bf.
pub fn fn_2992d0bf(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d0c7 a 2992d0c7.
pub fn fn_2992d0c7(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d0d9 a 2992d0d9.
pub fn fn_2992d0d9(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffffdc, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29813942, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d0e1 a 2992d0e1.
pub fn fn_2992d0e1(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d0e9 a 2992d0e9.
pub fn fn_2992d0e9(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d0fb a 2992d0fb.
pub fn fn_2992d0fb(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d103 a 2992d103.
pub fn fn_2992d103(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d10b a 2992d10b.
pub fn fn_2992d10b(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d113 a 2992d113.
pub fn fn_2992d113(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff88, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d11b a 2992d11b.
pub fn fn_2992d11b(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d123 a 2992d123.
pub fn fn_2992d123(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6800, 4), vn(548, 0x14, 4), vn(48, 0xffffff78, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6800, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d12e a 2992d12e.
pub fn fn_2992d12e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d136 a 2992d136.
pub fn fn_2992d136(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0xffffff88, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29807e96, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d13e a 2992d13e.
pub fn fn_2992d13e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d150 a 2992d150.
pub fn fn_2992d150(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d162 a 2992d162.
pub fn fn_2992d162(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d174 a 2992d174.
pub fn fn_2992d174(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d186 a 2992d186.
pub fn fn_2992d186(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d198 a 2992d198.
pub fn fn_2992d198(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d1aa a 2992d1aa.
pub fn fn_2992d1aa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d1bc a 2992d1bc.
pub fn fn_2992d1bc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d1ce a 2992d1ce.
pub fn fn_2992d1ce(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d1e0 a 2992d1e0.
pub fn fn_2992d1e0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d1f2 a 2992d1f2.
pub fn fn_2992d1f2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d204 a 2992d204.
pub fn fn_2992d204(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d216 a 2992d216.
pub fn fn_2992d216(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d228 a 2992d228.
pub fn fn_2992d228(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d23a a 2992d23a.
pub fn fn_2992d23a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d24c a 2992d24c.
pub fn fn_2992d24c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d25e a 2992d25e.
pub fn fn_2992d25e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d270 a 2992d270.
pub fn fn_2992d270(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d282 a 2992d282.
pub fn fn_2992d282(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d294 a 2992d294.
pub fn fn_2992d294(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d2a6 a 2992d2a6.
pub fn fn_2992d2a6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d2b8 a 2992d2b8.
pub fn fn_2992d2b8(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992d2c0, 4))?;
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

/// Raw P-Code di Unwind@2992d2cc a 2992d2cc.
pub fn fn_2992d2cc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d2de a 2992d2de.
pub fn fn_2992d2de(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d2f0 a 2992d2f0.
pub fn fn_2992d2f0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d302 a 2992d302.
pub fn fn_2992d302(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d314 a 2992d314.
pub fn fn_2992d314(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d326 a 2992d326.
pub fn fn_2992d326(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d338 a 2992d338.
pub fn fn_2992d338(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d34a a 2992d34a.
pub fn fn_2992d34a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d35c a 2992d35c.
pub fn fn_2992d35c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d36e a 2992d36e.
pub fn fn_2992d36e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d380 a 2992d380.
pub fn fn_2992d380(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d392 a 2992d392.
pub fn fn_2992d392(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d3a4 a 2992d3a4.
pub fn fn_2992d3a4(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d3b6 a 2992d3b6.
pub fn fn_2992d3b6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d3c8 a 2992d3c8.
pub fn fn_2992d3c8(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d3da a 2992d3da.
pub fn fn_2992d3da(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d3ec a 2992d3ec.
pub fn fn_2992d3ec(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d3fe a 2992d3fe.
pub fn fn_2992d3fe(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d406 a 2992d406.
pub fn fn_2992d406(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d418 a 2992d418.
pub fn fn_2992d418(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d42a a 2992d42a.
pub fn fn_2992d42a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d43c a 2992d43c.
pub fn fn_2992d43c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d44e a 2992d44e.
pub fn fn_2992d44e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d460 a 2992d460.
pub fn fn_2992d460(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d472 a 2992d472.
pub fn fn_2992d472(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992d47a, 4))?;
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

/// Raw P-Code di Unwind@2992d486 a 2992d486.
pub fn fn_2992d486(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d498 a 2992d498.
pub fn fn_2992d498(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d4aa a 2992d4aa.
pub fn fn_2992d4aa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d4bc a 2992d4bc.
pub fn fn_2992d4bc(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d4ce a 2992d4ce.
pub fn fn_2992d4ce(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d4e0 a 2992d4e0.
pub fn fn_2992d4e0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d4f2 a 2992d4f2.
pub fn fn_2992d4f2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d504 a 2992d504.
pub fn fn_2992d504(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d516 a 2992d516.
pub fn fn_2992d516(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d528 a 2992d528.
pub fn fn_2992d528(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d530 a 2992d530.
pub fn fn_2992d530(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d538 a 2992d538.
pub fn fn_2992d538(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d54a a 2992d54a.
pub fn fn_2992d54a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d55c a 2992d55c.
pub fn fn_2992d55c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d56e a 2992d56e.
pub fn fn_2992d56e(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d580 a 2992d580.
pub fn fn_2992d580(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d592 a 2992d592.
pub fn fn_2992d592(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d5a4 a 2992d5a4.
pub fn fn_2992d5a4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d5b6 a 2992d5b6.
pub fn fn_2992d5b6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d5be a 2992d5be.
pub fn fn_2992d5be(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d5d0 a 2992d5d0.
pub fn fn_2992d5d0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d5e2 a 2992d5e2.
pub fn fn_2992d5e2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d5f4 a 2992d5f4.
pub fn fn_2992d5f4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d606 a 2992d606.
pub fn fn_2992d606(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d618 a 2992d618.
pub fn fn_2992d618(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d62a a 2992d62a.
pub fn fn_2992d62a(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d63c a 2992d63c.
pub fn fn_2992d63c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d64e a 2992d64e.
pub fn fn_2992d64e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d660 a 2992d660.
pub fn fn_2992d660(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d672 a 2992d672.
pub fn fn_2992d672(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d684 a 2992d684.
pub fn fn_2992d684(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d696 a 2992d696.
pub fn fn_2992d696(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d6a8 a 2992d6a8.
pub fn fn_2992d6a8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d6ba a 2992d6ba.
pub fn fn_2992d6ba(st: &mut State) -> Result<()> {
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
                st.store(vn(48, 0x1a1, 8), vn(548, 0x10, 4), vn(48, 0x2992d6c2, 4))?;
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

/// Raw P-Code di Unwind@2992d6ce a 2992d6ce.
pub fn fn_2992d6ce(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d6d6 a 2992d6d6.
pub fn fn_2992d6d6(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d6e8 a 2992d6e8.
pub fn fn_2992d6e8(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d6fa a 2992d6fa.
pub fn fn_2992d6fa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d70c a 2992d70c.
pub fn fn_2992d70c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d71e a 2992d71e.
pub fn fn_2992d71e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d730 a 2992d730.
pub fn fn_2992d730(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d742 a 2992d742.
pub fn fn_2992d742(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d754 a 2992d754.
pub fn fn_2992d754(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d766 a 2992d766.
pub fn fn_2992d766(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d778 a 2992d778.
pub fn fn_2992d778(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d78a a 2992d78a.
pub fn fn_2992d78a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d79c a 2992d79c.
pub fn fn_2992d79c(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d7ae a 2992d7ae.
pub fn fn_2992d7ae(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d7c0 a 2992d7c0.
pub fn fn_2992d7c0(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d7d2 a 2992d7d2.
pub fn fn_2992d7d2(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d7e4 a 2992d7e4.
pub fn fn_2992d7e4(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d7f6 a 2992d7f6.
pub fn fn_2992d7f6(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d808 a 2992d808.
pub fn fn_2992d808(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d81a a 2992d81a.
pub fn fn_2992d81a(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d82c a 2992d82c.
pub fn fn_2992d82c(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d83e a 2992d83e.
pub fn fn_2992d83e(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d850 a 2992d850.
pub fn fn_2992d850(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d862 a 2992d862.
pub fn fn_2992d862(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d874 a 2992d874.
pub fn fn_2992d874(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d886 a 2992d886.
pub fn fn_2992d886(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d898 a 2992d898.
pub fn fn_2992d898(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d8aa a 2992d8aa.
pub fn fn_2992d8aa(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d8bc a 2992d8bc.
pub fn fn_2992d8bc(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d8ce a 2992d8ce.
pub fn fn_2992d8ce(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d8e0 a 2992d8e0.
pub fn fn_2992d8e0(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d8f2 a 2992d8f2.
pub fn fn_2992d8f2(st: &mut State) -> Result<()> {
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

/// Raw P-Code di Unwind@2992d904 a 2992d904.
pub fn fn_2992d904(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d916 a 2992d916.
pub fn fn_2992d916(st: &mut State) -> Result<()> {
    let mut b: u32 = 0;
    loop {
        match b {
            0 => {
                st.add(vn(291, 0x6600, 4), vn(548, 0x14, 4), vn(48, 0x8, 4))?;
                st.copy(vn(548, 0x4, 4), vn(291, 0x6600, 4))?;
                st.call_tail(vn(417, 0x29924723, 4))?;
                return Ok(());
            }
            _ => return Err(PcodeError::BadBlock(b)),
        }
    }
}

/// Raw P-Code di Unwind@2992d928 a 2992d928.
pub fn fn_2992d928(st: &mut State) -> Result<()> {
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
    (0x2992b94cu64, fn_2992b94c),
    (0x2992b960u64, fn_2992b960),
    (0x2992b968u64, fn_2992b968),
    (0x2992b970u64, fn_2992b970),
    (0x2992b978u64, fn_2992b978),
    (0x2992b980u64, fn_2992b980),
    (0x2992b992u64, fn_2992b992),
    (0x2992b99au64, fn_2992b99a),
    (0x2992b9acu64, fn_2992b9ac),
    (0x2992b9b4u64, fn_2992b9b4),
    (0x2992b9c6u64, fn_2992b9c6),
    (0x2992b9d1u64, fn_2992b9d1),
    (0x2992b9d9u64, fn_2992b9d9),
    (0x2992b9e1u64, fn_2992b9e1),
    (0x2992b9ecu64, fn_2992b9ec),
    (0x2992b9f4u64, fn_2992b9f4),
    (0x2992b9fcu64, fn_2992b9fc),
    (0x2992ba04u64, fn_2992ba04),
    (0x2992ba0fu64, fn_2992ba0f),
    (0x2992ba17u64, fn_2992ba17),
    (0x2992ba1fu64, fn_2992ba1f),
    (0x2992ba27u64, fn_2992ba27),
    (0x2992ba32u64, fn_2992ba32),
    (0x2992ba3du64, fn_2992ba3d),
    (0x2992ba45u64, fn_2992ba45),
    (0x2992ba4du64, fn_2992ba4d),
    (0x2992ba58u64, fn_2992ba58),
    (0x2992ba60u64, fn_2992ba60),
    (0x2992ba68u64, fn_2992ba68),
    (0x2992ba70u64, fn_2992ba70),
    (0x2992ba78u64, fn_2992ba78),
    (0x2992ba8au64, fn_2992ba8a),
    (0x2992ba9cu64, fn_2992ba9c),
    (0x2992baaeu64, fn_2992baae),
    (0x2992bac0u64, fn_2992bac0),
    (0x2992bad2u64, fn_2992bad2),
    (0x2992bae4u64, fn_2992bae4),
    (0x2992baf6u64, fn_2992baf6),
    (0x2992bb08u64, fn_2992bb08),
    (0x2992bb1au64, fn_2992bb1a),
    (0x2992bb22u64, fn_2992bb22),
    (0x2992bb2au64, fn_2992bb2a),
    (0x2992bb3cu64, fn_2992bb3c),
    (0x2992bb4eu64, fn_2992bb4e),
    (0x2992bb60u64, fn_2992bb60),
    (0x2992bb72u64, fn_2992bb72),
    (0x2992bb84u64, fn_2992bb84),
    (0x2992bb96u64, fn_2992bb96),
    (0x2992bba8u64, fn_2992bba8),
    (0x2992bbbau64, fn_2992bbba),
    (0x2992bbccu64, fn_2992bbcc),
    (0x2992bbdeu64, fn_2992bbde),
    (0x2992bbf0u64, fn_2992bbf0),
    (0x2992bbf8u64, fn_2992bbf8),
    (0x2992bc00u64, fn_2992bc00),
    (0x2992bc08u64, fn_2992bc08),
    (0x2992bc1au64, fn_2992bc1a),
    (0x2992bc2cu64, fn_2992bc2c),
    (0x2992bc3eu64, fn_2992bc3e),
    (0x2992bc50u64, fn_2992bc50),
    (0x2992bc62u64, fn_2992bc62),
    (0x2992bc74u64, fn_2992bc74),
    (0x2992bc86u64, fn_2992bc86),
    (0x2992bc98u64, fn_2992bc98),
    (0x2992bcaau64, fn_2992bcaa),
    (0x2992bcbcu64, fn_2992bcbc),
    (0x2992bcd0u64, fn_2992bcd0),
    (0x2992bcd8u64, fn_2992bcd8),
    (0x2992bceau64, fn_2992bcea),
    (0x2992bcfcu64, fn_2992bcfc),
    (0x2992bd0eu64, fn_2992bd0e),
    (0x2992bd20u64, fn_2992bd20),
    (0x2992bd32u64, fn_2992bd32),
    (0x2992bd44u64, fn_2992bd44),
    (0x2992bd56u64, fn_2992bd56),
    (0x2992bd68u64, fn_2992bd68),
    (0x2992bd7au64, fn_2992bd7a),
    (0x2992bd8cu64, fn_2992bd8c),
    (0x2992bd9eu64, fn_2992bd9e),
    (0x2992bdb0u64, fn_2992bdb0),
    (0x2992bdc2u64, fn_2992bdc2),
    (0x2992bdd4u64, fn_2992bdd4),
    (0x2992bde6u64, fn_2992bde6),
    (0x2992bdf8u64, fn_2992bdf8),
    (0x2992be0au64, fn_2992be0a),
    (0x2992be1cu64, fn_2992be1c),
    (0x2992be2eu64, fn_2992be2e),
    (0x2992be40u64, fn_2992be40),
    (0x2992be52u64, fn_2992be52),
    (0x2992be64u64, fn_2992be64),
    (0x2992be76u64, fn_2992be76),
    (0x2992be88u64, fn_2992be88),
    (0x2992be9au64, fn_2992be9a),
    (0x2992beacu64, fn_2992beac),
    (0x2992bebeu64, fn_2992bebe),
    (0x2992bed0u64, fn_2992bed0),
    (0x2992bee2u64, fn_2992bee2),
    (0x2992bef4u64, fn_2992bef4),
    (0x2992bf06u64, fn_2992bf06),
    (0x2992bf18u64, fn_2992bf18),
    (0x2992bf2au64, fn_2992bf2a),
    (0x2992bf3cu64, fn_2992bf3c),
    (0x2992bf4eu64, fn_2992bf4e),
    (0x2992bf60u64, fn_2992bf60),
    (0x2992bf72u64, fn_2992bf72),
    (0x2992bf84u64, fn_2992bf84),
    (0x2992bf8cu64, fn_2992bf8c),
    (0x2992bf94u64, fn_2992bf94),
    (0x2992bfa6u64, fn_2992bfa6),
    (0x2992bfb8u64, fn_2992bfb8),
    (0x2992bfcau64, fn_2992bfca),
    (0x2992bfdcu64, fn_2992bfdc),
    (0x2992bfeeu64, fn_2992bfee),
    (0x2992c000u64, fn_2992c000),
    (0x2992c012u64, fn_2992c012),
    (0x2992c024u64, fn_2992c024),
    (0x2992c038u64, fn_2992c038),
    (0x2992c04cu64, fn_2992c04c),
    (0x2992c05eu64, fn_2992c05e),
    (0x2992c066u64, fn_2992c066),
    (0x2992c078u64, fn_2992c078),
    (0x2992c08au64, fn_2992c08a),
    (0x2992c09cu64, fn_2992c09c),
    (0x2992c0aeu64, fn_2992c0ae),
    (0x2992c0c0u64, fn_2992c0c0),
    (0x2992c0d2u64, fn_2992c0d2),
    (0x2992c0dau64, fn_2992c0da),
    (0x2992c0e2u64, fn_2992c0e2),
    (0x2992c0eau64, fn_2992c0ea),
    (0x2992c0f2u64, fn_2992c0f2),
    (0x2992c104u64, fn_2992c104),
    (0x2992c116u64, fn_2992c116),
    (0x2992c128u64, fn_2992c128),
    (0x2992c13au64, fn_2992c13a),
    (0x2992c14cu64, fn_2992c14c),
    (0x2992c15eu64, fn_2992c15e),
    (0x2992c170u64, fn_2992c170),
    (0x2992c182u64, fn_2992c182),
    (0x2992c194u64, fn_2992c194),
    (0x2992c1a6u64, fn_2992c1a6),
    (0x2992c1b8u64, fn_2992c1b8),
    (0x2992c1cau64, fn_2992c1ca),
    (0x2992c1dcu64, fn_2992c1dc),
    (0x2992c1eeu64, fn_2992c1ee),
    (0x2992c1f6u64, fn_2992c1f6),
    (0x2992c208u64, fn_2992c208),
    (0x2992c21au64, fn_2992c21a),
    (0x2992c22cu64, fn_2992c22c),
    (0x2992c23eu64, fn_2992c23e),
    (0x2992c250u64, fn_2992c250),
    (0x2992c262u64, fn_2992c262),
    (0x2992c276u64, fn_2992c276),
    (0x2992c288u64, fn_2992c288),
    (0x2992c290u64, fn_2992c290),
    (0x2992c298u64, fn_2992c298),
    (0x2992c2aau64, fn_2992c2aa),
    (0x2992c2b2u64, fn_2992c2b2),
    (0x2992c2c4u64, fn_2992c2c4),
    (0x2992c2d6u64, fn_2992c2d6),
    (0x2992c2e8u64, fn_2992c2e8),
    (0x2992c2fau64, fn_2992c2fa),
    (0x2992c30cu64, fn_2992c30c),
    (0x2992c31eu64, fn_2992c31e),
    (0x2992c330u64, fn_2992c330),
    (0x2992c342u64, fn_2992c342),
    (0x2992c354u64, fn_2992c354),
    (0x2992c35cu64, fn_2992c35c),
    (0x2992c364u64, fn_2992c364),
    (0x2992c376u64, fn_2992c376),
    (0x2992c388u64, fn_2992c388),
    (0x2992c39au64, fn_2992c39a),
    (0x2992c3acu64, fn_2992c3ac),
    (0x2992c3beu64, fn_2992c3be),
    (0x2992c3d0u64, fn_2992c3d0),
    (0x2992c3e2u64, fn_2992c3e2),
    (0x2992c3f4u64, fn_2992c3f4),
    (0x2992c406u64, fn_2992c406),
    (0x2992c40eu64, fn_2992c40e),
    (0x2992c416u64, fn_2992c416),
    (0x2992c41eu64, fn_2992c41e),
    (0x2992c430u64, fn_2992c430),
    (0x2992c442u64, fn_2992c442),
    (0x2992c44au64, fn_2992c44a),
    (0x2992c452u64, fn_2992c452),
    (0x2992c45au64, fn_2992c45a),
    (0x2992c462u64, fn_2992c462),
    (0x2992c46au64, fn_2992c46a),
    (0x2992c472u64, fn_2992c472),
    (0x2992c484u64, fn_2992c484),
    (0x2992c496u64, fn_2992c496),
    (0x2992c4a8u64, fn_2992c4a8),
    (0x2992c4bau64, fn_2992c4ba),
    (0x2992c4ccu64, fn_2992c4cc),
    (0x2992c4deu64, fn_2992c4de),
    (0x2992c4f0u64, fn_2992c4f0),
    (0x2992c504u64, fn_2992c504),
    (0x2992c50cu64, fn_2992c50c),
    (0x2992c51eu64, fn_2992c51e),
    (0x2992c530u64, fn_2992c530),
    (0x2992c542u64, fn_2992c542),
    (0x2992c554u64, fn_2992c554),
    (0x2992c566u64, fn_2992c566),
    (0x2992c578u64, fn_2992c578),
    (0x2992c58au64, fn_2992c58a),
    (0x2992c59cu64, fn_2992c59c),
    (0x2992c5aeu64, fn_2992c5ae),
    (0x2992c5c0u64, fn_2992c5c0),
    (0x2992c5d2u64, fn_2992c5d2),
    (0x2992c5e4u64, fn_2992c5e4),
    (0x2992c5f6u64, fn_2992c5f6),
    (0x2992c608u64, fn_2992c608),
    (0x2992c61au64, fn_2992c61a),
    (0x2992c62cu64, fn_2992c62c),
    (0x2992c63eu64, fn_2992c63e),
    (0x2992c650u64, fn_2992c650),
    (0x2992c662u64, fn_2992c662),
    (0x2992c674u64, fn_2992c674),
    (0x2992c686u64, fn_2992c686),
    (0x2992c698u64, fn_2992c698),
    (0x2992c6aau64, fn_2992c6aa),
    (0x2992c6bcu64, fn_2992c6bc),
    (0x2992c6ceu64, fn_2992c6ce),
    (0x2992c6e0u64, fn_2992c6e0),
    (0x2992c6f2u64, fn_2992c6f2),
    (0x2992c704u64, fn_2992c704),
    (0x2992c716u64, fn_2992c716),
    (0x2992c728u64, fn_2992c728),
    (0x2992c73au64, fn_2992c73a),
    (0x2992c74cu64, fn_2992c74c),
    (0x2992c75eu64, fn_2992c75e),
    (0x2992c770u64, fn_2992c770),
    (0x2992c782u64, fn_2992c782),
    (0x2992c794u64, fn_2992c794),
    (0x2992c79cu64, fn_2992c79c),
    (0x2992c7a4u64, fn_2992c7a4),
    (0x2992c7b6u64, fn_2992c7b6),
    (0x2992c7c8u64, fn_2992c7c8),
    (0x2992c7dau64, fn_2992c7da),
    (0x2992c7ecu64, fn_2992c7ec),
    (0x2992c7feu64, fn_2992c7fe),
    (0x2992c810u64, fn_2992c810),
    (0x2992c822u64, fn_2992c822),
    (0x2992c834u64, fn_2992c834),
    (0x2992c848u64, fn_2992c848),
    (0x2992c864u64, fn_2992c864),
    (0x2992c86cu64, fn_2992c86c),
    (0x2992c880u64, fn_2992c880),
    (0x2992c892u64, fn_2992c892),
    (0x2992c8a4u64, fn_2992c8a4),
    (0x2992c8b6u64, fn_2992c8b6),
    (0x2992c8c8u64, fn_2992c8c8),
    (0x2992c8dau64, fn_2992c8da),
    (0x2992c8ecu64, fn_2992c8ec),
    (0x2992c8feu64, fn_2992c8fe),
    (0x2992c910u64, fn_2992c910),
    (0x2992c922u64, fn_2992c922),
    (0x2992c934u64, fn_2992c934),
    (0x2992c946u64, fn_2992c946),
    (0x2992c958u64, fn_2992c958),
    (0x2992c96au64, fn_2992c96a),
    (0x2992c97cu64, fn_2992c97c),
    (0x2992c98eu64, fn_2992c98e),
    (0x2992c9a0u64, fn_2992c9a0),
    (0x2992c9a8u64, fn_2992c9a8),
    (0x2992c9b0u64, fn_2992c9b0),
    (0x2992c9b8u64, fn_2992c9b8),
    (0x2992c9c0u64, fn_2992c9c0),
    (0x2992c9c8u64, fn_2992c9c8),
    (0x2992c9dau64, fn_2992c9da),
    (0x2992c9e2u64, fn_2992c9e2),
    (0x2992c9f4u64, fn_2992c9f4),
    (0x2992c9fcu64, fn_2992c9fc),
    (0x2992ca0eu64, fn_2992ca0e),
    (0x2992ca20u64, fn_2992ca20),
    (0x2992ca32u64, fn_2992ca32),
    (0x2992ca44u64, fn_2992ca44),
    (0x2992ca56u64, fn_2992ca56),
    (0x2992ca68u64, fn_2992ca68),
    (0x2992ca7cu64, fn_2992ca7c),
    (0x2992ca8eu64, fn_2992ca8e),
    (0x2992caa0u64, fn_2992caa0),
    (0x2992cab2u64, fn_2992cab2),
    (0x2992cac4u64, fn_2992cac4),
    (0x2992cad6u64, fn_2992cad6),
    (0x2992cae8u64, fn_2992cae8),
    (0x2992cafau64, fn_2992cafa),
    (0x2992cb0cu64, fn_2992cb0c),
    (0x2992cb1eu64, fn_2992cb1e),
    (0x2992cb26u64, fn_2992cb26),
    (0x2992cb2eu64, fn_2992cb2e),
    (0x2992cb40u64, fn_2992cb40),
    (0x2992cb52u64, fn_2992cb52),
    (0x2992cb64u64, fn_2992cb64),
    (0x2992cb76u64, fn_2992cb76),
    (0x2992cb88u64, fn_2992cb88),
    (0x2992cb9au64, fn_2992cb9a),
    (0x2992cbacu64, fn_2992cbac),
    (0x2992cbbeu64, fn_2992cbbe),
    (0x2992cbd0u64, fn_2992cbd0),
    (0x2992cbe2u64, fn_2992cbe2),
    (0x2992cbf4u64, fn_2992cbf4),
    (0x2992cc06u64, fn_2992cc06),
    (0x2992cc18u64, fn_2992cc18),
    (0x2992cc2au64, fn_2992cc2a),
    (0x2992cc3cu64, fn_2992cc3c),
    (0x2992cc4eu64, fn_2992cc4e),
    (0x2992cc60u64, fn_2992cc60),
    (0x2992cc72u64, fn_2992cc72),
    (0x2992cc86u64, fn_2992cc86),
    (0x2992cc8eu64, fn_2992cc8e),
    (0x2992cc96u64, fn_2992cc96),
    (0x2992cca8u64, fn_2992cca8),
    (0x2992ccbau64, fn_2992ccba),
    (0x2992ccccu64, fn_2992cccc),
    (0x2992ccdeu64, fn_2992ccde),
    (0x2992ccf0u64, fn_2992ccf0),
    (0x2992cd02u64, fn_2992cd02),
    (0x2992cd14u64, fn_2992cd14),
    (0x2992cd26u64, fn_2992cd26),
    (0x2992cd38u64, fn_2992cd38),
    (0x2992cd4au64, fn_2992cd4a),
    (0x2992cd5cu64, fn_2992cd5c),
    (0x2992cd6eu64, fn_2992cd6e),
    (0x2992cd80u64, fn_2992cd80),
    (0x2992cd92u64, fn_2992cd92),
    (0x2992cda4u64, fn_2992cda4),
    (0x2992cdb6u64, fn_2992cdb6),
    (0x2992cdc8u64, fn_2992cdc8),
    (0x2992cddau64, fn_2992cdda),
    (0x2992cdecu64, fn_2992cdec),
    (0x2992cdfeu64, fn_2992cdfe),
    (0x2992ce10u64, fn_2992ce10),
    (0x2992ce22u64, fn_2992ce22),
    (0x2992ce34u64, fn_2992ce34),
    (0x2992ce46u64, fn_2992ce46),
    (0x2992ce58u64, fn_2992ce58),
    (0x2992ce6au64, fn_2992ce6a),
    (0x2992ce7cu64, fn_2992ce7c),
    (0x2992ce8eu64, fn_2992ce8e),
    (0x2992cea0u64, fn_2992cea0),
    (0x2992ceb2u64, fn_2992ceb2),
    (0x2992cec4u64, fn_2992cec4),
    (0x2992ced6u64, fn_2992ced6),
    (0x2992cee8u64, fn_2992cee8),
    (0x2992cefau64, fn_2992cefa),
    (0x2992cf0cu64, fn_2992cf0c),
    (0x2992cf1eu64, fn_2992cf1e),
    (0x2992cf26u64, fn_2992cf26),
    (0x2992cf2eu64, fn_2992cf2e),
    (0x2992cf40u64, fn_2992cf40),
    (0x2992cf52u64, fn_2992cf52),
    (0x2992cf64u64, fn_2992cf64),
    (0x2992cf76u64, fn_2992cf76),
    (0x2992cf88u64, fn_2992cf88),
    (0x2992cf9au64, fn_2992cf9a),
    (0x2992cfacu64, fn_2992cfac),
    (0x2992cfbeu64, fn_2992cfbe),
    (0x2992cfd0u64, fn_2992cfd0),
    (0x2992cfe2u64, fn_2992cfe2),
    (0x2992cff6u64, fn_2992cff6),
    (0x2992d008u64, fn_2992d008),
    (0x2992d01au64, fn_2992d01a),
    (0x2992d02cu64, fn_2992d02c),
    (0x2992d03eu64, fn_2992d03e),
    (0x2992d050u64, fn_2992d050),
    (0x2992d062u64, fn_2992d062),
    (0x2992d074u64, fn_2992d074),
    (0x2992d07cu64, fn_2992d07c),
    (0x2992d091u64, fn_2992d091),
    (0x2992d0a3u64, fn_2992d0a3),
    (0x2992d0b7u64, fn_2992d0b7),
    (0x2992d0bfu64, fn_2992d0bf),
    (0x2992d0c7u64, fn_2992d0c7),
    (0x2992d0d9u64, fn_2992d0d9),
    (0x2992d0e1u64, fn_2992d0e1),
    (0x2992d0e9u64, fn_2992d0e9),
    (0x2992d0fbu64, fn_2992d0fb),
    (0x2992d103u64, fn_2992d103),
    (0x2992d10bu64, fn_2992d10b),
    (0x2992d113u64, fn_2992d113),
    (0x2992d11bu64, fn_2992d11b),
    (0x2992d123u64, fn_2992d123),
    (0x2992d12eu64, fn_2992d12e),
    (0x2992d136u64, fn_2992d136),
    (0x2992d13eu64, fn_2992d13e),
    (0x2992d150u64, fn_2992d150),
    (0x2992d162u64, fn_2992d162),
    (0x2992d174u64, fn_2992d174),
    (0x2992d186u64, fn_2992d186),
    (0x2992d198u64, fn_2992d198),
    (0x2992d1aau64, fn_2992d1aa),
    (0x2992d1bcu64, fn_2992d1bc),
    (0x2992d1ceu64, fn_2992d1ce),
    (0x2992d1e0u64, fn_2992d1e0),
    (0x2992d1f2u64, fn_2992d1f2),
    (0x2992d204u64, fn_2992d204),
    (0x2992d216u64, fn_2992d216),
    (0x2992d228u64, fn_2992d228),
    (0x2992d23au64, fn_2992d23a),
    (0x2992d24cu64, fn_2992d24c),
    (0x2992d25eu64, fn_2992d25e),
    (0x2992d270u64, fn_2992d270),
    (0x2992d282u64, fn_2992d282),
    (0x2992d294u64, fn_2992d294),
    (0x2992d2a6u64, fn_2992d2a6),
    (0x2992d2b8u64, fn_2992d2b8),
    (0x2992d2ccu64, fn_2992d2cc),
    (0x2992d2deu64, fn_2992d2de),
    (0x2992d2f0u64, fn_2992d2f0),
    (0x2992d302u64, fn_2992d302),
    (0x2992d314u64, fn_2992d314),
    (0x2992d326u64, fn_2992d326),
    (0x2992d338u64, fn_2992d338),
    (0x2992d34au64, fn_2992d34a),
    (0x2992d35cu64, fn_2992d35c),
    (0x2992d36eu64, fn_2992d36e),
    (0x2992d380u64, fn_2992d380),
    (0x2992d392u64, fn_2992d392),
    (0x2992d3a4u64, fn_2992d3a4),
    (0x2992d3b6u64, fn_2992d3b6),
    (0x2992d3c8u64, fn_2992d3c8),
    (0x2992d3dau64, fn_2992d3da),
    (0x2992d3ecu64, fn_2992d3ec),
    (0x2992d3feu64, fn_2992d3fe),
    (0x2992d406u64, fn_2992d406),
    (0x2992d418u64, fn_2992d418),
    (0x2992d42au64, fn_2992d42a),
    (0x2992d43cu64, fn_2992d43c),
    (0x2992d44eu64, fn_2992d44e),
    (0x2992d460u64, fn_2992d460),
    (0x2992d472u64, fn_2992d472),
    (0x2992d486u64, fn_2992d486),
    (0x2992d498u64, fn_2992d498),
    (0x2992d4aau64, fn_2992d4aa),
    (0x2992d4bcu64, fn_2992d4bc),
    (0x2992d4ceu64, fn_2992d4ce),
    (0x2992d4e0u64, fn_2992d4e0),
    (0x2992d4f2u64, fn_2992d4f2),
    (0x2992d504u64, fn_2992d504),
    (0x2992d516u64, fn_2992d516),
    (0x2992d528u64, fn_2992d528),
    (0x2992d530u64, fn_2992d530),
    (0x2992d538u64, fn_2992d538),
    (0x2992d54au64, fn_2992d54a),
    (0x2992d55cu64, fn_2992d55c),
    (0x2992d56eu64, fn_2992d56e),
    (0x2992d580u64, fn_2992d580),
    (0x2992d592u64, fn_2992d592),
    (0x2992d5a4u64, fn_2992d5a4),
    (0x2992d5b6u64, fn_2992d5b6),
    (0x2992d5beu64, fn_2992d5be),
    (0x2992d5d0u64, fn_2992d5d0),
    (0x2992d5e2u64, fn_2992d5e2),
    (0x2992d5f4u64, fn_2992d5f4),
    (0x2992d606u64, fn_2992d606),
    (0x2992d618u64, fn_2992d618),
    (0x2992d62au64, fn_2992d62a),
    (0x2992d63cu64, fn_2992d63c),
    (0x2992d64eu64, fn_2992d64e),
    (0x2992d660u64, fn_2992d660),
    (0x2992d672u64, fn_2992d672),
    (0x2992d684u64, fn_2992d684),
    (0x2992d696u64, fn_2992d696),
    (0x2992d6a8u64, fn_2992d6a8),
    (0x2992d6bau64, fn_2992d6ba),
    (0x2992d6ceu64, fn_2992d6ce),
    (0x2992d6d6u64, fn_2992d6d6),
    (0x2992d6e8u64, fn_2992d6e8),
    (0x2992d6fau64, fn_2992d6fa),
    (0x2992d70cu64, fn_2992d70c),
    (0x2992d71eu64, fn_2992d71e),
    (0x2992d730u64, fn_2992d730),
    (0x2992d742u64, fn_2992d742),
    (0x2992d754u64, fn_2992d754),
    (0x2992d766u64, fn_2992d766),
    (0x2992d778u64, fn_2992d778),
    (0x2992d78au64, fn_2992d78a),
    (0x2992d79cu64, fn_2992d79c),
    (0x2992d7aeu64, fn_2992d7ae),
    (0x2992d7c0u64, fn_2992d7c0),
    (0x2992d7d2u64, fn_2992d7d2),
    (0x2992d7e4u64, fn_2992d7e4),
    (0x2992d7f6u64, fn_2992d7f6),
    (0x2992d808u64, fn_2992d808),
    (0x2992d81au64, fn_2992d81a),
    (0x2992d82cu64, fn_2992d82c),
    (0x2992d83eu64, fn_2992d83e),
    (0x2992d850u64, fn_2992d850),
    (0x2992d862u64, fn_2992d862),
    (0x2992d874u64, fn_2992d874),
    (0x2992d886u64, fn_2992d886),
    (0x2992d898u64, fn_2992d898),
    (0x2992d8aau64, fn_2992d8aa),
    (0x2992d8bcu64, fn_2992d8bc),
    (0x2992d8ceu64, fn_2992d8ce),
    (0x2992d8e0u64, fn_2992d8e0),
    (0x2992d8f2u64, fn_2992d8f2),
    (0x2992d904u64, fn_2992d904),
    (0x2992d916u64, fn_2992d916),
    (0x2992d928u64, fn_2992d928),
];

pub fn lookup(entry: u64) -> Option<fn(&mut State) -> Result<()>> {
    FUNCTIONS.binary_search_by_key(&entry, |x| x.0)
        .ok()
        .map(|i| FUNCTIONS[i].1)
}