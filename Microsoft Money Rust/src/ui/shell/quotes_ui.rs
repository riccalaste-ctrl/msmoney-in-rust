//! quotes_ui — l'aggiornamento delle quotazioni visto dal guscio.
//!
//! Il download e la conversione sono in `engine::quotes`; qui c'è solo il
//! dialogo con la finestra: un thread per il lotto, `WM_QUOTES` per il ritorno,
//! la scrittura nell'archivio e il messaggio d'epoca quando non risponde
//! nessuno.

use super::*;

/// Il testo d'epoca per un servizio che non risponde: lo stesso di «MoneyZone»,
/// con il nome del servizio di quotazioni.
pub(super) fn quotes_offline_message() -> String {
    ONLINE_MISSING.replace("%s", QUOTES_SERVICE)
}

/// Intervallo della sincronizzazione prezzi in background: 6 ore.
pub(super) const QUOTES_INTERVAL_MS: u32 = 6 * 60 * 60 * 1000;
/// Identificativo del timer di sincronizzazione.
pub(super) const QUOTES_TIMER_ID: usize = 1;

/// Titoli da chiedere al servizio: quelli con una posizione o già quotati.
/// Un titolo senza simbolo non si chiede a nessuno.
pub(super) fn quote_jobs(securities: &[Security], held: &[i64]) -> Vec<(i64, String)> {
    securities
        .iter()
        .filter(|s| !s.symbol.trim().is_empty())
        .filter(|s| held.contains(&s.id) || !s.price.is_zero())
        .map(|s| (s.id, s.symbol.clone()))
        .collect()
}

impl Shell {
    /// Sincronizzazione in background (timer e avvio): come il comando manuale
    /// ma senza messaggi se la rete non risponde; i prezzi vecchi restano.
    pub(super) fn sync_quotes_in_background(&mut self) {
        // Se c'è già una richiesta in volo non la si marca «quieta»: quella
        // richiesta può essere partita da un comando dell'utente e il suo esito
        // va mostrato.
        if self.quotes_pending {
            return;
        }
        self.quiet_quotes = true;
        self.start_quote_update();
    }

    /// Chiede i prezzi in un thread: la finestra resta viva e il lotto torna
    /// con `WM_QUOTES`. Una richiesta alla volta: due clic non raddoppiano il
    /// download.
    pub(super) fn start_quote_update(&mut self) {
        if self.quotes_pending {
            // Un comando manuale durante un aggiornamento automatico: l'esito
            // della richiesta in volo torna a essere quello che l'utente aspetta.
            self.quiet_quotes = false;
            self.status = "Aggiornamento quotazioni già in corso…".into();
            return;
        }
        let held: Vec<i64> = self
            .app
            .holdings
            .iter()
            .map(|h| h.holding.security_id)
            .collect();
        let jobs = quote_jobs(&self.securities, &held);
        if jobs.is_empty() {
            if !self.quiet_quotes {
                self.status = "Nessun titolo da quotare.".into();
            }
            return;
        }
        self.quotes_pending = true;
        // La sincronizzazione automatica resta muta: il suo esito vive nella
        // pagina Investimenti e non deve coprire i comandi del rendiconto.
        if !self.quiet_quotes {
            self.status = "Aggiornamento quotazioni in corso…".into();
        }
        let base = self.app.db.base_currency();
        let hwnd = self.hwnd;
        std::thread::spawn(move || {
            let batch = quotes::download_batch(&jobs, &base);
            let raw = Box::into_raw(Box::new(batch));
            let posted = unsafe { PostMessageW(hwnd, WM_QUOTES, 0, raw as isize) };
            if posted == 0 {
                // La finestra non c'è più: il lotto va liberato qui.
                drop(unsafe { Box::from_raw(raw) });
            }
        });
    }

    /// Applica il lotto arrivato dal thread. Se nessun simbolo ha risposto si
    /// dà il messaggio classico dell'originale; un simbolo sbagliato non
    /// impedisce di salvare gli altri.
    pub(super) fn finish_quote_update(&mut self, batch: quotes::QuoteBatch) {
        self.quotes_pending = false;
        let mut prices: Vec<(i64, Money)> = Vec::new();
        let mut failed = 0usize;
        for (id, result) in batch {
            match result {
                Ok(price) => prices.push((id, price)),
                Err(_) => failed += 1,
            }
        }
        let quiet = self.quiet_quotes;
        if prices.is_empty() {
            if quiet {
                self.quiet_quotes = false;
                return;
            }
            self.status = "Quotazioni non aggiornate.".into();
            let body = wide(&quotes_offline_message());
            let caption = wide("Microsoft Money");
            unsafe {
                MessageBoxW(self.hwnd, body.as_ptr(), caption.as_ptr(), 0x0000_0030);
            }
            return;
        }
        self.quiet_quotes = false;
        match self.app.db.set_security_prices(&prices) {
            Ok(count) => {
                // I cambi usati per convertire i prezzi restano nell'archivio,
                // così rendiconti e convertitore usano gli stessi valori anche
                // dopo un riavvio o senza rete.
                for (code, rate) in crate::engine::currency::live_rates() {
                    let _ = self.app.db.set_setting(&format!("fx_{code}"), &rate.to_string());
                }
                let stamp = chrono::Local::now().format("%d/%m/%Y %H:%M").to_string();
                let _ = self.app.db.set_setting(QUOTES_UPDATED_KEY, &stamp);
                self.app.reload();
                self.reload();
                if !quiet {
                    self.status = if failed == 0 {
                        format!("{count} quotazioni aggiornate ({stamp}).")
                    } else {
                        format!("{count} quotazioni aggiornate, {failed} non disponibili.")
                    };
                }
            }
            Err(err) => {
                self.status = format!("Prezzi non salvati: {err}");
                let body = wide(&format!(
                    "Impossibile salvare i prezzi nell'archivio:\n{err}"
                ));
                let caption = wide("Microsoft Money");
                unsafe {
                    MessageBoxW(self.hwnd, body.as_ptr(), caption.as_ptr(), 0x0000_0030);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titolo(id: i64, symbol: &str, price: Money) -> Security {
        Security {
            id,
            symbol: symbol.to_string(),
            name: symbol.to_string(),
            kind: "fondo".to_string(),
            price,
            prev_close: Money::ZERO,
        }
    }

    /// Si quotano i titoli che hanno una posizione o un prezzo; un titolo
    /// senza simbolo non si chiede a nessuno. È la regola che manda i due ETF
    /// dell'archivio al servizio.
    #[test]
    fn da_quotare_sono_i_titoli_detenuti_o_con_prezzo() {
        let securities = [
            titolo(58, "CSSPX.MI", Money::ZERO),
            titolo(59, "SPXS.MI", Money::from_units(13)),
            titolo(60, "", Money::from_units(5)),
            titolo(61, "ENI.MI", Money::ZERO),
        ];
        let jobs = quote_jobs(&securities, &[58]);
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0], (58, "CSSPX.MI".to_string()));
        assert_eq!(jobs[1], (59, "SPXS.MI".to_string()));
    }

    #[test]
    fn senza_rete_il_messaggio_e_quello_del_servizio() {
        assert_eq!(
            quotes_offline_message(),
            "Impossibile trovare i Servizi in linea relativi a Quotazioni in linea."
        );
    }
}
