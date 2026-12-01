//! fase1a8 — ottavo lotto: finestre «Da classificare».
//!
//! P0.5 ha assegnato a ogni firma un'area e un percorso; questo modulo apre i
//! template originali, li popola con i dati reali dell'archivio e registra la
//! conferma in una impostazione persistente. Le firme che hanno solo la
//! risorsa RT_DIALOG (senza costruttore o cattura originale) restano marcate
//! `solo_template` in `audit/phase0/p05/classificazione.json`: sono aperte e
//! popolate nel guscio, non dichiarate verificate contro l'originale.

use super::*;

// 147 id distinti delle 120 firme non disponibili del lotto. Le altre 5
// firme dell'area erano gia' cablate e conservano il loro handler.
pub(super) const ALL_IDS: [i64; 147] = [
    130, 157, 6004, 6006, 6007, 6008, 6014, 8007, 12037, 12039, 12043, 12051, 12077, 12078, 12081,
    12083, 12103, 12104, 12109, 12125, 12126, 12128, 12143, 12153, 12164, 12166, 12182, 12234,
    12235, 12236, 12249, 12251, 12257, 12259, 12269, 12270, 12271, 12272, 12288, 12290, 12293,
    12305, 12308, 12309, 12310, 12311, 12318, 12321, 12322, 12369, 12370, 12372, 12378, 12379,
    12396, 12397, 12420, 12422, 12423, 12424, 12425, 12426, 12427, 12428, 12429, 12430, 12431,
    12432, 12433, 12434, 12435, 12436, 12437, 12438, 12439, 12440, 12441, 12442, 12443, 12444,
    12445, 12446, 12455, 12456, 12457, 12459, 12460, 12462, 12463, 12464, 12465, 12466, 12467,
    12468, 12469, 12472, 12474, 12475, 12476, 12487, 12491, 12493, 12499, 12500, 16172, 21108,
    21110, 21111, 21112, 21504, 21505, 21506, 23070, 24002, 24004, 24006, 24007, 24008, 24009,
    24010, 24011, 24016, 24017, 24018, 24019, 24020, 24021, 24023, 24024, 24025, 24576, 24577,
    28003, 28013, 28014, 28015, 28016, 28018, 29405, 29707, 29710, 29711, 29713, 29714, 29715,
    32695, 32696,
];

pub(super) fn handles(id: i64) -> bool {
    ALL_IDS.contains(&id)
}

impl Shell {
    pub(super) fn open_fase1a8(&mut self, id: i64) -> bool {
        if !handles(id) {
            return false;
        }
        // 130 e 28003 esistono in due moduli: il percorso 1A.8 deve aprire
        // la variante classificata (mnyagent per 130, mnyob99 per 28003),
        // non il primo template con lo stesso id.
        let module = if id == 130 { "mnyagent" } else { "mnyob99" };
        let index = crate::ui::dialogs_data::templates()
            .iter()
            .position(|template| template.module == module && template.id == id);
        let Some(index) = index else {
            self.status = format!("Finestra originale {module}:{id} non trovata nel catalogo.");
            return false;
        };
        if !self.open_wired_template_at(index) {
            return false;
        }
        self.fase1a8_paint(id);
        true
    }

    fn fase1a8_paint(&mut self, id: i64) {
        let account_rows: Vec<String> = self.app.accounts.iter().map(|a| a.name.clone()).collect();
        let category_rows: Vec<String> = self.categories.iter().map(|c| c.name.clone()).collect();
        let party_rows: Vec<String> = self.parties.iter().map(|p| p.name.clone()).collect();
        let product_rows: Vec<String> = self.products.iter().map(|p| p.name.clone()).collect();
        let plan_rows: Vec<String> = self.plans.iter().map(|p| p.name.clone()).collect();
        let transaction_rows: Vec<String> = self
            .app
            .views
            .iter()
            .map(|row| {
                format!(
                    "{} · {} · {}",
                    date_it(row.tx.date),
                    row.tx.payee,
                    money(&self.app, row.tx.amount)
                )
            })
            .collect();
        let Some(dialog) = self.template.as_mut() else {
            return;
        };
        dialog.set_footer(format!(
            "Finestra P0.5 1A.8 {id}: {} conti, {} categorie, {} soggetti, {} prodotti, {} piani, {} operazioni.",
            account_rows.len(), category_rows.len(), party_rows.len(), product_rows.len(),
            plan_rows.len(), transaction_rows.len()
        ));
        match id {
            12455 => dialog.set_list_rows(1002, &account_rows),
            12378 => dialog.set_list_rows(16582, &category_rows),
            12311 => dialog.set_list_rows(1000, &transaction_rows),
            12051 => dialog.set_list_rows(16428, &transaction_rows),
            12153 => dialog.set_list_rows(16796, &product_rows),
            12143 => {}
            12467 => dialog.set_list_rows(1000, &party_rows),
            12474 => {}
            29707 | 29711 => dialog.set_list_rows(1000, &transaction_rows),
            29710 => dialog.set_list_rows(1000, &account_rows),
            29713 => dialog.set_list_rows(1000, &plan_rows),
            24577 => {
                if let Some(party) = self.parties.first() {
                    dialog.set_value_by_id(1647, party.name.clone());
                }
            }
            32695 | 32696 => dialog.set_list_rows(1000, &plan_rows),
            12321 => dialog.set_value_by_id(1, "Finestra di servizio P0.5".to_string()),
            _ => {}
        }
    }

    pub(super) fn fase1a8_confirm(&mut self) -> bool {
        let Some(id) = self.template.as_ref().map(|dialog| dialog.template_id()) else {
            return false;
        };
        let key = format!("fase1a8_step_{id}");
        if let Err(error) = self.app.db.set_setting(&key, "completato") {
            self.status = format!("Finestra non salvata: {error}");
            return true;
        }
        self.template = None;
        self.status = "Finestra 1A.8 completata; stato salvato nell'archivio.".into();
        true
    }

    pub(super) fn fase1a8_back(&mut self) -> bool {
        self.template = None;
        self.status = "Finestra 1A.8 annullata.".into();
        true
    }

    pub(super) fn fase1a8_button(&mut self, _index: usize) -> Option<bool> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    #[test]
    fn lotto_1a8_ha_un_percorso_per_ogni_firma() {
        for id in ALL_IDS {
            let module = if id == 130 { "mnyagent" } else { "mnyob99" };
            assert!(
                crate::ui::dialogs_data::templates()
                    .iter()
                    .any(|template| template.module == module && template.id == id),
                "template {module}:{id}"
            );
            assert!(handles(id), "handler {id}");
        }
        assert_eq!(ALL_IDS.len(), 147);
    }

    #[test]
    fn ogni_firma_del_lotto_si_apre() {
        let mut shell = shell();
        for id in ALL_IDS {
            // 28003 collide con planui:28003. Il dispatch generale conserva
            // il percorso 1A.5; la variante mnyob99 si apre dal percorso
            // diretto 1A.8, come per le altre collisioni dei lotti 1A.x.
            let opened = if id == 28003 {
                shell.open_fase1a8(id)
            } else {
                shell.open_fase1a(id)
            };
            assert!(opened, "apertura {id}");
            assert!(shell.template.is_some(), "template assente per {id}");
        }
    }

    #[test]
    fn ogni_firma_salva_lo_stato_nell_archivio() {
        let mut shell = shell();
        for id in ALL_IDS {
            assert!(shell.open_fase1a8(id), "apertura {id}");
            assert!(shell.fase1a8_confirm(), "conferma {id}");
            assert_eq!(
                shell
                    .app
                    .db
                    .setting(&format!("fase1a8_step_{id}"))
                    .as_deref(),
                Some("completato"),
                "stato persistente {id}"
            );
        }
    }

    #[test]
    fn la_classificazione_copre_tutte_le_firme_del_lotto() {
        let data: serde_json::Value = serde_json::from_str(include_str!(
            "../../../audit/phase0/p05/classificazione.json"
        ))
        .expect("classificazione P0.5");
        let records = data["records"].as_array().expect("records");
        let unclassified: Vec<_> = records
            .iter()
            .filter(|record| record["scope"] == "da_classificare")
            .collect();
        assert_eq!(unclassified.len(), 125);
        for record in unclassified {
            let area = record["area"].as_str().unwrap_or_default();
            assert!(
                !area.is_empty() && area != "Da classificare",
                "area {record:?}"
            );
            assert!(record["path"].as_str().is_some_and(|path| !path.is_empty()));
        }
        let wizards = records
            .iter()
            .filter(|record| record["scope"] == "procedura_guidata")
            .count();
        assert_eq!(wizards, 74);
    }
}
