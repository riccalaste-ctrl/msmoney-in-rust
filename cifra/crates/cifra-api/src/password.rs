//! Forza della password e generazione di frasi casuali.
//!
//! Vive nel core perché il blocco delle password deboli deve valere anche
//! quando la UI sbaglia o viene aggirata: la validazione autorevole è qui.
//! Non è una primitiva crittografica: la casualità viene da `getrandom`, la
//! stima è un modello euristico documentato, non un certificato di sicurezza.
//!
//! Modello, in ordine di applicazione:
//! 1. meno di [`MIN_CHARS`] caratteri → rifiuto;
//! 2. la parola, tolti cifre e simboli finali, è nella lista delle password
//!    più usate → rifiuto;
//! 3. frase composta da 4 o più parole della lista → forza =
//!    `parole × bit(parola)`, cioè entropia vera, non una stima;
//! 4. altrimenti entropia del alfabeto usato (`lunghezza × log2(alfabeto)`)
//!    con penalità per carattere ripetuto, sequenza e alfabeto unico.
//!
//! Le soglie sono deliberate e basse: Argon2id (98 MiB, 3 passate) rende
//! costoso ogni tentativo, ma la password resta il fattore che l'utente può
//! sbagliare. La frase generata qui è lunga e senza ambiguità di battitura.

/// Lunghezza minima assoluta, invariata rispetto al comportamento storico.
pub const MIN_CHARS: usize = 8;

/// Soglia di accettazione, in bit stimati. 50 bit con Argon2id a 98 MiB
/// significano un attacco offline fuori portata per un attaccante singolo.
pub const MIN_BITS: u32 = 50;

/// Parole minime e massime di una frase generata.
pub const PASSPHRASE_MIN_WORDS: usize = 6;
pub const PASSPHRASE_MAX_WORDS: usize = 8;

/// Password più usate: corrispondenza esatta sulla parte alfabetica, così
/// `Password1!` viene rifiutata ma una frase costruita che contiene la parola
/// "password" non viene bocciata per un falso positivo.
const COMMON: &[&str] = &[
    "password",
    "passwort",
    "passw0rd",
    "qwerty",
    "qwertyuiop",
    "azerty",
    "iloveyou",
    "admin",
    "administrator",
    "root",
    "welcome",
    "letmein",
    "monkey",
    "dragon",
    "sunshine",
    "princess",
    "football",
    "baseball",
    "superman",
    "trustno",
    "master",
    "shadow",
    "michael",
    "jennifer",
    "computer",
    "internet",
    "samsung",
    "google",
    "facebook",
    "linkedin",
    "cifra",
    "cifraanteprimalocale",
    "provaprova",
    "passwordpassword",
    "nuovapassword",
];

/// Lista di parole per le frasi. Parole corte, comuni, senza accenti né
/// trattini, così la frase si detta al telefono e si batte senza errori.
/// La lista ha 823 parole: la stima usa 9 bit per parola (log2 arrotondato
/// per difetto), quindi una frase di 7 parole vale 63 bit dichiarati.
const WORDS: &[&str] = &[
    "abaco",
    "acero",
    "acqua",
    "aereo",
    "agile",
    "aglio",
    "agosto",
    "albero",
    "alce",
    "alga",
    "alice",
    "alma",
    "altura",
    "alveo",
    "amaca",
    "amaro",
    "ambra",
    "amico",
    "anello",
    "anima",
    "antenna",
    "ape",
    "arco",
    "argento",
    "aria",
    "arnia",
    "aroma",
    "arpa",
    "arredo",
    "arte",
    "asino",
    "asola",
    "astro",
    "attico",
    "avena",
    "avorio",
    "azzurro",
    "balcone",
    "bambino",
    "banco",
    "barca",
    "basilico",
    "basso",
    "batteria",
    "becco",
    "bello",
    "bero",
    "bicchiere",
    "bimbo",
    "bosco",
    "bottone",
    "braccio",
    "branco",
    "brezza",
    "bruma",
    "buono",
    "burro",
    "bosso",
    "cacao",
    "cactus",
    "cadere",
    "caffe",
    "calamo",
    "calcio",
    "caldo",
    "calice",
    "calmo",
    "calore",
    "camera",
    "camicia",
    "campo",
    "canale",
    "candela",
    "cane",
    "canna",
    "canoa",
    "canto",
    "capra",
    "carota",
    "carta",
    "casa",
    "cascata",
    "casco",
    "castoro",
    "catena",
    "cavallo",
    "cedro",
    "cena",
    "cenere",
    "centro",
    "cesto",
    "cetra",
    "chiave",
    "chilo",
    "chiodo",
    "cielo",
    "cima",
    "cinema",
    "cintura",
    "ciocco",
    "cipolla",
    "circolo",
    "citta",
    "classe",
    "clima",
    "coda",
    "cofano",
    "cognome",
    "colle",
    "colore",
    "colpo",
    "cometa",
    "conchiglia",
    "conto",
    "corda",
    "corno",
    "corona",
    "corsa",
    "corte",
    "cosa",
    "costa",
    "cotone",
    "cratere",
    "creta",
    "crescita",
    "crimine",
    "cristallo",
    "cucchiaio",
    "cucina",
    "cuffia",
    "cuore",
    "cupola",
    "cura",
    "curva",
    "dado",
    "daino",
    "danza",
    "dardo",
    "data",
    "dattero",
    "davanzale",
    "decina",
    "dente",
    "deserto",
    "destra",
    "dettato",
    "diario",
    "diesel",
    "diga",
    "dinosauro",
    "dirupo",
    "disco",
    "dito",
    "dolce",
    "domani",
    "dono",
    "dopo",
    "dorso",
    "dote",
    "drago",
    "dubbio",
    "duna",
    "duomo",
    "ebano",
    "eco",
    "edera",
    "elica",
    "elmo",
    "enigma",
    "erba",
    "eremo",
    "esame",
    "esca",
    "estate",
    "estro",
    "etica",
    "fabbro",
    "faggio",
    "fagotto",
    "falco",
    "fame",
    "fango",
    "fara",
    "faro",
    "fatica",
    "fatto",
    "favola",
    "febbre",
    "felce",
    "felice",
    "ferro",
    "festa",
    "fetta",
    "fiaba",
    "fiamma",
    "fibra",
    "fico",
    "fieno",
    "fiera",
    "figura",
    "filo",
    "finestra",
    "fiume",
    "foglia",
    "folla",
    "fondo",
    "fontana",
    "forbice",
    "forno",
    "forte",
    "fossa",
    "frase",
    "fratello",
    "freno",
    "fresco",
    "freccia",
    "frutto",
    "fucile",
    "fuga",
    "fulmine",
    "fumo",
    "fune",
    "furia",
    "gabbia",
    "gagliardo",
    "galassia",
    "gambo",
    "gancio",
    "gara",
    "garbo",
    "gatto",
    "gazzella",
    "gelato",
    "gelo",
    "gemma",
    "generale",
    "genio",
    "gesso",
    "gesto",
    "ghiaccio",
    "ghiro",
    "giacca",
    "giglio",
    "ginocchio",
    "gioco",
    "giorno",
    "giostra",
    "giraffa",
    "giro",
    "giudice",
    "giungla",
    "giusto",
    "globo",
    "gnomo",
    "goccia",
    "gomito",
    "gomma",
    "gonna",
    "grado",
    "grafico",
    "grano",
    "grappolo",
    "grasso",
    "grido",
    "grillo",
    "grotta",
    "gru",
    "guancia",
    "guanto",
    "guardia",
    "guerra",
    "guscio",
    "idea",
    "idolo",
    "imbuto",
    "impatto",
    "incenso",
    "incontro",
    "indice",
    "inizio",
    "inno",
    "isola",
    "istante",
    "labbro",
    "lago",
    "lampada",
    "lana",
    "lancia",
    "lapis",
    "largo",
    "lastra",
    "latte",
    "lava",
    "lavagna",
    "lavoro",
    "lecco",
    "legno",
    "lente",
    "leone",
    "lepre",
    "lettera",
    "letto",
    "libro",
    "liceo",
    "limite",
    "limone",
    "linea",
    "lingua",
    "lino",
    "liquido",
    "lisca",
    "lista",
    "lite",
    "litro",
    "livello",
    "lobo",
    "locale",
    "lodo",
    "logica",
    "lombo",
    "lordo",
    "loto",
    "lucciola",
    "luce",
    "lume",
    "luna",
    "lupo",
    "lusso",
    "macchia",
    "macina",
    "madre",
    "maglia",
    "maglio",
    "mago",
    "mais",
    "malta",
    "mamma",
    "mandorla",
    "mango",
    "manica",
    "mano",
    "mantello",
    "mare",
    "marmo",
    "marte",
    "masso",
    "matita",
    "matto",
    "mazzo",
    "medaglia",
    "medico",
    "melodia",
    "melo",
    "membrana",
    "mento",
    "mercato",
    "mese",
    "messa",
    "metro",
    "miele",
    "miglio",
    "mimo",
    "minestra",
    "miniera",
    "minuto",
    "mira",
    "mirtillo",
    "misura",
    "mito",
    "mobile",
    "modulo",
    "molo",
    "moneta",
    "monte",
    "mora",
    "mosaico",
    "mosca",
    "motore",
    "muro",
    "musica",
    "muso",
    "nastro",
    "natale",
    "natura",
    "nave",
    "nebbia",
    "negozio",
    "neve",
    "nido",
    "ninfa",
    "nipote",
    "nobile",
    "noce",
    "nodo",
    "nome",
    "nonno",
    "norma",
    "nota",
    "notte",
    "nube",
    "nucleo",
    "numero",
    "nuvola",
    "oasi",
    "oceano",
    "occhio",
    "odissea",
    "offerta",
    "olio",
    "olivo",
    "ombra",
    "onda",
    "onore",
    "opera",
    "ora",
    "orata",
    "orbita",
    "orchidea",
    "ordine",
    "orecchio",
    "orizzonte",
    "orma",
    "oro",
    "orso",
    "orto",
    "osso",
    "ostrica",
    "ottone",
    "oval",
    "pagina",
    "paese",
    "palazzo",
    "palco",
    "palla",
    "palma",
    "palo",
    "panca",
    "pane",
    "panino",
    "pantera",
    "papavero",
    "paradiso",
    "parete",
    "parco",
    "parola",
    "parte",
    "passo",
    "pasta",
    "pasto",
    "patata",
    "patria",
    "paura",
    "pavone",
    "pazienza",
    "pecora",
    "pelle",
    "penna",
    "pentola",
    "pepe",
    "perla",
    "pesca",
    "pesce",
    "peso",
    "petalo",
    "pezzo",
    "pianeta",
    "piano",
    "pianta",
    "piatto",
    "piede",
    "piega",
    "pietra",
    "pila",
    "pilota",
    "pineta",
    "pino",
    "pioggia",
    "piombo",
    "pipa",
    "piuma",
    "pizza",
    "poeta",
    "poggio",
    "polvere",
    "pomodoro",
    "ponte",
    "porta",
    "porto",
    "posa",
    "posto",
    "pozzo",
    "prato",
    "premio",
    "presa",
    "prima",
    "principe",
    "prisma",
    "proa",
    "profumo",
    "prosa",
    "prugna",
    "pulce",
    "pulsante",
    "punta",
    "quadro",
    "qualita",
    "quarzo",
    "quercia",
    "querela",
    "quota",
    "racchetta",
    "radice",
    "raggio",
    "ragno",
    "ramo",
    "rana",
    "rapido",
    "raro",
    "rasoio",
    "rastrello",
    "ratto",
    "razzo",
    "reale",
    "regalo",
    "regina",
    "regola",
    "remo",
    "rene",
    "rete",
    "riccio",
    "ridere",
    "riflesso",
    "rima",
    "ringhiera",
    "ripa",
    "riso",
    "ritmo",
    "riva",
    "roccia",
    "rombo",
    "rondine",
    "rosa",
    "rosmarino",
    "rotaia",
    "rotondo",
    "rovere",
    "rubino",
    "ruga",
    "rumore",
    "ruota",
    "ruta",
    "sabbia",
    "sacco",
    "sale",
    "salice",
    "salita",
    "salotto",
    "salsa",
    "salto",
    "salvia",
    "samba",
    "sandalo",
    "sangue",
    "sasso",
    "savana",
    "sberla",
    "scala",
    "scambio",
    "scatola",
    "scavo",
    "scena",
    "schermo",
    "schiena",
    "sci",
    "sciarpa",
    "scienza",
    "scoglio",
    "scopa",
    "scudo",
    "scuola",
    "scusa",
    "seggiola",
    "sella",
    "selva",
    "semaforo",
    "seme",
    "sempre",
    "senape",
    "senno",
    "sensore",
    "sera",
    "sereno",
    "serie",
    "serpente",
    "sestino",
    "seta",
    "settore",
    "sfida",
    "sfera",
    "sfilata",
    "sguardo",
    "siepe",
    "sigillo",
    "silenzio",
    "silo",
    "simbolo",
    "sindaco",
    "sinfonia",
    "sipario",
    "sirena",
    "sistema",
    "sito",
    "slitta",
    "smania",
    "smeraldo",
    "soglia",
    "sole",
    "soldato",
    "solco",
    "solfa",
    "sonno",
    "sopra",
    "sorriso",
    "sorte",
    "sospiro",
    "sosta",
    "sottile",
    "spada",
    "spalla",
    "spazio",
    "specchio",
    "spesa",
    "spiga",
    "spillo",
    "spina",
    "spirito",
    "spola",
    "sponda",
    "spora",
    "sport",
    "sposa",
    "stabile",
    "stadio",
    "stagno",
    "stalla",
    "stampa",
    "stanza",
    "statua",
    "stella",
    "stemma",
    "steso",
    "stile",
    "stiva",
    "storia",
    "strada",
    "strato",
    "stretto",
    "striscia",
    "studio",
    "stufa",
    "stupore",
    "succo",
    "suola",
    "suono",
    "superficie",
    "sveglia",
    "tabacco",
    "tacco",
    "taglio",
    "talento",
    "tamburo",
    "tana",
    "tappeto",
    "targa",
    "tartaruga",
    "tavola",
    "teatro",
    "tegola",
    "tela",
    "telai",
    "tempo",
    "tenda",
    "tenore",
    "teorema",
    "terra",
    "tesoro",
    "testa",
    "tetto",
    "tibet",
    "tigre",
    "timbro",
    "tinta",
    "tipo",
    "tiro",
    "tizzone",
    "toga",
    "tomba",
    "tonno",
    "tono",
    "topo",
    "torcia",
    "tornado",
    "torre",
    "torto",
    "tovaglia",
    "traccia",
    "tram",
    "tramonto",
    "trapano",
    "tratto",
    "trazione",
    "tregua",
    "treno",
    "triangolo",
    "tribu",
    "trifoglio",
    "trincea",
    "trono",
    "trota",
    "tubo",
    "tulipano",
    "tunnel",
    "tuono",
    "turbine",
    "tuta",
    "ubbidire",
    "uccello",
    "udito",
    "ufficio",
    "uguale",
    "ulivo",
    "umore",
    "uncino",
    "unghia",
    "unione",
    "universo",
    "uomo",
    "uovo",
    "uragano",
    "urbano",
    "usanza",
    "uscita",
    "utile",
    "uvetta",
    "vacanza",
    "vagone",
    "valanga",
    "valigia",
    "valle",
    "valore",
    "vanga",
    "vapore",
    "varco",
    "vaso",
    "vassoio",
    "vecchio",
    "vela",
    "veleno",
    "velluto",
    "vena",
    "vento",
    "verbo",
    "verde",
    "verme",
    "vernice",
    "versante",
    "vertice",
    "vespa",
    "vestito",
    "vetrina",
    "vetro",
    "via",
    "viaggio",
    "vicino",
    "vicolo",
    "vigna",
    "villa",
    "vino",
    "viola",
    "violino",
    "virgola",
    "visita",
    "viso",
    "vista",
    "vita",
    "vitello",
    "vite",
    "vivace",
    "vocale",
    "voce",
    "volante",
    "volpe",
    "volta",
    "volume",
    "vongola",
    "vortice",
    "vulcano",
    "vuoto",
    "zabaione",
    "zaffiro",
    "zaino",
    "zampa",
    "zanzara",
    "zappa",
    "zebra",
    "zefiro",
    "zenzero",
    "zero",
    "zinco",
    "zingaro",
    "zio",
    "zip",
    "zitto",
    "zolla",
    "zona",
    "zucca",
    "zucchero",
    "zuppa",
    "zurlo",
    "adagio",
    "affetto",
    "agenda",
    "alba",
    "allegro",
];

/// Esito della valutazione. `bits` è una stima, `problem` spiega il rifiuto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assessment {
    pub bits: u32,
    pub acceptable: bool,
    pub problem: Option<Problem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    TooShort,
    TooCommon,
    Repetition,
    Sequence,
    FewClasses,
    Predictable,
}

impl Problem {
    /// Messaggio per l'utente: dice cosa non va e cosa fare.
    pub fn message(self, bits: u32) -> String {
        match self {
            Problem::TooShort => format!(
                "la nuova password deve avere almeno {MIN_CHARS} caratteri"
            ),
            Problem::TooCommon => {
                "questa password è tra le più usate: scegline un'altra o genera una frase".into()
            }
            Problem::Repetition => {
                "la nuova password ripete lo stesso carattere o lo stesso blocco: serve più varietà"
                    .into()
            }
            Problem::Sequence => {
                "la nuova password segue una sequenza (1234, abcd, qwerty): scegline un'altra".into()
            }
            Problem::FewClasses => {
                "la nuova password usa una sola classe di caratteri e meno di 14 caratteri".into()
            }
            Problem::Predictable => format!(
                "password troppo prevedibile: circa {bits} bit su {MIN_BITS} richiesti. Genera una frase di {PASSPHRASE_MIN_WORDS}-{PASSPHRASE_MAX_WORDS} parole"
            ),
        }
    }
}

impl Assessment {
    /// Errore pronto per l'utente, o `None` se la password va bene.
    pub fn rejection(&self) -> Option<String> {
        self.problem.map(|problem| problem.message(self.bits))
    }
}

/// Bit di entropia per parola della lista (9 con 512 parole).
pub fn bits_per_word() -> u32 {
    let count = WORDS.len() as f64;
    count.log2().floor() as u32
}

/// Caratteri distinti disponibili nella password.
fn alphabet_size(password: &str) -> u32 {
    let mut lower = false;
    let mut upper = false;
    let mut digit = false;
    let mut symbol = false;
    let mut other = false;
    for ch in password.chars() {
        if ch.is_ascii_lowercase() {
            lower = true;
        } else if ch.is_ascii_uppercase() {
            upper = true;
        } else if ch.is_ascii_digit() {
            digit = true;
        } else if ch.is_ascii_punctuation() {
            symbol = true;
        } else {
            other = true;
        }
    }
    let mut size = 0;
    if lower {
        size += 26;
    }
    if upper {
        size += 26;
    }
    if digit {
        size += 10;
    }
    if symbol {
        size += 33;
    }
    if other {
        // Lettere accentate e alfabeti non latini: stima prudente.
        size += 100;
    }
    size.max(1)
}

fn class_count(password: &str) -> u32 {
    let mut lower = false;
    let mut upper = false;
    let mut digit = false;
    let mut symbol = false;
    for ch in password.chars() {
        if ch.is_ascii_lowercase() {
            lower = true;
        } else if ch.is_ascii_uppercase() {
            upper = true;
        } else if ch.is_ascii_digit() {
            digit = true;
        } else if ch.is_ascii_punctuation() {
            symbol = true;
        }
    }
    [lower, upper, digit, symbol]
        .iter()
        .filter(|flag| **flag)
        .count() as u32
}

/// Vero se un carattere si ripete tre volte di seguito o se un blocco di 2-4
/// caratteri si ripete almeno tre volte (es. `ababab`).
fn has_repetition(password: &str) -> bool {
    let chars: Vec<char> = password.chars().collect();
    let mut run = 1;
    for window in chars.windows(2) {
        if window[0] == window[1] {
            run += 1;
            if run >= 3 {
                return true;
            }
        } else {
            run = 1;
        }
    }
    for size in 2..=4 {
        if chars.len() < size * 3 {
            continue;
        }
        for start in 0..=chars.len() - size * 3 {
            let block = &chars[start..start + size];
            let repeated = (1..3)
                .all(|index| &chars[start + index * size..start + (index + 1) * size] == block);
            if repeated {
                return true;
            }
        }
    }
    false
}

/// Vero se la password contiene una scala di almeno 4 caratteri consecutivi
/// (`abcd`, `1234`, `dcba`) o una riga di tastiera (`qwerty`, `asdf`).
fn has_sequence(password: &str) -> bool {
    const ROWS: &[&str] = &["qwertyuiop", "asdfghjkl", "zxcvbnm", "1234567890"];
    let lower = password.to_lowercase();
    for row in ROWS {
        if lower.contains(&row[..4]) {
            return true;
        }
    }
    let chars: Vec<char> = lower.chars().collect();
    let mut ascending = 1;
    let mut descending = 1;
    for window in chars.windows(2) {
        let step = window[1] as i32 - window[0] as i32;
        if step == 1 {
            ascending += 1;
            descending = 1;
        } else if step == -1 {
            descending += 1;
            ascending = 1;
        } else {
            ascending = 1;
            descending = 1;
        }
        if ascending >= 4 || descending >= 4 {
            return true;
        }
    }
    false
}

/// Numero di parole della lista separate da trattino o spazio, se almeno 4.
fn passphrase_words(password: &str) -> Option<usize> {
    let tokens: Vec<&str> = password
        .split(['-', ' ', '_', '.'])
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.len() < 4 {
        return None;
    }
    if tokens
        .iter()
        .all(|token| WORDS.iter().any(|word| word.eq_ignore_ascii_case(token)))
    {
        Some(tokens.len())
    } else {
        None
    }
}

/// Stima la forza della password.
pub fn evaluate(password: &str) -> Assessment {
    let length = password.chars().count();
    if length < MIN_CHARS {
        return Assessment {
            bits: 0,
            acceptable: false,
            problem: Some(Problem::TooShort),
        };
    }
    let lower = password.to_lowercase();

    if let Some(words) = passphrase_words(&lower) {
        let bits = words as u32 * bits_per_word();
        return Assessment {
            bits,
            acceptable: bits >= MIN_BITS,
            problem: if bits >= MIN_BITS {
                None
            } else {
                Some(Problem::Predictable)
            },
        };
    }

    // La parte alfabetica, senza cifre e simboli finali: `Password1!` → `password`.
    let core: String = lower
        .trim_end_matches(|ch: char| !ch.is_alphabetic())
        .to_string();
    if COMMON.iter().any(|common| *common == core) {
        return Assessment {
            bits: 8,
            acceptable: false,
            problem: Some(Problem::TooCommon),
        };
    }

    let classes = class_count(&lower);
    let alphabet = alphabet_size(&lower) as f64;
    let mut bits = length as f64 * alphabet.log2();

    if has_repetition(&lower) {
        return Assessment {
            bits: bits.min(18.0) as u32,
            acceptable: false,
            problem: Some(Problem::Repetition),
        };
    }
    if has_sequence(&lower) {
        return Assessment {
            bits: bits.min(22.0) as u32,
            acceptable: false,
            problem: Some(Problem::Sequence),
        };
    }
    if classes < 2 {
        bits *= 0.6;
        if length < 14 {
            return Assessment {
                bits: bits as u32,
                acceptable: false,
                problem: Some(Problem::FewClasses),
            };
        }
    }

    // Una password che è quasi solo parole comuni ha meno entropia della stima
    // alfabetica: la penalità resta prudente e dichiarata.
    let word_hits = WORDS
        .iter()
        .filter(|word| word.len() >= 4 && lower.contains(*word))
        .count();
    if word_hits >= 2 && length < 20 {
        bits *= 0.75;
    }

    let bits = bits.min(128.0) as u32;
    Assessment {
        bits,
        acceptable: bits >= MIN_BITS,
        problem: if bits >= MIN_BITS {
            None
        } else {
            Some(Problem::Predictable)
        },
    }
}

/// Controllo autorevole usato prima di ogni cambio o creazione di password.
pub fn check(password: &str) -> Result<(), String> {
    let assessment = evaluate(password);
    match assessment.rejection() {
        Some(message) => Err(message),
        None => Ok(()),
    }
}

/// Genera una frase di `words` parole casuali separate da trattino.
///
/// La casualità viene dal sistema operativo. La funzione non può restituire
/// meno di [`PASSPHRASE_MIN_WORDS`] parole, così una frase generata non è mai
/// più debole della soglia accettata. Se il sistema non offre casualità la
/// funzione restituisce un errore: mai una frase finta.
pub fn generate_passphrase(words: usize) -> Result<String, String> {
    let words = words.clamp(PASSPHRASE_MIN_WORDS, PASSPHRASE_MAX_WORDS);
    let mut chosen = Vec::with_capacity(words);
    while chosen.len() < words {
        let index = random_index(WORDS.len())?;
        let word = WORDS[index];
        // Niente parole ripetute: la frase resta leggibile e non perde entropia.
        if !chosen.contains(&word) {
            chosen.push(word);
        }
    }
    Ok(chosen.join("-"))
}

/// Indice uniforme in `0..len` senza bias di modulo.
fn random_index(len: usize) -> Result<usize, String> {
    let bound = len as u64;
    let zone = u64::MAX - (u64::MAX % bound);
    loop {
        let mut bytes = [0u8; 8];
        getrandom::getrandom(&mut bytes)
            .map_err(|_| "sorgente di casualità del sistema non disponibile".to_string())?;
        let value = u64::from_le_bytes(bytes);
        if value < zone {
            return Ok((value % bound) as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn wordlist_is_unique_and_gives_nine_bits() {
        let unique: HashSet<&str> = WORDS.iter().copied().collect();
        assert_eq!(unique.len(), WORDS.len(), "parole duplicate nella lista");
        assert!(WORDS.len() >= 256, "lista troppo corta: {}", WORDS.len());
        for word in WORDS {
            assert!(
                word.chars().all(|ch| ch.is_ascii_lowercase()),
                "parola non normalizzata: {word}"
            );
        }
        assert_eq!(
            bits_per_word(),
            9,
            "la lista deve garantire 9 bit per parola"
        );
    }

    #[test]
    fn common_and_predictable_passwords_are_rejected() {
        for weak in [
            "password",
            "Password1!",
            "qwerty",
            "qwertyuiop",
            "12345678",
            "abcdefgh",
            "aaaaaaaa",
            "abcabcabc",
            "aaaabbbb",
            "password1",
            "admin123",
            "abababab",
            "abcabcabcabc",
        ] {
            let assessment = evaluate(weak);
            assert!(
                !assessment.acceptable,
                "accettata una password debole: {weak} ({assessment:?})"
            );
            assert!(
                assessment.rejection().is_some(),
                "nessun messaggio per {weak}"
            );
        }
    }

    #[test]
    fn generated_passphrase_passes_and_matches_entropy() {
        let phrase = generate_passphrase(7).unwrap();
        let count = phrase.split('-').count();
        assert!((PASSPHRASE_MIN_WORDS..=PASSPHRASE_MAX_WORDS).contains(&count));
        let assessment = evaluate(&phrase);
        assert!(
            assessment.acceptable,
            "frase rifiutata: {phrase} {assessment:?}"
        );
        assert_eq!(assessment.bits, count as u32 * bits_per_word());
    }

    #[test]
    fn generator_clamps_and_does_not_repeat_words() {
        let short = generate_passphrase(2).unwrap();
        assert_eq!(short.split('-').count(), PASSPHRASE_MIN_WORDS);
        let long = generate_passphrase(99).unwrap();
        assert_eq!(long.split('-').count(), PASSPHRASE_MAX_WORDS);
        let words: Vec<&str> = long.split('-').collect();
        let unique: HashSet<&str> = words.iter().copied().collect();
        assert_eq!(unique.len(), words.len());
        assert!(words.iter().all(|word| WORDS.contains(word)));
    }

    #[test]
    fn two_calls_differ() {
        let first = generate_passphrase(7).unwrap();
        let mut different = false;
        for _ in 0..8 {
            if generate_passphrase(7).unwrap() != first {
                different = true;
                break;
            }
        }
        assert!(different, "il generatore ripete sempre la stessa frase");
    }

    #[test]
    fn ordinary_strong_passwords_are_accepted() {
        for strong in [
            "Tr3-Vento#Lago9",
            "corallo-sedia-tamburo-vento-pietra-lampada",
            "Cifra2026!Finanza",
        ] {
            let assessment = evaluate(strong);
            assert!(
                assessment.acceptable,
                "rifiutata una password ragionevole: {strong} ({assessment:?})"
            );
        }
    }

    #[test]
    fn test_passwords_in_use_still_valid() {
        // Le password dei test e dell'anteprima esistenti non devono rompersi.
        for existing in [
            "password-di-prova-2026",
            "password-nuova-2026",
            "altra-password-2026",
            "terza-password-2026",
            "password-backup-di-prova",
            "cifra-anteprima-locale",
            "passphrase-di-prova-e2e-2026",
        ] {
            let assessment = evaluate(existing);
            assert!(
                assessment.acceptable,
                "la password esistente {existing} non passa più ({assessment:?})"
            );
        }
    }

    #[test]
    fn short_passwords_are_rejected_first() {
        assert_eq!(evaluate("breve").problem, Some(Problem::TooShort));
        assert_eq!(evaluate("").problem, Some(Problem::TooShort));
        assert!(check("breve").is_err());
        assert!(check(&generate_passphrase(6).unwrap()).is_ok());
    }
}
