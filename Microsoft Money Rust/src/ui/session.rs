//! session.rs — impostazioni di sessione che l'originale teneva nel registro
//! (o nel file personale) e che qui vivono nella tabella `settings`.
//!
//! Raccoglie le tre finestre che completano il menu File e Strumenti:
//! "Imposta stampante", "Trova e sostituisci" e "Consigli di Money". Sono
//! strutture pure con `load`/`save`: la finestra che le modifica sta in
//! `dialogs.rs`, così il formato su disco è verificabile senza GUI.

use crate::storage::{Db, TextTarget};

// Il verbo «print» dell'associazione PDF di Windows.
#[cfg(target_os = "windows")]
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        verb: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show: i32,
    ) -> isize;
}

/// Modello di stampa: l'originale offriva più impaginazioni dello stesso
/// registro. Il modello si applica a registro e rendiconto, non ai PDF fiscali
/// (fattura e registro IVA hanno un formato di legge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintStyle {
    /// Data, descrizione, categoria, importo, saldo.
    Standard,
    /// Aggiunge la colonna della riconciliazione (R).
    Detailed,
    /// Solo i totali per categoria, senza le singole operazioni.
    Summary,
}

impl PrintStyle {
    pub const ALL: [PrintStyle; 3] = [
        PrintStyle::Standard,
        PrintStyle::Detailed,
        PrintStyle::Summary,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PrintStyle::Standard => "Standard",
            PrintStyle::Detailed => "Analitico (con R)",
            PrintStyle::Summary => "Sintesi per categoria",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            PrintStyle::Standard => "standard",
            PrintStyle::Detailed => "detailed",
            PrintStyle::Summary => "summary",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "detailed" => PrintStyle::Detailed,
            "summary" => PrintStyle::Summary,
            _ => PrintStyle::Standard,
        }
    }
}

/// Formato e margini usati da tutte le stampe PDF.
///
/// Money 2000 delegava al driver della stampante; qui il PDF è l'unica uscita,
/// quindi carta, orientamento e margine sono le impostazioni che l'utente può
/// davvero cambiare.
#[derive(Clone, Debug, PartialEq)]
pub struct PrinterSettings {
    /// Indice in [`PrinterSettings::PAPERS`].
    pub paper: usize,
    /// Foglio orizzontale (le larghezze vengono scambiate).
    pub landscape: bool,
    /// Margine in punti PDF (1 pt = 1/72 di pollice).
    pub margin: f32,
    /// Dopo il salvataggio il PDF viene inviato alla stampante predefinita:
    /// è ciò che rende "Stampa" una stampa e non solo un salvataggio.
    pub print_after_save: bool,
    /// Impaginazione di registro e rendiconto.
    pub style: PrintStyle,
}

impl Default for PrinterSettings {
    fn default() -> Self {
        PrinterSettings {
            paper: 0,
            landscape: false,
            margin: 42.0,
            print_after_save: true,
            style: PrintStyle::Standard,
        }
    }
}

impl PrinterSettings {
    /// Formati disponibili: nome, larghezza, altezza in punti PDF.
    pub const PAPERS: [(&'static str, f32, f32); 4] = [
        ("A4", 595.0, 842.0),
        ("Letter", 612.0, 792.0),
        ("A5", 420.0, 595.0),
        ("Legal", 612.0, 1008.0),
    ];

    pub fn load(db: &Db) -> Self {
        let mut out = PrinterSettings::default();
        if let Some(v) = db.setting("printer_paper").and_then(|v| v.parse().ok()) {
            out.paper = v;
        }
        out.paper = out.paper.min(Self::PAPERS.len() - 1);
        out.landscape = db
            .setting("printer_landscape")
            .map(|v| v == "1")
            .unwrap_or(false);
        if let Some(m) = db.setting("printer_margin").and_then(|v| v.parse().ok()) {
            out.margin = m;
        }
        out.print_after_save = db
            .setting("printer_send")
            .map(|v| v != "0")
            .unwrap_or(true);
        out.style = db
            .setting("print_style")
            .map(|v| PrintStyle::parse(&v))
            .unwrap_or(PrintStyle::Standard);
        out
    }

    pub fn save(&self, db: &Db) {
        let _ = db.set_setting("printer_paper", &self.paper.to_string());
        let _ = db.set_setting("printer_landscape", if self.landscape { "1" } else { "0" });
        let _ = db.set_setting("printer_margin", &format!("{:.1}", self.margin));
        let _ = db.set_setting(
            "printer_send",
            if self.print_after_save { "1" } else { "0" },
        );
        let _ = db.set_setting("print_style", self.style.as_str());
    }

    /// Larghezza, altezza e margine effettivi, con l'orientamento applicato.
    pub fn geometry(&self) -> (f32, f32, f32) {
        let (_, mut w, mut h) = Self::PAPERS[self.paper.min(Self::PAPERS.len() - 1)];
        if self.landscape {
            std::mem::swap(&mut w, &mut h);
        }
        (w, h, self.margin)
    }

    /// Applica le impostazioni a un documento appena creato.
    pub fn apply(&self, doc: &mut crate::pdf::PdfDoc) {
        let (w, h, m) = self.geometry();
        doc.set_page(w, h, m);
    }

    /// Consegna un PDF già salvato alla stampante predefinita.
    ///
    /// Non esiste un motore di stampa nel 1999 da reimplementare: si chiede a
    /// Windows il verbo «print» dell'associazione PDF, che apre il dialogo di
    /// stampa di sistema. Se non c'è alcuna associazione il verbo non fa nulla
    /// e il file resta salvato.
    /// Restituisce `true` se il documento è stato consegnato alla stampante,
    /// `false` se Windows non ha un verbo «print» per i PDF (nessuna
    /// associazione): il file resta comunque salvato.
    pub fn send_to_printer(&self, path: &std::path::Path) -> bool {
        if !self.print_after_save {
            return true;
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::ffi::OsStrExt;
            let verb: Vec<u16> = "print\0".encode_utf16().collect();
            let file: Vec<u16> = path
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let outcome = unsafe {
                ShellExecuteW(
                    0,
                    verb.as_ptr(),
                    file.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    1,
                )
            };
            Self::print_verb_delivered(outcome)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = path;
            false
        }
    }

    /// `ShellExecute` restituisce un valore maggiore di 32 quando il verbo è
/// partito; da 0 a 32 è un codice d'errore (31 = nessuna associazione).
fn print_verb_delivered(outcome: isize) -> bool {
    outcome > 32
}

/// Riga di riepilogo mostrata nel dialogo e nella barra di stato.
    pub fn summary(&self) -> String {
        let (name, _, _) = Self::PAPERS[self.paper.min(Self::PAPERS.len() - 1)];
        format!(
            "{name} {}, margine {:.0} pt",
            if self.landscape {
                "orizzontale"
            } else {
                "verticale"
            },
            self.margin
        )
    }
}

/// Stato della finestra "Trova e sostituisci".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FindReplaceForm {
    pub find: String,
    pub replace: String,
    pub target: usize,
    pub case_sensitive: bool,
    pub whole_word: bool,
    /// Righe cambiate dall'ultima esecuzione; `None` finché non si esegue.
    pub result: Option<usize>,
}

impl FindReplaceForm {
    pub const TARGETS: [TextTarget; 3] = [
        TextTarget::Payee,
        TextTarget::Memo,
        TextTarget::Category,
    ];

    pub fn target(&self) -> TextTarget {
        Self::TARGETS[self.target.min(Self::TARGETS.len() - 1)]
    }
}

/// Quali riquadri di suggerimenti mostrare ("Personalizza i Consigli di Money").
#[derive(Clone, Debug, PartialEq)]
pub struct AdviceSettings {
    pub portfolio: bool,
    pub home: bool,
    pub budget: bool,
}

impl Default for AdviceSettings {
    fn default() -> Self {
        AdviceSettings {
            portfolio: true,
            home: true,
            budget: true,
        }
    }
}

impl AdviceSettings {
    pub fn load(db: &Db) -> Self {
        let get = |key: &str, default: bool| {
            db.setting(key)
                .map(|v| v != "0")
                .unwrap_or(default)
        };
        AdviceSettings {
            portfolio: get("advice_portfolio", true),
            home: get("advice_home", true),
            budget: get("advice_budget", true),
        }
    }

    pub fn save(&self, db: &Db) {
        let _ = db.set_setting("advice_portfolio", if self.portfolio { "1" } else { "0" });
        let _ = db.set_setting("advice_home", if self.home { "1" } else { "0" });
        let _ = db.set_setting("advice_budget", if self.budget { "1" } else { "0" });
    }
}

/// Dati del cedente usati nell'intestazione delle fatture (File > Imposta
/// fattura). Sono salvati nelle impostazioni dell'archivio, come i modelli di
/// stampa, e valgono per tutte le fatture emesse.
#[derive(Clone, Debug, PartialEq)]
pub struct InvoiceSettings {
    pub company: String,
    pub address: String,
    pub vat: String,
    pub tax_code: String,
    pub iban: String,
    pub footer: String,
    /// Giorni di pagamento proposti per una nuova fattura.
    pub terms: u32,
}

impl Default for InvoiceSettings {
    fn default() -> Self {
        InvoiceSettings {
            company: "FILE PERSONALE".into(),
            address: String::new(),
            vat: String::new(),
            tax_code: String::new(),
            iban: String::new(),
            footer: "Documento generato da Microsoft Money 2000".into(),
            terms: 30,
        }
    }
}

impl InvoiceSettings {
    pub fn load(db: &Db) -> Self {
        let get = |key: &str, default: &str| {
            db.setting(key)
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| default.to_string())
        };
        let d = Self::default();
        InvoiceSettings {
            company: get("inv_company", &d.company),
            address: db.setting("inv_address").unwrap_or_default(),
            vat: db.setting("inv_vat").unwrap_or_default(),
            tax_code: db.setting("inv_tax_code").unwrap_or_default(),
            iban: db.setting("inv_iban").unwrap_or_default(),
            footer: db.setting("inv_footer").unwrap_or(d.footer.clone()),
            terms: db
                .setting("inv_terms")
                .and_then(|v| v.parse().ok())
                .unwrap_or(30),
        }
    }

    pub fn save(&self, db: &Db) {
        let _ = db.set_setting("inv_company", &self.company);
        let _ = db.set_setting("inv_address", &self.address);
        let _ = db.set_setting("inv_vat", &self.vat);
        let _ = db.set_setting("inv_tax_code", &self.tax_code);
        let _ = db.set_setting("inv_iban", &self.iban);
        let _ = db.set_setting("inv_footer", &self.footer);
        let _ = db.set_setting("inv_terms", &self.terms.to_string());
    }
}

/// Un rendiconto personalizzato salvato: nome più tutte le scelte che ne
/// determinano aspetto e contenuto.
///
/// È il sostituto dei rendiconti preferiti dell'originale: si configura una
/// volta (scheda, intervallo, colonne, grafico, filtro) e si riapre con un
/// clic, senza ripetere le stesse scelte a ogni stampa.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ReportPreset {
    pub name: String,
    /// Scheda: `income`, `worth`, `flow` o `tax`.
    pub tab: String,
    pub interval: usize,
    pub year: i32,
    pub detail: bool,
    pub compare: bool,
    pub percent: bool,
    pub graph: bool,
    pub bars: usize,
    pub chart: usize,
    pub title: String,
    /// Filtro testuale sulle voci di entrata e spesa.
    pub filter: String,
}

impl Default for ReportPreset {
    fn default() -> Self {
        use chrono::Datelike;
        ReportPreset {
            name: String::new(),
            tab: "income".into(),
            interval: 0,
            year: chrono::Local::now().year(),
            detail: true,
            compare: false,
            percent: false,
            graph: true,
            bars: 8,
            chart: 0,
            title: "Rendiconto".into(),
            filter: String::new(),
        }
    }
}

impl ReportPreset {
    /// Chiave in `settings`: l'elenco viaggia come JSON e non richiede una
    /// tabella dedicata, perché è una preferenza e non un dato contabile.
    pub const KEY: &'static str = "report_presets";

    pub fn load(db: &Db) -> Vec<Self> {
        db.setting(Self::KEY)
            .and_then(|raw| serde_json::from_str::<Vec<Self>>(&raw).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|p| !p.name.trim().is_empty())
            .collect()
    }

    pub fn save_all(db: &Db, list: &[Self]) -> anyhow::Result<()> {
        let json = serde_json::to_string(list)?;
        db.set_setting(Self::KEY, &json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendiconto_salvato_roundtrip() {
        let db = Db::memory(false).unwrap();
        assert!(ReportPreset::load(&db).is_empty());
        let preset = ReportPreset {
            name: "Patrimonio famiglia".into(),
            tab: "worth".into(),
            interval: 1,
            year: 1999,
            detail: false,
            compare: false,
            percent: true,
            graph: false,
            bars: 12,
            chart: 2,
            title: "Patrimonio".into(),
            filter: "casa".into(),
        };
        ReportPreset::save_all(&db, std::slice::from_ref(&preset)).unwrap();
        let back = ReportPreset::load(&db);
        assert_eq!(back, vec![preset]);
        // Un elenco senza nome viene scartato: non compare nel menu.
        let mut unnamed = ReportPreset::default();
        unnamed.name = "   ".into();
        ReportPreset::save_all(&db, &[unnamed]).unwrap();
        assert!(ReportPreset::load(&db).is_empty());
    }

    #[test]
    fn elenco_rendiconti_malformato_non_blocca_avvio() {
        let db = Db::memory(false).unwrap();
        db.set_setting(ReportPreset::KEY, "{non-json").unwrap();
        assert!(ReportPreset::load(&db).is_empty());
    }

    #[test]
    fn dati_fattura_roundtrip() {
        let db = Db::memory(false).unwrap();
        let mut s = InvoiceSettings::default();
        s.company = "Studio Rossi".into();
        s.vat = "01234567890".into();
        s.terms = 60;
        s.save(&db);
        let back = InvoiceSettings::load(&db);
        assert_eq!(back, s);
    }

    #[test]
    fn stampante_roundtrip() {
        let db = Db::memory(false).unwrap();
        let mut p = PrinterSettings::default();
        p.paper = 1;
        p.landscape = true;
        p.margin = 60.0;
        p.save(&db);
        let back = PrinterSettings::load(&db);
        assert_eq!(back, p);
        let (w, h, m) = back.geometry();
        // Letter orizzontale: larghezza e altezza scambiate.
        assert!((w - 792.0).abs() < 0.1 && (h - 612.0).abs() < 0.1 && (m - 60.0).abs() < 0.1);
        assert!(back.summary().contains("orizzontale"));
    }

    #[test]
    fn modello_di_stampa_roundtrip() {
        let db = Db::memory(false).unwrap();
        let mut p = PrinterSettings::default();
        assert_eq!(p.style, PrintStyle::Standard);
        p.style = PrintStyle::Summary;
        p.save(&db);
        assert_eq!(PrinterSettings::load(&db).style, PrintStyle::Summary);
        p.style = PrintStyle::Detailed;
        p.save(&db);
        assert_eq!(PrinterSettings::load(&db).style, PrintStyle::Detailed);
    }

    #[test]
    fn consigli_roundtrip() {
        let db = Db::memory(false).unwrap();
        let a = AdviceSettings {
            portfolio: false,
            home: true,
            budget: false,
        };
        a.save(&db);
        assert_eq!(AdviceSettings::load(&db), a);
    }

    #[test]
    fn formato_predefinito_a4_verticale() {
        let p = PrinterSettings::default();
        let (w, h, _) = p.geometry();
        assert!((w - 595.0).abs() < 0.1 && (h - 842.0).abs() < 0.1);
    }

    #[test]
    fn il_verbo_di_stampa_riesce_solo_sopra_32() {
        assert!(!PrinterSettings::print_verb_delivered(0));
        assert!(!PrinterSettings::print_verb_delivered(31)); // nessuna associazione
        assert!(!PrinterSettings::print_verb_delivered(32));
        assert!(PrinterSettings::print_verb_delivered(33));
        assert!(PrinterSettings::print_verb_delivered(42));
    }
}
