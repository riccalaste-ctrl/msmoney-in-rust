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

/// Risposta del thread di ricerca titoli. Il `Result` è già in forma di
/// messaggio: la finestra non deve conoscere altro del servizio.
pub(super) struct SecuritySearchReply {
    pub(super) result: Result<Vec<quotes::SearchHit>, String>,
}

/// Apre un indirizzo con il programma predefinito. `ShellExecute` non passa
/// da `cmd`, quindi un simbolo con `&` non può diventare un altro comando.
pub(super) fn open_external(url: &str) {
    let verb = wide("open");
    let file = wide(url);
    unsafe {
        ShellExecuteW(
            0,
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        );
    }
}

impl Shell {
    /// Avvia la ricerca Yahoo in un thread: la finestra resta viva e i
    /// risultati tornano con `WM_SECURITY_SEARCH`.
    pub(super) fn start_security_search(&mut self) {
        if self.security_pending {
            self.security_status = "Una ricerca è già in corso…".into();
            return;
        }
        let query = self.security_query.trim().to_string();
        if query.is_empty() {
            self.security_status = "Scrivere un nome o un simbolo da cercare.".into();
            self.security_focus = true;
            return;
        }
        self.security_pending = true;
        self.security_status = format!("Ricerca di «{query}» in corso…");
        self.security_results.clear();
        let hwnd = self.hwnd;
        std::thread::spawn(move || {
            let result = quotes::search_securities(&query).map_err(|err| format!("{err:#}"));
            let raw = Box::into_raw(Box::new(SecuritySearchReply { result }));
            let posted = unsafe { PostMessageW(hwnd, WM_SECURITY_SEARCH, 0, raw as isize) };
            if posted == 0 {
                drop(unsafe { Box::from_raw(raw) });
            }
        });
    }

    /// Applica la risposta del thread di ricerca: risultati, nessun risultato
    /// ed errore restano tre stati distinti (e l'errore non cancella la
    /// possibilità di aprire Yahoo dal pulsante).
    pub(super) fn finish_security_search(&mut self, reply: SecuritySearchReply) {
        self.security_pending = false;
        match reply.result {
            Ok(hits) => {
                self.security_results = hits;
                self.security_status = if self.security_results.is_empty() {
                    "Nessun risultato per questa ricerca.".into()
                } else {
                    format!("{} risultati", self.security_results.len())
                };
            }
            Err(err) => {
                self.security_results.clear();
                self.security_status = format!("Ricerca non riuscita: {err}");
            }
        }
    }

    /// Chiede i prezzi in un thread: la finestra resta viva e il lotto torna
    /// con `WM_QUOTES`. Una richiesta alla volta: due clic non raddoppiano il
    /// download. Parte solo da un comando: aprire l'archivio non cambia i
    /// prezzi che l'archivio contiene.
    pub(super) fn start_quote_update(&mut self) {
        if self.quotes_pending {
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
            self.status = "Nessun titolo da quotare.".into();
            return;
        }
        self.quotes_pending = true;
        self.status = "Aggiornamento quotazioni in corso…".into();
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
        let mut prices: Vec<(i64, Price)> = Vec::new();
        let mut failed = 0usize;
        for (id, result) in batch {
            match result {
                Ok(price) => prices.push((id, price)),
                Err(_) => failed += 1,
            }
        }
        if prices.is_empty() {
            self.status = "Quotazioni non aggiornate.".into();
            let body = wide(&quotes_offline_message());
            let caption = wide("Cifra");
            unsafe {
                MessageBoxW(self.hwnd, body.as_ptr(), caption.as_ptr(), 0x0000_0030);
            }
            return;
        }
        match self.app.db.set_security_prices(&prices) {
            Ok(count) => {
                // I cambi usati per convertire i prezzi restano nell'archivio,
                // così rendiconti e convertitore usano gli stessi valori anche
                // dopo un riavvio o senza rete.
                for (code, rate) in crate::engine::currency::live_rates() {
                    let _ = self
                        .app
                        .db
                        .set_setting(&format!("fx_{code}"), &rate.to_string());
                }
                let stamp = chrono::Local::now().format("%d/%m/%Y %H:%M").to_string();
                let _ = self.app.db.set_setting(QUOTES_UPDATED_KEY, &stamp);
                self.app.reload();
                self.reload();
                self.status = if failed == 0 {
                    format!("{count} quotazioni aggiornate ({stamp}).")
                } else {
                    format!("{count} quotazioni aggiornate, {failed} non disponibili.")
                };
            }
            Err(err) => {
                self.status = format!("Prezzi non salvati: {err}");
                let body = wide(&format!(
                    "Impossibile salvare i prezzi nell'archivio:\n{err}"
                ));
                let caption = wide("Cifra");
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

    fn titolo(id: i64, symbol: &str, price: Price) -> Security {
        Security {
            id,
            symbol: symbol.to_string(),
            name: symbol.to_string(),
            kind: "fondo".to_string(),
            price,
            prev_close: Price::ZERO,
            prev_year_close: Price::ZERO,
        }
    }

    /// Si quotano i titoli che hanno una posizione o un prezzo; un titolo
    /// senza simbolo non si chiede a nessuno. È la regola che manda i due ETF
    /// dell'archivio al servizio.
    #[test]
    fn da_quotare_sono_i_titoli_detenuti_o_con_prezzo() {
        let securities = [
            titolo(58, "CSSPX.MI", Price::ZERO),
            titolo(59, "SPXS.MI", Price::from_float(13.0)),
            titolo(60, "", Price::from_float(5.0)),
            titolo(61, "ENI.MI", Price::ZERO),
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
