//! Traduzioni 1:1 da `ocvt.dll` (conversione dati Jet/OFD), lotto 1B-10.
//!
//! Lotto: 30 funzioni `compila`, tutte leaf: nessuna chiamata, nessuna tabella
//! dati, nessuna vtable, nessuna jumptable e nessuna dereferenziazione di basi
//! assolute. Gli offset sono quelli del decompilato.
//!
//! Il residuo pulito di `mnyutil` dopo il lotto 1B-9 e' composto quasi solo da
//! shell UI/MFC, message map e funzioni che dereferenziano puntatori assoluti;
//! non basta per un lotto di dati coeso. Il successivo modulo di conversione
//! dati con almeno 30 corpi puliti e' `ocvt`, usato qui.
//!
//! Strutture prerequisito ricostruite dagli offset osservati:
//!
//! - `CJetProperty`: `Iprop` a `+4` (enum 32 bit), `Pvar` a `+8` (handle `u32`
//!   al `COfdVariant` originale), `Clear` azzera `+8` e porta `+4` a 1000.
//! - `CJetTable`: `Pju` a `+4`, `Pjcli`/`Jcli` a `+8`, `Pjdb`/`Jdb` a `+0xc`,
//!   `Pjtdef`/`Jtdef` a `+0x10`, `PjrsData`/`JrsData` a `+0x14`; tutti handle
//!   `u32`. `Ecvtt`/`Chet` restituiscono 0.
//! - `CJetReference`: `Pjrdef` a `+4` (handle `u32`), `Clear` azzera `+4`,
//!   `Ecvtt` restituisce 2, `Chet` 0.
//! - `CJetCvt`: indici `IceCur`/`ItblCur` a `+0x18`, `IcolCur` a `+0x1c`,
//!   `IrowCur` a `+0x20`, `IidxCur` a `+0x24`.
//! - `CEntityCvt`: `Clear` restituisce 0, `Ecvtt`/`Chet` restituiscono `-1`.
//! - `CIsamCvt`: `EntityCur` restituisce l'handle a `+4`, `operator=` copia
//!   `+4`.
//!
//! I puntatori memorizzati nei campi da 4 byte sono handle `u32`; i puntatori
//! passati come parametri restano `*mut u8`. Restano fuori `CJetTable::Ecst`
//! (dereferenzia `*(int *)(this + 0x10)`), le funzioni con chiamate/globali,
//! le virtuali con vtable e le `Clear` che chiamano distruttori.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

// ---------------------------------------------------------------------------
// CJetProperty.
// ---------------------------------------------------------------------------

/// `ocvt:0252102d` — `CJetProperty::Iprop`: enum a `+4`.
pub unsafe fn fn_0252102d(this: *const u8) -> i32 {
    rd32(this, 4) as i32
}

/// `ocvt:02521031` — `CJetProperty::Pvar`: handle a `+8`.
pub unsafe fn fn_02521031(this: *const u8) -> u32 {
    rd32(this, 8)
}

/// `ocvt:02521035` — `CJetProperty::Clear`: azzera `+8`, porta `+4` a 1000,
/// restituisce 0.
pub unsafe fn fn_02521035(this: *mut u8) -> i32 {
    wr32(this, 8, 0);
    wr32(this, 4, 1000);
    0
}

/// `ocvt:02521043` — `CJetProperty::Ecvtt`: costante 1.
pub unsafe fn fn_02521043(_this: *const u8) -> i32 {
    1
}

/// `ocvt:02521047` — `CJetProperty::Chet`: costante 0.
pub unsafe fn fn_02521047(_this: *const u8) -> i32 {
    0
}

// ---------------------------------------------------------------------------
// CJetTable.
// ---------------------------------------------------------------------------

/// `ocvt:0252114f` — `CJetTable::Ecvtt`: costante 0.
pub unsafe fn fn_0252114f(_this: *const u8) -> i32 {
    0
}

/// `ocvt:02521152` — `CJetTable::Chet`: costante 0.
pub unsafe fn fn_02521152(_this: *const u8) -> i32 {
    0
}

/// `ocvt:0252115c` — `CJetTable::Jtdef`: handle a `+0x10`.
pub unsafe fn fn_0252115c(this: *const u8) -> u32 {
    rd32(this, 0x10)
}

/// `ocvt:02521160` — `CJetTable::Pjtdef`: handle a `+0x10`.
pub unsafe fn fn_02521160(this: *const u8) -> u32 {
    rd32(this, 0x10)
}

/// `ocvt:02521164` — `CJetTable::Pju`: handle a `+4`.
pub unsafe fn fn_02521164(this: *const u8) -> u32 {
    rd32(this, 4)
}

/// `ocvt:02521168` — `CJetTable::Pjcli`: handle a `+8`.
pub unsafe fn fn_02521168(this: *const u8) -> u32 {
    rd32(this, 8)
}

/// `ocvt:0252116c` — `CJetTable::Jcli`: handle a `+8`.
pub unsafe fn fn_0252116c(this: *const u8) -> u32 {
    rd32(this, 8)
}

/// `ocvt:02521170` — `CJetTable::Pjdb`: handle a `+0xc`.
pub unsafe fn fn_02521170(this: *const u8) -> u32 {
    rd32(this, 0xc)
}

/// `ocvt:02521174` — `CJetTable::Jdb`: handle a `+0xc`.
pub unsafe fn fn_02521174(this: *const u8) -> u32 {
    rd32(this, 0xc)
}

/// `ocvt:02521178` — `CJetTable::PjrsData`: handle a `+0x14`.
pub unsafe fn fn_02521178(this: *const u8) -> u32 {
    rd32(this, 0x14)
}

/// `ocvt:0252117c` — `CJetTable::JrsData`: handle a `+0x14`.
pub unsafe fn fn_0252117c(this: *const u8) -> u32 {
    rd32(this, 0x14)
}

// ---------------------------------------------------------------------------
// CJetReference.
// ---------------------------------------------------------------------------

/// `ocvt:02521239` — `CJetReference::Clear`: azzera `+4`, restituisce 0.
pub unsafe fn fn_02521239(this: *mut u8) -> i32 {
    wr32(this, 4, 0);
    0
}

/// `ocvt:02521240` — `CJetReference::Ecvtt`: costante 2.
pub unsafe fn fn_02521240(_this: *const u8) -> i32 {
    2
}

/// `ocvt:02521244` — `CJetReference::Chet`: costante 0.
pub unsafe fn fn_02521244(_this: *const u8) -> i32 {
    0
}

/// `ocvt:02521247` — `CJetReference::Pjrdef`: handle a `+4`.
pub unsafe fn fn_02521247(this: *const u8) -> u32 {
    rd32(this, 4)
}

// ---------------------------------------------------------------------------
// CJetCvt.
// ---------------------------------------------------------------------------

/// `ocvt:025212d4` — `CJetCvt::IceCur`: dword a `+0x18`.
pub unsafe fn fn_025212d4(this: *const u8) -> i32 {
    rd32(this, 0x18) as i32
}

/// `ocvt:02521321` — `CJetCvt::ItblCur`: dword a `+0x18`.
pub unsafe fn fn_02521321(this: *const u8) -> i32 {
    rd32(this, 0x18) as i32
}

/// `ocvt:02521342` — `CJetCvt::IcolCur`: dword a `+0x1c`.
pub unsafe fn fn_02521342(this: *const u8) -> i32 {
    rd32(this, 0x1c) as i32
}

/// `ocvt:02521346` — `CJetCvt::IrowCur`: dword a `+0x20`.
pub unsafe fn fn_02521346(this: *const u8) -> i32 {
    rd32(this, 0x20) as i32
}

/// `ocvt:0252134a` — `CJetCvt::IidxCur`: dword a `+0x24`.
pub unsafe fn fn_0252134a(this: *const u8) -> i32 {
    rd32(this, 0x24) as i32
}

// ---------------------------------------------------------------------------
// CEntityCvt.
// ---------------------------------------------------------------------------

/// `ocvt:025216db` — `CEntityCvt::Clear`: costante 0.
pub unsafe fn fn_025216db(_this: *const u8) -> i32 {
    0
}

/// `ocvt:025216de` — `CEntityCvt::Ecvtt`: costante -1.
pub unsafe fn fn_025216de(_this: *const u8) -> i32 {
    -1
}

/// `ocvt:025216e2` — `CEntityCvt::Chet`: costante -1.
pub unsafe fn fn_025216e2(_this: *const u8) -> i32 {
    -1
}

// ---------------------------------------------------------------------------
// CIsamCvt.
// ---------------------------------------------------------------------------

/// `ocvt:0252174d` — `CIsamCvt::EntityCur`: handle a `+4`.
pub unsafe fn fn_0252174d(this: *const u8) -> u32 {
    rd32(this, 4)
}

/// `ocvt:02540be6` — `CIsamCvt::operator=`: copia la dword a `+4`.
pub unsafe fn fn_02540be6(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 4, rd32(param_1, 4));
    this
}
