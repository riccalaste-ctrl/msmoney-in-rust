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
            let branch = self.categories.iter().find(|c| {
                c.kind == kind && c.parent_id.is_none() && c.name.eq_ignore_ascii_case(header)
            });
            let mut roots: Vec<&Category> = self
                .categories
                .iter()
                .filter(|c| {
                    c.kind == kind && c.parent_id.is_none() && Some(c.id) != branch.map(|b| b.id)
                })
                .collect();
            let mut children: Vec<&Category> = match branch {
                Some(b) => self
                    .categories
                    .iter()
                    .filter(|c| c.parent_id == Some(b.id))
                    .collect(),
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
    pub(super) fn push_category_children(
        &self,
        rows: &mut Vec<CatRow>,
        parent: i64,
        depth: usize,
        parent_name: &str,
    ) {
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
    /// Il totale di un ramo somma anche i figli: l'archivio conserva i totali
    /// per categoria foglia, e senza questa somma i genitori resterebbero
    /// vuoti pur avendo movimenti sotto di sé.
    pub(super) fn category_amount(&self, id: i64) -> String {
        let cents = self.category_total_cents(id);
        if cents == 0 {
            String::new()
        } else {
            money(&self.app, Money(cents))
        }
    }

    fn category_total_cents(&self, id: i64) -> i64 {
        let own = self
            .cat_totals
            .iter()
            .find(|total| total.category_id == id)
            .map(|total| total.actual.abs().0)
            .unwrap_or(0);
        own + self
            .categories
            .iter()
            .filter(|category| category.parent_id == Some(id))
            .map(|category| self.category_total_cents(category.id))
            .sum::<i64>()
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
                1 => self
                    .category_total_cents(a.id)
                    .cmp(&self.category_total_cents(b.id)),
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
        let c = Canvas::new(hdc, f);
        let right = client.right - 20;
        let rows = self.category_rows();
        let total_categories = self.categories.len();
        let roots = self
            .categories
            .iter()
            .filter(|category| category.parent_id.is_none())
            .count();
        let total_year: Money = self
            .cat_totals
            .iter()
            .map(|total| total.actual.abs())
            .fold(Money::ZERO, |a, b| a + b);
        let selected = self
            .categories
            .iter()
            .find(|c| c.id == self.cat_selected)
            .map(|c| c.name.clone())
            .unwrap_or_default();

        // ---------------------------------------------------------- testata
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 76,
                right,
                bottom: 168,
            },
        );
        text(hdc, f, 176, 90, "CATEGORIE", Style::Label, ACCENT_DARK);
        text(hdc, f, 176, 104, "Piano delle categorie", Style::Heading, INK);
        text(
            hdc,
            f,
            176,
            136,
            &format!(
                "{total_categories} categorie · {} sottocategorie · totale anno {}",
                total_categories.saturating_sub(roots),
                money(&self.app, total_year)
            ),
            Style::Body,
            MUTED,
        );
        self.primary_button(
            hdc,
            Rect {
                left: right - 196,
                top: 92,
                right: right - 20,
                bottom: 120,
            },
            "Nuova categoria",
            Act::CategoryNew,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: right - 336,
                top: 92,
                right: right - 204,
                bottom: 120,
            },
            "Vai alla categoria",
            Act::CategoryGo,
        );
        let footer_actions: [(&str, i32, Act); 3] = [
            ("Sposta…", 78, Act::CategoryEdit),
            ("Modifica…", 92, Act::CategoryEdit),
            ("Elimina", 78, Act::CategoryDelete),
        ];
        let mut x = right - 20 - (78 + 92 + 78 + 16);
        for (label, width, act) in footer_actions {
            self.secondary_button(
                hdc,
                Rect {
                    left: x,
                    top: 128,
                    right: x + width,
                    bottom: 154,
                },
                label,
                act,
            );
            x += width + 8;
        }

        // ------------------------------------------------------------- KPI
        let gap = 12;
        let card_width = (right - 156 - gap * 2) / 3;
        self.kpi(
            hdc,
            156,
            176,
            card_width,
            "CATEGORIE",
            &total_categories.to_string(),
            "voci nell'albero",
            INK,
        );
        self.kpi(
            hdc,
            156 + card_width + gap,
            176,
            card_width,
            "SOTTOCATEGORIE",
            &total_categories.saturating_sub(roots).to_string(),
            "voci con un genitore",
            INK,
        );
        self.kpi(
            hdc,
            156 + (card_width + gap) * 2,
            176,
            card_width,
            "TOTALE ANNO",
            &money(&self.app, total_year),
            "movimenti categorizzati",
            ACCENT_DARK,
        );

        // ---------------------------------------------------------- elenco
        let table_top = 266;
        let table_bottom = client.bottom - 14;
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 250,
                right,
                bottom: table_bottom,
            },
        );
        self.table_head(
            hdc,
            164,
            right - 16,
            table_top,
            &[
                ("Categoria", 176, false),
                ("Totale anno", 900, true),
                ("Raggruppamento", 940, false),
            ],
        );
        self.hits
            .add_labeled(164, table_top, 880, table_top + 19, Act::CategorySort(0), "Categoria");
        self.hits.add_labeled(
            880,
            table_top,
            930,
            table_top + 19,
            Act::CategorySort(1),
            "Totale anno",
        );
        self.hits.add_labeled(
            930,
            table_top,
            right - 16,
            table_top + 19,
            Act::CategorySort(2),
            "Raggruppamento",
        );
        // Il verso dell'ordinamento si legge nell'intestazione attiva.
        match self.category_sort.0 {
            0 => text(
                hdc,
                f,
                176,
                table_top + 4,
                &format!("Categoria{}", if self.category_sort.1 { " ▲" } else { " ▼" }),
                Style::Bold,
                ACCENT_DARK,
            ),
            1 => text_right(
                hdc,
                f,
                900,
                table_top + 4,
                &format!("Totale anno{}", if self.category_sort.1 { " ▲" } else { " ▼" }),
                Style::Bold,
                ACCENT_DARK,
            ),
            _ => text(
                hdc,
                f,
                940,
                table_top + 4,
                &format!(
                    "Raggruppamento{}",
                    if self.category_sort.1 { " ▲" } else { " ▼" }
                ),
                Style::Bold,
                ACCENT_DARK,
            ),
        }

        let start = self.scroll.max(0) as usize / 18;
        let mut y = table_top + 20;
        let rows_bottom = table_bottom - 26;
        let mut shown = 0;
        for row in rows.iter().skip(start) {
            if y + 18 > rows_bottom {
                break;
            }
            if let Some(color) = row.group {
                fill(
                    hdc,
                    Rect {
                        left: 164,
                        top: y,
                        right: right - 16,
                        bottom: y + 18,
                    },
                    HDR_BAND,
                );
                hline(hdc, 164, right - 16, y + 17, GRID);
                text(hdc, f, 176, y + 3, &row.label, Style::Bold, color);
            } else {
                let is_selected = row.id == self.cat_selected;
                self.table_row(hdc, 164, right - 16, y, shown % 2 == 1);
                if is_selected {
                    fill(
                        hdc,
                        Rect {
                            left: 164,
                            top: y,
                            right: right - 16,
                            bottom: y + 18,
                        },
                        ACCENT_SOFT,
                    );
                    fill(
                        hdc,
                        Rect {
                            left: 160,
                            top: y,
                            right: 163,
                            bottom: y + 18,
                        },
                        ACCENT,
                    );
                }
                let x = 176 + row.depth as i32 * 18;
                let id = row.id;
                // La riga si seleziona su tutta la larghezza; il segno + / −
                // viene aggiunto dopo, così vince sul clic della riga.
                self.hits
                    .add(164, y, right - 16, y + 18, Act::Category(id));
                if row.expandable {
                    let box_x = x - 14;
                    c.round_rect(
                        Rect {
                            left: box_x,
                            top: y + 3,
                            right: box_x + 12,
                            bottom: y + 15,
                        },
                        3,
                        if row.expanded { ACCENT_SOFT } else { SURFACE },
                        ACCENT,
                    );
                    text_center(
                        hdc,
                        f,
                        box_x,
                        box_x + 12,
                        y + 1,
                        if row.expanded { "−" } else { "+" },
                        Style::Small,
                        ACCENT_DARK,
                    );
                    self.hits
                        .add(box_x - 2, y, box_x + 14, y + 18, Act::CategoryToggle(id));
                } else if row.depth > 0 {
                    text(hdc, f, x - 10, y + 3, "•", Style::Body, GRAY);
                }
                let name = ellipsis(&row.label, hdc, f, Style::Body, 640);
                text(hdc, f, x, y + 3, &name, Style::Body, INK);
                text_right(hdc, f, 900, y + 3, &row.amount, Style::Body, MUTED);
                let parent = ellipsis(&row.parent, hdc, f, Style::Body, 320);
                text(
                    hdc,
                    f,
                    940,
                    y + 3,
                    &parent,
                    Style::Body,
                    if row.parent == "—" { MUTED } else { INK_SOFT },
                );
            }
            y += 18;
            shown += 1;
        }
        if shown == 0 {
            text(
                hdc,
                f,
                176,
                table_top + 34,
                "Nessuna categoria registrata.",
                Style::Body,
                MUTED,
            );
        }
        text(
            hdc,
            f,
            176,
            table_bottom - 19,
            &ellipsis(
                &format!(
                    "{total_categories} categorie · selezionata: {}",
                    if selected.is_empty() {
                        "nessuna"
                    } else {
                        selected.as_str()
                    }
                ),
                hdc,
                f,
                Style::Small,
                900,
            ),
            Style::Small,
            MUTED,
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
