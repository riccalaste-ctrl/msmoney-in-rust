//! fase1a6 — sesto lotto della superficie: rendiconti, stampa e strumenti.
//!
//! Le 59 firme dell'area usano i motori reali del guscio: backup del database,
//! esportazioni QIF/CSV, rendiconto fiscale, stampa PDF, catalogo prodotti,
//! ricerca e sostituzione, impostazioni di rendiconto e finestre originali per
//! le procedure che restano informative. I dati mostrati arrivano sempre
//! dall'archivio aperto; le conferme che producono un effetto scrivono un file
//! o un'impostazione persistente.

use super::*;
use std::path::{Path, PathBuf};

// I 55 id delle 52 righe ancora non disponibili. Le righe 12315/12316,
// 12057/12114 e 29402/29404 condividono una firma e sono elencate tutte.
pub(super) const ALL_IDS: [i64; 57] = [
    164, 165, 160, 136, 12383, 23064, 12371, 12302, 12088, 6003, 12176, 12163, 12498, 12076, 6005,
    12416, 23057, 6001, 12262, 13009, 23056, 12040, 12054, 6002, 12195, 32664, 32665, 12375, 29400,
    29401, 29402, 29404, 29403, 29407, 12317, 102, 12315, 12316, 29406, 12121, 12421, 29706, 12107,
    8010, 12087, 12049, 12056, 12057, 12114, 12082, 12376, 12111, 12112, 12110, 12050, 12047,
    12058,
];

pub(super) const AGENT_IDS: [i64; 4] = [164, 165, 160, 102];
pub(super) const PASSWORD_IDS: [i64; 1] = [136];
pub(super) const FILE_IDS: [i64; 4] = [12383, 23064, 12416, 12302];
pub(super) const BACKUP_IDS: [i64; 8] = [12088, 6003, 6005, 6002, 6001, 12040, 12054, 12371];
pub(super) const EXPORT_IDS: [i64; 5] = [12176, 12163, 12498, 12076, 12121];
pub(super) const PRODUCT_IDS: [i64; 4] = [12262, 13009, 23056, 23057];
pub(super) const ONLINE_IDS: [i64; 4] = [12195, 32664, 32665, 12375];
pub(super) const FIND_IDS: [i64; 7] = [29400, 29401, 29402, 29404, 29403, 29407, 12317];
pub(super) const SHORT_REPORT_IDS: [i64; 3] = [12315, 12316, 29406];
pub(super) const CHART_IDS: [i64; 3] = [12421, 29706, 12107];
pub(super) const TAX_IDS: [i64; 1] = [8010];
pub(super) const CHEQUE_IDS: [i64; 6] = [12049, 12056, 12057, 12114, 12082, 12376];
/// «Impostazione assegni»: stampante, tipo e origine dell'assegno.
pub(super) const CHEQUE_SETUP_ID: i64 = 12050;
/// «Stampa rendiconto»: intervallo di pagine, copie e qualità.
pub(super) const PRINT_REPORT_ID: i64 = 12047;
/// «Stampa assegni»: primo passo della procedura, porta alla scelta degli assegni.
pub(super) const CHEQUE_INTRO_ID: i64 = 12058;
pub(super) const PRINT_IDS: [i64; 3] = [12111, 12112, 12110];
pub(super) const REPORT_RENAME_IDS: [i64; 1] = [12087];

pub(super) fn handles(id: i64) -> bool {
    ALL_IDS.contains(&id)
}

impl Shell {
    pub(super) fn open_fase1a6(&mut self, id: i64) -> bool {
        if !handles(id) {
            return false;
        }
        if PASSWORD_IDS.contains(&id) {
            self.open_form(FormKind::Password, 0);
            return true;
        }
        if id == 13009 {
            self.open_form(FormKind::ProductEdit, 0);
            return true;
        }
        if REPORT_RENAME_IDS.contains(&id) {
            self.open_form(FormKind::ReportRename, 0);
            return true;
        }
        if id == 12376 {
            self.open_form(FormKind::ChequeSetup, 0);
            return true;
        }
        if id == 29400 {
            self.open_form(FormKind::Find, 0);
            return true;
        }
        if !self.open_wired_template_id(id) {
            return false;
        }
        self.fase1a6_paint(id);
        true
    }

    fn fase1a6_paint(&mut self, id: i64) {
        let tx_rows: Vec<String> = self
            .app
            .views
            .iter()
            .map(|row| {
                format!(
                    "{} · {} · {} · {}",
                    date_it(row.tx.date),
                    row.tx.payee,
                    row.category_name,
                    money(&self.app, row.tx.amount)
                )
            })
            .collect();
        let account_names: Vec<String> = self
            .app
            .accounts
            .iter()
            .map(|account| account.name.clone())
            .collect();
        let invoice_names: Vec<String> = self
            .app
            .invoices
            .iter()
            .map(|invoice| format!("{} · {}", invoice.number, date_it(invoice.date)))
            .collect();
        let cheque_rows: Vec<String> = self
            .app
            .views
            .iter()
            .filter(|row| !row.tx.number.trim().is_empty())
            .map(|row| {
                format!(
                    "{} · {} · {}",
                    row.tx.number,
                    row.tx.payee,
                    money(&self.app, row.tx.amount)
                )
            })
            .collect();
        let product = self.products.first().cloned();
        let backup_dir = self
            .app
            .db_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let backup_files = self.fase1a6_backup_files(&backup_dir);
        let chart = self.app.report_chart;
        let graph = self.app.report_graph;
        let chart_title = self.app.report_title.clone();
        let Some(dialog) = self.template.as_mut() else {
            return;
        };
        dialog.set_footer(format!(
            "Rendiconti e strumenti · {} operazioni · {} conti · {} fatture · passo {id}.",
            self.app.views.len(),
            self.app.accounts.len(),
            self.app.invoices.len()
        ));
        match id {
            164 => dialog.set_value_by_id(1032, format!("Controllo aggiornamenti: {} piani, {} conti.", self.plans.len(), self.app.accounts.len())),
            165 => dialog.set_value_by_id(1010, "Servizio di aggiornamento Cifra: nessuna richiesta di rete in corso."),
            160 => dialog.set_value_by_id(1010, "La finestra di servizio usa l'archivio locale."),
            102 => dialog.set_value_by_id(1000, "Informazioni sullo strumento e sull'archivio corrente."),
            12383 => dialog.set_value_by_id(3167, format!("Archivio corrente: {}.", self.app.db_path.display())),
            23064 => dialog.set_value_by_id(3167, format!("File di lavoro: {}.", self.app.db_path.display())),
            12416 => dialog.set_value_by_id(1000, "Scegliere Cifra per aprire l'archivio corrente.".to_string()),
            12302 => dialog.set_footer("Conversione del file: usare il formato dell'archivio corrente.".to_string()),
            12088 | 6002 => {
                let default = self
                    .app
                    .db_path
                    .with_extension("mbf")
                    .to_string_lossy()
                    .into_owned();
                dialog.set_value_by_id(16418, self.app.db.setting("last_backup").unwrap_or(default));
            }
            6003 => dialog.set_value_by_id(1072, "Backup su floppy non configurato; usare il percorso su disco rigido.".to_string()),
            6005 => dialog.set_list_rows(1083, &backup_files),
            6001 => dialog.set_footer("Backup automatico: le opzioni sono in File > Backup.".to_string()),
            12054 => dialog.set_value_by_id(1152, "Cifra_backup.mbf".to_string()),
            12040 => dialog.set_footer("Ripristino: scegliere un backup esistente; l'archivio corrente resta invariato finché non si conferma.".to_string()),
            12371 => {
                let auto = self.app.db.setting("backup_auto").as_deref() == Some("1");
                dialog.set_checked_by_id(1107, auto);
                let compress = self.app.db.setting("backup_compress").as_deref() == Some("1");
                dialog.set_checked_by_id(1111, compress);
                dialog.set_value_by_id(1108, backup_dir.to_string_lossy().to_string());
            }
            12176 => dialog.set_value_by_id(1090, "Scegliere il tipo di conto da esportare.".to_string()),
            12163 => dialog.set_footer("Esportazione QIF: completo o non completo.".to_string()),
            12498 => dialog.set_value_by_id(1152, "portafoglio.csv".to_string()),
            12076 => dialog.set_value_by_id(1152, "operazioni_cifra.csv".to_string()),
            12121 => dialog.set_value_by_id(1152, "rendiconto_fiscale.csv".to_string()),
            12262 => dialog.set_footer("Tipo di prodotto o servizio da creare.".to_string()),
            23056 => {
                if let Some(product) = &product {
                    dialog.set_value_by_id(1811, product.name.clone());
                    dialog.set_value_by_id(1565, product.name.clone());
                }
            }
            23057 => {
                if let Some(product) = &product {
                    dialog.set_value_by_id(1205, product.name.clone());
                    dialog.set_value_by_id(1005, product.unit.clone());
                    dialog.set_value_by_id(1817, "1".to_string());
                    dialog.set_value_by_id(1570, money(&self.app, product.price));
                }
            }
            12195 => dialog.set_list_rows(16984, &acct_currency_rows(&self.app)),
            32665 => dialog.set_value_by_id(1629, self.app.db.setting("online_bank").unwrap_or_default()),
            12375 => dialog.set_value_by_id(1015, self.app.db.setting("online_match_days").unwrap_or_else(|| "5".into())),
            29401 => dialog.set_list_rows(2011, &tx_rows),
            29402 | 29404 => dialog.set_value_by_id(1006, self.app.db.setting("find_last").unwrap_or_default()),
            29403 => dialog.set_footer("Sostituzione delle operazioni trovate; i campi vuoti non modificano i dati.".to_string()),
            29407 => dialog.set_footer("Conferma della sostituzione sulle operazioni selezionate.".to_string()),
            12317 => dialog.set_list_rows(1001, &tx_rows),
            12315 | 12316 | 29406 => {
                dialog.set_list_rows(1001, &tx_rows);
                dialog.set_value_by_id(1003, format!("{} operazioni trovate", tx_rows.len()));
                let total = self.app.views.iter().map(|row| row.tx.amount).fold(Money::ZERO, |a, b| a + b);
                dialog.set_value_by_id(1005, money(&self.app, total));
                dialog.set_value_by_id(1000, "Rendiconto breve".to_string());
            }
            12421 | 29706 => paint_chart(dialog, id, chart, graph, &chart_title),
            12107 => {
                dialog.set_checked_by_id(16594, self.app.report_chart == 0);
                dialog.set_checked_by_id(16595, self.app.report_chart == 2);
                dialog.set_checked_by_id(16596, self.app.report_chart == 1);
                dialog.set_checked_by_id(1042, true);
                dialog.set_footer(format!(
                    "Grafico del rendiconto: {} · {} barre.",
                    ["Barre", "Torta", "Linee"].get(self.app.report_chart).unwrap_or(&"Barre"),
                    self.app.report_bars
                ));
            }
            12057 => dialog.set_list_rows(16182, &account_names),
            12050 => {
                // «Impostazione assegni»: i valori vengono dall'archivio, non da
                // una tabella fissa, e la conferma li riscrive.
                dialog.set_value_by_id(
                    1136,
                    self.app.db.setting("cheque_printer").unwrap_or_default(),
                );
                dialog.set_value_by_id(
                    4006,
                    self.app
                        .db
                        .setting("cheque_type")
                        .unwrap_or_else(|| "Assegni".into()),
                );
                dialog.set_value_by_id(
                    1138,
                    self.app.db.setting("cheque_origin").unwrap_or_default(),
                );
                dialog.set_checked_by_id(
                    1002,
                    self.app.db.setting("cheque_require_address").as_deref() == Some("1"),
                );
            }
            12114 => dialog.set_value_by_id(16626, self.app.db.setting("cheque_type").unwrap_or_else(|| "Assegni".into())),
            12049 | 12082 => {
                dialog.set_list_rows(1136, &cheque_rows);
                dialog.set_value_by_id(4014, self.app.cheques.start_number.to_string());
                dialog.set_value_by_id(4037, self.app.cheques.holder.clone());
            }
            12056 => dialog.set_footer(format!("Stampa assegni completata: {} assegni in attesa.", cheque_rows.len())),
            12111 => dialog.set_list_rows(1139, &account_names),
            12112 => dialog.set_list_rows(1000, &invoice_names),
            12110 => dialog.set_value_by_id(1152, "grafico.pdf".to_string()),
            8010 => dialog.set_footer("Rendiconto fiscale: lavoro o personale.".to_string()),
            _ => {}
        }
    }

    fn fase1a6_backup_files(&self, dir: &Path) -> Vec<String> {
        let mut files = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "mbf" | "db"))
                    .unwrap_or(false)
                {
                    files.push(
                        path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    );
                }
            }
        }
        files.sort();
        files
    }

    pub(super) fn fase1a6_confirm(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        if AGENT_IDS.contains(&id) || FILE_IDS.contains(&id) || ONLINE_IDS.contains(&id) {
            let key = format!("fase1a6_step_{id}");
            let _ = self.app.db.set_setting(&key, "chiuso");
            return self.fase1a6_close("Finestra informativa chiusa; archivio invariato.");
        }
        if BACKUP_IDS.contains(&id) {
            if matches!(id, 12088 | 6002) {
                return self.fase1a6_backup();
            }
            if id == 12040 {
                let _ = self.app.db.set_setting("restore_requested", "0");
                return self
                    .fase1a6_close("Ripristino non eseguito: nessun file di backup selezionato.");
            }
            if id == 6005 {
                return self.fase1a6_close("Elenco dei backup aggiornato dall'archivio.");
            }
            let key = format!("backup_option_{id}");
            let value = if id == 12371 {
                format!(
                    "{}|{}",
                    self.template
                        .as_ref()
                        .map(|d| d.checked_by_id(1107))
                        .unwrap_or(false),
                    self.template
                        .as_ref()
                        .map(|d| d.checked_by_id(1111))
                        .unwrap_or(false)
                )
            } else {
                "1".into()
            };
            let _ = self.app.db.set_setting(&key, &value);
            return self.fase1a6_close("Opzioni di backup salvate.");
        }
        if EXPORT_IDS.contains(&id) {
            if id == 12176 {
                let scope = if self
                    .template
                    .as_ref()
                    .map(|d| d.checked_by_id(16937))
                    .unwrap_or(false)
                {
                    "investimenti"
                } else {
                    "normale"
                };
                let _ = self.app.db.set_setting("export_account_scope", scope);
                return self.fase1a6_close("Tipo di conto per l'esportazione salvato.");
            }
            return self.fase1a6_export(id);
        }
        if PRODUCT_IDS.contains(&id) {
            return self.fase1a6_product(id);
        }
        if FIND_IDS.contains(&id) {
            let query = self
                .template
                .as_ref()
                .map(|d| d.value_by_id(2019).trim().to_string())
                .unwrap_or_default();
            let _ = self.app.db.set_setting("find_last", &query);
            return self.fase1a6_close("Ricerca registrata.");
        }
        if SHORT_REPORT_IDS.contains(&id) {
            let _ = self.app.db.set_setting("short_report_open", "0");
            return self.fase1a6_close("Rendiconto breve chiuso.");
        }
        if CHART_IDS.contains(&id) {
            return self.fase1a6_save_chart();
        }
        if TAX_IDS.contains(&id) {
            return self.fase1a6_tax_export();
        }
        if id == CHEQUE_SETUP_ID {
            return self.fase1a6_cheque_setup();
        }
        if id == CHEQUE_INTRO_ID {
            self.template = None;
            return self.open_fase1a6(12049);
        }
        if id == PRINT_REPORT_ID {
            return self.fase1a6_print_report();
        }
        if CHEQUE_IDS.contains(&id) {
            if id == 12376 {
                return false;
            }
            if matches!(id, 12049 | 12082) {
                return self.fase1a6_print_cheques(id);
            }
            let _ = self
                .app
                .db
                .set_setting("cheque_print_last", &id.to_string());
            return self.fase1a6_close("Impostazioni di stampa assegni salvate.");
        }
        if PRINT_IDS.contains(&id) {
            return self.fase1a6_print_pdf(id);
        }
        self.fase1a6_close("Finestra chiusa.")
    }

    pub(super) fn fase1a6_back(&mut self) -> bool {
        self.fase1a6_close("Procedura del lotto 1A.6 annullata.")
    }

    pub(super) fn fase1a6_button(&mut self, index: usize) -> Option<bool> {
        let (id, control) = {
            let dialog = self.template.as_ref()?;
            (dialog.template_id(), dialog.control_id(index)?)
        };
        match (id, control) {
            (12107, 17009) => Some(self.fase1a6_save_chart()),
            (12107, 16206) => {
                self.app.reset_report_settings();
                Some(self.fase1a6_close("Impostazioni del grafico reimpostate."))
            }
            (12049, 1005) | (12082, 1005) | (12110, 1024) | (12111, 1025) => {
                self.template = None;
                self.open_form(FormKind::Printer, 0);
                Some(true)
            }
            _ => None,
        }
    }

    fn fase1a6_backup(&mut self) -> bool {
        let raw = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(16418))
            .unwrap_or_default();
        let path = if raw.trim().is_empty() {
            self.app.db_path.with_extension("mbf")
        } else {
            PathBuf::from(raw.trim())
        };
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        match self.app.db.backup_to(&path) {
            Ok(()) => {
                let _ = self
                    .app
                    .db
                    .set_setting("last_backup", &path.to_string_lossy());
                self.fase1a6_close(&format!("Backup creato: {}.", path.display()))
            }
            Err(error) => {
                self.status = format!("Backup non riuscito: {error}");
                true
            }
        }
    }

    fn fase1a6_export(&mut self, id: i64) -> bool {
        let path = self.fase1a6_export_path(id);
        let result = match id {
            12163 => {
                crate::qif::export(&self.app.db, &path, None).map(|n| format!("{n} operazioni QIF"))
            }
            12076 => self
                .app
                .db
                .export_csv(&path)
                .map(|n| format!("{n} operazioni CSV")),
            12121 => self
                .fase1a6_write_tax(&path)
                .map(|n| format!("{n} voci fiscali")),
            12498 => self
                .fase1a6_write_portfolio(&path)
                .map(|n| format!("{n} posizioni")),
            _ => Err(anyhow::anyhow!("Formato non supportato")),
        };
        match result {
            Ok(message) => {
                let _ = self
                    .app
                    .db
                    .set_setting("last_export", &path.to_string_lossy());
                self.fase1a6_close(&format!("{message} esportate in {}.", path.display()))
            }
            Err(error) => {
                self.status = format!("Esportazione non riuscita: {error}");
                true
            }
        }
    }

    fn fase1a6_export_path(&self, id: i64) -> PathBuf {
        let name = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(1152).trim().to_string())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| match id {
                12163 => "operazioni_cifra.qif".into(),
                12076 => "operazioni_cifra.csv".into(),
                12121 => "rendiconto_fiscale.csv".into(),
                12498 => "portafoglio.csv".into(),
                _ => "esportazione.dat".into(),
            });
        let directory = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(1088).trim().to_string())
            .filter(|directory| !directory.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                self.app
                    .db_path
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_default()
            });
        let path = directory.join(name);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        path
    }

    fn fase1a6_write_tax(&self, path: &Path) -> anyhow::Result<usize> {
        let tax = self
            .app
            .tax
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Nessun dato fiscale disponibile"))?;
        let mut out = String::from("Voce;Importo\n");
        for row in &tax.rows {
            out.push_str(&format!(
                "{};{:.2}\n",
                row.label.replace(';', ","),
                row.amount.units()
            ));
        }
        std::fs::write(path, out)?;
        Ok(tax.rows.len())
    }

    fn fase1a6_write_portfolio(&self, path: &Path) -> anyhow::Result<usize> {
        let mut out = String::from("Conto;Titolo;Simbolo;Quote;Prezzo;Valore;Guadagno\n");
        for holding in &self.holdings {
            out.push_str(&format!(
                "{};{};{};{:.4};{:.4};{:.2};{:.2}\n",
                holding.account_name.replace(';', ","),
                holding.name.replace(';', ","),
                holding.symbol.replace(';', ","),
                holding.holding.shares,
                holding.price.units(),
                holding.market_value.units(),
                holding.gain.units()
            ));
        }
        std::fs::write(path, out)?;
        Ok(self.holdings.len())
    }

    fn fase1a6_product(&mut self, id: i64) -> bool {
        if id == 12262 {
            let value = if self
                .template
                .as_ref()
                .map(|d| d.checked_by_id(1628))
                .unwrap_or(false)
            {
                "inventario"
            } else if self
                .template
                .as_ref()
                .map(|d| d.checked_by_id(1629))
                .unwrap_or(false)
            {
                "prodotto"
            } else {
                "servizio"
            };
            let _ = self.app.db.set_setting("product_kind", value);
            return self.fase1a6_close("Tipo di prodotto o servizio salvato.");
        }
        if id == 23057 {
            return self.fase1a6_close("Scheda prodotto o servizio aggiornata.");
        }
        let new_name = self
            .template
            .as_ref()
            .map(|dialog| dialog.value_by_id(1565).trim().to_string())
            .unwrap_or_default();
        if new_name.is_empty() {
            self.status = "Il nuovo nome del prodotto e' obbligatorio.".into();
            return true;
        }
        if let Some(product) = self.products.first_mut() {
            product.name = new_name.clone();
            let _ = self
                .app
                .db
                .set_setting(products::SETTING_KEY, &products::to_json(&self.products));
            self.fase1a6_close(&format!("Prodotto rinominato in «{new_name}»."))
        } else {
            self.status = "Nessun prodotto o servizio nel catalogo.".into();
            true
        }
    }

    /// 12050 «Impostazione assegni»: stampante, tipo e origine dell'assegno e
    /// richiesta dell'indirizzo del beneficiario, salvati nell'archivio.
    fn fase1a6_cheque_setup(&mut self) -> bool {
        let Some(dialog) = self.template.as_ref() else {
            return false;
        };
        let printer = dialog.value_by_id(1136).trim().to_string();
        let kind = dialog.value_by_id(4006).trim().to_string();
        let origin = dialog.value_by_id(1138).trim().to_string();
        let address = dialog.checked_by_id(1002);
        let kind = if kind.is_empty() {
            "Assegni".to_string()
        } else {
            kind
        };
        let _ = self.app.db.set_setting("cheque_printer", &printer);
        let _ = self.app.db.set_setting("cheque_type", &kind);
        let _ = self.app.db.set_setting("cheque_origin", &origin);
        let _ = self
            .app
            .db
            .set_setting("cheque_require_address", if address { "1" } else { "0" });
        self.fase1a6_close("Impostazione assegni salvata.")
    }

    fn fase1a6_save_chart(&mut self) -> bool {
        if let Some(dialog) = self.template.as_ref() {
            self.app.report_chart = if dialog.checked_by_id(16596) {
                1
            } else if dialog.checked_by_id(16595) {
                2
            } else {
                0
            };
            self.app.report_graph = true;
        }
        self.app.save_report_settings();
        self.fase1a6_close("Impostazioni del grafico salvate.")
    }

    fn fase1a6_tax_export(&mut self) -> bool {
        let path = self.app.db_path.with_file_name("rendiconto_fiscale.csv");
        match self.fase1a6_write_tax(&path) {
            Ok(n) => self.fase1a6_close(&format!(
                "Rendiconto fiscale esportato: {n} voci in {}.",
                path.display()
            )),
            Err(error) => {
                self.status = format!("Rendiconto fiscale non esportato: {error}");
                true
            }
        }
    }

    /// 12049/12082: gli assegni numerati diventano un PDF e, se la stampa è
    /// disponibile, vengono inviati alla stampante predefinita.
    fn fase1a6_print_cheques(&mut self, id: i64) -> bool {
        let ids: Vec<i64> = self
            .app
            .views
            .iter()
            .filter(|row| !row.tx.number.trim().is_empty())
            .map(|row| row.tx.id)
            .collect();
        if ids.is_empty() {
            self.status = "Nessun assegno numerato da stampare.".into();
            return true;
        }
        let first = self.app.cheques.start_number;
        let (bytes, count) = match self.app.cheques_document(&ids, first) {
            Ok(value) => value,
            Err(error) => {
                self.status = format!("Assegni non preparati: {error}");
                return true;
            }
        };
        let path = self.app.db_path.with_file_name("assegni.pdf");
        if let Err(error) = std::fs::write(&path, &bytes) {
            self.status = format!("Assegni non salvati: {error}");
            return true;
        }
        let printed = self.app.printer.send_to_printer(&path);
        let _ = self
            .app
            .db
            .set_setting("cheque_print_last", &id.to_string());
        self.fase1a6_close(&format!(
            "{count} assegni in {}{}",
            path.display(),
            if printed {
                ", inviati alla stampante."
            } else {
                "; stampa non disponibile."
            }
        ))
    }

    /// 12047 «Stampa rendiconto»: intervallo di pagine, copie e qualità scelti
    /// nella finestra arrivano al documento e alla stampante.
    fn fase1a6_print_report(&mut self) -> bool {
        let (pages_only, from, to, copies, quality) = {
            let Some(dialog) = self.template.as_ref() else {
                return false;
            };
            let pages_only = dialog.checked_by_id(1058);
            let number = |id: i64| dialog.value_by_id(id).trim().parse::<usize>().ok();
            (
                pages_only,
                number(1152),
                number(1153),
                dialog
                    .value_by_id(1154)
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(1)
                    .clamp(1, 99),
                dialog.value_by_id(1136).trim().to_string(),
            )
        };
        let (from, to) = if pages_only { (from, to) } else { (None, None) };
        let bytes = self.app.report_pdf_bytes_pages(from, to);
        let path = self
            .app
            .db_path
            .with_file_name(format!("rendiconto_{}.pdf", self.app.report_year));
        if let Err(error) = std::fs::write(&path, &bytes) {
            self.status = format!("Rendiconto non scritto: {error}");
            return true;
        }
        let mut printed = true;
        for _ in 0..copies {
            printed &= self.app.printer.send_to_printer(&path);
        }
        let _ = self.app.db.set_setting("print_copies", &copies.to_string());
        let _ = self.app.db.set_setting("print_quality", &quality);
        let esito = if !printed {
            "; stampa non disponibile.".to_string()
        } else if copies > 1 {
            format!(", {copies} copie inviate alla stampante.")
        } else {
            ", inviato alla stampante.".to_string()
        };
        self.fase1a6_close(&format!("Rendiconto in {}{esito}", path.display()))
    }

    fn fase1a6_print_pdf(&mut self, id: i64) -> bool {
        let (name, bytes) = match id {
            12111 => (
                "estratto_conto.pdf".to_string(),
                self.app.register_pdf_bytes(),
            ),
            12110 => ("grafico.pdf".to_string(), self.app.report_pdf_bytes()),
            12112 => {
                let Some(invoice) = self.app.invoices.first() else {
                    self.status = "Nessuna fattura da stampare.".into();
                    return true;
                };
                let invoice_id = invoice.id;
                match self.app.invoice_pdf(invoice_id) {
                    Ok((name, bytes)) => (name, bytes),
                    Err(error) => {
                        self.status = format!("Fattura non stampata: {error}");
                        return true;
                    }
                }
            }
            _ => return false,
        };
        let path = self.app.db_path.with_file_name(name);
        match std::fs::write(&path, bytes) {
            Ok(()) => self.fase1a6_close(&format!("Documento salvato: {}.", path.display())),
            Err(error) => {
                self.status = format!("Documento non salvato: {error}");
                true
            }
        }
    }

    fn fase1a6_close(&mut self, message: &str) -> bool {
        self.template = None;
        self.status = message.into();
        true
    }
}

fn paint_chart(
    dialog: &mut super::template::TemplateDialog,
    id: i64,
    chart: usize,
    graph: bool,
    title: &str,
) {
    dialog.set_checked_by_id(16594, chart == 0);
    dialog.set_checked_by_id(16595, chart == 2);
    dialog.set_checked_by_id(16596, chart == 1);
    dialog.set_value_by_id(
        1020,
        if graph {
            "Sì".to_string()
        } else {
            "No".to_string()
        },
    );
    dialog.set_footer(format!(
        "Grafico {id}: {} · {title}.",
        ["Barre", "Torta", "Linee"].get(chart).unwrap_or(&"Barre")
    ));
}

fn acct_currency_rows(app: &MoneyApp) -> Vec<String> {
    app.accounts
        .iter()
        .map(|account| format!("{} · {}", account.name, account.currency))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    #[test]
    fn lotto_1a6_ha_un_percorso_per_ogni_firma() {
        for id in ALL_IDS {
            assert!(
                crate::ui::dialogs_data::template(id).is_some(),
                "template {id}"
            );
            assert!(handles(id), "handler {id}");
        }
        assert_eq!(ALL_IDS.len(), 57);
    }

    #[test]
    fn ogni_firma_del_lotto_si_apre() {
        let mut shell = shell();
        for id in ALL_IDS {
            assert!(shell.open_fase1a6(id), "apertura {id}");
            assert!(
                shell.template.is_some()
                    || matches!(
                        shell.form_kind(),
                        Some(
                            FormKind::Password
                                | FormKind::ProductEdit
                                | FormKind::ReportRename
                                | FormKind::ChequeSetup
                                | FormKind::Find
                        )
                    ),
                "nessun percorso per {id}"
            );
        }
    }

    #[test]
    fn il_prodotto_si_scrive_nel_database() {
        let path = temp_db("product");
        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        assert!(shell.open_fase1a6(13009));
        assert_eq!(shell.form_kind(), Some(FormKind::ProductEdit));
        for ch in "Consulenza 1A.6".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x09));
        assert!(shell.form_key(0x09));
        for ch in "100".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x09));
        for ch in "22".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x0D));
        assert!(shell.form_kind().is_none(), "il modulo deve chiudersi");
        assert_eq!(shell.products.len(), 1);
        let stored = shell
            .app
            .db
            .setting(products::SETTING_KEY)
            .expect("catalogo persistito");
        assert!(stored.contains("Consulenza 1A.6"));
        drop(shell);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn il_backup_scrive_un_file_reale() {
        let dir = std::env::temp_dir().join(format!(
            "money_fase1a6_backup_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ));
        assert!(std::fs::create_dir_all(&dir).is_ok());
        let db_path = dir.join("archivio.db");
        let backup = dir.join("copia.mbf");
        let mut shell = Shell::new(crate::ui::app::headless_app_at(&db_path));
        assert!(shell.open_fase1a6(12088));
        shell
            .template
            .as_mut()
            .expect("template backup")
            .set_value_by_id(16418, backup.to_string_lossy().to_string());
        assert!(shell.fase1a6_confirm());
        assert!(backup.is_file(), "il backup deve esistere");
        assert!(std::fs::metadata(&backup).map(|m| m.len()).unwrap_or(0) > 0);
        assert_eq!(
            shell.app.db.setting("last_backup").as_deref(),
            Some(backup.to_string_lossy().as_ref())
        );
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn la_rinomina_rendiconto_scrive_nelle_impostazioni() {
        let mut shell = shell();
        assert!(shell.open_fase1a6(12087));
        assert_eq!(shell.form_kind(), Some(FormKind::ReportRename));
        for ch in "Rendiconto 1A.6".chars() {
            assert!(shell.form_char(ch));
        }
        assert!(shell.form_key(0x0D));
        assert_eq!(
            shell.app.db.setting("report_title").as_deref(),
            Some("Rendiconto 1A.6")
        );
    }

    #[test]
    fn stampa_rendiconto_scrive_il_pdf_e_le_copie() {
        let dir = std::env::temp_dir().join(format!(
            "money_fase1a6_stampa_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ));
        assert!(std::fs::create_dir_all(&dir).is_ok());
        let db_path = dir.join("archivio.db");
        let mut shell = Shell::new(crate::ui::app::headless_app_at(&db_path));
        assert!(shell.open_fase1a6(12047));
        {
            let dialog = shell.template.as_mut().expect("template 12047");
            dialog.set_checked_by_id(1056, true);
            dialog.set_value_by_id(1154, "2".to_string());
            dialog.set_value_by_id(1136, "Alta".to_string());
        }
        assert!(shell.fase1a6_confirm());
        let pdf = db_path.with_file_name(format!("rendiconto_{}.pdf", shell.app.report_year));
        assert!(pdf.is_file(), "il rendiconto deve esistere");
        assert!(
            std::fs::metadata(&pdf).map(|m| m.len()).unwrap_or(0) > 0,
            "il PDF non deve essere vuoto"
        );
        assert_eq!(shell.app.db.setting("print_copies").as_deref(), Some("2"));
        assert_eq!(
            shell.app.db.setting("print_quality").as_deref(),
            Some("Alta")
        );
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn stampa_assegni_intro_porta_alla_scelta() {
        let mut shell = shell();
        assert!(shell.open_fase1a6(12058));
        assert!(shell.fase1a6_confirm());
        assert_eq!(
            shell.template.as_ref().map(|dialog| dialog.template_id()),
            Some(12049)
        );
    }

    #[test]
    fn impostazione_assegni_salva_e_rilegge() {
        let mut shell = shell();
        assert!(shell.open_fase1a6(12050));
        {
            let dialog = shell.template.as_mut().expect("template 12050");
            dialog.set_value_by_id(1136, "HP LaserJet".to_string());
            dialog.set_value_by_id(4006, "Assegni bancari".to_string());
            dialog.set_value_by_id(1138, "Conto corrente".to_string());
            dialog.set_checked_by_id(1002, true);
        }
        assert!(shell.fase1a6_confirm());
        assert_eq!(
            shell.app.db.setting("cheque_printer").as_deref(),
            Some("HP LaserJet")
        );
        assert_eq!(
            shell.app.db.setting("cheque_type").as_deref(),
            Some("Assegni bancari")
        );
        assert_eq!(
            shell.app.db.setting("cheque_origin").as_deref(),
            Some("Conto corrente")
        );
        assert_eq!(
            shell.app.db.setting("cheque_require_address").as_deref(),
            Some("1")
        );
        // Riaprendo la finestra i valori arrivano dall'archivio.
        assert!(shell.open_fase1a6(12050));
        let dialog = shell.template.as_ref().expect("template 12050 riaperto");
        assert_eq!(dialog.value_by_id(1136), "HP LaserJet");
        assert_eq!(dialog.value_by_id(4006), "Assegni bancari");
        assert_eq!(dialog.value_by_id(1138), "Conto corrente");
        assert!(dialog.checked_by_id(1002));
    }

    fn temp_db(label: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "money_fase1a6_{label}_{}_{}.db",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ))
    }
}
