use crate::translated::{
pcode_mnyutil_0002, pcode_ocvt_0002, pcode_msofd_0026, pcode_msofd_0022, pcode_msofd_0023, pcode_msofd_0016, pcode_msofd_0020, pcode_msofd_0017, pcode_msofd_0018, pcode_msofd_0019, pcode_msofd_0021, pcode_msofd_0024, pcode_msofd_0025,
    pcode_runtime,
};

type PcodeFn = fn(&mut pcode_runtime::State) -> pcode_runtime::Result<()>;

/// Cerca l'entry point nelle ondate P-Code integrate nel crate.
///
/// Gli indirizzi provengono da immagini diverse; se due moduli condividessero
/// un indirizzo vince il primo, quindi l'API pubblica espone anche il lookup
/// per modulo quando serve disambiguare.
pub(crate) fn lookup(addr: u64) -> Option<PcodeFn> {
    pcode_mnyutil_0002::lookup(addr)
        .or_else(|| pcode_ocvt_0002::lookup(addr))
        .or_else(|| pcode_msofd_0026::lookup(addr))
        .or_else(|| pcode_msofd_0022::lookup(addr))
        .or_else(|| pcode_msofd_0023::lookup(addr))
        .or_else(|| pcode_msofd_0016::lookup(addr))
        .or_else(|| pcode_msofd_0020::lookup(addr))
        .or_else(|| pcode_msofd_0017::lookup(addr))
        .or_else(|| pcode_msofd_0018::lookup(addr))
        .or_else(|| pcode_msofd_0019::lookup(addr))
        .or_else(|| pcode_msofd_0021::lookup(addr))
        .or_else(|| pcode_msofd_0024::lookup(addr))
        .or_else(|| pcode_msofd_0025::lookup(addr))
}
