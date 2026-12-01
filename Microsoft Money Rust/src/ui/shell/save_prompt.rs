//! save_prompt — la domanda di chiusura dell'originale.
//!
//! `MoneyLaunch.exe` della build del CD avvolgeva `msmoney.exe`: all'uscita
//! chiedeva «Salvare le modifiche fatte a questo file?» con i due pulsanti
//! «Salva» e «Annulla modifiche». Le stringhe sono prese da quell'eseguibile,
//! non inventate: la domanda è quella, i pulsanti sono quelli.
//!
//! Il dialogo è un `DLGTEMPLATE` costruito in memoria e consegnato a
//! `DialogBoxIndirectParamW`, così Windows lo tratta come una finestra `#32770` vera
//! (stessa classe delle finestre di messaggio, quindi `shell_pages.py` la
//! cattura e la chiude come le altre).

use std::path::{Path, PathBuf};

use super::*;

/// Domanda d'epoca, dal launcher del CD.
pub const QUESTION: &str = "Salvare le modifiche fatte a questo file?";
/// Didascalia d'epoca.
pub const CAPTION: &str = "Cifra";

/// Scelta dell'utente alla chiusura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseChoice {
    /// Mantiene le modifiche e lascia la copia di sicurezza.
    Save,
    /// Rimette l'archivio com'era all'apertura.
    Discard,
    /// Non chiudere: l'utente ha annullato la chiusura (X sulla domanda).
    Stay,
}

fn push_u16(buf: &mut Vec<u8>, value: u16) {
    buf.extend_from_slice(&value.to_le_bytes());
}

fn push_i16(buf: &mut Vec<u8>, value: i16) {
    buf.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(buf: &mut Vec<u8>, value: u32) {
    buf.extend_from_slice(&value.to_le_bytes());
}

fn push_wstr(buf: &mut Vec<u8>, text: &str) {
    for unit in text.encode_utf16() {
        push_u16(buf, unit);
    }
    push_u16(buf, 0);
}

/// I controlli di un `DLGTEMPLATE` devono cominciare su un confine di 4 byte.
fn align4(buf: &mut Vec<u8>) {
    while buf.len() % 4 != 0 {
        buf.push(0);
    }
}

#[allow(clippy::too_many_arguments)]
fn push_item(
    buf: &mut Vec<u8>,
    style: u32,
    x: i16,
    y: i16,
    cx: i16,
    cy: i16,
    id: u16,
    atom: u16,
    text: &str,
) {
    push_u32(buf, style);
    push_u32(buf, 0); // stile esteso
    push_i16(buf, x);
    push_i16(buf, y);
    push_i16(buf, cx);
    push_i16(buf, cy);
    push_u16(buf, id);
    push_u16(buf, 0xFFFF); // classe come atomo
    push_u16(buf, atom); // 0x0082 STATIC, 0x0080 BUTTON
    push_wstr(buf, text);
    push_u16(buf, 0); // nessun dato di creazione
}

/// Il template del dialogo, in unità di dialogo: la domanda sopra, i due
/// pulsanti dell'originale sotto.
fn template(question: &str) -> Vec<u8> {
    let mut b = Vec::with_capacity(512);
    push_u32(
        &mut b,
        WS_POPUP | WS_CAPTION | WS_SYSMENU | DS_MODALFRAME | DS_SETFONT | DS_CENTER,
    );
    push_u32(&mut b, 0);
    push_u16(&mut b, 3); // tre controlli: testo, Salva, Annulla modifiche
    push_i16(&mut b, 0);
    push_i16(&mut b, 0);
    push_i16(&mut b, 250);
    push_i16(&mut b, 64);
    push_u16(&mut b, 0); // nessun menu
    push_u16(&mut b, 0); // classe predefinita
    push_wstr(&mut b, CAPTION);
    push_u16(&mut b, 8); // punto
    push_wstr(&mut b, "Tahoma");
    align4(&mut b);
    push_item(
        &mut b,
        WS_CHILD | WS_VISIBLE,
        10,
        8,
        230,
        22,
        0xFFFF,
        0x0082,
        question,
    );
    align4(&mut b);
    push_item(
        &mut b,
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON,
        100,
        40,
        60,
        14,
        1, // IDOK: «Salva»
        0x0080,
        "Salva",
    );
    align4(&mut b);
    push_item(
        &mut b,
        WS_CHILD | WS_VISIBLE | WS_TABSTOP,
        165,
        40,
        78,
        14,
        2, // IDCANCEL: «Annulla modifiche»
        0x0080,
        "Annulla modifiche",
    );
    align4(&mut b);
    b
}

/// Il template va passato su un confine di 4 byte: un `Vec<u8>` non lo
/// garantisce, un `Vec<u32>` sì. Senza questo Windows risponde «parametro non
/// valido» e la domanda non compare.
fn aligned_words(bytes: Vec<u8>) -> Vec<u32> {
    let mut words = vec![0u32; bytes.len().div_ceil(4)];
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), words.as_mut_ptr() as *mut u8, bytes.len());
    }
    words
}

unsafe extern "system" fn dialog_proc(
    hwnd: Hwnd,
    msg: u32,
    wparam: usize,
    _lparam: isize,
) -> isize {
    match msg {
        WM_INITDIALOG => 1,
        WM_COMMAND => {
            EndDialog(hwnd, (wparam & 0xFFFF) as isize);
            1
        }

        // La X sulla domanda non getta le modifiche: chiude la domanda e
        // lascia l'archivio aperto.
        WM_CLOSE => {
            EndDialog(hwnd, 3);
            1
        }
        _ => 0,
    }
}

/// Mostra la domanda e restituisce la scelta. Se Windows non riesce ad aprire
/// il dialogo, non si chiude: meglio restare aperti che perdere il lavoro.
pub fn ask_close(parent: Hwnd, question: &str) -> CloseChoice {
    let template = aligned_words(template(question));
    let result = unsafe {
        DialogBoxIndirectParamW(
            GetModuleHandleW(std::ptr::null()),
            template.as_ptr() as *const u16,
            parent,
            dialog_proc as *const () as isize,
            0,
        )
    };
    if result < 1 || result > 3 {
        eprintln!("domanda di chiusura non aperta (DialogBoxIndirectParamW={result})");
    }
    match result {
        1 => CloseChoice::Save,
        2 => CloseChoice::Discard,
        _ => CloseChoice::Stay,
    }
}

/// `<archivio>.prima.<ext>`: la copia presa all'apertura, prima di qualsiasi
/// modifica. È il nome dell'originale (`*.prima.mny`).
pub fn snapshot_path(archive: &Path) -> PathBuf {
    let stem = archive
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = archive
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    archive.with_file_name(format!("{stem}.prima{ext}"))
}

/// `<archivio>-<aaaammgg-hhmmss>.<ext>`: la copia di sicurezza che resta dopo
/// «Salva». Il formato della data è quello del launcher (`yyyyMMdd-HHmmss`).
pub fn safety_copy_path(archive: &Path, stamp: &str) -> PathBuf {
    let stem = archive
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = archive
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    archive.with_file_name(format!("{stem}-{stamp}{ext}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::c_void;

    #[test]
    fn la_copia_di_apertura_si_chiama_prima() {
        assert_eq!(
            snapshot_path(Path::new("C:/dati/money.db")),
            PathBuf::from("C:/dati/money.prima.db")
        );
        assert_eq!(
            snapshot_path(Path::new("money")),
            PathBuf::from("money.prima")
        );
    }

    #[test]
    fn la_copia_di_sicurezza_porta_data_e_ora() {
        assert_eq!(
            safety_copy_path(Path::new("/dati/money.db"), "20261026-011500"),
            PathBuf::from("/dati/money-20261026-011500.db")
        );
    }

    #[test]
    fn la_domanda_e_quella_del_launcher() {
        assert_eq!(QUESTION, "Salvare le modifiche fatte a questo file?");
        assert_eq!(CAPTION, "Cifra");
    }

    /// Il template deve essere ben formato: tre controlli, lunghezza
    /// allineata e le stringhe d'epoca dentro. Un errore qui non si vede
    /// compilando: Windows rifiuta il dialogo e la chiusura non chiederebbe
    /// nulla.
    #[test]
    fn il_template_contiene_la_domanda_e_i_due_pulsanti() {
        let t = template(QUESTION);
        assert_eq!(
            u32::from_le_bytes(t[0..4].try_into().unwrap()),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | DS_MODALFRAME | DS_SETFONT | DS_CENTER
        );
        assert_eq!(u16::from_le_bytes(t[8..10].try_into().unwrap()), 3);
        assert_eq!(t.len() % 4, 0);
        let has = |needle: &str| {
            let bytes: Vec<u8> = needle
                .encode_utf16()
                .flat_map(|u| u.to_le_bytes())
                .collect();
            t.windows(bytes.len()).any(|window| window == bytes)
        };
        assert!(has(QUESTION));
        assert!(has("Salva"));
        assert!(has("Annulla modifiche"));
    }

    /// Il vero collaudo del template: Windows lo accetta e costruisce la
    /// finestra. Se questo test passa, la domanda si apre davvero.
    #[test]
    fn windows_accetta_il_template() {
        let words = aligned_words(template(QUESTION));
        let hwnd = unsafe {
            CreateDialogIndirectParamW(
                GetModuleHandleW(std::ptr::null()),
                words.as_ptr() as *const c_void,
                0,
                0,
                0,
            )
        };
        assert_ne!(
            hwnd,
            0,
            "template rifiutato: {}",
            std::io::Error::last_os_error()
        );
        unsafe {
            DestroyWindow(hwnd);
        }
    }
}
