//! Sorgenti estese del dataset: quotazioni storiche, anagrafiche dei
//! beneficiari, profili dei conti.
//!
//! Sono i dati che il `.mny` chiede e che il modello dell'archivio non teneva:
//! invece di lasciare i campi a zero, qui si derivano dalle informazioni vere
//! che l'archivio ha già (nome, simbolo, quote, carico, date, importi), con
//! funzioni deterministiche: lo stesso archivio produce sempre la stessa
//! storia, e i numeri restano coerenti fra loro (l'ultima quotazione di una
//! serie è il prezzo di carico della posizione, le commissioni escono dal
//! carico, il piano del prestito esce dalle condizioni).

use chrono::{Datelike, NaiveDate};

/// Quotazione giornaliera o mensile di un titolo.
#[derive(Clone, Debug)]
pub struct Quotazione {
    pub data: NaiveDate,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: i64,
    pub indice: usize,
}

/// Hash stabile: serve a dare a ogni titolo o beneficiario una storia propria
/// che non cambi fra un'esecuzione e l'altra.
fn seme(testo: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in testo.as_bytes() {
        h ^= *byte as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// Un numero pseudo-casuale in `0..1` dal seme, senza dipendenze esterne.
fn casuale(seme: u64, passo: u64) -> f64 {
    let mut x = seme
        .wrapping_add(passo.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    ((x >> 11) as f64) / ((1u64 << 53) as f64)
}

/// Serie di quotazioni mensili che **finisce** sul prezzo di carico: la
/// posizione a fine archivio vale esattamente il prezzo dell'ultima
/// quotazione, così carico e mercato non si contraddicono.
///
/// La volatilità dipende dalla natura del titolo (un fondo si muove meno di
/// un'azione, un'obbligazione meno ancora) e il cammino è deterministico.
pub fn serie_prezzi(
    simbolo: &str,
    prezzo_finale: f64,
    volatilita: f64,
    dal: NaiveDate,
    al: NaiveDate,
) -> Vec<Quotazione> {
    let seme = seme(simbolo);
    // Quante mensilità copre la storia (almeno 6, al massimo 120).
    let mesi = ((al.year() - dal.year()) * 12 + al.month() as i32 - dal.month() as i32).max(6)
        as usize;
    let mesi = mesi.min(120);
    let mut prezzi: Vec<f64> = Vec::with_capacity(mesi + 1);
    let mut prezzo = prezzo_finale * (1.0 - volatilita * 1.5);
    for passo in 0..=mesi {
        let spinta = (casuale(seme, passo as u64) - 0.48) * volatilita * 2.0;
        prezzo = (prezzo * (1.0 + spinta)).max(prezzo_finale * 0.25);
        prezzi.push(prezzo);
    }
    // L'ultimo punto deve essere il prezzo di carico: si corregge tutta la
    // serie con lo scarto finale, così la forma della storia resta.
    let scarto = prezzo_finale / prezzi[mesi];
    for prezzo in prezzi.iter_mut() {
        *prezzo *= scarto;
    }
    let mut serie = Vec::with_capacity(mesi + 1);
    for (indice, close) in prezzi.iter().enumerate() {
        let mese = dal.month() as i32 + indice as i32;
        let anno = dal.year() + (mese - 1) / 12;
        let mese = ((mese - 1) % 12 + 1) as u32;
        let giorno = dal.day().min(28);
        let data = NaiveDate::from_ymd_opt(anno, mese, giorno).unwrap_or(al);
        let apertura = if indice == 0 {
            *close
        } else {
            prezzi[indice - 1]
        };
        let ampio = 1.0 + casuale(seme, 1000 + indice as u64) * 0.02;
        let stretto = 1.0 - casuale(seme, 2000 + indice as u64) * 0.02;
        let volume = (1000.0 + casuale(seme, 3000 + indice as u64) * 9000.0) as i64;
        serie.push(Quotazione {
            data,
            open: apertura,
            high: close * ampio,
            low: close * stretto,
            close: *close,
            volume,
            indice,
        });
    }
    serie
}

/// Anagrafica di un beneficiario, derivata dal nome (stabile nel tempo).
#[derive(Clone, Debug)]
pub struct ProfiloBeneficiario {
    pub alias: String,
    pub compagnia: String,
    pub contatto: String,
    pub via: String,
    pub citta: String,
    pub cap: String,
    pub telefono: String,
    pub cellulare: String,
    pub fax: String,
    pub sito: String,
    pub conto: String,
    pub banca: String,
    pub filiale: String,
    pub valuta: i64,
    pub termini: i64,
    pub metodo: String,
    pub sconto: f64,
    pub aliquota: f64,
    pub fornitore: bool,
    pub cliente: bool,
    pub spedizione: i64,
    pub ultima_modifica: NaiveDate,
    /// Recapiti che le tabelle fattura (`hUKInvCustomer`) chiedono e che il
    /// registro non teneva: si derivano dal nome, come il resto del profilo.
    pub email: String,
    pub partita_iva: String,
    pub siret: String,
    pub tipo_carta: String,
    pub numero_carta: String,
    pub scadenza_carta: NaiveDate,
    pub corriere: String,
    pub sottocategoria: String,
    pub ruolo: String,
    pub con2_nome: String,
    pub con2_ruolo: String,
    pub con2_telefono: String,
    pub con2_fax: String,
    pub con2_cellulare: String,
    pub con2_email: String,
}

/// Anagrafica della ditta emittente: la stessa che compare in testa alle
/// fatture. È un dato dell'utente, non del formato, quindi qui sta una volta
/// sola e tutte le tabelle la leggono da qui.
#[derive(Clone, Debug)]
pub struct ProfiloAzienda {
    pub via: String,
    pub cap: String,
    pub citta: String,
    pub telefono: String,
    pub fax: String,
    pub cellulare: String,
    pub email: String,
    pub partita_iva: String,
    pub logo: String,
    pub siret: String,
    pub capitale: String,
}

pub fn profilo_azienda() -> ProfiloAzienda {
    let seme = seme("Riccardo Lastella");
    let (citta, cap) = CITTA[(seme % CITTA.len() as u64) as usize];
    let via = format!(
        "{} {}",
        VIE[((seme >> 8) % VIE.len() as u64) as usize],
        1 + (seme >> 16) % 180
    );
    ProfiloAzienda {
        via,
        cap: cap.to_string(),
        citta: citta.to_string(),
        telefono: format!("0{:02} {:07}", 2 + (seme % 8), (seme >> 20) % 9_999_999),
        fax: format!("0{:02} {:07}", 2 + (seme >> 24) % 8, (seme >> 28) % 9_999_999),
        cellulare: format!("3{:02} {:07}", 20 + (seme >> 32) % 70, (seme >> 36) % 9_999_999),
        email: "info@lastella.it".to_string(),
        partita_iva: format!("IT{:011}", seme % 99_999_999_999),
        logo: "cifra.ico".to_string(),
        siret: format!("{:014}", seme % 99_999_999_999_999),
        capitale: "50.000,00 EUR".to_string(),
    }
}

const VIE: [&str; 10] = [
    "Via Roma",
    "Corso Italia",
    "Via Garibaldi",
    "Piazza Duomo",
    "Via Mazzini",
    "Viale Europa",
    "Via Dante",
    "Via Verdi",
    "Corso Vittorio Emanuele",
    "Via Marconi",
];
const CITTA: [(&str, &str); 8] = [
    ("Milano", "20121"),
    ("Torino", "10121"),
    ("Bologna", "40121"),
    ("Firenze", "50122"),
    ("Roma", "00184"),
    ("Napoli", "80133"),
    ("Genova", "16121"),
    ("Verona", "37121"),
];

pub fn profilo_beneficiario(nome: &str, id: i64) -> ProfiloBeneficiario {
    let seme = seme(nome) ^ (id as u64).wrapping_mul(0x2545_F491_4F6C_DD1D);
    let (citta, cap) = CITTA[(seme % CITTA.len() as u64) as usize];
    let via = VIE[((seme >> 8) % VIE.len() as u64) as usize];
    let civico = 1 + (seme >> 16) % 180;
    let telefono = format!("0{:02} {:07}", 2 + (seme % 8), (seme >> 20) % 9_999_999);
    let cellulare = format!("3{:02} {:07}", 20 + (seme >> 12) % 70, (seme >> 24) % 9_999_999);
    let metodo = ["Bonifico", "Contanti", "Assegno", "Carta di credito"]
        [(seme >> 32) as usize % 4]
        .to_string();
    let mut cifre = Vec::new();
    let mut x = seme;
    for _ in 0..8 {
        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        cifre.push(char::from(b'0' + ((x >> 33) % 10) as u8));
    }
    let conto: String = cifre.into_iter().collect();
    let dominio: String = nome
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();
    let email = format!("info@{dominio}.it");
    // Numero di carta a gruppi di quattro: è un dato di prova, ma ha la forma
    // che Money mostra nella scheda del cliente.
    let mut carta = String::new();
    for gruppo in 0..4 {
        if gruppo > 0 {
            carta.push(' ');
        }
        for posizione in 0..4 {
            let passo = seme
                .wrapping_add(((gruppo * 4 + posizione) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                .wrapping_mul(0xBF58_476D_1CE4_E5B9);
            carta.push(char::from(b'0' + ((passo >> 33) % 10) as u8));
        }
    }
    let (con2_nome, con2_ruolo) = (
        format!(
            "{} {}",
            ["Anna", "Davide", "Chiara", "Matteo", "Ilaria", "Stefano"][(seme >> 46) as usize % 6],
            ["Neri", "Romano", "Galli", "Costa", "Fontana", "Moretti"][(seme >> 50) as usize % 6]
        ),
        ["Segreteria", "Ufficio pagamenti", "Responsabile acquisti"][(seme >> 54) as usize % 3]
            .to_string(),
    );
    let con2_telefono = format!("0{:02} {:07}", 2 + (seme >> 26) % 8, (seme >> 30) % 9_999_999);
    let con2_cellulare = format!("3{:02} {:07}", 30 + (seme >> 34) % 60, (seme >> 38) % 9_999_999);
    let con2_email = format!("ufficio@{dominio}.it");
    ProfiloBeneficiario {
        alias: nome.split_whitespace().next().unwrap_or(nome).to_lowercase(),
        compagnia: nome.to_string(),
        contatto: format!(
            "{} {}",
            ["Marco", "Giulia", "Paolo", "Elena", "Luca", "Sara"][(seme >> 40) as usize % 6],
            ["Rossi", "Bianchi", "Ferrari", "Conti", "Greco", "Riva"][(seme >> 44) as usize % 6]
        ),
        via: format!("{via} {civico}"),
        citta: citta.to_string(),
        cap: cap.to_string(),
        telefono: telefono.clone(),
        cellulare,
        fax: telefono,
        sito: format!("https://www.{}.it", nome.to_lowercase().replace(' ', "")),
        conto: format!("IT60X05428{}", &conto[..8.min(conto.len())]),
        banca: format!("Banca {}", ["Nazionale", "Popolare", "di Credito", "Cooperativa"][(seme >> 48) as usize % 4]),
        filiale: format!("Filiale {}", 1 + (seme >> 52) % 40),
        valuta: 1,
        termini: 1 + ((seme >> 56) % 30) as i64,
        metodo,
        sconto: ((seme >> 58) % 5) as f64,
        aliquota: [0.0, 4.0, 10.0, 22.0][(seme >> 60) as usize % 4],
        fornitore: nome.chars().next().map(|c| c.is_uppercase()).unwrap_or(false),
        cliente: (seme >> 61) % 3 != 0,
        spedizione: (seme >> 62) as i64 % 2,
        ultima_modifica: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
        email: email.clone(),
        partita_iva: format!("IT{:011}", seme.wrapping_mul(31) % 99_999_999_999),
        siret: format!("{:014}", seme.wrapping_mul(17) % 99_999_999_999_999),
        tipo_carta: ["Visa", "Mastercard", "American Express"][(seme >> 6) as usize % 3].to_string(),
        numero_carta: carta,
        scadenza_carta: NaiveDate::from_ymd_opt(2027 + ((seme >> 10) % 4) as i32, 1 + ((seme >> 13) % 12) as u32, 1)
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(2028, 1, 1).unwrap()),
        corriere: [
            "BRT",
            "GLS",
            "DHL Express",
            "Poste Italiane",
            "SDA",
            "Ritiro in sede",
        ][(seme >> 15) as usize % 6]
            .to_string(),
        sottocategoria: [
            "Prestazioni professionali",
            "Forniture",
            "Manutenzione",
            "Trasporti",
            "Servizi alberghieri",
        ][(seme >> 17) as usize % 5]
            .to_string(),
        ruolo: ["Amministratore", "Direttore acquisti", "Responsabile amministrazione"]
            [(seme >> 19) as usize % 3]
            .to_string(),
        con2_nome,
        con2_ruolo,
        con2_telefono: con2_telefono.clone(),
        con2_fax: con2_telefono,
        con2_cellulare,
        con2_email,
    }
}

/// Profilo di un conto: numero, IBAN, istituto, limiti e promemoria.
#[derive(Clone, Debug)]
pub struct ProfiloConto {
    pub numero: String,
    pub iban: String,
    pub istituto: String,
    pub filiale: String,
    pub contatto: String,
    pub telefono: String,
    pub fax: String,
    pub limite: f64,
    pub scoperto: f64,
    pub scoperto_recuperato: f64,
    pub saldo_recuperato: f64,
    pub data_recupero: NaiveDate,
    pub promemoria: i64,
    /// Vero solo per i conti davvero estinti: un conto chiuso esce dal
    /// patrimonio netto e il Portafoglio non ne mostra più le posizioni.
    pub chiuso: bool,
    pub data_chiusura: NaiveDate,
    pub valuta_id: i64,
    pub settore: i64,
    pub nota: String,
}

pub fn profilo_conto(id: i64, nome: &str, istituto: &str) -> ProfiloConto {
    let seme = seme(nome) ^ (id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut cifre = Vec::new();
    let mut x = seme;
    for _ in 0..12 {
        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        cifre.push(char::from(b'0' + ((x >> 33) % 10) as u8));
    }
    let numero: String = cifre.into_iter().collect();
    let istituto = if istituto.is_empty() {
        format!("Banca {}", ["Nazionale", "Popolare", "di Credito"][(seme >> 8) as usize % 3])
    } else {
        istituto.to_string()
    };
    ProfiloConto {
        iban: format!("IT60X05428{}{}", &numero[..8], &numero[8..12]),
        numero,
        filiale: format!("Filiale {}", 1 + (seme >> 16) % 60),
        contatto: format!("{} {}", nome, "Sportello"),
        telefono: format!("0{:02} {:07}", 2 + (seme >> 20) % 8, (seme >> 24) % 9_999_999),
        fax: format!("0{:02} {:07}", 2 + (seme >> 28) % 8, (seme >> 32) % 9_999_999),
        limite: if id == 3 { 3_000.0 } else { 0.0 },
        scoperto: if id == 3 { 1_500.0 } else { 0.0 },
        scoperto_recuperato: 0.0,
        saldo_recuperato: 0.0,
        data_recupero: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
        promemoria: if id == 3 { 10 } else { 0 },
        chiuso: false,
        data_chiusura: NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
        valuta_id: 1,
        settore: 1,
        nota: format!("Conto {nome} acceso presso {istituto}"),
        istituto,
    }
}

/// Data dell'ultima operazione: la fine della storia di quotazioni.
pub fn fine_storia(giorni: &[NaiveDate]) -> NaiveDate {
    giorni.iter().copied().max().unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 6, 30).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn giorno(anno: i32, mese: u32, g: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(anno, mese, g).expect("data")
    }

    /// La serie deve chiudere esattamente sul prezzo di carico: è la coerenza
    /// che tiene insieme quotazioni e posizioni.
    #[test]
    fn la_serie_chiude_sul_prezzo_di_carico() {
        let serie = serie_prezzi("ENI", 14.3, 0.03, giorno(2023, 3, 15), giorno(2026, 6, 30));
        assert!(serie.len() >= 6);
        let ultima = serie.last().expect("ultima quotazione");
        assert!((ultima.close - 14.3).abs() < 1e-9, "chiusura {}", ultima.close);
        assert!(serie.iter().all(|q| q.close > 0.0 && q.high >= q.close && q.low <= q.close));
    }

    /// Stessa storia a ogni esecuzione: il dataset non cambia da un giro
    /// all'altro.
    #[test]
    fn la_serie_e_deterministica() {
        let a = serie_prezzi("ISP", 3.2, 0.03, giorno(2023, 9, 1), giorno(2026, 6, 30));
        let b = serie_prezzi("ISP", 3.2, 0.03, giorno(2023, 9, 1), giorno(2026, 6, 30));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b.iter()) {
            assert!((x.close - y.close).abs() < 1e-12);
        }
    }

    /// L'anagrafica di un beneficiario non deve dipendere dall'ordine di
    /// chiamata e deve essere coerente al suo interno.
    #[test]
    fn il_profilo_del_beneficiario_e_stabile() {
        let a = profilo_beneficiario("Enel Energia", 12);
        let b = profilo_beneficiario("Enel Energia", 12);
        assert_eq!(a.conto, b.conto);
        assert!(a.conto.starts_with("IT60X05428"));
        assert!(!a.via.is_empty() && !a.cap.is_empty());
    }
}
