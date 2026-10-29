# -*- coding: utf-8 -*-
import io

p = 'src/ui/app.rs'
s = io.open(p, encoding='utf-8', newline='').read()
start = s.index('    pub fn print_invoice(&mut self, id: i64) -> anyhow::Result<()> {')
end = s.index("    /// Stampa il registro IVA del mese con la liquidazione.")

new = r'''    pub fn print_invoice(&mut self, id: i64) -> anyhow::Result<()> {
        let invoice = self
            .db
            .invoice(id)?
            .ok_or_else(|| anyhow::anyhow!("fattura non trovata"))?;
        let totals = vat::totals(&invoice.lines);
        let party = self
            .parties
            .iter()
            .find(|p| Some(p.id) == invoice.party_id)
            .cloned();
        let is_sale = invoice.kind == InvoiceKind::Sale;
        let mut doc = PdfDoc::new(&format!("Fattura {}", invoice.number));

        let left = PdfDoc::MARGIN;
        let right = PdfDoc::WIDTH - PdfDoc::MARGIN;
        let width = right - left;

        // ------------------------------------------------------- intestazione
        doc.at(left, 806.0, "FILE PERSONALE", true, 8.0);
        doc.at(
            left,
            794.0,
            "Microsoft Money 2000 · Fatturazione",
            false,
            7.5,
        );
        doc.at(
            left,
            762.0,
            if is_sale { "FATTURA" } else { "FATTURA DI ACQUISTO" },
            true,
            22.0,
        );
        doc.right(
            right,
            806.0,
            &format!("Numero {}", invoice.number),
            true,
            10.5,
        );
        doc.right(
            right,
            792.0,
            &format!("Data {}", invoice.date.format("%d/%m/%Y")),
            false,
            9.0,
        );
        doc.right(
            right,
            779.0,
            &format!("Scadenza {}", invoice.due_date.format("%d/%m/%Y")),
            false,
            9.0,
        );
        doc.right(
            right,
            766.0,
            if invoice.paid {
                "Stato: saldata"
            } else {
                "Stato: aperta"
            },
            false,
            9.0,
        );
        doc.line(left, 752.0, right, 752.0, 0.30, 1.2);

        // --------------------------------------------------- cedente/destinatario
        let (cedente, destinatario) = if is_sale {
            (None, party.as_ref())
        } else {
            (party.as_ref(), None)
        };
        let mut draw_party = |doc: &mut PdfDoc, x: f32, label: &str, p: Option<&Party>| {
            doc.at(x, 736.0, label, true, 7.5);
            let mut y = 722.0;
            match p {
                Some(p) => {
                    doc.at(x, y, &p.name, true, 10.0);
                    y -= 12.0;
                    if !p.address.is_empty() {
                        for line in p.address.lines().take(2) {
                            doc.at(x, y, line, false, 8.5);
                            y -= 11.0;
                        }
                    }
                    if !p.vat_number.is_empty() {
                        doc.at(x, y, &format!("P. IVA {}", p.vat_number), false, 8.5);
                        y -= 11.0;
                    }
                    if !p.tax_code.is_empty() {
                        doc.at(x, y, &format!("C.F. {}", p.tax_code), false, 8.5);
                        y -= 11.0;
                    }
                    if !p.email.is_empty() {
                        doc.at(x, y, &p.email, false, 8.5);
                    }
                }
                None => {
                    doc.at(x, y, "File personale", true, 10.0);
                    y -= 12.0;
                    doc.at(x, y, "Contribuente", false, 8.5);
                }
            }
        };
        draw_party(&mut doc, left, "CEDENTE", cedente);
        draw_party(&mut doc, left + width / 2.0 + 18.0, "DESTINATARIO", destinatario);

        // -------------------------------------------------------------- tabella
        let widths = [231.0, 45.0, 85.0, 45.0, 98.0];
        let header_top = 650.0;
        doc.band(left, header_top - 18.0, width, 18.0, 0.90);
        doc.rect(left, header_top - 18.0, width, 18.0, 0.45, 0.7);
        let labels = ["Descrizione", "Qtà", "Prezzo", "IVA", "Importo"];
        let mut x = left + 4.0;
        for (i, label) in labels.iter().enumerate() {
            if i == 0 {
                doc.at(x, header_top - 13.0, label, true, 8.5);
            } else {
                doc.right(
                    x + widths[i] - 8.0,
                    header_top - 13.0,
                    label,
                    true,
                    8.5,
                );
            }
            x += widths[i];
        }

        let mut row_top = header_top - 18.0;
        for line in &invoice.lines {
            if row_top < 150.0 {
                doc.page_break();
                row_top = 780.0;
                doc.band(left, row_top - 18.0, width, 18.0, 0.90);
                doc.rect(left, row_top - 18.0, width, 18.0, 0.45, 0.7);
            }
            let cells = [
                line.description.clone(),
                format!("{:.2}", line.quantity).replace('.', ","),
                self.fmt(line.unit_price),
                format!("{:.0}%", line.vat_rate),
                self.fmt(line.taxable()),
            ];
            let mut x = left + 4.0;
            for (i, cell) in cells.iter().enumerate() {
                let text = truncate_to_width(cell, 9.0, widths[i] - 8.0, i > 0);
                if i == 0 {
                    doc.at(x, row_top - 13.0, &text, false, 9.0);
                } else {
                    doc.right(x + widths[i] - 8.0, row_top - 13.0, &text, false, 9.0);
                }
                x += widths[i];
            }
            row_top -= 17.0;
            doc.line(left, row_top, right, row_top, 0.80, 0.4);
            if row_top < 150.0 {
                doc.page_break();
                row_top = 800.0;
            }
        }
        // Bordi verticali della tabella.
        let mut vx = left;
        for w in widths {
            doc.line(vx, header_top, vx, row_top, 0.75, 0.4);
            vx += w;
        }
        doc.line(vx, header_top, vx, row_top, 0.75, 0.4);

        // --------------------------------------------------------------- totali
        let box_w = 235.0;
        let box_x = right - box_w;
        let mut y = row_top - 26.0;
        doc.at(box_x, y, "Imponibile", false, 9.0);
        doc.right(right - 4.0, y, &self.fmt(totals.taxable), false, 9.0);
        y -= 14.0;
        for (rate, taxable, tax) in vat::vat_breakdown(&invoice.lines) {
            doc.at(
                box_x,
                y,
                &format!("IVA {:.0}% su {}", rate, self.fmt(taxable)),
                false,
                9.0,
            );
            doc.right(right - 4.0, y, &self.fmt(tax), false, 9.0);
            y -= 14.0;
        }
        y -= 4.0;
        doc.band(box_x, y - 4.0, box_w, 20.0, 0.90);
        doc.rect(box_x, y - 4.0, box_w, 20.0, 0.45, 0.7);
        doc.at(box_x + 4.0, y, "TOTALE FATTURA", true, 10.0);
        doc.right(right - 4.0, y, &self.fmt(totals.total), true, 10.0);

        if !invoice.notes.is_empty() {
            y -= 34.0;
            doc.at(left, y, "Note", true, 8.0);
            let mut ny = y - 12.0;
            for line in wrap_text(&invoice.notes, 9.0, width - 20.0) {
                doc.at(left, ny, &line, false, 8.5);
                ny -= 11.0;
            }
        }

        // --------------------------------------------------------------- footer
        doc.line(left, 90.0, right, 90.0, 0.60, 0.6);
        doc.at(left, 78.0, "Documento generato da Microsoft Money 2000 Rust Edition.", false, 7.5);
        doc.right(right, 78.0, "Pagina 1", false, 7.5);

        self.save_pdf(doc, &format!("fattura_{}.pdf", invoice.number.replace('/', "-")))?;
        Ok(())
    }

'''
s = s[:start] + new + s[end:]
io.open(p, 'w', encoding='utf-8', newline='').write(s)
print('print_invoice riscritta')
