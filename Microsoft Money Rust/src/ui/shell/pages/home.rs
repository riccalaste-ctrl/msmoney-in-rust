//! home — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

use chrono::NaiveDate;
use crate::engine::reports;

/// Le quattro colonne della Panoramica «Base», misurate sulla cattura
/// certificata `screenshots/orig/home.png`: il filetto di ogni sezione è largo
/// 277 px e le colonne distano 297 px. La colonna «Annunci» è la quarta.
const BASE_COLUMNS: [i32; 4] = [158, 455, 752, 1049];
const BASE_RULE_WIDTH: i32 = 277;
const BASE_SECTION_Y: i32 = 82;
/// La colonna «Conti preferiti» allinea l'ultimo pixel a 1028; `text_right`
/// parte dal bordo destro, quindi il limite è 1029.
const BASE_AMOUNT_RIGHT: i32 = 1029;
const BASE_TABLE_HEADER_Y: i32 = 104;
const BASE_TABLE_ROW_Y: i32 = 122;
/// Rettangolo puntinato del fuoco sul primo collegamento della pagina.
const BASE_FOCUS_TOP: i32 = 136;
const BASE_FOCUS_BOTTOM: i32 = 148;

/// I tre radio della barra laterale, in coordinate cliente. Il disegno e le
/// etichette vengono dalla cattura; questi rettangoli rendono il controllo
/// vero, come nell'originale.
const VIEW_HITS: [(i32, i32); 3] = [(229, 246), (248, 265), (268, 285)];
/// Le quattro sezioni della Panoramica Base, nell'ordine in cui compaiono.
const HOME_ALL_SECTIONS: u8 = 0x0F;

impl Shell {
    // ---------------------------------------------------------- Panoramica

    /// La Panoramica cambia con «Visualizza: Base / Completa / Personalizzata»,
    /// come quella dell'originale. La cattura certificata è la Base; la
    /// Completa è l'impianto a cinque colonne che il guscio mostrava prima.
    pub(super) fn paint_home(&mut self, hdc: Hdc) {
        for (mode, (top, bottom)) in VIEW_HITS.iter().enumerate() {
            self.hits.add(4, *top, 140, *bottom, Act::ViewMode(mode));
        }
        // La Panoramica è una dashboard: le vecchie colonne restano solo nella
        // vista «Personalizzata», dove l'utente sceglie le sezioni da tenere.
        // «Base» mostra sei mesi, «Completa» l'anno intero.
        if self.app.view_mode == 2 {
            let sections = self.home_sections();
            self.paint_home_base(hdc, sections);
            let label = "Personalizza la Panoramica…";
            text(hdc, self.fonts, 158, 680, label, Style::Body, INK);
            let end = 158 + measure(hdc, self.fonts, Style::Body, label);
            self.hits.add(158, 677, end + 4, 692, Act::Options);
            return;
        }
        // La vista Base è la griglia di collegamenti certificata; la Completa
        // aggiunge le sezioni operative e il grafico, ma conserva le stesse
        // cinque colonne e lo stesso ordine della Panoramica di Money.
        if self.app.view_mode == 0 {
            self.paint_home_base(hdc, HOME_ALL_SECTIONS);
            return;
        }
        self.paint_home_completa(hdc);
    }

    /// Vista «Completa» precedente, tenuta come riferimento interno: la
    /// Panoramica visibile usa le cinque colonne di Money.
    #[allow(dead_code)]
    fn paint_home_overview(&mut self, hdc: Hdc, months: usize) {
        let f = self.fonts;
        let left = 158;
        let right = (self.client.right - 24).max(980);
        let content = right - left;
        let hero_right = left + (content * 59 / 100).max(560);
        let side_left = hero_right + 16;
        let top = 76;
        let hero_bottom = 306;
        let chart_top = 322;
        let chart_bottom = 500;
        let recent_top = 516;
        let recent_bottom = 704;
        let side_top = 322;
        let side_middle = 486;
        let side_bottom = 704;

        self.soft_card(
            hdc,
            Rect {
                left,
                top,
                right: hero_right,
                bottom: hero_bottom,
            },
        );
        self.soft_card(
            hdc,
            Rect {
                left: side_left,
                top,
                right,
                bottom: hero_bottom,
            },
        );

        // ---------------------------------------------------------- hero
        text(hdc, f, left + 24, top + 18, "PATRIMONIO NETTO", Style::Label, MUTED);
        let value = money(&self.app, self.app.net_worth.net);
        let value_style = if measure(hdc, f, Style::Display, &value) > hero_right - left - 56 {
            Style::Number
        } else {
            Style::Display
        };
        text(hdc, f, left + 22, top + 33, &value, value_style, INK);
        let delta = dashboard_net_worth_delta(&self.app);
        let delta_text = match delta {
            Some(delta) if delta.0 != 0 => format!(
                "{} rispetto al mese scorso",
                signed_money(&self.app, delta)
            ),
            _ => "Dati locali, aggiornati all'ultimo movimento".to_string(),
        };
        text(
            hdc,
            f,
            left + 24,
            top + 76,
            &delta_text,
            Style::Body,
            delta.map(|v| if v.0 < 0 { NEGATIVE } else { POSITIVE }).unwrap_or(MUTED),
        );
        hline(hdc, left + 24, hero_right - 24, top + 106, BORDER);
        text(hdc, f, left + 24, top + 120, "ATTIVITÀ", Style::Small, MUTED);
        text(
            hdc,
            f,
            left + 24,
            top + 136,
            &money(&self.app, self.app.net_worth.assets),
            Style::Bold,
            POSITIVE,
        );
        text(hdc, f, left + 178, top + 120, "PASSIVITÀ", Style::Small, MUTED);
        text(
            hdc,
            f,
            left + 178,
            top + 136,
            &money(&self.app, self.app.net_worth.liabilities),
            Style::Bold,
            NEGATIVE,
        );
        text(hdc, f, left + 320, top + 120, "CONTI", Style::Small, MUTED);
        text(
            hdc,
            f,
            left + 320,
            top + 136,
            &self.app.accounts.len().to_string(),
            Style::Bold,
            INK,
        );
        self.primary_button(
            hdc,
            Rect {
                left: hero_right - 178,
                top: top + 180,
                right: hero_right - 22,
                bottom: top + 208,
            },
            "Nuova operazione",
            Act::TxNew,
        );

        // I conti principali dentro la stessa scheda: una barra relativa
        // rende immediato il peso di ogni saldo, senza una tabella in più.
        let accounts = dashboard_accounts(&self.app);
        if hero_right - left > 610 && !accounts.is_empty() {
            let account_x = left + 390;
            let amount_right = hero_right - 24;
            text(hdc, f, account_x, top + 18, "PRINCIPALI CONTI", Style::Label, MUTED);
            let max = accounts
                .iter()
                .map(|(_, balance)| balance.units().abs())
                .fold(1.0, f64::max);
            for (index, (account, balance)) in accounts.iter().take(3).enumerate() {
                let y = top + 42 + index as i32 * 28;
                let color = account_color(account.kind);
                let name = ellipsis(&account.name, hdc, f, Style::Body, 142);
                text(hdc, f, account_x, y, &name, Style::Body, INK_SOFT);
                text_right(
                    hdc,
                    f,
                    amount_right,
                    y,
                    &money(&self.app, *balance),
                    Style::Body,
                    if balance.0 < 0 { NEGATIVE } else { INK },
                );
                self.progress(
                    hdc,
                    account_x,
                    y + 17,
                    176,
                    balance.units().abs() / max,
                    color,
                );
            }
        }

        // ---------------------------------------------------------- conti
        text(hdc, f, side_left + 20, top + 18, "Conti", Style::Heading, INK);
        let all = "Tutti i conti";
        let all_width = measure(hdc, f, Style::Body, all);
        text(hdc, f, right - 20 - all_width, top + 22, all, Style::Body, ACCENT);
        self.hits.add(right - 130, top + 16, right - 18, top + 38, Act::Go(Page::Accounts));
        hline(hdc, side_left + 20, right - 20, top + 46, BORDER);
        if accounts.is_empty() {
            text(hdc, f, side_left + 20, top + 62, "Nessun conto ancora.", Style::Body, MUTED);
        }
        for (index, (account, balance)) in accounts.iter().take(4).enumerate() {
            let y = top + 58 + index as i32 * 48;
            Canvas::new(hdc, f).ellipse(
                Rect {
                    left: side_left + 22,
                    top: y + 4,
                    right: side_left + 34,
                    bottom: y + 16,
                },
                account_color(account.kind),
            );
            let name = ellipsis(&account.name, hdc, f, Style::Bold, 245);
            text(hdc, f, side_left + 44, y, &name, Style::Bold, INK);
            text(hdc, f, side_left + 44, y + 17, account.kind.label(), Style::Small, MUTED);
            text_right(
                hdc,
                f,
                right - 20,
                y + 4,
                &money(&self.app, *balance),
                Style::Bold,
                if balance.0 < 0 { NEGATIVE } else { INK },
            );
            self.hits.add(
                side_left + 16,
                y - 3,
                right - 16,
                y + 34,
                Act::OpenAccount(account.id),
            );
        }

        // ------------------------------------------------------ cash flow
        let flow = dashboard_cash_flow(&self.app, &self.app.month, months);
        self.soft_card(
            hdc,
            Rect {
                left,
                top: chart_top,
                right: hero_right,
                bottom: chart_bottom,
            },
        );
        text(hdc, f, left + 22, chart_top + 14, "Entrate e uscite", Style::Heading, INK);
        let period = match (flow.first(), flow.last()) {
            (Some(first), Some(last)) => format!(
                "{} – {} · importi mensili",
                month_label(&first.month),
                month_label(&last.month)
            ),
            _ => format!("Ultimi {months} mesi · importi mensili"),
        };
        text(hdc, f, left + 22, chart_top + 34, &period, Style::Small, MUTED);
        let span = format!("Saldo {}", money(
            &self.app,
            flow.iter().map(|m| m.inflow - m.outflow).sum::<Money>(),
        ));
        let span_width = measure(hdc, f, Style::Small, &span);
        text(hdc, f, hero_right - 22 - span_width, chart_top + 34, &span, Style::Small, ACCENT_DARK);
        let plot = Rect {
            left: left + 64,
            top: chart_top + 58,
            right: hero_right - 22,
            bottom: chart_bottom - 22,
        };
        self.paint_cash_flow(hdc, plot, &flow, chart_bottom - 10);

        // ------------------------------------------------- movimenti recenti
        self.soft_card(
            hdc,
            Rect {
                left,
                top: recent_top,
                right: hero_right,
                bottom: recent_bottom,
            },
        );
        text(hdc, f, left + 22, recent_top + 14, "Movimenti recenti", Style::Heading, INK);
        let see = "Vedi tutti";
        let see_width = measure(hdc, f, Style::Small, see);
        text(hdc, f, hero_right - 22 - see_width, recent_top + 17, see, Style::Small, ACCENT);
        self.hits.add(hero_right - 110, recent_top + 10, hero_right - 18, recent_top + 32, Act::Go(Page::Register));
        hline(hdc, left + 22, hero_right - 22, recent_top + 42, BORDER);
        let recent = dashboard_recent(&self.app, 4);
        if recent.is_empty() {
            text(hdc, f, left + 22, recent_top + 58, "Nessun movimento recente.", Style::Body, MUTED);
        }
        for (index, view) in recent.iter().enumerate() {
            let y = recent_top + 54 + index as i32 * 33;
            text(hdc, f, left + 22, y, &date_it(view.tx.date), Style::Small, MUTED);
            let payee = if view.tx.payee.is_empty() {
                view.tx.memo.clone()
            } else {
                view.tx.payee.clone()
            };
            let payee = ellipsis(&payee, hdc, f, Style::Body, 290);
            text(hdc, f, left + 94, y - 1, &payee, Style::Body, INK);
            let detail = if view.category_name.is_empty() {
                view.account_name.clone()
            } else {
                format!("{} · {}", view.account_name, view.category_name)
            };
            let detail = ellipsis(&detail, hdc, f, Style::Small, 360);
            text(hdc, f, left + 94, y + 13, &detail, Style::Small, MUTED);
            text_right(
                hdc,
                f,
                hero_right - 22,
                y,
                &money(&self.app, view.tx.amount),
                Style::Bold,
                if view.tx.amount.0 < 0 { NEGATIVE } else { POSITIVE },
            );
            self.hits.add(
                left + 16,
                y - 3,
                hero_right - 16,
                y + 28,
                Act::OpenAccount(view.tx.account_id),
            );
            if index + 1 < recent.len() {
                hline(hdc, left + 22, hero_right - 22, y + 29, RULE);
            }
        }

        // -------------------------------------------------------- scadenze
        self.soft_card(
            hdc,
            Rect {
                left: side_left,
                top: side_top,
                right,
                bottom: side_middle,
            },
        );
        text(hdc, f, side_left + 20, side_top + 14, "Prossime scadenze", Style::Heading, INK);
        text(hdc, f, side_left + 20, side_top + 34, "Le prossime uscite programmate", Style::Small, MUTED);
        let open = "Apri";
        let open_width = measure(hdc, f, Style::Small, open);
        text(hdc, f, right - 20 - open_width, side_top + 18, open, Style::Small, ACCENT);
        self.hits.add(right - 80, side_top + 10, right - 18, side_top + 32, Act::Go(Page::Scheduled));
        hline(hdc, side_left + 20, right - 20, side_top + 46, BORDER);
        let scheduled = dashboard_scheduled(&self.app, 3);
        if scheduled.is_empty() {
            text(hdc, f, side_left + 20, side_top + 64, "Nessuna scadenza in programma.", Style::Body, MUTED);
            self.secondary_button(
                hdc,
                Rect {
                    left: side_left + 20,
                    top: side_top + 88,
                    right: side_left + 176,
                    bottom: side_top + 116,
                },
                "Aggiungi scadenza",
                Act::ScheduleNew,
            );
        }
        for (index, item) in scheduled.iter().enumerate() {
            let y = side_top + 58 + index as i32 * 34;
            text(hdc, f, side_left + 20, y, &date_it(item.due_date), Style::Small, MUTED);
            let name = ellipsis(&item.payee, hdc, f, Style::Body, 190);
            text(hdc, f, side_left + 92, y - 1, &name, Style::Body, INK);
            text_right(
                hdc,
                f,
                right - 20,
                y,
                &money(&self.app, item.amount.abs()),
                Style::Bold,
                if item.amount.0 < 0 { NEGATIVE } else { POSITIVE },
            );
            self.hits.add(
                side_left + 16,
                y - 3,
                right - 16,
                y + 27,
                Act::Go(Page::Scheduled),
            );
        }

        // ------------------------------------------------------ suggerimenti
        self.soft_card(
            hdc,
            Rect {
                left: side_left,
                top: side_middle + 16,
                right,
                bottom: side_bottom,
            },
        );
        text(hdc, f, side_left + 20, side_middle + 30, "Suggerimenti", Style::Heading, INK);
        Canvas::new(hdc, f).ellipse(
            Rect {
                left: side_left + 20,
                top: side_middle + 58,
                right: side_left + 44,
                bottom: side_middle + 82,
            },
            ACCENT_SOFT,
        );
        text_center(hdc, f, side_left + 20, side_left + 44, side_middle + 64, "i", Style::Bold, ACCENT_DARK);
        // Il suggerimento segue lo stato reale: chiedere «Crea un budget»
        // quando il mese ne ha già uno sarebbe una contraddizione visibile.
        let budget_total: Money = self.app.budget_rows.iter().map(|row| row.budget).sum();
        let (tip_title, tip_body, tip_button) = if budget_total.is_zero() {
            (
                "Dai un ritmo al mese",
                "Imposta un budget per categoria: Cifra confronta le spese reali senza inviare dati a servizi esterni.",
                "Crea un budget",
            )
        } else {
            (
                "Budget sotto controllo",
                "Hai già un budget per questo mese: Cifra confronta le spese reali e mostra quanto resta.",
                "Apri il budget",
            )
        };
        text(hdc, f, side_left + 56, side_middle + 56, tip_title, Style::Bold, INK);
        for (index, line) in wrap_lines(
            hdc,
            f,
            tip_body,
            right - side_left - 80,
            2,
        )
        .iter()
        .enumerate()
        {
            text(hdc, f, side_left + 56, side_middle + 76 + index as i32 * 15, line, Style::Small, MUTED);
        }
        self.secondary_button(
            hdc,
            Rect {
                left: side_left + 20,
                top: side_middle + 126,
                right: side_left + 152,
                bottom: side_middle + 154,
            },
            tip_button,
            Act::Go(Page::Budget),
        );
        text(hdc, f, side_left + 20, side_bottom - 22, "Tutto in locale: i tuoi dati restano sul PC.", Style::Small, MUTED);
    }

    fn paint_cash_flow(&mut self, hdc: Hdc, plot: Rect, flow: &[CashFlowMonth], label_y: i32) {
        let f = self.fonts;
        if flow.is_empty() {
            text(hdc, f, plot.left + 8, plot.top + 20, "Nessun movimento nel periodo.", Style::Body, MUTED);
            return;
        }
        let max = flow
            .iter()
            .flat_map(|month| [month.inflow.units().abs(), month.outflow.units().abs()])
            .fold(1.0, f64::max);
        record_geometry("grafico:area", plot);
        for step in 0..=3 {
            let y = plot.bottom - (plot.bottom - plot.top) * step / 3;
            record_geometry(
                format!("grafico:asse:{step}"),
                Rect {
                    left: plot.left,
                    top: y,
                    right: plot.right,
                    bottom: y + 1,
                },
            );
            hline(hdc, plot.left, plot.right, y, if step == 0 { BORDER } else { CHART_GRID });
            let value = max * step as f64 / 3.0;
            text_right(
                hdc,
                f,
                plot.left - 8,
                y - 5,
                &axis_money(value),
                Style::Small,
                MUTED,
            );
        }
        let slot = (plot.right - plot.left) / flow.len() as i32;
        let bar = (slot / 3).clamp(7, 17);
        let canvas = Canvas::new(hdc, f);
        for (index, month) in flow.iter().enumerate() {
            let center = plot.left + slot * index as i32 + slot / 2;
            let inflow = (month.inflow.units().abs() / max * (plot.bottom - plot.top) as f64) as i32;
            let outflow = (month.outflow.units().abs() / max * (plot.bottom - plot.top) as f64) as i32;
            if inflow > 0 {
                let rect = Rect {
                    left: center - bar - 2,
                    top: plot.bottom - inflow,
                    right: center - 2,
                    bottom: plot.bottom,
                };
                record_geometry(format!("grafico:barra:{index}:entrate"), rect);
                canvas.round_rect(rect, bar / 2, ACCENT, ACCENT);
            }
            if outflow > 0 {
                let rect = Rect {
                    left: center + 2,
                    top: plot.bottom - outflow,
                    right: center + bar + 2,
                    bottom: plot.bottom,
                };
                record_geometry(format!("grafico:barra:{index}:uscite"), rect);
                canvas.round_rect(rect, bar / 2, CHART_ROSE, CHART_ROSE);
            }
            record_geometry(
                format!("grafico:etichetta:{index}"),
                Rect {
                    left: center - slot / 2,
                    top: label_y,
                    right: center + slot / 2,
                    bottom: label_y + 10,
                },
            );
            text_center(
                hdc,
                f,
                center - slot / 2,
                center + slot / 2,
                label_y,
                &month_abbr(&month.month),
                Style::Small,
                MUTED,
            );
        }
        // La legenda sta nella riga del titolo: dentro l'area del grafico
        // coprirebbe le barre più alte del mese.
        let legend = [("Entrate", ACCENT), ("Uscite", CHART_ROSE)];
        let legend_top = plot.top - 42;
        for (index, (label, color)) in legend.into_iter().enumerate() {
            let x = plot.right - 142 + index as i32 * 72;
            canvas.round_rect(
                Rect {
                    left: x,
                    top: legend_top + 7,
                    right: x + 8,
                    bottom: legend_top + 15,
                },
                3,
                color,
                color,
            );
            text(hdc, f, x + 13, legend_top + 5, label, Style::Small, INK_SOFT);
        }
    }

    /// Il cruscotto in fondo alla Panoramica: quattro misure del mese e sei
    /// mesi di entrate/uscite. È l'unica parte nuova della pagina, sotto le
    /// colonne Money, che restano intatte.
    fn paint_home_dashboard(&mut self, hdc: Hdc) {
        let f = self.fonts;
        let right = 1320;
        self.section(hdc, 158, 428, "Panoramica finanziaria", right);

        let month = month_label(&self.app.month);
        let income = self.app.month_income;
        let expense = self.app.month_expense;
        let net = income - expense;
        let width = (right - 158 - 3 * 16) / 4;
        let cards = [
            (
                format!("ENTRATE · {}", month.to_uppercase()),
                money(&self.app, income),
                "incassi del mese",
                POSITIVE,
            ),
            (
                "USCITE DEL MESE".to_string(),
                format!("-{}", money(&self.app, expense)),
                "pagamenti registrati",
                NEGATIVE,
            ),
            (
                "SALDO DEL MESE".to_string(),
                money(&self.app, net),
                "entrate meno uscite",
                if net.0 < 0 { NEGATIVE } else { INK },
            ),
            (
                "PATRIMONIO NETTO".to_string(),
                money(&self.app, self.app.net_worth.net),
                "attività meno passività",
                INK,
            ),
        ];
        for (index, (label, value, caption, color)) in cards.iter().enumerate() {
            let x = 158 + index as i32 * (width + 16);
            self.kpi(hdc, x, 458, width, label, value, caption, *color);
        }

        // Grafico del flusso di cassa: due serie, griglia leggera e mesi
        // leggibili. La scheda occupa l'ultima fascia libera della pagina.
        let card = Rect {
            left: 158,
            top: 550,
            right,
            bottom: 708,
        };
        self.soft_card(hdc, card);
        text(hdc, f, 178, 564, "Entrate e uscite", Style::Heading, INK);
        text(
            hdc,
            f,
            178,
            583,
            "Ultimi sei mesi, importi mensili",
            Style::Small,
            MUTED,
        );
        let months: Vec<CashFlowMonth> = self
            .app
            .cashflow
            .iter()
            .rev()
            .take(6)
            .rev()
            .cloned()
            .collect();
        if months.is_empty() {
            text(
                hdc,
                f,
                190,
                630,
                "Nessun movimento negli ultimi sei mesi.",
                Style::Body,
                MUTED,
            );
            return;
        }
        let plot_left = 196;
        let plot_right = 1018;
        let plot_top = 598;
        let plot_bottom = 674;
        let max = months
            .iter()
            .flat_map(|m| [m.inflow.units(), m.outflow.units()])
            .fold(1.0f64, f64::max);
        for step in 0..=3 {
            let y = plot_bottom - (plot_bottom - plot_top) * step / 3;
            hline(hdc, plot_left, plot_right, y, CHART_GRID);
        }
        hline(hdc, plot_left, plot_right, plot_bottom, BORDER);
        let slot = (plot_right - plot_left) / months.len() as i32;
        for (index, month) in months.iter().enumerate() {
            let center = plot_left + slot * index as i32 + slot / 2;
            let inflow = ((month.inflow.units() / max) * (plot_bottom - plot_top) as f64) as i32;
            let outflow = ((month.outflow.units() / max) * (plot_bottom - plot_top) as f64) as i32;
            let bar = (slot / 4).clamp(8, 18);
            if inflow > 0 {
                Canvas::new(hdc, f).round_rect(
                    Rect {
                        left: center - bar - 2,
                        top: plot_bottom - inflow,
                        right: center - 2,
                        bottom: plot_bottom,
                    },
                    bar / 2,
                    ACCENT,
                    ACCENT,
                );
            }
            if outflow > 0 {
                Canvas::new(hdc, f).round_rect(
                    Rect {
                        left: center + 2,
                        top: plot_bottom - outflow,
                        right: center + bar + 2,
                        bottom: plot_bottom,
                    },
                    bar / 2,
                    CHART_ROSE,
                    CHART_ROSE,
                );
            }
            text_center(
                hdc,
                f,
                center - slot / 2,
                center + slot / 2,
                680,
                &month_label(&month.month),
                Style::Small,
                MUTED,
            );
        }
        let legend = [("Entrate", ACCENT), ("Uscite", CHART_ROSE)];
        for (index, (label, color)) in legend.into_iter().enumerate() {
            let x = 1060 + index as i32 * 78;
            Canvas::new(hdc, f).round_rect(
                Rect {
                    left: x,
                    top: 602,
                    right: x + 9,
                    bottom: 611,
                },
                3,
                color,
                color,
            );
            text(hdc, f, x + 15, 600, label, Style::Small, INK);
        }
        let average = months
            .iter()
            .map(|m| m.inflow - m.outflow)
            .sum::<Money>()
            .split(months.len() as u32)
            .0;
        text(hdc, f, 1060, 630, "RISPARMIO MEDIO", Style::Label, MUTED);
        text(
            hdc,
            f,
            1060,
            648,
            &money(&self.app, average),
            Style::Number,
            if average.0 < 0 { NEGATIVE } else { POSITIVE },
        );
        text(
            hdc,
            f,
            1060,
            678,
            "La media degli ultimi sei mesi",
            Style::Small,
            MUTED,
        );
    }

    /// La Panoramica «Base»: quattro colonne, nessun grafico e nessun riquadro
    /// di riepilogo. Le quote vengono dalla cattura del 26/10/2026, non da
    /// proporzioni: se qualcuno le sposta, il confronto al pixel peggiora.
    fn paint_home_base(&mut self, hdc: Hdc, sections: u8) {
        let f = self.fonts;

        if sections & 0x01 != 0 {
            self.section(
                hdc,
                BASE_COLUMNS[0],
                BASE_SECTION_Y,
                "Operazioni frequenti",
                BASE_COLUMNS[0] + BASE_RULE_WIDTH,
            );
            text(
                hdc,
                f,
                158,
                112,
                "Si è scelto di non visualizzare alcun collegamento su",
                Style::Body,
                INK,
            );
            text(hdc, f, 158, 125, "questa pagina.", Style::Body, INK);
            let frequente = "Aggiungere un'operazione all'elenco";
            // La cattura mostra il collegamento con il rettangolo puntinato del
            // fuoco (il primo elemento della pagina): testo a 138, bordo in alto a
            // 136, in basso a 148, lati a 158 e 328. Il grigio del bordo è 112.
            let end = 158 + measure(hdc, f, Style::Body, frequente);
            text(hdc, f, 158, BASE_FOCUS_TOP + 2, frequente, Style::Body, INK);
            self.hits.add_labeled(
                158 - 3,
                BASE_FOCUS_TOP - 3,
                end + 3,
                BASE_FOCUS_BOTTOM + 1,
                Act::TxNew,
                frequente,
            );
            dotted_rect(
                hdc,
                158,
                BASE_FOCUS_TOP,
                end,
                BASE_FOCUS_BOTTOM,
                0x0070_7070,
            );
        }

        if sections & 0x02 != 0 {
            self.section(
                hdc,
                BASE_COLUMNS[1],
                BASE_SECTION_Y,
                "Vai ai centri finanziari di Money",
                BASE_COLUMNS[1] + BASE_RULE_WIDTH,
            );
            let centri: [(&str, i32, Page); 7] = [
                ("Conti", 102, Page::Accounts),
                ("Pagamenti e depositi", 122, Page::Scheduled),
                ("Fatturazione", 142, Page::Billing),
                ("Investimenti", 162, Page::Investments),
                ("Pianificazione", 182, Page::Budget),
                ("Categorie e beneficiari", 202, Page::Categories),
                ("Rendiconti", 222, Page::Reports),
            ];
            for (label, y, page) in centri {
                self.link(hdc, BASE_COLUMNS[1], y, label, Act::Go(page));
            }
        }

        if sections & 0x04 != 0 {
            self.section(
                hdc,
                BASE_COLUMNS[2],
                BASE_SECTION_Y,
                "Conti preferiti",
                BASE_COLUMNS[2] + BASE_RULE_WIDTH,
            );
            text(hdc, f, 752, BASE_TABLE_HEADER_Y, "Conto", Style::Bold, INK);
            text_right(
                hdc,
                f,
                BASE_AMOUNT_RIGHT,
                BASE_TABLE_HEADER_Y,
                "Saldo finale",
                Style::Bold,
                INK,
            );
            let banks = self.home_accounts();
            let mut row = BASE_TABLE_ROW_Y;
            for account in &banks {
                let name = ellipsis(&account.name, hdc, f, Style::Body, 240);
                text(hdc, f, 752, row, &name, Style::Body, INK);
                let balance = self.app.db.balance(account.id).unwrap_or_default();
                text_right(
                    hdc,
                    f,
                    BASE_AMOUNT_RIGHT,
                    row,
                    &saldo(&self.app, balance),
                    Style::Body,
                    INK,
                );
                let id = account.id;
                self.hits
                    .add(752, row - 3, 1028, row + 12, Act::OpenAccount(id));
                row += 18;
            }
            self.link(
                hdc,
                752,
                178,
                "Vai all'elenco conti",
                Act::Go(Page::Accounts),
            );
        }

        if sections & 0x08 != 0 {
            // Quarta colonna: «Annunci». L'icona è ritagliata dalla cattura (è il
            // globo con la freccia rossa), non ridisegnata: misurata 20x16 e
            // identica nelle due posizioni.
            blit(hdc, 1046, 78, (20, 16), HOME_IE);
            text(hdc, f, 1069, 82, "Annunci", Style::Bold, HEAD_BLUE);
            hline(hdc, 1049, 1326, 96, RULE);
            text(
                hdc,
                f,
                1049,
                102,
                "Click below to get the latest on personal finance from",
                Style::Body,
                INK,
            );
            text(hdc, f, 1049, 115, "MSN MoneyCentral.", Style::Body, INK);
            blit(hdc, 1046, 136, (20, 16), HOME_IE);
            let aggiorna = "Aggiorna informazioni via Internet";
            // Il collegamento in linea è grigio scuro (42,42,42), non nero: è il
            // colore che l'originale usa per le voci «via Internet» della pagina.
            let link_gray = 0x002A_2A2A;
            text(hdc, f, 1071, 138, aggiorna, Style::Body, link_gray);
            let end = 1071 + measure(hdc, f, Style::Body, aggiorna);
            self.hits
                .add(1068, 135, end + 4, 149, Act::OnlineMissing("MoneyCentral"));
            hline(hdc, 1071, end, 148, link_gray);
            text(
                hdc,
                f,
                1071,
                151,
                "Nessun aggiornamento recente",
                Style::Body,
                GRAY,
            );
        }

        if sections == 0 {
            text(
                hdc,
                f,
                158,
                112,
                "Nessuna sezione selezionata: aprire Strumenti > Opzioni per sceglierla.",
                Style::Body,
                INK,
            );
        }
    }

    /// La Panoramica «Completa»: cinque colonne, grafici e riepiloghi.
    fn paint_home_completa(&mut self, hdc: Hdc) {
        let f = self.fonts;

        // Cinque colonne, cinque superfici: la struttura della Panoramica
        // originale resta leggibile, ma ogni gruppo è una card del redesign.
        for (left, right) in [(148, 383), (386, 621), (624, 859), (862, 1097), (1100, 1335)] {
            self.soft_card(
                hdc,
                Rect {
                    left,
                    top: 70,
                    right,
                    bottom: 510,
                },
            );
        }

        self.section(hdc, 158, 82, "Operazioni frequenti", 375);
        // L'elenco dei collegamenti frequenti: Money lo riempie con le voci che
        // si usano di più. Prima qui compariva la frase dell'elenco vuoto
        // («Si è scelto di non visualizzare alcun collegamento…»), che è lo
        // stato che l'archivio dell'utente mostrava all'origine.
        let frequenti: [(&str, i32, Act); 3] = [
            ("Registrare un'operazione", 112, Act::TxNew),
            ("Aggiungere un'operazione all'elenco", 134, Act::TxNew),
            ("Trova un'operazione", 156, Act::Find),
        ];
        for (label, y, act) in frequenti {
            self.link(hdc, 158, y, label, act);
        }

        let today = chrono::Local::now().date_naive();

        // colonna 2 — centri finanziari
        self.section(hdc, 396, 82, "Centri finanziari di Money", 613);
        let links: [(&str, i32, Page); 6] = [
            ("Conti", 103, Page::Accounts),
            ("Pagamenti e depositi", 122, Page::Scheduled),
            ("Investimenti", 143, Page::Investments),
            ("Pianificazione", 162, Page::Budget),
            ("Categorie e beneficiari", 182, Page::Categories),
            ("Rendiconti", 202, Page::Reports),
        ];
        for (label, y, page) in links {
            self.link(hdc, 396, y, label, Act::Go(page));
        }
        // colonna 3 — conti preferiti, come la Panoramica certificata
        self.section(hdc, 634, 82, "Conti preferiti", 851);
        text(hdc, f, 634, 104, "Conto", Style::Bold, INK);
        text_right(hdc, f, 851, 104, "Saldo finale", Style::Bold, INK);
        let mut row = 122;
        for account in self.app.accounts.iter().take(3) {
            let balance = self.app.db.balance(account.id).unwrap_or_default();
            let shown = money(&self.app, balance);
            let amount_width = measure(hdc, f, Style::Body, &shown);
            let name = ellipsis(
                &account.name,
                hdc,
                f,
                Style::Body,
                (851 - 634 - amount_width - 12).max(60),
            );
            text(hdc, f, 634, row, &name, Style::Body, INK);
            text_right(
                hdc,
                f,
                851,
                row,
                &shown,
                Style::Body,
                INK,
            );
            let id = account.id;
            self.hits.add(634, row - 3, 851, row + 12, Act::Account(id));
            row += 18;
        }
        self.link(
            hdc,
            634,
            row + 2,
            "Vai all'elenco conti",
            Act::Go(Page::Accounts),
        );

        // colonna 4 — promemoria e pagamenti
        self.section_icon(hdc, 872, 80, "Promemoria", 1089, Icon::Warning);
        text(
            hdc,
            f,
            890,
            104,
            "Analizza gli interessi economici",
            Style::Body,
            INK,
        );
        self.hits.add(888, 101, 1089, 116, Act::Go(Page::Reports));
        text(hdc, f, 890, 124, "Pagamenti scaduti", Style::Body, INK);
        self.hits.add(888, 121, 1089, 136, Act::Go(Page::Scheduled));

        self.section(hdc, 872, 160, "Pagamenti e depositi", 1089);
        text(hdc, f, 872, 180, "Scaduto", Style::Bold, RED);
        let scheduled = self.app.db.scheduled().unwrap_or_default();
        let mut overdue: Vec<&Scheduled> =
            scheduled.iter().filter(|s| s.due_date <= today).collect();
        overdue.sort_by_key(|s| s.due_date);
        let mut pay_y = 200;
        for item in overdue.iter().take(4) {
            text(
                hdc,
                f,
                872,
                pay_y,
                &date_it(item.due_date),
                Style::Body,
                INK,
            );
            self.hits
                .add(872, pay_y - 3, 1089, pay_y + 30, Act::Go(Page::Scheduled));
            let amount = money(&self.app, item.amount);
            let room = 1089 - 948;
            let name = ellipsis(&item.payee, hdc, f, Style::Body, room.max(40));
            text(hdc, f, 948, pay_y, &name, Style::Body, INK);
            text_right(hdc, f, 1089, pay_y + 16, &amount, Style::Body, INK);
            pay_y += 38;
        }
        let link_y = 368;
        self.link(
            hdc,
            872,
            link_y,
            "Visualizza altri pagamenti e depositi",
            Act::Go(Page::Scheduled),
        );

        text(hdc, f, 872, 395, "Immissione automatica", Style::Bold, INK);
        // La serie che Money inserisce da sola: prima quelle marcate come
        // automatiche, altrimenti la prossima in scadenza, come fa l'originale
        // quando l'archivio non ha il contrassegno.
        let next = scheduled
            .iter()
            .filter(|s| s.auto)
            .min_by_key(|s| s.due_date)
            .or_else(|| scheduled.iter().min_by_key(|s| s.due_date));
        if let Some(item) = next {
            let y = 414;
            text(hdc, f, 872, y, &date_it(item.due_date), Style::Body, INK);
            let name = ellipsis(&item.payee, hdc, f, Style::Body, 1089 - 948);
            text(hdc, f, 948, y, &name, Style::Body, INK);
            let amount = money(&self.app, item.amount);
            text_right(hdc, f, 1089, y + 16, &amount, Style::Body, INK);
        }

        // colonna 5 — novità locali e suggerimenti
        self.section_icon(hdc, 1110, 80, "Novità", 1327, Icon::Globe);
        text(
            hdc,
            f,
            1110,
            102,
            "Nessun annuncio da mostrare: Cifra",
            Style::Body,
            INK,
        );
        text(
            hdc,
            f,
            1110,
            115,
            "funziona interamente sul tuo PC.",
            Style::Body,
            INK,
        );
        text(
            hdc,
            f,
            1110,
            140,
            "Personalizza la Panoramica…",
            Style::Body,
            ACCENT_DARK,
        );
        let customize = "Personalizza la Panoramica…";
        self.hits.add(
            1108,
            137,
            1110 + measure(hdc, f, Style::Body, customize),
            152,
            Act::Options,
        );

        self.section_icon(hdc, 1110, 180, "Suggerimenti", 1327, Icon::Tip);
        let budget_total: Money = self.app.budget_rows.iter().map(|row| row.budget).sum();
        let budget_used: Money = self
            .app
            .budget_rows
            .iter()
            .filter(|row| row.actual.0 < 0)
            .map(|row| row.actual.abs())
            .sum();
        if budget_total.is_zero() {
            text(hdc, f, 1110, 203, "Imposta un budget mensile", Style::Bold, ACCENT_DARK);
            text(
                hdc,
                f,
                1110,
                225,
                "Confronta le spese reali con i tuoi",
                Style::Body,
                MUTED,
            );
            text(
                hdc,
                f,
                1110,
                238,
                "limiti, senza fogli di calcolo.",
                Style::Body,
                MUTED,
            );
        } else {
            let used = if budget_total.is_zero() {
                0
            } else {
                (budget_used.units() / budget_total.units() * 100.0).round() as i32
            };
            text(
                hdc,
                f,
                1110,
                203,
                &format!("Budget utilizzato al {used}%"),
                Style::Bold,
                if used > 100 { NEGATIVE } else { ACCENT_DARK },
            );
            text(
                hdc,
                f,
                1110,
                225,
                "Spese e limiti a confronto.",
                Style::Body,
                MUTED,
            );
            text(
                hdc,
                f,
                1110,
                238,
                "Tieni il mese sotto controllo.",
                Style::Body,
                MUTED,
            );
        }
        text(hdc, f, 1110, 266, "Apri il budget", Style::Body, ACCENT_DARK);
        self.hits.add(
            1108,
            263,
            1110 + measure(hdc, f, Style::Body, "Apri il budget"),
            278,
            Act::Go(Page::Budget),
        );

        // Una lettura immediata del mese, sotto le cinque colonne: il grafico
        // non sostituisce nessun blocco originale, aggiunge il contesto.
        self.soft_card(
            hdc,
            Rect {
                left: 148,
                top: 526,
                right: 1335,
                bottom: 700,
            },
        );
        text(hdc, f, 172, 542, "Entrate e uscite", Style::Heading, INK);
        text(
            hdc,
            f,
            172,
            566,
            "Ultimi sei mesi · importi mensili",
            Style::Body,
            MUTED,
        );
        let flow = dashboard_cash_flow(&self.app, &self.app.month, 6);
        self.paint_cash_flow(
            hdc,
            Rect {
                left: 220,
                top: 592,
                right: 1312,
                bottom: 672,
            },
            &flow,
            686,
        );
    }

    /// Sezioni scelte per la Panoramica Personalizzata: bit 0 operazioni,
    /// bit 1 centri, bit 2 conti preferiti, bit 3 annunci. Il valore 15 è la
    /// vista Base completa, così un archivio nuovo si apre come l'originale.
    fn home_sections(&self) -> u8 {
        self.app
            .db
            .setting("home_sections")
            .and_then(|value| value.parse::<u8>().ok())
            .unwrap_or(HOME_ALL_SECTIONS)
            & HOME_ALL_SECTIONS
    }

    /// Conti della colonna «Conti preferiti»: il conto scelto in Preferiti
    /// viene per primo; senza scelta restano i primi tre conti correnti, come
    /// nella cattura certificata.
    fn home_accounts(&self) -> Vec<Account> {
        let saved = self.app.db.setting("favorite_accounts").unwrap_or_default();
        let mut rows: Vec<Account> = saved
            .split(',')
            .filter_map(|value| value.trim().parse::<i64>().ok())
            .filter_map(|id| {
                self.app
                    .accounts
                    .iter()
                    .find(|account| account.id == id)
                    .cloned()
            })
            .fold(Vec::new(), |mut rows, account| {
                if rows.len() < 3 && !rows.iter().any(|row| row.id == account.id) {
                    rows.push(account);
                }
                rows
            });
        if !rows.is_empty() {
            return rows;
        }
        let favorite = self
            .app
            .db
            .setting("favorite_account")
            .and_then(|value| value.parse::<i64>().ok())
            .and_then(|id| self.app.accounts.iter().find(|account| account.id == id));
        if let Some(account) = favorite {
            rows.push(account.clone());
        }
        for account in self
            .app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Bank)
        {
            if rows.len() >= 3 {
                break;
            }
            if !rows.iter().any(|row| row.id == account.id) {
                rows.push(account.clone());
            }
        }
        if rows.is_empty() {
            rows.extend(self.app.accounts.iter().take(3).cloned());
        }
        rows.truncate(3);
        rows
    }
}

/// I conti che compaiono nel riquadro «Principali conti» e nella colonna
/// destra: saldo reale, non il saldo di apertura, e ordine per peso assoluto.
fn dashboard_accounts(app: &MoneyApp) -> Vec<(Account, Money)> {
    let mut rows: Vec<(Account, Money)> = app
        .db
        .listed_accounts()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|account| {
            app.db
                .listed_balance(&account)
                .ok()
                .flatten()
                .map(|balance| (account, balance))
        })
        .collect();
    rows.sort_by_key(|(_, balance)| std::cmp::Reverse(balance.units().abs() as i64));
    rows.truncate(4);
    rows
}

fn dashboard_recent(app: &MoneyApp, limit: usize) -> Vec<TransactionView> {
    let mut rows = app.db.transactions(&TxFilter::default()).unwrap_or_default();
    rows.sort_by(|a, b| b.tx.date.cmp(&a.tx.date).then(b.tx.id.cmp(&a.tx.id)));
    rows.truncate(limit);
    rows
}

fn dashboard_scheduled(app: &MoneyApp, limit: usize) -> Vec<Scheduled> {
    let today = crate::model::today().min(crate::model::month_bounds(&app.month).1);
    let mut upcoming = Vec::new();
    for mut item in app.db.scheduled().unwrap_or_default() {
        if item.amount.0 >= 0 {
            continue;
        }
        let mut guard = 0;
        while item.due_date < today && guard < 240 {
            if !item.advance() {
                break;
            }
            guard += 1;
        }
        if item.due_date >= today {
            upcoming.push(item);
        }
    }
    upcoming.sort_by_key(|item| item.due_date);
    upcoming.truncate(limit);
    upcoming
}

/// Etichetta compatta per l'asse del grafico: i valori restano leggibili
/// senza rubare spazio alle barre.
fn axis_money(value: f64) -> String {
    if value >= 1_000_000.0 {
        format!("{:.0} Mln", value / 1_000_000.0)
    } else if value >= 1_000.0 {
        format!("{:.0} k", value / 1_000.0)
    } else {
        format!("{value:.0}")
    }
}

/// Flusso di cassa del periodo che l'utente sta guardando, non di «oggi»:
/// un archivio storico deve mostrare i mesi del registro, non mesi vuoti.
fn dashboard_cash_flow(app: &MoneyApp, end_month: &str, months: usize) -> Vec<CashFlowMonth> {
    let start_month = shift_month(end_month, -(months as i32 - 1));
    let start = NaiveDate::parse_from_str(&format!("{start_month}-01"), "%Y-%m-%d")
        .unwrap_or_else(|_| crate::model::today());
    reports::cash_flow(&app.db, start, months).unwrap_or_default()
}

fn dashboard_net_worth_delta(app: &MoneyApp) -> Option<Money> {
    let start = NaiveDate::parse_from_str(&format!("{}-01", app.month), "%Y-%m-%d").ok()?;
    let previous = start.pred_opt()?;
    let before = reports::net_worth_at(&app.db, previous).ok()?;
    Some(app.net_worth.net - before.net)
}

fn signed_money(app: &MoneyApp, value: Money) -> String {
    if value.0 > 0 {
        format!("+{}", money(app, value))
    } else {
        money(app, value)
    }
}

fn account_color(kind: AccountKind) -> u32 {
    match kind {
        AccountKind::Bank => AREA_CONTI,
        AccountKind::Cash => ACCENT,
        AccountKind::CreditCard => CHART_ROSE,
        AccountKind::Investment => CHART_AMBER,
        AccountKind::Loan => NEGATIVE,
        AccountKind::Asset => CHART_INDIGO,
        AccountKind::Invoice => CHART_SLATE,
    }
}

fn month_abbr(month: &str) -> String {
    month_label(month)
        .chars()
        .take(3)
        .collect::<String>()
        .to_uppercase()
}

/// Saldo della Panoramica. La valuta sta dopo il numero perché è così che
/// `format_money` la scrive per tutti gli importi dell'applicazione.
fn saldo(app: &MoneyApp, value: Money) -> String {
    money(app, value)
}

/// Rettangolo puntinato del fuoco: un pixel ogni due, sulle quattro cornici.
/// L'originale lo disegna sul collegamento scelto della Panoramica Base.
fn dotted_rect(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32, color: u32) {
    let mut x = left;
    while x <= right {
        fill(
            hdc,
            Rect {
                left: x,
                top,
                right: x + 1,
                bottom: top + 1,
            },
            color,
        );
        fill(
            hdc,
            Rect {
                left: x,
                top: bottom,
                right: x + 1,
                bottom: bottom + 1,
            },
            color,
        );
        x += 2;
    }
    let mut y = top;
    while y <= bottom {
        fill(
            hdc,
            Rect {
                left,
                top: y,
                right: left + 1,
                bottom: y + 1,
            },
            color,
        );
        fill(
            hdc,
            Rect {
                left: right,
                top: y,
                right: right + 1,
                bottom: y + 1,
            },
            color,
        );
        y += 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Geometria misurata sulla cattura certificata `screenshots/orig/home.png`
    /// (1360x725, Panoramica Base del 26/10/2026) e verificata dal confronto
    /// al pixel descritto in `PARITA_HOME.md`: quattro colonne a 297 px di
    /// passo, filetto di 277, tabella dei saldi a 104/122 e rettangolo del
    /// fuoco 136..148. Se qualcuno riporta la pagina alle quote della vecchia
    /// Completa, questo test cade prima del confronto al pixel.
    #[test]
    fn la_panoramica_base_ha_le_misure_della_cattura() {
        assert_eq!(BASE_COLUMNS, [158, 455, 752, 1049]);
        assert_eq!(BASE_COLUMNS[1] - BASE_COLUMNS[0], 297);
        assert_eq!(BASE_COLUMNS[2] - BASE_COLUMNS[1], 297);
        assert_eq!(BASE_COLUMNS[3] - BASE_COLUMNS[2], 297);
        assert_eq!(BASE_RULE_WIDTH, 277);
        assert_eq!(BASE_SECTION_Y, 82);
        assert_eq!(BASE_AMOUNT_RIGHT, 1029);
        assert_eq!(BASE_TABLE_HEADER_Y, 104);
        assert_eq!(BASE_TABLE_ROW_Y, 122);
        assert_eq!((BASE_FOCUS_TOP, BASE_FOCUS_BOTTOM), (136, 148));
        assert_eq!(VIEW_HITS, [(229, 246), (248, 265), (268, 285)]);
    }

    /// L'originale scrive «649,28 €», non «€ 649,28»: la differenza non è
    /// solo estetica, è l'ordine di valuta e numero letto dalla cattura.
    #[test]
    fn i_saldi_della_panoramica_mettono_la_valuta_dopo_il_numero() {
        assert_eq!(format_money(Money::from_cents(64_928), "EUR"), "649,28 €");
        assert_eq!(format_money(Money::from_cents(-500), "EUR"), "-5,00 €");
        assert_eq!(
            format_money(Money::from_cents(450_000_000), "ITL"),
            "4.500.000,00 Lit"
        );
    }

    #[test]
    fn il_conto_preferito_viene_prima_nella_panoramica() {
        let app = crate::ui::app::headless_app();
        let bank = app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Bank)
            .nth(1)
            .or_else(|| {
                app.accounts
                    .iter()
                    .find(|account| account.kind == AccountKind::Bank)
            })
            .map(|account| account.id)
            .expect("archivio headless senza conti correnti");
        let shell = Shell::new(app);
        shell
            .app
            .db
            .set_setting("favorite_account", &bank.to_string())
            .unwrap();
        let rows = shell.home_accounts();
        assert_eq!(rows.first().map(|account| account.id), Some(bank));
    }

    #[test]
    fn i_tre_conti_preferiti_sono_letti_in_ordine() {
        let app = crate::ui::app::headless_app();
        let ids: Vec<i64> = app
            .accounts
            .iter()
            .filter(|account| account.kind == AccountKind::Bank)
            .take(2)
            .map(|account| account.id)
            .collect();
        assert_eq!(ids.len(), 2, "servono due conti correnti nella fixture");
        let shell = Shell::new(app);
        shell
            .app
            .db
            .set_setting("favorite_accounts", &format!("{},{}", ids[1], ids[0]))
            .unwrap();
        let rows = shell.home_accounts();
        assert_eq!(
            rows.iter().map(|account| account.id).collect::<Vec<_>>(),
            vec![ids[1], ids[0]]
        );
    }

    #[test]
    fn la_panoramica_personalizzata_legge_le_sezioni_salvate() {
        let shell = Shell::new(crate::ui::app::headless_app());
        shell.app.db.set_setting("home_sections", "5").unwrap();
        assert_eq!(shell.home_sections(), 5);
        shell.app.db.set_setting("home_sections", "15").unwrap();
        assert_eq!(shell.home_sections(), HOME_ALL_SECTIONS);
    }
}
