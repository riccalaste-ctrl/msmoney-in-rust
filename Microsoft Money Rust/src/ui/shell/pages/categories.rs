//! categories — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ------------------------------------------------------------ Categorie

    pub(in crate::ui::shell) fn category_rows(&self) -> Vec<CatRow> {
        let mut rows = Vec::new();
        // Nell'archivio importato i due rami principali si chiamano REDDITO e
        // SPESA e le categorie vere sono i loro figli: il ramo diventa
        // l'intestazione del gruppo, non una riga duplicata.
        let mut kinds = vec![
            crate::model::CategoryKind::Income,
            crate::model::CategoryKind::Expense,
            crate::model::CategoryKind::Transfer,
        ];
        // La colonna «Raggruppamento» ordina i tre gruppi, non le righe
        // interne: cambiare l'ordine dei fratelli romperebbe l'albero.
        if self.category_sort.0 == 2 {
            kinds.sort_by_key(|kind| match kind {
                crate::model::CategoryKind::Income => "REDDITO",
                crate::model::CategoryKind::Expense => "SPESA",
                crate::model::CategoryKind::Transfer => "TRASFERIMENTI",
            });
            if !self.category_sort.1 {
                kinds.reverse();
            }
        }
        for kind in kinds {
            let header = match kind {
                crate::model::CategoryKind::Income => "REDDITO",
                crate::model::CategoryKind::Expense => "SPESA",
                crate::model::CategoryKind::Transfer => "TRASFERIMENTI",
            };
            let colour = match kind {
                crate::model::CategoryKind::Income => GREEN,
                crate::model::CategoryKind::Expense => RED,
                crate::model::CategoryKind::Transfer => HEAD_BLUE,
            };
            let branch = self
                .categories
                .iter()
                .find(|c| c.kind == kind && c.parent_id.is_none() && c.name.eq_ignore_ascii_case(header));
            let mut roots: Vec<&Category> = self
                .categories
                .iter()
                .filter(|c| c.kind == kind && c.parent_id.is_none() && Some(c.id) != branch.map(|b| b.id))
                .collect();
            let mut children: Vec<&Category> = match branch {
                Some(b) => self.categories.iter().filter(|c| c.parent_id == Some(b.id)).collect(),
                None => Vec::new(),
            };
            if roots.is_empty() && children.is_empty() {
                continue;
            }
            self.sort_categories(&mut roots);
            self.sort_categories(&mut children);
            rows.push(CatRow {
                id: 0,
                label: header.into(),
                group: Some(colour),
                depth: 0,
                parent: String::new(),
                amount: String::new(),
                expandable: false,
                expanded: true,
            });
            for child in children {
                rows.push(CatRow {
                    id: child.id,
                    label: child.name.clone(),
                    group: None,
                    depth: 0,
                    parent: "—".into(),
                    amount: self.category_amount(child.id),
                    expandable: self.has_children(child.id),
                    expanded: !self.collapsed.contains(&child.id),
                });
                self.push_category_children(&mut rows, child.id, 1, &child.name);
            }
            for root in roots {
                rows.push(CatRow {
                    id: root.id,
                    label: root.name.clone(),
                    group: None,
                    depth: 0,
                    parent: "—".into(),
                    amount: self.category_amount(root.id),
                    expandable: self.has_children(root.id),
                    expanded: !self.collapsed.contains(&root.id),
                });
                self.push_category_children(&mut rows, root.id, 1, &root.name);
            }
        }
        rows
    }

    /// Sottocategorie a qualsiasi livello: l'archivio importato ha rami a tre
    /// livelli, e fermarsi ai figli diretti ne nasconderebbe due terzi.
    pub(super) fn push_category_children(&self, rows: &mut Vec<CatRow>, parent: i64, depth: usize, parent_name: &str) {
        // Una categoria chiusa dall'utente nasconde il proprio sottoalbero.
        if self.collapsed.contains(&parent) {
            return;
        }
        let mut children: Vec<&Category> = self
            .categories
            .iter()
            .filter(|c| c.parent_id == Some(parent))
            .collect();
        self.sort_categories(&mut children);
        for child in children {
            rows.push(CatRow {
                id: child.id,
                label: child.name.clone(),
                group: None,
                depth,
                parent: parent_name.to_string(),
                amount: self.category_amount(child.id),
                expandable: self.has_children(child.id),
                expanded: !self.collapsed.contains(&child.id),
            });
            self.push_category_children(rows, child.id, depth + 1, &child.name);
        }
    }

    pub(super) fn has_children(&self, id: i64) -> bool {
        self.categories.iter().any(|c| c.parent_id == Some(id))
    }

    /// Totale dell'anno per la categoria, se il rendiconto lo ha calcolato.
    pub(super) fn category_amount(&self, id: i64) -> String {
        self.cat_totals
            .iter()
            .find(|t| t.category_id == id)
            .map(|t| money(&self.app, t.actual.abs()))
            .unwrap_or_default()
    }

    fn category_total_cents(&self, id: i64) -> i64 {
        self.cat_totals
            .iter()
            .find(|total| total.category_id == id)
            .map(|total| total.actual.abs().0)
            .unwrap_or(0)
    }

    /// Ordina i fratelli di un ramo: la gerarchia resta quella dell'archivio,
    /// cambia solo l'ordine dentro ogni gruppo.
    fn sort_categories(&self, rows: &mut Vec<&Category>) {
        let (column, ascending) = self.category_sort;
        if column == 2 {
            return;
        }
        rows.sort_by(|a, b| {
            let order = match column {
                1 => self.category_total_cents(a.id).cmp(&self.category_total_cents(b.id)),
                _ => a
                    .name
                    .to_lowercase()
                    .cmp(&b.name.to_lowercase())
                    .then(a.id.cmp(&b.id)),
            };
            if ascending {
                order
            } else {
                order.reverse()
            }
        });
    }

    pub(super) fn paint_categories(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let rows = self.category_rows();
        let table_top = 86;
        self.table_head(
            hdc,
            158,
            client.right - 28,
            table_top,
            &[
                ("Categoria", 164, false),
                ("Totale anno", 800, true),
                ("Raggruppamento", 860, false),
            ],
        );
        let head = table_top;
        self.hits.add_labeled(158, head, 790, head + 19, Act::CategorySort(0), "Categoria");
        self.hits.add_labeled(790, head, 850, head + 19, Act::CategorySort(1), "Totale anno");
        self.hits.add_labeled(850, head, client.right - 28, head + 19, Act::CategorySort(2), "Raggruppamento");
        let start = self.scroll / 16;
        let mut y = table_top + 20 - (self.scroll % 16);
        let mut shown = 0;
        for row in rows.iter().skip(start as usize) {
            if y + 16 > client.bottom - 44 {
                break;
            }
            if let Some(color) = row.group {
                fill(hdc, Rect { left: 158, top: y, right: client.right - 28, bottom: y + 16 }, HDR_BAND);
                text(hdc, f, 164, y + 2, &row.label, Style::Bold, color);
            } else {
                let selected = row.id == self.cat_selected;
                if selected {
                    fill(hdc, Rect { left: 158, top: y, right: client.right - 28, bottom: y + 16 }, 0x00E8_F0D8);
                }
                hline(hdc, 158, client.right - 28, y + 15, GRID);
                let x = 164 + row.depth as i32 * 18;
                // La riga si seleziona su tutta la larghezza; il segno + / −
                // viene aggiunto dopo, così vince sul clic della riga.
                let id = row.id;
                self.hits.add(158, y, client.right - 28, y + 16, Act::Category(id));
                if row.expandable {
                    // Il segno + / − apre e chiude il sottoalbero, come in Money.
                    let box_x = x - 11;
                    fill(hdc, Rect { left: box_x, top: y + 3, right: box_x + 9, bottom: y + 12 }, WHITE);
                    hline(hdc, box_x, box_x + 9, y + 3, HDR_EDGE);
                    hline(hdc, box_x, box_x + 9, y + 12, HDR_EDGE);
                    vline(hdc, box_x, y + 3, y + 13, HDR_EDGE);
                    vline(hdc, box_x + 8, y + 3, y + 13, HDR_EDGE);
                    text_center(hdc, f, box_x, box_x + 9, y + 1, if row.expanded { "−" } else { "+" }, Style::Small, INK);
                    self.hits.add(box_x - 2, y, box_x + 11, y + 16, Act::CategoryToggle(id));
                } else if row.depth > 0 {
                    text(hdc, f, x - 10, y + 2, "•", Style::Body, GRAY);
                }
                let name = ellipsis(&row.label, hdc, f, Style::Body, 560);
                text(hdc, f, x, y + 2, &name, Style::Body, INK);
                text_right(hdc, f, 800, y + 2, &row.amount, Style::Body, MUTED);
                let parent = ellipsis(&row.parent, hdc, f, Style::Body, 320);
                text(hdc, f, 860, y + 2, &parent, Style::Body, if row.parent == "—" { MUTED } else { INK });
            }
            y += 16;
            shown += 1;
        }
        if shown == 0 {
            text(hdc, f, 170, table_top + 30, "Nessuna categoria registrata.", Style::Body, MUTED);
        }
        let buttons: [(&str, i32, Act); 5] = [
            ("Vai alla categoria", 158, Act::CategoryGo),
            ("Nuova…", 278, Act::CategoryNew),
            ("Sposta…", 362, Act::CategoryEdit),
            ("Modifica…", 452, Act::CategoryEdit),
            ("Elimina", 546, Act::CategoryDelete),
        ];
        let mut x = 158;
        for (label, _, act) in buttons {
            let width = measure(hdc, f, Style::Body, label) + 24;
            self.action_button(hdc, x, client.bottom - 38, width, label, act);
            x += width + 8;
        }
        let selected = self
            .categories
            .iter()
            .find(|c| c.id == self.cat_selected)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        text_right(
            hdc,
            f,
            client.right - 28,
            client.bottom - 32,
            &format!("{} categorie · selezionata: {}", self.categories.len(), selected),
            Style::Body,
            GRAY,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn categorie() -> Shell {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.activate(Act::Go(Page::Categories));
        shell
    }

    #[test]
    fn le_intestazioni_ordinano_i_gruppi_e_il_secondo_clic_inverte() {
        let mut shell = categorie();
        shell.activate(Act::CategorySort(2));
        let ascending: Vec<String> = shell
            .category_rows()
            .into_iter()
            .filter(|row| row.group.is_some())
            .map(|row| row.label)
            .collect();
        assert!(ascending.len() > 1);
        assert!(ascending.windows(2).all(|pair| pair[0] <= pair[1]));

        shell.activate(Act::CategorySort(2));
        let descending: Vec<String> = shell
            .category_rows()
            .into_iter()
            .filter(|row| row.group.is_some())
            .map(|row| row.label)
            .collect();
        assert!(descending.windows(2).all(|pair| pair[0] >= pair[1]));
        assert_ne!(ascending, descending);
    }
}
