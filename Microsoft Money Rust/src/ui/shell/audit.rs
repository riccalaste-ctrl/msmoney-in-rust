//! audit — verifica che ogni rettangolo cliccabile faccia qualcosa.
//!
//! Il guscio disegna con GDI: per sapere quali controlli esistono davvero
//! bisogna dipingere la pagina. L'audit la dipinge su un DC in memoria, senza
//! aprire finestre, e legge lo stesso registro `Hits` che usa il clic vero.
//! Un controllo con esito `Disabled` è un morto: o si collega a una funzione,
//! o si toglie dal registro e si disegna spento.
//!
//! Con `MONEY_AUDIT_SHOTS=cartella` salva anche un BMP per pagina, con i
//! bordi di `MONEY_HITS` accesi: è la prova visiva che i collegamenti dipinti
//! hanno un rettangolo. Nella stessa cartella salva un BMP pulito per ognuno
//! dei 39 moduli, aperto con `open_form` e dipinto dallo stesso `paint_form`
//! della finestra: è la prova visiva del layout delle schede.

use super::commands::{MenuAction, Outcome};
use super::gdi;
use super::*;
use std::path::{Path, PathBuf};

pub struct AuditReport {
    pub pages: usize,
    pub controls: usize,
    pub forms: usize,
    /// Voci del menu storico (esclusi i 676 template del catalogo).
    pub menus: usize,
    /// Voci del catalogo «Finestre originali».
    pub catalog: usize,
    pub findings: Vec<String>,
    pub matrix: Vec<String>,
}

impl Shell {
    pub(super) fn audit_clicks(&mut self) -> AuditReport {
        let pages = [
            Page::Home,
            Page::Accounts,
            Page::Register,
            Page::Scheduled,
            Page::Calendar,
            Page::Beneficiaries,
            Page::DebtPlan,
            Page::Transactions,
            Page::Categories,
            Page::Budget,
            Page::Portfolio,
            Page::Investments,
            Page::Loans,
            Page::Billing,
            Page::Planning,
            Page::Scenarios,
            Page::Invoices,
            Page::Reports,
            Page::Tools,
        ];
        let shots = std::env::var_os("MONEY_AUDIT_SHOTS").map(PathBuf::from);
        if shots.is_some() {
            // I bordi colorati sono la parte visibile dell'audit: un testo che
            // sembra un collegamento e non ha bordo è un controllo morto.
            std::env::set_var("MONEY_HITS", "1");
            if let Some(dir) = &shots {
                let _ = std::fs::create_dir_all(dir);
            }
        }
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        self.client = client;
        // La cattura certificata della Panoramica è la vista Base. L'audit
        // controlla quella, poi ripristina la scelta dell'utente; le altre due
        // viste restano provate dal comando `ViewMode`.
        let original_view_mode = self.app.view_mode;
        self.app.view_mode = 0;
        let mut report = AuditReport {
            pages: pages.len(),
            controls: 0,
            forms: 0,
            menus: 0,
            catalog: 0,
            findings: Vec::new(),
            matrix: Vec::new(),
        };
        unsafe {
            let screen = GetDC(0);
            let back = Back::new(screen, (client.right, client.bottom));
            match &back {
                Some(back) => {
                    for (position, page) in pages.into_iter().enumerate() {
                        // Una prova può aver lasciato aperto un modulo o un
                        // template: se restasse a video coprirebbe la pagina e
                        // l'audit conterebbe solo i suoi tre controlli.
                        self.form = None;
                        self.template = None;
                        if page == Page::Register {
                            self.seed_register_account();
                        }
                        if page == Page::Scheduled {
                            self.seed_scheduled();
                        }
                        self.switch_to(page);
                        self.hits.clear();
                        gdi::begin_painted();
                        self.paint_scene(back.dc, client);
                        let painted = gdi::take_painted();
                        gdi::end_painted();
                        if let Some(dir) = &shots {
                            let name = if page.title().is_empty() {
                                format!("pagina-{position:02}.bmp")
                            } else {
                                format!(
                                    "{position:02}-{}.bmp",
                                    page.title().to_lowercase().replace(' ', "-")
                                )
                            };
                            if let Err(err) = save_bmp(back, &dir.join(name)) {
                                report
                                    .findings
                                    .push(format!("{}: cattura non salvata: {err}", page.title()));
                            }
                        }
                        let detail = std::env::var_os("MONEY_AUDIT_DETAIL").is_some();
                        // Due controlli possono condividere lo stesso `Act`
                        // (per esempio «Effettuare pagamenti» nella colonna e
                        // «Elenco scadenze» nella pagina): il controllo va
                        // fatto su entrambe le etichette, non solo sul primo
                        // atto incontrato. Le righe ripetute della stessa
                        // tabella restano una sola prova, perché hanno anche
                        // la stessa etichetta.
                        let mut seen: Vec<(Act, &'static str)> = Vec::new();
                        for hit in self.hits.all() {
                            if detail {
                                println!(
                                    "{}|{}|{}|{:?}|{},{},{},{}",
                                    page.title(),
                                    hit.label,
                                    hit.act.label(),
                                    hit.act.outcome(),
                                    hit.left,
                                    hit.top,
                                    hit.right,
                                    hit.bottom
                                );
                            }
                            if hit.label.trim().is_empty() {
                                report.findings.push(format!(
                                    "{}: un'area cliccabile non dichiara l'etichetta",
                                    page.title()
                                ));
                            }
                            let key = (hit.act, hit.label);
                            if seen.contains(&key) {
                                continue;
                            }
                            seen.push(key);
                            if hit.right <= hit.left || hit.bottom <= hit.top {
                                report.findings.push(format!(
                                    "{}: «{}» ha un rettangolo vuoto",
                                    page.title(),
                                    hit.label
                                ));
                            }
                            match hit.act.outcome() {
                                Outcome::Disabled => report.findings.push(format!(
                                    "{}: «{}» è cliccabile ma non fa nulla",
                                    page.title(),
                                    hit.label
                                )),
                                Outcome::Message
                                    if !matches!(
                                        hit.act,
                                        Act::About
                                            | Act::OnlineMissing(_)
                                            | Act::OnlineService(_)
                                            | Act::HelpTopic(_)
                                    ) =>
                                {
                                    report.findings.push(format!(
                                        "{}: «{}» mostra solo un messaggio",
                                        page.title(),
                                        hit.label
                                    ))
                                }
                                _ => {}
                            }
                        }
                        report.controls += seen.len();
                        audit_painted(page.title(), &painted, &self.hits, &mut report.findings);
                        audit_sidebar(&self.hits, &mut report.findings);
                        // Verifica la destinazione, non solo l'esistenza del
                        // rettangolo. Un `OpenForm` che non apre il modulo
                        // promesso e un `Navigate` che finisce altrove sono
                        // difetti anche se il clic "fa qualcosa".
                        for (act, _) in &seen {
                            let expected_form = if *act == Act::PrintPage
                                && !matches!(page, Page::Register | Page::Reports | Page::Budget)
                            {
                                None
                            } else {
                                act.expected_form()
                            };
                            if let Some(kind) = expected_form {
                                self.form = None;
                                self.template = None;
                                self.switch_to(page);
                                self.activate(*act);
                                if self.form_kind() != Some(kind) {
                                    let actual =
                                        self.form_kind().map(|k| k.name()).unwrap_or("nessuno");
                                    report.findings.push(format!(
                                        "{}: «{}» doveva aprire «{}», ha aperto {}",
                                        page.title(),
                                        act.label(),
                                        kind.name(),
                                        actual
                                    ));
                                }
                                self.form = None;
                            }
                            if let Some(expected) = act.expected_page() {
                                self.form = None;
                                self.template = None;
                                self.switch_to(page);
                                self.activate(*act);
                                if self.page != expected {
                                    report.findings.push(format!(
                                        "{}: «{}» doveva portare a «{}», è finito su «{}»",
                                        page.title(),
                                        act.label(),
                                        expected.title(),
                                        self.page.title()
                                    ));
                                }
                            }
                            if let Act::TemplateOpen(id) = act {
                                self.template = None;
                                self.activate(*act);
                                let actual = self.template.as_ref().map(|d| d.template_id());
                                if actual != Some(*id) {
                                    report.findings.push(format!(
                                        "{}: «{}» doveva aprire il template {id}, ha aperto {actual:?}",
                                        page.title(),
                                        act.label()
                                    ));
                                }
                                self.template = None;
                            }
                            // La prova successiva parte dalla pagina, non dal
                            // modulo che questa ha aperto.
                            self.form = None;
                            self.template = None;
                            // Prova che un comando `Mutate` scriva davvero
                            // nell'archivio. `ViewMode` salva `view_mode` nelle
                            // impostazioni: è la scrittura più antica e
                            // reversibile, quindi non serve un archivio usa e
                            // getta per ogni pagina.
                            if let Act::ViewMode(mode) = act {
                                let target = (*mode).min(2);
                                if target != self.app.view_mode {
                                    let original = self.app.view_mode;
                                    self.activate(Act::ViewMode(target));
                                    let stored = self.app.db.setting("view_mode");
                                    let expected = target.to_string();
                                    if self.app.view_mode != target
                                        || stored.as_deref() != Some(expected.as_str())
                                    {
                                        report.findings.push(format!(
                                            "{}: «{} (vista {target})» doveva scrivere view_mode={target}, ha lasciato view_mode={} e impostazione {:?}",
                                            page.title(),
                                            act.label(),
                                            self.app.view_mode,
                                            stored
                                        ));
                                    }
                                    self.app.view_mode = original;
                                    let _ =
                                        self.app.db.set_setting("view_mode", &original.to_string());
                                }
                            }
                        }
                        self.form = None;
                        self.template = None;
                        self.switch_to(page);
                    }
                    // I moduli sono finestre dipinte a mano: senza questa
                    // passata i loro pulsanti non entrano mai nel registro
                    // dell'audit, ed è proprio lì che è nato il difetto dello
                    // sblocco.
                    // Le catture dei moduli non devono portare i bordi di
                    // `MONEY_HITS`: sono una prova di layout, non un'audit dei
                    // rettangoli. Le pagine sono già state salvate con i bordi.
                    if shots.is_some() {
                        std::env::remove_var("MONEY_HITS");
                    }
                    for (form_index, kind) in FormKind::ALL.into_iter().enumerate() {
                        self.form = None;
                        self.template = None;
                        self.security = None;
                        let page = Self::audit_form_page(kind);
                        self.switch_to(page);
                        if page == Page::Register {
                            self.seed_register_account();
                        }
                        if page == Page::Scheduled && self.scheduled.is_empty() {
                            self.seed_scheduled();
                        }
                        if kind == FormKind::ImportReport {
                            // Il rapportino è la risposta a un'importazione:
                            // senza il file di prova la scheda resta vuota.
                            if let Ok(path) = write_qif_fixture() {
                                self.import_qif_path(&path);
                            }
                        } else {
                            let target = self.audit_form_target(kind);
                            self.open_form(kind, target);
                        }
                        self.hits.clear();
                        self.paint_scene(back.dc, client);
                        if let Some(dir) = &shots {
                            let slug: String = kind
                                .name()
                                .to_lowercase()
                                .chars()
                                .map(|ch| if ch.is_alphanumeric() { ch } else { '-' })
                                .collect();
                            let slug = slug.trim_matches('-').to_string();
                            let name = format!(
                                "modale-{:02}-{slug}.bmp",
                                form_index + 1
                            );
                            if let Err(err) = save_bmp(back, &dir.join(name)) {
                                report.findings.push(format!(
                                    "modulo {}: cattura non salvata: {err}",
                                    kind.name()
                                ));
                            }
                        }
                        report.forms += 1;
                        for (label, act) in [("OK", Act::FormOk), ("Annulla", Act::FormCancel)] {
                            match self.hits.all().iter().find(|hit| hit.act == act) {
                                Some(hit) => {
                                    let x = (hit.left + hit.right) / 2;
                                    let y = (hit.top + hit.bottom) / 2;
                                    if self.hits.at(x, y) != Some(act) {
                                        report.findings.push(format!(
                                            "modulo {}: «{}» non è raggiungibile dal suo centro",
                                            kind.name(),
                                            label
                                        ));
                                    }
                                }
                                None => report.findings.push(format!(
                                    "modulo {}: manca il pulsante «{}»",
                                    kind.name(),
                                    label
                                )),
                            }
                        }
                        self.form = None;
                    }
                    if shots.is_some() {
                        std::env::set_var("MONEY_HITS", "1");
                    }
                    // La finestra originale più importante: «Informazioni su
                    // Microsoft Money». Si disegna con i controlli veri e la
                    // conferma spenta, accanto alle catture delle pagine.
                    if shots.is_some() && self.open_template_id(12000) {
                        self.hits.clear();
                        self.paint_scene(back.dc, client);
                        if let Some(dir) = &shots {
                            let _ = save_bmp(back, &dir.join("99-informazioni.bmp"));
                        }
                        self.template = None;
                    }
                }
                None => report
                    .findings
                    .push("impossibile creare il DC in memoria per l'audit".into()),
            }
            ReleaseDC(0, screen);
        }
        let (matrix, findings) = self.reachability();
        report.matrix = matrix;
        report.findings.extend(findings);
        let (menu_findings, menus, catalog) = audit_menu();
        report.menus = menus;
        report.catalog = catalog;
        report.findings.extend(menu_findings);
        self.app.view_mode = original_view_mode;
        report
    }
}

/// Il menu vero è la prova che non esiste una voce accesa senza handler. Il
/// catalogo è compreso: ogni sua voce deve aprire un template esistente.
fn audit_painted(
    page: &str,
    texts: &[super::gdi::PaintedText],
    hits: &super::paint::Hits,
    findings: &mut Vec<String>,
) {
    // Un'etichetta Body che usa il vocabolario dei comandi è un controllo
    // dipinto, non una didascalia. Il registro degli hit non la conosce
    // perché non è passata da `flat_button`/`link`: qui la vediamo.
    // Verbi con cui i controlli dipinti iniziano. Non basta una parola
    // contenuta in una frase descrittiva («registrati», «investimenti»): un
    // comando si riconosce dall'inizio dell'etichetta e dalla lunghezza.
    const PREFIXES: &[&str] = &[
        "personalizza",
        "analizza",
        "pagamenti scaduti",
        "riconcilia",
        "preleva",
        "mostra moduli",
        "vai a",
        "visualizza",
        "aggiungi",
        "aggiungere",
        "registra",
        "aggiorna",
        "modifica",
        "elimina",
        "calcola",
        "cerca",
        "stampa",
        "esporta",
        "importa",
        "salva",
        "chiudi",
        "annulla",
        "scegli",
        "apri",
        "ripristina",
        "backup",
        "opzioni",
        "calcolatrice",
        "trova",
        "ricevi",
        "prevedi",
        "verifica",
        "imposta",
        "crea",
        "ordina",
        "utilizza",
        "immetti",
        "effettua",
        "collega",
        "disconnetti",
        "accedi",
        "cambia",
        "sincronizza",
        "invia",
        "seleziona",
        "gestisci",
    ];
    for text in texts {
        if !matches!(text.style, Style::Body | Style::Toolbar) {
            continue;
        }
        // Un pulsante spento è dichiarato tale dal grigio del suo inchiostro:
        // non è un controllo morto, è un controllo volutamente disabilitato.
        if text.color == 0x008E_949E || text.label.trim().len() > 42 {
            continue;
        }
        let lower = text.label.to_lowercase();
        // «Visualizza: tutte, per data» è lo stato del registro, non un
        // collegamento: il registro non ha una seconda vista da aprire.
        if lower.starts_with("visualizza:") {
            continue;
        }
        if !PREFIXES.iter().any(|prefix| starts_command(&lower, prefix)) {
            continue;
        }
        let covered = hits.all().iter().any(|hit| {
            hit.left <= text.right + 2
                && hit.right >= text.left - 2
                && hit.top <= text.bottom + 2
                && hit.bottom >= text.top - 2
        });
        if !covered {
            findings.push(format!(
                "{page}: «{}» è dipinto come controllo ma non ha un'area cliccabile",
                text.label
            ));
        }
    }
}

/// Destinazione attesa dei comandi della cornice, indipendente dalla tabella
/// `Act -> destinazione`. Se qualcuno rimappa una voce della barra laterale su
/// una pagina generica, il confronto cade qui anche quando il clic "fa
/// qualcosa".
#[derive(Clone, Copy)]
enum SidebarExpect {
    Form(FormKind),
    Message,
    Mutate,
    Forecast,
    Template(i64),
    Any(&'static [SidebarExpect]),
}

const SIDEBAR_EXPECT: &[(&str, SidebarExpect)] = &[
    ("Imposta conti", SidebarExpect::Form(FormKind::AccountNew)),
    ("Ricevi estratti conto in", SidebarExpect::Message),
    ("Effettua pagamenti", SidebarExpect::Message),
    ("Riconcilia conto", SidebarExpect::Form(FormKind::Reconcile)),
    ("Trova operazione", SidebarExpect::Form(FormKind::Find)),
    ("Crea fattura", SidebarExpect::Form(FormKind::InvoiceNew)),
    (
        "Ordina elenco conti per",
        SidebarExpect::Any(&[
            SidebarExpect::Mutate,
            SidebarExpect::Form(FormKind::PortfolioView),
            SidebarExpect::Template(25605),
        ]),
    ),
    ("Prevedi saldo conto", SidebarExpect::Forecast),
    ("Verifica effettuazione", SidebarExpect::Message),
    (
        "Imposta pagamenti e",
        SidebarExpect::Form(FormKind::ScheduledNew),
    ),
    ("Visualizza dettagli dei", SidebarExpect::Template(12022)),
    (
        "Crea piano di debito",
        SidebarExpect::Form(FormKind::LoanTerms),
    ),
    (
        "Aggiungere un'operazione all'elenco",
        SidebarExpect::Form(FormKind::TxNew),
    ),
    (
        "Registrare un'operazione",
        SidebarExpect::Form(FormKind::TxNew),
    ),
];

fn satisfies(act: Act, expect: SidebarExpect) -> bool {
    match expect {
        SidebarExpect::Form(kind) => act.expected_form() == Some(kind),
        SidebarExpect::Message => act.outcome() == Outcome::Message,
        SidebarExpect::Mutate => act.outcome() == Outcome::Mutate,
        SidebarExpect::Forecast => act == Act::Forecast,
        SidebarExpect::Template(id) => matches!(act, Act::TemplateOpen(got) if got == id),
        SidebarExpect::Any(options) => options.iter().any(|option| satisfies(act, *option)),
    }
}

fn audit_sidebar(hits: &super::paint::Hits, findings: &mut Vec<String>) {
    for (label, expected) in SIDEBAR_EXPECT {
        for hit in hits.all().iter().filter(|hit| hit.label == *label) {
            if !satisfies(hit.act, *expected) {
                findings.push(format!(
                    "cornice: «{}» non porta alla destinazione attesa (act {:?})",
                    label, hit.act
                ));
            }
        }
    }
}

/// Il verbo deve essere una parola intera: «personalizzati» non è il comando
/// «Personalizza...», mentre «Personalizza...» e «Modifica dettagli» lo sono.
fn starts_command(label: &str, prefix: &str) -> bool {
    if !label.starts_with(prefix) {
        return false;
    }
    label[prefix.len()..]
        .chars()
        .next()
        .map(|next| !next.is_alphanumeric())
        .unwrap_or(true)
}

fn audit_menu() -> (Vec<String>, usize, usize) {
    let mut findings = Vec::new();
    let mut menus = 0;
    let mut catalog = 0;
    for (id, label) in window::menu_spec() {
        if commands::menu_action(CMD_BASE + id).is_none() {
            findings.push(format!("menu specifica: {id} «{label}» senza handler"));
        }
    }
    for command in window::menu_ids() {
        if command >= CMD_BASE + commands::TEMPLATE_MENU_BASE {
            catalog += 1;
        } else {
            menus += 1;
        }
        match commands::menu_action(command) {
            Some(MenuAction::Act(Act::TemplateOpenIndex(index)))
                if command >= CMD_BASE + commands::TEMPLATE_MENU_BASE =>
            {
                if crate::ui::dialogs_data::templates().get(index).is_none() {
                    findings.push(format!("menu catalogo: indice {index} assente"));
                }
            }
            Some(_) => {}
            None => findings.push(format!("menu: id {} senza handler", command - CMD_BASE)),
        }
    }
    // La destinazione delle voci «Vai a» è verificata qui con una tabella
    // indipendente da `menu_action`: se qualcuno rimappa un id, il gate cade.
    const NAV: &[(usize, Page)] = &[
        (200, Page::Home),
        (201, Page::Accounts),
        (203, Page::Scheduled),
        (210, Page::Billing),
        (208, Page::Investments),
        (206, Page::Planning),
        (205, Page::Categories),
        (211, Page::Reports),
    ];
    for (id, expected) in NAV {
        match commands::menu_action(CMD_BASE + *id) {
            Some(MenuAction::Act(Act::Go(page))) if page == *expected => {}
            other => findings.push(format!(
                "menu: id {id} doveva portare a «{}», ha {:?}",
                expected.title(),
                other
            )),
        }
    }
    (findings, menus, catalog)
}

#[derive(Clone, Copy)]
enum Step {
    Menu(usize),
    Go(Page),
    Act(Act),
    /// Mostra i moduli dell'area operazioni del registro: è lo stato che
    /// l'utente ottiene spuntando la casella, senza dipendere dal fatto che
    /// una rotta precedente l'abbia già acceso.
    ShowEntry,
    Open(FormKind),
    /// Apre il Registro su un conto che ha almeno un movimento, così le
    /// intestazioni e le righe vengono davvero dipinte e raccolte in `Hits`.
    RegisterWithData,
    SeedScheduled,
    ImportQifFixture,
    UnlockFixture,
    MnyPasswordFixture,
}

fn page_name(page: Page) -> &'static str {
    if page == Page::Billing {
        "Fatturazione"
    } else {
        page.title()
    }
}

fn menu_name(id: usize) -> &'static str {
    match id {
        200 => "Panoramica",
        201 => "Conti",
        203 => "Pagamenti",
        205 => "Categorie",
        206 => "Pianificazione",
        208 => "Investimenti",
        210 => "Fatturazione",
        211 => "Rendiconti",
        3001 => "Trova e sostituisci",
        3005 => "Strumenti",
        3006 => "Calcolatrice",
        3007 => "Opzioni",
        3008 => "Fatture e IVA",
        3018 => "Stampa",
        3019 => "Nuovo file",
        3020 => "Password",
        3024 => "Imposta stampante",
        3025 => "Suggerimenti",
        3033 => "Scegli conti preferiti",
        _ => "menu",
    }
}

fn step_path(step: &Step) -> String {
    match step {
        Step::Menu(id) => menu_name(*id).to_string(),
        Step::Go(page) => page_name(*page).to_string(),
        Step::Act(act) => act.label().to_string(),
        Step::ShowEntry => "Mostra moduli operazione".to_string(),
        Step::Open(kind) => kind.name().to_string(),
        Step::RegisterWithData => "Conto con operazioni".to_string(),
        Step::SeedScheduled => "Nuova scadenza > salva".to_string(),
        Step::ImportQifFixture => "Importa QIF (file di prova)".to_string(),
        Step::UnlockFixture => "Avvio con archivio protetto (fixture)".to_string(),
        Step::MnyPasswordFixture => "Apri .mny protetto (fixture)".to_string(),
    }
}

fn route_path(steps: &[Step]) -> String {
    steps.iter().map(step_path).collect::<Vec<_>>().join(" > ")
}

fn page_steps(page: Page) -> Vec<Step> {
    match page {
        Page::Home => vec![Step::Menu(200)],
        Page::Accounts => vec![Step::Menu(201)],
        // Il registro si apre dal conto scelto in Conti, non da una voce
        // generica della Panoramica.
        Page::Register => vec![
            Step::Menu(201),
            Step::Go(Page::Register),
            // Dopo il collegamento che apre il Registro scelto, si passa a un
            // conto che ha movimenti: così l'audit dipinge intestazioni e righe.
            // L'ordine inverso farebbe scegliere di nuovo il conto vuoto al
            // passo `Go`.
            Step::RegisterWithData,
        ],
        Page::Scheduled => vec![Step::Menu(203)],
        Page::Calendar => vec![Step::Menu(203), Step::Go(Page::Calendar)],
        Page::Beneficiaries => vec![Step::Menu(203), Step::Go(Page::Beneficiaries)],
        Page::DebtPlan => vec![Step::Menu(203), Step::Go(Page::DebtPlan)],
        // «Immetti operazioni» nell'area Investimenti apre l'elenco completo.
        Page::Transactions => vec![Step::Menu(208), Step::Go(Page::Transactions)],
        Page::Categories => vec![Step::Menu(205)],
        Page::Budget => vec![Step::Menu(200), Step::Go(Page::Budget)],
        Page::Portfolio => vec![Step::Menu(208), Step::Act(Act::InvestTab(0))],
        Page::Investments => vec![Step::Menu(208)],
        Page::Loans => vec![Step::Menu(3005), Step::Go(Page::Loans)],
        Page::Billing => vec![Step::Menu(210)],
        Page::Planning => vec![Step::Menu(206)],
        Page::Scenarios => vec![Step::Menu(206), Step::Go(Page::Scenarios)],
        Page::Invoices => vec![Step::Menu(3008)],
        Page::Reports => vec![Step::Menu(211)],
        Page::Tools => vec![Step::Menu(3005)],
    }
}

/// Percorso concreto per ogni modulo. Il primo elemento è la pagina, il
/// secondo il controllo dipinto che apre il modulo. `external` indica una
/// apertura che richiede un file o un archivio protetto scelto dall'utente:
/// non è un difetto, ma non è verificabile su un archivio temporaneo.
fn form_steps(kind: FormKind) -> (Vec<Step>, String, bool) {
    use FormKind::*;
    let direct = |page: Page| {
        let mut steps = page_steps(page);
        steps.push(Step::Open(kind));
        let path = format!("{} > {}", route_path(&page_steps(page)), kind.name());
        (steps, path, false)
    };
    let menu = |id: usize| (vec![Step::Menu(id)], menu_name(id).to_string(), false);
    match kind {
        AccountNew => direct(Page::Investments),
        ScheduledNew => direct(Page::Scheduled),
        ScheduledPay => {
            let mut steps = page_steps(Page::Scheduled);
            steps.push(Step::SeedScheduled);
            steps.push(Step::Open(kind));
            (
                steps,
                "Pagamenti > Nuova scadenza > salva > Registra pagamento".into(),
                false,
            )
        }
        TxNew => direct(Page::Register),
        TxEdit => {
            let base = page_steps(Page::Register);
            let mut steps = base.clone();
            steps.push(Step::ShowEntry);
            steps.push(Step::Open(kind));
            (
                steps,
                format!(
                    "{} > Mostra moduli operazione > {}",
                    route_path(&base),
                    kind.name()
                ),
                false,
            )
        }
        CategoryNew | CategoryEdit => direct(Page::Categories),
        BudgetEdit | AutoBudget => direct(Page::Budget),
        PriceEdit | TradeNew | HoldingEdit | PortfolioView => direct(Page::Portfolio),
        SecurityNew => {
            let mut steps = page_steps(Page::Investments);
            steps.push(Step::Act(Act::InvestTab(1)));
            steps.push(Step::Open(kind));
            (
                steps,
                "Investimenti > Conti > Registra attività speciale".into(),
                false,
            )
        }
        LoanTerms | LoanAdjust => direct(Page::Loans),
        ReportSetup | ReportRename => direct(Page::Reports),
        ImportReport => (
            vec![Step::ImportQifFixture],
            "Strumenti > Importa QIF > file di prova".into(),
            false,
        ),
        PrintPreview => (
            {
                let mut steps = page_steps(Page::Register);
                steps.push(Step::Menu(3018));
                steps
            },
            "Registro dei conti > Stampa".into(),
            false,
        ),
        InvoiceNew | InvoiceSetup => direct(Page::Billing),
        PartyNew => direct(Page::Invoices),
        ProductEdit => {
            let mut steps = page_steps(Page::Invoices);
            steps.push(Step::Act(Act::InvoiceTab(3)));
            steps.push(Step::Open(kind));
            (
                steps,
                "Fatture e IVA > Prodotti e servizi > Nuovo prodotto".into(),
                false,
            )
        }
        FavoriteAccount => menu(3033),
        FinancialPlan => direct(Page::Planning),
        Options => menu(3007),
        Find => menu(3001),
        Reconcile => direct(Page::Accounts),
        Calculator => menu(3006),
        Split => direct(Page::Transactions),
        ChequeSetup | PrintCheques => {
            let base = page_steps(Page::Register);
            let mut steps = base.clone();
            steps.push(Step::ShowEntry);
            steps.push(Step::Open(kind));
            (
                steps,
                format!(
                    "{} > Mostra moduli operazione > {}",
                    route_path(&base),
                    kind.name()
                ),
                false,
            )
        }
        Printer => menu(3024),
        Advice => menu(3025),
        NewFile => menu(3019),
        Password => menu(3020),
        Unlock => (
            vec![Step::UnlockFixture],
            "Avvio con archivio protetto (fixture)".into(),
            false,
        ),
        MnyPassword => (
            vec![Step::MnyPasswordFixture],
            "File > Apri file .mny protetto (fixture)".into(),
            false,
        ),
    }
}

fn fixture_path(extension: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "money2000-audit-{}-{}.{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed),
        extension
    ))
}

fn write_qif_fixture() -> Result<PathBuf, String> {
    let path = fixture_path("qif");
    std::fs::write(
        &path,
        "!Type:Bank\nD10/08/2000\nT-12,34\nPProva audit\nMSpesa\nLAlimentari\n^\n",
    )
    .map_err(|e| format!("fixture QIF non scritta: {e}"))?;
    Ok(path)
}

fn write_protected_mny_fixture() -> Result<PathBuf, String> {
    let source = PathBuf::from("assets/sample.mny");
    let data = std::fs::read(&source)
        .map_err(|e| format!("fixture .mny non letta ({}): {e}", source.display()))?;
    let protected = crate::mny_crypt::protect(&data, "prova2000", [9, 8, 7, 6, 5, 4, 3, 2]);
    let path = fixture_path("mny");
    std::fs::write(&path, protected).map_err(|e| format!("fixture .mny non scritta: {e}"))?;
    Ok(path)
}

impl Shell {
    /// Sceglie il primo conto che ha almeno un movimento. Serve all'audit per
    /// non misurare il Registro vuoto del conto «Registro fatture»: le
    /// intestazioni e le righe esistono solo quando la griglia ha dati.
    fn seed_register_account(&mut self) -> bool {
        let id = self
            .app
            .accounts
            .iter()
            .find(|account| {
                self.app
                    .db
                    .transactions(&TxFilter {
                        account_id: Some(account.id),
                        ..Default::default()
                    })
                    .map(|rows| !rows.is_empty())
                    .unwrap_or(false)
            })
            .map(|account| account.id);
        match id {
            Some(id) => {
                self.account = Some(id);
                self.load_register();
                true
            }
            None => false,
        }
    }

    fn open_unlock_fixture(&mut self) {
        self.app.set_password(Some("audit-pass"));
        self.app.locked = true;
        self.open_form(FormKind::Unlock, 0);
    }

    /// Pagina su cui il modulo compare nel percorso di prodotto. Serve alla
    /// cattura: la stessa scheda sopra il Registro o sopra Fatturazione
    /// racconta il contesto giusto, e l'anteprima di stampa usa il registro
    /// vero invece del rendiconto generico.
    fn audit_form_page(kind: FormKind) -> Page {
        use FormKind::*;
        match kind {
            AccountNew | SecurityNew => Page::Investments,
            ScheduledNew | ScheduledPay => Page::Scheduled,
            TxNew | TxEdit | ChequeSetup | PrintCheques | PrintPreview => Page::Register,
            CategoryNew | CategoryEdit => Page::Categories,
            BudgetEdit | AutoBudget => Page::Budget,
            PriceEdit | TradeNew | HoldingEdit | PortfolioView => Page::Portfolio,
            LoanTerms | LoanAdjust => Page::Loans,
            ReportSetup | ReportRename => Page::Reports,
            ImportReport | Options | Find | Calculator | Printer | Advice | NewFile | Password => {
                Page::Tools
            }
            InvoiceNew | InvoiceSetup => Page::Billing,
            PartyNew | ProductEdit => Page::Invoices,
            Reconcile => Page::Accounts,
            Split => Page::Transactions,
            FinancialPlan => Page::Planning,
            FavoriteAccount | Unlock | MnyPassword => Page::Home,
        }
    }

    /// Sceglie un record reale per le maschere di modifica. La cattura non
    /// deve mostrare una «Modifica operazione» vuota o una categoria senza
    /// nome: il percorso di prodotto parte sempre da una riga scelta.
    fn audit_form_target(&self, kind: FormKind) -> i64 {
        match kind {
            FormKind::TxEdit => self
                .app
                .db
                .transactions(&TxFilter::default())
                .ok()
                .and_then(|rows| {
                    let today = crate::model::today();
                    rows.into_iter()
                        .find(|row| {
                            row.tx.date <= today
                                && !row.tx.amount.is_zero()
                                && !row.tx.payee.trim().is_empty()
                        })
                        .map(|row| row.tx.id)
                })
                .unwrap_or(0),
            FormKind::CategoryEdit => self
                .categories
                .iter()
                .find(|category| category.kind == crate::model::CategoryKind::Expense)
                .map(|category| category.id)
                .unwrap_or(0),
            FormKind::BudgetEdit => self
                .categories
                .iter()
                .find(|category| {
                    self.app
                        .db
                        .budget_amount(category.id, &self.budget_month)
                        .map(|amount| !amount.is_zero())
                        .unwrap_or(false)
                })
                .map(|category| category.id)
                .unwrap_or(0),
            FormKind::ScheduledPay => self
                .scheduled
                .first()
                .map(|scheduled| scheduled.id)
                .unwrap_or(0),
            FormKind::HoldingEdit => self
                .holdings
                .first()
                .map(|holding| holding.holding.id)
                .unwrap_or(0),
            FormKind::PriceEdit => self
                .securities
                .iter()
                .find(|security| security.price.units() != 0.0)
                .or_else(|| self.securities.first())
                .map(|security| security.id)
                .unwrap_or(0),
            FormKind::ProductEdit => self
                .products
                .first()
                .map(|product| product.id)
                .unwrap_or(0),
            FormKind::FinancialPlan => self
                .plans
                .first()
                .map(|plan| plan.id)
                .unwrap_or(0),
            _ => 0,
        }
    }

    fn seed_scheduled(&mut self) {
        let Some(account_id) = self
            .app
            .accounts
            .iter()
            .find(|a| a.kind == AccountKind::Bank)
            .or_else(|| self.app.accounts.first())
            .map(|a| a.id)
        else {
            return;
        };
        let mut scheduled = Scheduled {
            id: 0,
            account_id,
            // La scadenza di prova deve cadere nel mese dell'archivio: le
            // pagine Pagamenti/Calendario non mostrano rate fuori dal mese
            // aperto, e l'audit usa un archivio storico (agosto 2000).
            due_date: crate::model::month_bounds(&self.app.month).1,
            amount: Money(1234),
            payee: "Scadenza di prova".into(),
            category_id: None,
            recurrence: "once".into(),
            every: 1,
            anchor_day: 0,
            remaining: None,
            auto: false,
            notice: 0,
            memo: String::new(),
            splits: Vec::new(),
        };
        let _ = self.app.db.save_scheduled(&mut scheduled);
        self.switch_to(Page::Scheduled);
    }

    fn run_route(
        &mut self,
        back: &Back,
        client: Rect,
        steps: &[Step],
    ) -> Result<Option<FormKind>, String> {
        self.form = None;
        self.template = None;
        self.security = None;
        self.show_entry = true;
        self.show_checks = false;
        self.switch_to(Page::Home);
        for step in steps {
            self.hits.clear();
            self.paint_scene(back.dc, client);
            match step {
                Step::Menu(id) => match commands::menu_action(CMD_BASE + *id) {
                    Some(MenuAction::Act(act)) => {
                        self.activate(act);
                    }
                    Some(MenuAction::Exit) => return Err("menu Esci".into()),
                    None => return Err(format!("menu {id} senza handler")),
                },
                Step::Go(page) => {
                    let act = self
                        .hits
                        .all()
                        .iter()
                        .find(|h| h.act.expected_page() == Some(*page))
                        .map(|h| h.act)
                        .ok_or_else(|| format!("nessun collegamento a «{}»", page_name(*page)))?;
                    self.activate(act);
                }
                Step::ShowEntry => {
                    self.show_checks = true;
                    self.show_modules = true;
                }
                Step::Act(act) => {
                    let found = self.hits.all().iter().any(|h| h.act == *act);
                    if !found {
                        return Err(format!("nessun controllo «{}»", act.label()));
                    }
                    self.activate(*act);
                }
                Step::Open(kind) => {
                    let act = self
                        .hits
                        .all()
                        .iter()
                        .find(|h| h.act.expected_form() == Some(*kind))
                        .map(|h| h.act)
                        .ok_or_else(|| format!("nessun controllo che apra «{}»", kind.name()))?;
                    self.activate(act);
                }
                Step::RegisterWithData => {
                    if !self.seed_register_account() {
                        return Err("nessun conto con operazioni".to_string());
                    }
                }
                Step::SeedScheduled => self.seed_scheduled(),
                Step::ImportQifFixture => {
                    let path = write_qif_fixture()?;
                    self.import_qif_path(&path);
                }
                Step::UnlockFixture => self.open_unlock_fixture(),
                Step::MnyPasswordFixture => {
                    let path = write_protected_mny_fixture()?;
                    self.open_archive_path(&path);
                }
            }
            if self.form_active() || self.security.is_some() {
                break;
            }
        }
        Ok(self.form_kind())
    }

    /// Matrice verificata: ogni pagina e ogni modulo parte dalla finestra
    /// principale e passa da menu o da un rettangolo cliccabile dipinto.
    fn reachability(&mut self) -> (Vec<String>, Vec<String>) {
        let pages = [
            Page::Home,
            Page::Accounts,
            Page::Register,
            Page::Scheduled,
            Page::Calendar,
            Page::Beneficiaries,
            Page::DebtPlan,
            Page::Transactions,
            Page::Categories,
            Page::Budget,
            Page::Portfolio,
            Page::Investments,
            Page::Loans,
            Page::Billing,
            Page::Planning,
            Page::Scenarios,
            Page::Invoices,
            Page::Reports,
            Page::Tools,
        ];
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        self.client = client;
        let mut matrix = Vec::new();
        let mut findings = Vec::new();
        unsafe {
            let screen = GetDC(0);
            let Some(back) = Back::new(screen, (client.right, client.bottom)) else {
                ReleaseDC(0, screen);
                return (matrix, vec!["matrice: DC non disponibile".into()]);
            };
            for page in pages {
                let steps = page_steps(page);
                let path = route_path(&steps);
                let result = self.run_route(&back, client, &steps);
                let ok = matches!(result, Ok(None)) && self.page == page;
                if ok {
                    matrix.push(format!("PAGINA|{}|{}|OK", page_name(page), path));
                } else {
                    let detail = match &result {
                        Ok(Some(k)) => format!("ha aperto {}", k.name()),
                        Ok(None) => "nessuna pagina".to_string(),
                        Err(err) => err.clone(),
                    };
                    findings.push(format!(
                        "matrice: pagina «{}» non raggiungibile da {path}: {detail}",
                        page_name(page)
                    ));
                }
            }
            for kind in FormKind::ALL {
                let (steps, path, external) = form_steps(kind);
                if external {
                    matrix.push(format!("MODULO|{}|{}|CONDIZIONALE", kind.name(), path));
                    continue;
                }
                let result = self.run_route(&back, client, &steps);
                let wizard_ok = kind == FormKind::SecurityNew
                    && self.security.is_some()
                    && self
                        .template
                        .as_ref()
                        .map(|dialog| dialog.template_id() == 12130)
                        .unwrap_or(false);
                // Quattro moduli sono ora finestre native del dump: il
                // percorso di prodotto apre il template originale, non il
                // modulo egui legacy. La destinazione è comunque verificata.
                let opened_id = self.template.as_ref().map(|dialog| dialog.template_id());
                let template_ok = matches!(
                    (kind, opened_id),
                    (FormKind::LoanTerms, Some(12324))
                        | (FormKind::LoanAdjust, Some(12289))
                        | (FormKind::Printer, Some(12233))
                        | (FormKind::Password, Some(12042))
                );
                if wizard_ok || template_ok || matches!(result, Ok(Some(actual)) if actual == kind)
                {
                    matrix.push(format!("MODULO|{}|{}|OK", kind.name(), path));
                } else {
                    let detail = match &result {
                        Ok(Some(k)) => format!("ha aperto {}", k.name()),
                        Ok(None) => "nessun modulo".to_string(),
                        Err(err) => err.clone(),
                    };
                    findings.push(format!(
                        "matrice: modulo «{}» non raggiungibile da {path}: {detail}",
                        kind.name()
                    ));
                }
            }
            self.form = None;
            self.template = None;
            self.security = None;
            self.switch_to(Page::Home);
            ReleaseDC(0, screen);
        }
        (matrix, findings)
    }
}

/// Salva la superficie in un BMP a 32 bit. Il DIB è già BGRA e alto verso il
/// basso, quindi i byte si copiano così come sono e l'altezza si scrive
/// negativa.
pub(super) fn save_bmp(back: &Back, path: &Path) -> std::io::Result<()> {
    let (width, height) = back.size;
    let stride = width * 4;
    let image = stride * height;
    let file = 54 + image;
    let mut out = Vec::with_capacity(file as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&(-height).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(image as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    unsafe {
        let pixels = std::slice::from_raw_parts(back.bits as *const u8, image as usize);
        out.extend_from_slice(pixels);
    }
    std::fs::write(path, out)
}

/// Esegue l'audit su un archivio temporaneo e stampa il rapporto. Il codice di
/// uscita è 0 solo quando non ci sono controlli morti.
pub fn run_audit(app: MoneyApp) -> i32 {
    let mut shell = Shell::new(app);
    let report = shell.audit_clicks();
    for finding in &report.findings {
        println!("  {finding}");
    }
    println!(
        "Audit dei clic: {} pagine, {} controlli, {} morti",
        report.pages,
        report.controls,
        report.findings.len()
    );
    println!("Audit delle finestre: {} moduli controllati", report.forms);
    println!(
        "Audit dei menu: {} storici + {} catalogo, {} senza handler",
        report.menus,
        report.catalog,
        report
            .findings
            .iter()
            .filter(|finding| finding.starts_with("menu"))
            .count()
    );
    for row in &report.matrix {
        println!("MATRICE {row}");
    }
    if report.findings.is_empty() {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrice_di_raggiungibilita_ha_zero_difetti() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        let report = shell.audit_clicks();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
        assert_eq!(report.pages, 19);
        assert_eq!(report.forms, 39);
        // Baseline: 416 controlli prima del catalogo. Il numero può crescere
        // con i controlli nuovi, ma non può tornare ai tre overlay di un
        // modulo rimasto aperto durante l'audit.
        assert!(report.controls >= 416, "controlli: {}", report.controls);
        // Il menu reale ha 60 comandi (87 righe con i separatori). Il piano
        // parlava di 100 id, ma non si inventano quaranta voci per far
        // tornare un numero: il gate verifica tutte quelle che esistono.
        assert_eq!(report.menus, 60, "menu storici: {}", report.menus);
        assert_eq!(report.catalog, crate::ui::dialogs_data::templates().len());
        assert_eq!(
            report
                .matrix
                .iter()
                .filter(|row| row.starts_with("PAGINA|"))
                .count(),
            19
        );
        assert_eq!(
            report
                .matrix
                .iter()
                .filter(|row| row.starts_with("MODULO|"))
                .count(),
            39
        );
        assert_eq!(
            report
                .matrix
                .iter()
                .filter(|row| row.ends_with("|CONDIZIONALE"))
                .count(),
            0
        );
        assert_eq!(
            report
                .matrix
                .iter()
                .filter(|row| row.starts_with("MODULO|") && row.ends_with("|OK"))
                .count(),
            39
        );
    }

    #[test]
    fn rapportino_qif_apre_i_controlli_e_chiude() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        let path = write_qif_fixture().unwrap();
        shell.import_qif_path(&path);
        assert_eq!(shell.form_kind(), Some(FormKind::ImportReport));
        let form = shell.form.as_ref().unwrap();
        assert!(form.fields.is_empty());
        assert!(form
            .preview
            .iter()
            .any(|line| line.contains("Operazioni importate")));
        assert!(shell.form_submit());
        assert!(shell.form.is_none());
        assert!(shell.status.contains("Rapportino"));
    }

    #[test]
    fn avvio_protetto_apre_sblocco_e_accetta_solo_la_password() {
        let mut app = crate::ui::app::headless_app();
        app.set_password(Some("audit-pass"));
        app.locked = true;
        let mut shell = Shell::new(app);
        assert_eq!(shell.form_kind(), Some(FormKind::Unlock));
        shell.form.as_mut().unwrap().fields[0].value = "sbagliata".into();
        assert!(shell.form_submit());
        assert!(shell.form.is_some());
        assert!(shell.form.as_ref().unwrap().error.contains("errata"));
        shell.form.as_mut().unwrap().fields[0].value = "audit-pass".into();
        assert!(shell.form_submit());
        assert!(shell.form.is_none());
        assert!(!shell.app.locked);
    }

    #[test]
    fn archivio_mny_protetto_apre_il_modulo_e_importa_con_la_password() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        let path = write_protected_mny_fixture().unwrap();
        assert!(crate::mny::requires_password(&path));
        shell.open_archive_path(&path);
        assert_eq!(shell.form_kind(), Some(FormKind::MnyPassword));
        assert!(shell.pending_mny.is_some());
        shell.form.as_mut().unwrap().fields[0].value = "sbagliata".into();
        assert!(shell.form_submit());
        assert!(shell.form.is_some());
        assert!(
            shell.form.as_ref().unwrap().error.contains("non corretta"),
            "errore inatteso: {}",
            shell.form.as_ref().unwrap().error
        );
        shell.form.as_mut().unwrap().fields[0].value = "prova2000".into();
        assert!(shell.form_submit());
        assert!(shell.form.is_none());
        assert!(shell.status.contains("Importate"));
        let target = crate::storage::data_dir().join(format!(
            "{}.db",
            path.file_stem().unwrap().to_string_lossy()
        ));
        let _ = std::fs::remove_file(target);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn lo_sblocco_risponde_al_clic_nella_posizione_ok() {
        let mut app = crate::ui::app::headless_app();
        app.set_password(Some("audit-pass"));
        app.locked = true;
        let mut shell = Shell::new(app);
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        shell.client = client;
        unsafe {
            let screen = GetDC(0);
            let back = Back::new(screen, (client.right, client.bottom)).expect("DC memoria");
            shell.hits.clear();
            shell.paint_scene(back.dc, client);
            // Il modulo ridisegnato mette OK in basso a destra, non al centro
            // della vecchia finestra di dialogo.
            assert_eq!(shell.hits.at(990, 449), Some(Act::FormOk));
            shell.form.as_mut().unwrap().fields[0].value = "audit-pass".into();
            assert!(shell.activate(Act::FormOk));
            assert!(shell.form.is_none());
            assert!(!shell.app.locked);
        }
    }

    #[test]
    fn l_audit_vede_un_controllo_dipinto_senza_hit() {
        let painted = vec![super::gdi::PaintedText {
            label: "Personalizza...".into(),
            left: 10,
            top: 10,
            right: 110,
            bottom: 24,
            style: Style::Body,
            color: 0x0000_0000,
            owner: usize::MAX,
        }];
        let mut findings = Vec::new();
        audit_painted("Prova", &painted, &Hits::default(), &mut findings);
        assert_eq!(findings.len(), 1, "{:?}", findings);
        assert!(findings[0].contains("Personalizza"));
    }

    #[test]
    fn rinomina_rendiconto_scrive_il_titolo_nell_archivio() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.open_form(FormKind::ReportRename, 0);
        assert_eq!(shell.form_kind(), Some(FormKind::ReportRename));
        shell.form.as_mut().unwrap().fields[0].value = "Rendiconto di prova".into();
        assert!(shell.form_submit());
        assert!(shell.form.is_none());
        assert_eq!(shell.app.report_title, "Rendiconto di prova");
        assert_eq!(
            shell.app.db.setting("report_title").as_deref(),
            Some("Rendiconto di prova")
        );
    }

    fn loan_test_db(label: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "money-shell-{label}-{}-{}.db",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn loan_terms(account_id: i64, principal: i64, rate: f64, months: u32) -> LoanTerms {
        LoanTerms {
            account_id,
            principal: Money::from_units(principal),
            annual_rate: rate,
            months,
            method: "francese".into(),
            start: NaiveDate::from_ymd_opt(2025, 12, 1).unwrap(),
            extra_payment: Money::ZERO,
            other_expenses: Money::ZERO,
            paid: 0,
        }
    }

    #[test]
    fn fixture_importata_prestito_carica_condizioni_nella_shell() {
        let fixture = std::path::Path::new(".parity/loan_session3.mny");
        if !fixture.is_file() {
            eprintln!("fixture .parity/loan_session3.mny assente: verifica non eseguita");
            return;
        }
        let path = std::path::Path::new(".parity")
            .join(loan_test_db("fixture-importata").file_name().unwrap());
        {
            let mut db = crate::storage::Db::open_blank(&path).unwrap();
            crate::mny::import_mny(&mut db, fixture).expect("import fixture prestito");
        }
        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        assert_eq!(shell.loan_account, Some(12));
        let terms = shell.loan_terms.as_ref().expect("condizioni importate");
        assert_eq!(terms.principal, Money::from_units(10_000_000));
        assert_eq!(terms.annual_rate, 5.0);
        assert_eq!(terms.months, 60);
        assert_eq!(shell.loan_plan.len(), 60);
        let before: (Option<f64>, Option<i64>, i64) = shell
            .app
            .db
            .conn
            .query_row(
                "SELECT rate_user, payment, paid FROM loan_terms WHERE account_id=12",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        shell.switch_to(Page::Loans);
        let client = Rect {
            left: 0,
            top: 0,
            right: 1360,
            bottom: 725,
        };
        shell.client = client;
        unsafe {
            let screen = GetDC(0);
            let back = Back::new(screen, (client.right, client.bottom)).expect("DC memoria");
            shell.hits.clear();
            shell.paint_scene(back.dc, client);
            let action = shell.hits.at(250, 258).expect("campo data cliccabile");
            assert_eq!(action, Act::LoanEdit);
            assert!(shell.activate(action));
            drop(back);
            ReleaseDC(0, screen);
        }
        let form = shell.form.as_ref().expect("modulo condizioni");
        assert_eq!(form.fields[0].value, "10000000,00");
        assert_eq!(form.fields[1].value, "5,00");
        assert_eq!(form.fields[2].value, "60");
        let after: (Option<f64>, Option<i64>, i64) = shell
            .app
            .db
            .conn
            .query_row(
                "SELECT rate_user, payment, paid FROM loan_terms WHERE account_id=12",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            before, after,
            "la lettura non deve modificare le condizioni importate"
        );
        drop(shell);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn prestito_con_condizioni_senza_piano_non_diventa_esempio() {
        let path = loan_test_db("senza-piano");
        let _ = std::fs::remove_file(&path);
        let id = {
            let app = crate::ui::app::headless_app_at(&path);
            let mut account = Account::new("Prestito Test", AccountKind::Loan);
            app.db.save_account(&mut account).unwrap();
            app.db
                .save_loan_terms(&loan_terms(account.id, 10_000_000, 5.0, 60))
                .unwrap();
            account.id
        };

        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        assert_eq!(shell.loan_account, Some(id));
        assert!(shell.loan_terms.is_some(), "le condizioni non vanno perse");
        assert_eq!(
            shell.loan_plan.len(),
            60,
            "il piano va calcolato dalle condizioni"
        );
        assert!(shell.activate(Act::LoanCalc));
        assert!(shell.form.is_none(), "non deve aprire la creazione");
        assert_eq!(shell.app.db.loan_plan(id).unwrap().len(), 60);

        drop(shell);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn condizioni_rilegge_i_valori_correnti_anche_senza_snapshot() {
        let path = loan_test_db("condizioni-correnti");
        let _ = std::fs::remove_file(&path);
        let id = {
            let app = crate::ui::app::headless_app_at(&path);
            let mut account = Account::new("Prestito Test", AccountKind::Loan);
            app.db.save_account(&mut account).unwrap();
            app.db
                .save_loan_terms(&loan_terms(account.id, 10_000_000, 5.0, 60))
                .unwrap();
            account.id
        };

        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        shell.loan_terms = None;
        assert!(shell.activate(Act::LoanEdit));
        let form = shell.form.as_ref().unwrap();
        assert_eq!(form.target, 0, "modifica di un prestito esistente");
        assert_eq!(form.fields[0].value, "10000000,00");
        assert_eq!(form.fields[1].value, "5,00");
        assert_eq!(form.fields[2].value, "60");
        assert_eq!(form.fields[4].value, "01/12/2025");
        assert_eq!(form.fields[7].index, 0);
        assert_eq!(form.fields[7].options[0], "Prestito Test");
        assert_eq!(form.fields[8].value, "");
        assert_eq!(shell.loan_account, Some(id));

        drop(shell);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn il_prestito_scelto_resta_stabile_dopo_reload() {
        let path = loan_test_db("selezione");
        let _ = std::fs::remove_file(&path);
        let (first, second) = {
            let app = crate::ui::app::headless_app_at(&path);
            let mut first = Account::new("Primo prestito", AccountKind::Loan);
            app.db.save_account(&mut first).unwrap();
            let mut second = Account::new("Secondo prestito", AccountKind::Loan);
            app.db.save_account(&mut second).unwrap();
            (first.id, second.id)
        };

        let mut shell = Shell::new(crate::ui::app::headless_app_at(&path));
        assert_eq!(shell.loan_account, Some(first));
        shell.loan_account = Some(second);
        shell.reload();
        assert_eq!(shell.loan_account, Some(second));

        drop(shell);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn calcola_piano_senza_prestito_apre_le_condizioni() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        // L'archivio headless non ha un prestito scelto: il comando non resta
        // muto e apre il modulo che scrive le condizioni.
        shell.loan_account = None;
        shell.loan_terms = None;
        assert!(shell.activate(Act::LoanCalc));
        assert_eq!(shell.form_kind(), Some(FormKind::LoanTerms));
    }
}
