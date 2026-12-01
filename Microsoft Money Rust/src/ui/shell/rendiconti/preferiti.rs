//! preferiti.rs — i rendiconti salvati nel gruppo «Preferiti».
//!
//! L'originale tiene qui i rendiconti che l'utente ha messo da parte. La lista
//! vive nelle impostazioni dell'archivio (`report_favorites`) come sequenza
//! «gruppo:voce:titolo», nello stesso ordine di aggiunta: così sopravvive alla
//! chiusura del programma senza toccare lo schema del database.
//!
//! Il titolo è **salvato insieme alla voce** e non ricalcolato alla lettura.
//! Serve ai rendiconti mensili, che prendono il nome dal mese: senza il titolo
//! memorizzato, un preferito salvato a novembre si chiamerebbe col mese in cui
//! lo si guarda, e l'etichetta del rendiconto cambiarebbe da sola col tempo.
//!
//! Prima di questo modulo il gruppo «Preferiti» non aveva nulla da mostrare e
//! il pulsante «Elimina» rispondeva sempre «Nessun rendiconto preferito da
//! eliminare», perché nessuna parte del programma scriveva mai la lista.

use super::*;

/// Chiave della lista nelle impostazioni dell'archivio.
pub(crate) const SETTING: &str = "report_favorites";

/// Un rendiconto messo da parte: la voce del catalogo e il titolo che aveva
/// nel momento in cui è stato salvato.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Preferito {
    pub gruppo: usize,
    pub voce: usize,
    pub titolo: String,
}

/// I separatori sono `:` (fra i tre campi) e `,` (fra le righe): nel titolo
/// vanno neutralizzati, altrimenti un titolo con una virgola spezzerebbe la
/// lista. `%` fa da carattere di fuga.
fn proteggi(testo: &str) -> String {
    let mut uscita = String::with_capacity(testo.len());
    for ch in testo.chars() {
        match ch {
            '%' => uscita.push_str("%25"),
            ',' => uscita.push_str("%2C"),
            ':' => uscita.push_str("%3A"),
            '\n' | '\r' => uscita.push(' '),
            _ => uscita.push(ch),
        }
    }
    uscita
}

fn scopri(testo: &str) -> String {
    let mut uscita = String::with_capacity(testo.len());
    let mut resto = testo;
    while let Some(pos) = resto.find('%') {
        uscita.push_str(&resto[..pos]);
        resto = &resto[pos..];
        let (pezzo, lungo) = match resto.get(..3) {
            Some("%25") => ("%", 3),
            Some("%2C") => (",", 3),
            Some("%3A") => (":", 3),
            _ => ("%", 1),
        };
        uscita.push_str(pezzo);
        resto = &resto[lungo..];
    }
    uscita.push_str(resto);
    uscita
}

/// Le voci salvate, nell'ordine di aggiunta. Le righe illeggibili o fuori
/// catalogo vengono scartate invece di far fallire la lettura; una riga senza
/// titolo (scritta da una versione precedente) lo ricava dal catalogo.
pub(crate) fn lista(shell: &Shell) -> Vec<Preferito> {
    shell
        .app
        .db
        .setting(SETTING)
        .unwrap_or_default()
        .split(',')
        .filter_map(|riga| {
            let mut campi = riga.splitn(3, ':');
            let gruppo = campi.next()?.trim().parse::<usize>().ok()?;
            let voce = campi.next()?.trim().parse::<usize>().ok()?;
            if gruppo >= gruppi::GRUPPI.len() || gruppo == 6 || voce >= gruppi::quanti(gruppo) {
                return None;
            }
            let titolo = match campi.next() {
                Some(titolo) if !titolo.trim().is_empty() => scopri(titolo),
                _ => titolo(gruppo, voce),
            };
            Some(Preferito {
                gruppo,
                voce,
                titolo,
            })
        })
        .collect()
}

fn scrivi(shell: &mut Shell, voci: &[Preferito]) {
    let testo: Vec<String> = voci
        .iter()
        .map(|p| format!("{}:{}:{}", p.gruppo, p.voce, proteggi(&p.titolo)))
        .collect();
    let _ = shell.app.db.set_setting(SETTING, &testo.join(","));
}

/// Aggiunge un rendiconto ai preferiti con il titolo che ha adesso. Torna
/// `false` se non è una voce del catalogo o se era già salvato.
pub(crate) fn aggiungi(shell: &mut Shell, gruppo: usize, voce: usize) -> bool {
    if gruppo == 6 || gruppo >= gruppi::GRUPPI.len() || voce >= gruppi::quanti(gruppo) {
        return false;
    }
    let mut voci = lista(shell);
    if voci.iter().any(|p| p.gruppo == gruppo && p.voce == voce) {
        return false;
    }
    voci.push(Preferito {
        gruppo,
        voce,
        titolo: titolo(gruppo, voce),
    });
    scrivi(shell, &voci);
    true
}

/// Elimina la voce all'indice indicato (0-based) e torna quella tolta, così il
/// chiamante può dire quale rendiconto ha lasciato la lista.
pub(crate) fn elimina(shell: &mut Shell, indice: usize) -> Option<Preferito> {
    let mut voci = lista(shell);
    if indice >= voci.len() {
        return None;
    }
    let tolta = voci.remove(indice);
    scrivi(shell, &voci);
    Some(tolta)
}

/// Indice del preferito che punta a quella voce del catalogo, se c'è.
pub(crate) fn posizione(shell: &Shell, gruppo: usize, voce: usize) -> Option<usize> {
    lista(shell)
        .iter()
        .position(|p| p.gruppo == gruppo && p.voce == voce)
}

/// Titolo che il catalogo dà oggi a una voce: serve al momento del salvataggio.
pub(crate) fn titolo(gruppo: usize, voce: usize) -> String {
    gruppi::titolo(gruppo, voce, chrono::Local::now().date_naive())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    #[test]
    fn aggiunge_elimina_e_conserva_l_ordine() {
        let mut shell = shell();
        assert!(lista(&shell).is_empty());
        assert!(aggiungi(&mut shell, 1, 0));
        assert!(aggiungi(&mut shell, 4, 2));
        // La stessa voce non entra due volte.
        assert!(!aggiungi(&mut shell, 1, 0));
        let voci = lista(&shell);
        assert_eq!(
            voci.iter().map(|p| (p.gruppo, p.voce)).collect::<Vec<_>>(),
            vec![(1, 0), (4, 2)]
        );
        // La lista vive nelle impostazioni, quindi sopravvive al riavvio, e
        // porta con sé i titoli.
        let grezzo = shell.app.db.setting(SETTING).unwrap_or_default();
        assert_eq!(grezzo, format!("1:0:{},4:2:{}", titolo(1, 0), titolo(4, 2)));
        let tolta = elimina(&mut shell, 0).expect("la prima voce c'è");
        assert_eq!((tolta.gruppo, tolta.voce), (1, 0));
        assert_eq!(lista(&shell).len(), 1);
        assert_eq!(elimina(&mut shell, 5), None);
    }

    #[test]
    fn il_titolo_salvato_non_cambia_col_tempo() {
        let mut shell = shell();
        // Un mensile salvato anni fa: il titolo resta quello di allora anche
        // se il catalogo, oggi, darebbe un nome diverso.
        let oggi = titolo(5, 0);
        let _ = shell
            .app
            .db
            .set_setting(SETTING, "5:0:Resoconto mensile di luglio 1999");
        let voci = lista(&shell);
        assert_eq!(voci.len(), 1);
        assert_eq!(voci[0].titolo, "Resoconto mensile di luglio 1999");
        assert_ne!(voci[0].titolo, oggi, "il catalogo oggi direbbe altro");
        assert!(!oggi.is_empty());
    }

    #[test]
    fn i_separatori_nel_titolo_non_spezzano_la_lista() {
        let mut shell = shell();
        // Nel file i separatori sono protetti: virgola, due punti e il
        // carattere di fuga non spezzano la riga.
        let _ = shell
            .app
            .db
            .set_setting(SETTING, "1:0:Spese%2C incassi%3A totale 50%25");
        assert!(aggiungi(&mut shell, 4, 2));
        let voci = lista(&shell);
        assert_eq!(voci[0].titolo, "Spese, incassi: totale 50%");
        assert_eq!(voci.len(), 2);
    }

    #[test]
    fn le_voci_fuori_catalogo_non_entrano() {
        let mut shell = shell();
        assert!(
            !aggiungi(&mut shell, 6, 0),
            "il gruppo Preferiti non si salva"
        );
        assert!(!aggiungi(&mut shell, 99, 0));
        assert!(!aggiungi(&mut shell, 1, 999));
        assert!(lista(&shell).is_empty());
    }

    #[test]
    fn il_comando_di_menu_salva_il_rendiconto_aperto() {
        use crate::ui::shell::commands::Act;
        let mut shell = shell();
        shell.reports.open = Some((1, 0));
        assert!(shell.activate(Act::Favorites));
        assert_eq!(lista(&shell).len(), 1);
        assert_eq!(posizione(&shell, 1, 0), Some(0));
        // Lo stesso comando è un interruttore: la seconda volta lo toglie.
        assert!(shell.activate(Act::Favorites));
        assert!(lista(&shell).is_empty());
        assert_eq!(posizione(&shell, 1, 0), None);
    }

    #[test]
    fn le_righe_illeggibili_vengono_scartate() {
        let mut shell = shell();
        let _ = shell.app.db.set_setting(SETTING, "1:0,rotto,99:1,4:2");
        let voci = lista(&shell);
        assert_eq!(
            voci.iter().map(|p| (p.gruppo, p.voce)).collect::<Vec<_>>(),
            vec![(1, 0), (4, 2)]
        );
        // Le righe vecchie senza titolo lo ricavano dal catalogo.
        assert_eq!(voci[0].titolo, titolo(1, 0));
    }
}
