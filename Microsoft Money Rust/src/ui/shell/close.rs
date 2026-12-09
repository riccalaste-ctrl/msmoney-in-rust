//! close — la chiusura protetta dell'archivio.
//!
//! La copia `*.prima.db` nasce all'apertura e la domanda d'epoca decide: si
//! tiene il lavoro (con la copia di sicurezza datata) o si torna a com'era.

use super::*;
use std::path::{Path, PathBuf};
use super::save_prompt;

impl Shell {
    /// La chiusura chiede come l'originale, solo se l'archivio è cambiato:
    /// «Salva» tiene le modifiche e lascia la copia di sicurezza presa
    /// all'apertura, «Annulla modifiche» rimette l'archivio com'era. La X sulla
    /// domanda non chiude: meglio restare aperti che buttare il lavoro per un
    /// clic sbagliato.
    pub(super) fn ask_before_close(&mut self) {
        let Some(snapshot) = self.session_snapshot.clone() else {
            // Nessuna istantanea (archivio in memoria): non c'è niente da
            // annullare, si chiude come prima.
            unsafe {
                DestroyWindow(self.hwnd);
            }
            return;
        };
        // Come il launcher: la domanda compare solo se l'archivio è cambiato
        // dall'apertura. Se il confronto fallisce si chiede, per non buttare
        // lavoro in silenzio.
        if let Ok(false) = self.app.db.differs_from_snapshot(&snapshot) {
            let _ = std::fs::remove_file(&snapshot);
            self.session_snapshot = None;
            unsafe {
                DestroyWindow(self.hwnd);
            }
            return;
        }
        match save_prompt::ask_close(self.hwnd, save_prompt::QUESTION) {
            save_prompt::CloseChoice::Stay => {}
            save_prompt::CloseChoice::Save => {
                if let Err(err) = self.keep_safety_copy(&snapshot) {
                    let body = wide(&format!(
                        "Impossibile creare la copia di sicurezza:\n{err}"
                    ));
                    let caption = wide("Microsoft Money");
                    unsafe {
                        MessageBoxW(self.hwnd, body.as_ptr(), caption.as_ptr(), 0x0000_0030);
                    }
                    return;
                }
                self.session_snapshot = None;
                unsafe {
                    DestroyWindow(self.hwnd);
                }
            }
            save_prompt::CloseChoice::Discard => {
                match self.app.db.restore_from_snapshot(&snapshot) {
                    Ok(()) => {
                        let _ = std::fs::remove_file(&snapshot);
                        self.session_snapshot = None;
                        unsafe {
                            DestroyWindow(self.hwnd);
                        }
                    }
                    Err(err) => {
                        // Testo d'epoca del launcher; il motivo in coda.
                        let body = wide(&format!(
                            "Non è stato possibile annullare le modifiche:\n{err}"
                        ));
                        let caption = wide("Microsoft Money");
                        unsafe {
                            MessageBoxW(self.hwnd, body.as_ptr(), caption.as_ptr(), 0x0000_0030);
                        }
                    }
                }
            }
        }
    }

    /// Trasforma l'istantanea di apertura nella copia di sicurezza datata che
    /// resta dopo «Salva»: precede le modifiche, perché è lo stato di prima.
    pub(super) fn keep_safety_copy(&self, snapshot: &Path) -> std::io::Result<()> {
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
        let target = save_prompt::safety_copy_path(&self.app.db_path, &stamp);
        if target.exists() {
            std::fs::remove_file(&target)?;
        }
        match std::fs::rename(snapshot, &target) {
            Ok(()) => Ok(()),
            // Un'altra unità o un file bloccato: copia e poi togli la sorgente.
            Err(_) => {
                std::fs::copy(snapshot, &target)?;
                std::fs::remove_file(snapshot)
            }
        }
    }
}

/// Copia l'archivio prima di aprirlo. Se non si può (database in memoria o
/// copia non riuscita) si torna `None`: la chiusura non chiederà nulla, invece
/// di promettere un annullamento che non può mantenere.
pub(super) fn prepare_session_snapshot(app: &MoneyApp) -> Option<PathBuf> {
    if app.db.path.as_os_str() == ":memory:" {
        return None;
    }
    let path = save_prompt::snapshot_path(&app.db_path);
    match app.db.snapshot_file(&path) {
        Ok(()) => Some(path),
        Err(err) => {
            eprintln!("copia di sicurezza all'apertura non riuscita: {err}");
            None
        }
    }
}
