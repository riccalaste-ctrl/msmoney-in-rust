//! engine/portfolio_view.rs — colonne e raggruppamento del portafoglio.
//!
//! Ricostruisce il contenuto di due finestre originali che finora mancavano:
//! «Colonne portafoglio» (`mpport` 25503: colonne disponibili e visualizzate,
//! aggiungi/rimuovi, sposta su/giù, predefinite, allineamento e decimali) e
//! «Raggruppamento» (`mpport` 25606: intestazioni per conto, tipo, valuta,
//! capitalizzazione, rischio o nessuna). I calcoli stanno qui, separati dalla
//! UI, così sono verificabili senza aprire una finestra.

use serde::{Deserialize, Serialize};

use crate::model::HoldingView;
use crate::money::Money;
use crate::storage::Db;

/// Allineamento delle colonne numeriche («Allineamento:» nel dialogo
/// originale, combo 2112).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

impl Alignment {
    pub const ALL: [(&'static str, Alignment); 3] = [
        ("A sinistra", Alignment::Left),
        ("Al centro", Alignment::Center),
        ("A destra", Alignment::Right),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Alignment::Left => "A sinistra",
            Alignment::Center => "Al centro",
            Alignment::Right => "A destra",
        }
    }
}

/// Tipo di intestazione del raggruppamento (radio 2090-2095 del template).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grouping {
    None,
    Account,
    Kind,
    Currency,
    Capitalization,
    Risk,
}

impl Grouping {
    /// Le prime tre voci hanno i dati nell'archivio; capitalizzazione e
    /// rischio sono nel template ma non nel modello `.mny` importato, quindi
    /// restano visibili e disattivate invece di sparire.
    pub const ALL: [(&'static str, &'static str, Grouping, bool); 6] = [
        (
            "&Nome conto",
            "Raggruppa gli investimenti in base al nome dei conti in cui sono detenuti.",
            Grouping::Account,
            true,
        ),
        (
            "&Tipo di investimento",
            "Raggruppa gli investimenti per tipo, ad esempio azioni, obbligazioni o fondi.",
            Grouping::Kind,
            true,
        ),
        (
            "&Capitalizzazione",
            "Raggruppa le azioni in capitalizzazione bassa, media e grande.",
            Grouping::Capitalization,
            false,
        ),
        (
            "&Valuta",
            "Raggruppa gli investimenti in base alla valuta assegnata al conto.",
            Grouping::Currency,
            true,
        ),
        (
            "&Rischio",
            "Raggruppa gli investimenti in base al livello di rischio indicato.",
            Grouping::Risk,
            false,
        ),
        (
            "Nessuna &intestazione",
            "Elenca tutti gli investimenti senza intestazione.",
            Grouping::None,
            true,
        ),
    ];

    pub fn description(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(_, _, mode, _)| *mode == self)
            .map(|(_, text, _, _)| *text)
            .unwrap_or("")
    }

    pub fn label(self) -> String {
        Self::ALL
            .iter()
            .find(|(_, _, mode, _)| *mode == self)
            .map(|(label, _, _, _)| crate::ui::dialogs_catalog::strip_accel(label))
            .unwrap_or_else(|| "Nessuna intestazione".to_string())
    }
}

/// Una colonna del portafoglio: chiave stabile (salvata nelle impostazioni) ed
/// etichetta mostrata nell'intestazione.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    pub key: &'static str,
    pub label: &'static str,
    /// Larghezza di partenza in pixel, come nell'intestazione originale.
    pub width: f32,
}

pub const COLUMNS: [Column; 11] = [
    Column { key: "account", label: "Conto", width: 118.0 },
    Column { key: "symbol", label: "Simbolo", width: 68.0 },
    Column { key: "name", label: "Titolo", width: 150.0 },
    Column { key: "kind", label: "Tipo", width: 96.0 },
    Column { key: "shares", label: "Quote", width: 66.0 },
    Column { key: "price", label: "Prezzo", width: 78.0 },
    Column { key: "value", label: "Valore", width: 88.0 },
    Column { key: "cost", label: "Costo", width: 88.0 },
    Column { key: "gain", label: "Guadagno", width: 88.0 },
    Column { key: "gain_pct", label: "Guadagno %", width: 78.0 },
    Column { key: "weight", label: "Peso %", width: 62.0 },
];

pub fn column(key: &str) -> Option<&'static Column> {
    COLUMNS.iter().find(|c| c.key == key)
}

/// Colonne mostrate all'apertura: le stesse della vista storica del
/// portafoglio, così chi non tocca nulla vede quello che vedeva prima.
pub fn default_columns() -> Vec<String> {
    ["account", "symbol", "name", "shares", "price", "value", "gain"]
        .iter()
        .map(|k| (*k).to_string())
        .collect()
}

/// Configurazione della vista, salvata in `settings` come JSON.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PortfolioView {
    pub columns: Vec<String>,
    pub alignment: Alignment,
    pub decimals: usize,
    pub grouping: Grouping,
}

impl Default for PortfolioView {
    fn default() -> Self {
        PortfolioView {
            columns: default_columns(),
            alignment: Alignment::Right,
            decimals: 2,
            grouping: Grouping::None,
        }
    }
}

impl PortfolioView {
    pub const KEY: &'static str = "portfolio_view";

    pub fn load(db: &Db) -> Self {
        let parsed = db
            .setting(Self::KEY)
            .and_then(|raw| serde_json::from_str::<PortfolioView>(&raw).ok())
            .map(|mut view| {
                // Chiavi sconosciute (archivio di una versione futura) e
                // doppioni vengono scartati: la tabella non può rompersi.
                let mut seen = Vec::new();
                view.columns.retain(|key| {
                    column(key).is_some() && !seen.contains(key) && {
                        seen.push(key.clone());
                        true
                    }
                });
                view.decimals = view.decimals.min(6);
                view
            })
            .unwrap_or_default();
        if parsed.columns.is_empty() {
            PortfolioView { columns: default_columns(), ..parsed }
        } else {
            parsed
        }
    }

    pub fn save(&self, db: &Db) {
        if let Ok(json) = serde_json::to_string(self) {
            let _ = db.set_setting(Self::KEY, &json);
        }
    }

    pub fn has(&self, key: &str) -> bool {
        self.columns.iter().any(|c| c == key)
    }

    pub fn available(&self) -> Vec<&'static Column> {
        COLUMNS.iter().filter(|c| !self.has(c.key)).collect()
    }

    pub fn shown(&self) -> Vec<&'static Column> {
        self.columns.iter().filter_map(|k| column(k)).collect()
    }

    pub fn add(&mut self, key: &str) -> bool {
        if self.has(key) || column(key).is_none() {
            return false;
        }
        self.columns.push(key.to_string());
        true
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let Some(pos) = self.columns.iter().position(|c| c == key) else {
            return false;
        };
        // L'ultima colonna non si toglie: una tabella senza colonne non è una
        // vista, e il dialogo originale non lo permetteva.
        if self.columns.len() == 1 {
            return false;
        }
        self.columns.remove(pos);
        true
    }

    pub fn move_up(&mut self, key: &str) -> bool {
        match self.columns.iter().position(|c| c == key) {
            Some(pos) if pos > 0 => {
                self.columns.swap(pos - 1, pos);
                true
            }
            _ => false,
        }
    }

    pub fn move_down(&mut self, key: &str) -> bool {
        match self.columns.iter().position(|c| c == key) {
            Some(pos) if pos + 1 < self.columns.len() => {
                self.columns.swap(pos, pos + 1);
                true
            }
            _ => false,
        }
    }
}

/// Valore di una cella, prima della formattazione.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
    Amount(Money),
    Percent(f64),
}

/// Valore della colonna `key` per la posizione `h`.
///
/// `weight` è il peso percentuale sul valore totale di mercato: serve il
/// totale, che arriva dall'elenco completo e non dalla singola posizione.
pub fn cell(h: &HoldingView, key: &str, market_total: Money) -> Cell {
    match key {
        "account" => Cell::Text(h.account_name.clone()),
        "symbol" => Cell::Text(h.symbol.clone()),
        "name" => Cell::Text(h.name.clone()),
        "kind" => Cell::Text(h.kind.clone()),
        "shares" => Cell::Number(h.holding.shares),
        "price" => Cell::Amount(h.price.money()),
        "value" => Cell::Amount(h.market_value),
        "cost" => Cell::Amount(h.holding.cost_basis),
        "gain" => Cell::Amount(h.gain),
        "gain_pct" => Cell::Percent(h.gain_pct),
        "weight" => Cell::Percent(if market_total.is_zero() {
            0.0
        } else {
            h.market_value.units() / market_total.units() * 100.0
        }),
        _ => Cell::Text(String::new()),
    }
}

/// Un gruppo di posizioni con la sua intestazione e i totali.
#[derive(Clone, Debug)]
pub struct Group {
    pub title: String,
    pub rows: Vec<usize>,
    pub market_value: Money,
    pub gain: Money,
}

impl Group {
    pub fn gain_pct(&self) -> f64 {
        let cost = self.market_value - self.gain;
        // `inv7:6003f44d`: il calcolo passa dal facade tradotto, che conserva
        // il caso limite del capitale iniziale zero.
        crate::translated::api::calculate_roi(cost.units(), self.market_value.units()) * 100.0
    }
}

fn group_key(h: &HoldingView, grouping: Grouping) -> Option<String> {
    let value = match grouping {
        Grouping::None => return None,
        Grouping::Account => h.account_name.clone(),
        Grouping::Kind => h.kind.clone(),
        Grouping::Currency => h.currency.clone(),
        // Template originali senza dati corrispondenti nell'archivio: si
        // ricade su un elenco unico, e il dialogo le mostra disattivate.
        Grouping::Capitalization | Grouping::Risk => return None,
    };
    let value = value.trim();
    Some(if value.is_empty() { "Senza nome".to_string() } else { value.to_string() })
}

/// Raggruppa le posizioni mantenendo l'ordine di comparsa dei gruppi e quello
/// delle righe, come la vista originale.
pub fn groups(holdings: &[HoldingView], grouping: Grouping) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for (index, h) in holdings.iter().enumerate() {
        let key = group_key(h, grouping);
        let slot = match key {
            None => {
                if out.is_empty() {
                    out.push(Group {
                        title: String::new(),
                        rows: Vec::new(),
                        market_value: Money::ZERO,
                        gain: Money::ZERO,
                    });
                }
                0
            }
            Some(title) => match out.iter().position(|g| g.title == title) {
                Some(pos) => pos,
                None => {
                    out.push(Group {
                        title,
                        rows: Vec::new(),
                        market_value: Money::ZERO,
                        gain: Money::ZERO,
                    });
                    out.len() - 1
                }
            },
        };
        out[slot].rows.push(index);
        out[slot].market_value = out[slot].market_value + h.market_value;
        out[slot].gain = out[slot].gain + h.gain;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Holding, Security};
    use crate::money::Price;
    use chrono::NaiveDate;

    fn holding(account: &str, currency: &str, kind: &str, symbol: &str, value: i64) -> HoldingView {
        let price = Price::from_float(100.0);
        let shares = value as f64 / 10.0;
        HoldingView {
            holding: Holding {
                id: 0,
                account_id: 1,
                security_id: 1,
                shares,
                cost_basis: Money::from_cents(value / 2),
                date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            },
            account_name: account.into(),
            symbol: symbol.into(),
            name: format!("{symbol} spa"),
            kind: kind.into(),
            currency: currency.into(),
            price,
            market_value: Money::from_cents(value),
            gain: Money::from_cents(value / 2),
            gain_pct: 100.0,
        }
    }

    #[test]
    fn colonne_predefinite_come_la_vista_storica() {
        let view = PortfolioView::default();
        assert_eq!(
            view.columns,
            vec!["account", "symbol", "name", "shares", "price", "value", "gain"]
        );
        assert_eq!(view.available().len(), COLUMNS.len() - 7);
        assert!(view.available().iter().any(|c| c.key == "weight"));
        assert!(view.available().iter().all(|c| !view.has(c.key)));
    }

    #[test]
    fn aggiungi_rimuovi_sposta_e_predefinite() {
        let mut view = PortfolioView::default();
        assert!(view.add("cost"));
        assert!(!view.add("cost"), "niente doppioni");
        assert!(view.remove("gain"));
        assert!(!view.remove("gain"), "già rimossa");
        assert!(view.move_up("cost"));
        let pos = view.columns.iter().position(|c| c == "cost").unwrap();
        assert_eq!(view.columns[pos - 1], "price", "costo sale sopra il prezzo");
        assert_eq!(view.columns[pos + 1], "value");
        assert!(!view.move_up("account"), "la prima non sale");
        assert!(!view.move_down("value"), "l'ultima non scende");
        let predefinite = PortfolioView::default();
        assert_eq!(predefinite.columns, default_columns());
    }

    #[test]
    fn l_ultima_colonna_non_si_toglie() {
        let mut view = PortfolioView { columns: vec!["symbol".into()], ..Default::default() };
        assert!(!view.remove("symbol"));
        assert_eq!(view.columns, vec!["symbol".to_string()]);
    }

    #[test]
    fn vista_salvata_e_riletta_scartando_chiavi_ignote() {
        let db = Db::memory(false).unwrap();
        let view = PortfolioView {
            columns: vec!["symbol".into(), "inventata".into(), "symbol".into(), "value".into()],
            alignment: Alignment::Center,
            decimals: 4,
            grouping: Grouping::Account,
        };
        view.save(&db);
        let back = PortfolioView::load(&db);
        assert_eq!(back.columns, vec!["symbol".to_string(), "value".to_string()]);
        assert_eq!(back.alignment, Alignment::Center);
        assert_eq!(back.decimals, 4);
        assert_eq!(back.grouping, Grouping::Account);

        db.set_setting(PortfolioView::KEY, "non è json").unwrap();
        let fallback = PortfolioView::load(&db);
        assert_eq!(fallback, PortfolioView::default());
    }

    #[test]
    fn raggruppa_per_conto_tipo_e_valuta() {
        let holdings = vec![
            holding("Banca", "ITL", "Azione", "AAA", 1_000),
            holding("Banca", "ITL", "Obbligazione", "BBB", 2_000),
            holding("Titoli", "EUR", "Azione", "CCC", 3_000),
        ];
        let per_conto = groups(&holdings, Grouping::Account);
        assert_eq!(per_conto.len(), 2);
        assert_eq!(per_conto[0].title, "Banca");
        assert_eq!(per_conto[0].rows, vec![0, 1]);
        assert_eq!(per_conto[0].market_value, Money::from_cents(3_000));
        assert_eq!(per_conto[1].title, "Titoli");

        let per_tipo = groups(&holdings, Grouping::Kind);
        assert_eq!(per_tipo.len(), 2);
        assert_eq!(per_tipo[0].title, "Azione");
        assert_eq!(per_tipo[0].rows, vec![0, 2]);
        assert_eq!(per_tipo[1].title, "Obbligazione");

        let per_valuta = groups(&holdings, Grouping::Currency);
        assert_eq!(per_valuta.len(), 2);
        assert_eq!(per_valuta[0].title, "ITL");
        assert_eq!(per_valuta[0].market_value, Money::from_cents(3_000));
    }

    #[test]
    fn senza_intestazione_un_solo_gruppo_e_valori_delle_celle() {
        let holdings = vec![holding("Banca", "ITL", "Azione", "AAA", 1_000)];
        let plain = groups(&holdings, Grouping::None);
        assert_eq!(plain.len(), 1);
        assert!(plain[0].title.is_empty());
        assert_eq!(plain[0].rows, vec![0]);

        let total = Money::from_cents(4_000);
        assert_eq!(cell(&holdings[0], "symbol", total), Cell::Text("AAA".into()));
        assert_eq!(cell(&holdings[0], "shares", total), Cell::Number(100.0));
        assert_eq!(cell(&holdings[0], "value", total), Cell::Amount(Money::from_cents(1_000)));
        match cell(&holdings[0], "weight", total) {
            Cell::Percent(p) => assert!((p - 25.0).abs() < 1e-9),
            other => panic!("peso atteso percentuale, trovato {other:?}"),
        }
        match cell(&holdings[0], "weight", Money::ZERO) {
            Cell::Percent(p) => assert_eq!(p, 0.0),
            other => panic!("peso atteso percentuale, trovato {other:?}"),
        }
    }

    #[test]
    fn capitalizzazione_e_rischio_restano_senza_intestazione() {
        let holdings = vec![
            holding("Banca", "ITL", "Azione", "AAA", 1_000),
            holding("Titoli", "ITL", "Azione", "BBB", 2_000),
        ];
        assert_eq!(groups(&holdings, Grouping::Capitalization).len(), 1);
        assert_eq!(groups(&holdings, Grouping::Risk).len(), 1);
        // Il dialogo le elenca comunque, così il template resta 1:1.
        assert_eq!(Grouping::ALL.len(), 6);
        assert_eq!(Grouping::ALL.iter().filter(|(_, _, _, ok)| !ok).count(), 2);
    }

    #[test]
    fn sicurezza_di_una_posizione_come_nel_modello() {
        let sec = Security {
            id: 1,
            symbol: "AAA".into(),
            name: "AAA spa".into(),
            kind: "Azione".into(),
            price: Price::from_float(10.0),
            prev_close: Price::from_float(10.0),
            prev_year_close: Price::ZERO,
        };
        assert_eq!(sec.kind, "Azione");
    }
}
