//! 1A.9 — i comandi senza finestra.
//!
//! Il lotto non aggiunge nuove finestre: verifica che le 60 voci del menu
//! storico abbiano davvero un handler, che le voci di navigazione aprano la
//! pagina dichiarata e che toolbar e menu contestuali rispondano. La matrice
//! dei comandi è generata da `tools/matrix.py` leggendo `window::menu_spec`,
//! quindi il numero non è ricopiato a mano.

#[cfg(test)]
mod tests {
    use super::super::commands::{self, Act, MenuAction};
    use super::super::win32::CMD_BASE;
    use super::super::window;
    use super::super::{Page, Shell};
    use crate::ui::app::headless_app;

    #[test]
    fn lotto_1a9_ha_un_handler_per_ogni_comando() {
        let spec = window::menu_spec();
        assert_eq!(spec.len(), 60, "comandi storici dichiarati: {}", spec.len());
        for (id, label) in &spec {
            assert!(
                commands::menu_action(CMD_BASE + *id).is_some(),
                "menu {id} «{label}» senza handler"
            );
        }

        // L'audit dipinge le 19 pagine e percorre le azioni reali: se una voce
        // restasse senza handler o una pagina non fosse raggiungibile, il
        // rapporto avrebbe un difetto.
        let report = Shell::new(headless_app()).audit_clicks();
        assert_eq!(report.menus, spec.len(), "menu contati dall'audit");
        assert_eq!(report.pages, 19);
        assert_eq!(report.forms, 39);
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn lotto_1a9_apre_le_pagine_dai_comandi() {
        for id in 200..=212 {
            let action = commands::menu_action(CMD_BASE + id)
                .unwrap_or_else(|| panic!("menu {id} senza handler"));
            let MenuAction::Act(Act::Go(page)) = action else {
                panic!("menu {id} non porta a una pagina: {action:?}");
            };
            let mut shell = Shell::new(headless_app());
            assert!(shell.activate(Act::Go(page)), "menu {id} non attivo");
            assert_eq!(shell.page, page, "menu {id} ha aperto la pagina sbagliata");
        }
    }

    #[test]
    fn lotto_1a9_toolbar_e_menu_contestuali_rispondono() {
        let mut shell = Shell::new(headless_app());
        assert!(shell.activate(Act::Go(Page::Accounts)));
        assert!(shell.activate(Act::AccountSort));
        assert!(shell.account_sort_menu);
        assert!(shell.activate(Act::AccountSortBy(2)));
        assert!(!shell.account_sort_menu);

        assert!(!shell.altro_menu);
        assert!(shell.activate(Act::AltroMenu));
        assert!(shell.altro_menu);
        assert!(shell.activate(Act::Go(Page::Home)));
        assert!(!shell.altro_menu);
    }

    #[test]
    fn lotto_1a9_la_matrice_dei_comandi_e_derivata() {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let commands = std::fs::read_to_string(manifest.join("COMANDI_1_1.md"))
            .expect("COMANDI_1_1.md generato da tools/matrix.py");
        let rows = commands
            .lines()
            .filter(|line| line.starts_with("| ") && line.contains("`commands::menu_action`"))
            .count();
        assert_eq!(rows, window::menu_spec().len());
    }
}
