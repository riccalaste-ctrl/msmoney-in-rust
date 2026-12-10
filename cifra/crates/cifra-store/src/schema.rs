//! Migrazioni numerate e **immutabili** dello schema v2.
//!
//! Regola: una migrazione già rilasciata non si modifica; se ne aggiunge una.
//! Ogni migrazione gira in una transazione e registra la propria versione in
//! `schema_migration`, quindi rieseguirla è un no-op.

/// Versione dello schema attesa dal codice.
pub const SCHEMA_VERSION: u32 = 23;

/// Elenco ordinato delle migrazioni.
pub const MIGRATIONS: &[(u32, &str)] = &[
    (1, MIGRATION_1),
    (2, MIGRATION_2),
    (3, MIGRATION_3),
    (4, MIGRATION_4),
    (5, MIGRATION_5),
    (6, MIGRATION_6),
    (7, MIGRATION_7),
    (8, MIGRATION_8),
    (9, MIGRATION_9),
    (10, MIGRATION_10),
    (11, MIGRATION_11),
    (12, MIGRATION_12),
    (13, MIGRATION_13),
    (14, MIGRATION_14),
    (15, MIGRATION_15),
    (16, MIGRATION_16),
    (17, MIGRATION_17),
    (18, MIGRATION_18),
    (19, MIGRATION_19),
    (20, MIGRATION_20),
    (21, MIGRATION_21),
    (22, MIGRATION_22),
    (23, MIGRATION_23),
];

/// v1 — libro contabile, anagrafiche, change log append-only.
pub const MIGRATION_1: &str = r#"
CREATE TABLE app_meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE change_log (
    seq            INTEGER PRIMARY KEY AUTOINCREMENT,
    id             TEXT NOT NULL UNIQUE,
    device_id      TEXT NOT NULL,
    hlc            TEXT NOT NULL,
    entity         TEXT NOT NULL,
    entity_id      TEXT NOT NULL,
    op             TEXT NOT NULL CHECK (op IN ('insert', 'update', 'delete')),
    payload        TEXT,
    schema_version INTEGER NOT NULL,
    created_at     TEXT NOT NULL
);
CREATE INDEX idx_change_log_entity ON change_log (entity, entity_id);
CREATE INDEX idx_change_log_seq ON change_log (seq);

-- Append-only, non per convenzione: il database rifiuta UPDATE e DELETE.
CREATE TRIGGER trg_change_log_no_update
BEFORE UPDATE ON change_log
BEGIN
    SELECT RAISE(ABORT, 'change_log e append-only');
END;

CREATE TRIGGER trg_change_log_no_delete
BEFORE DELETE ON change_log
BEGIN
    SELECT RAISE(ABORT, 'change_log e append-only');
END;

CREATE TABLE payee (
    id                  TEXT PRIMARY KEY,
    name                TEXT NOT NULL UNIQUE COLLATE NOCASE,
    default_category_id TEXT
);

CREATE TABLE category (
    id        TEXT PRIMARY KEY,
    parent_id TEXT REFERENCES category(id) ON DELETE SET NULL,
    name      TEXT NOT NULL,
    kind      TEXT NOT NULL CHECK (kind IN ('income', 'expense', 'transfer', 'other')),
    essential INTEGER NOT NULL DEFAULT 0 CHECK (essential IN (0, 1))
);
CREATE INDEX idx_category_parent ON category (parent_id);

CREATE TABLE account (
    id          TEXT PRIMARY KEY,
    parent_id   TEXT REFERENCES account(id) ON DELETE SET NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('asset', 'liability', 'income', 'expense', 'equity', 'security_holding')),
    name        TEXT NOT NULL,
    currency    TEXT NOT NULL,
    opened_on   TEXT NOT NULL,
    closed_on   TEXT,
    in_overview INTEGER NOT NULL DEFAULT 1 CHECK (in_overview IN (0, 1))
);
CREATE INDEX idx_account_kind ON account (kind);

CREATE TABLE journal_entry (
    id              TEXT PRIMARY KEY,
    booked_on       TEXT NOT NULL,
    value_on        TEXT NOT NULL,
    payee_id        TEXT REFERENCES payee(id) ON DELETE SET NULL,
    memo            TEXT NOT NULL DEFAULT '',
    status          TEXT NOT NULL CHECK (status IN ('pending', 'cleared', 'reconciled')),
    source          TEXT NOT NULL CHECK (source IN ('manual', 'import', 'rule', 'system')),
    import_batch_id TEXT,
    created_at      TEXT NOT NULL
);
CREATE INDEX idx_entry_booked ON journal_entry (booked_on, id);
CREATE INDEX idx_entry_payee ON journal_entry (payee_id);

CREATE TABLE posting (
    id           TEXT PRIMARY KEY,
    entry_id     TEXT NOT NULL REFERENCES journal_entry(id) ON DELETE CASCADE,
    account_id   TEXT NOT NULL REFERENCES account(id) ON DELETE RESTRICT,
    amount_minor INTEGER NOT NULL,
    currency     TEXT NOT NULL,
    quantity     TEXT,
    unit_price   TEXT,
    fx_rate      TEXT,
    lot_id       TEXT,
    category_id  TEXT REFERENCES category(id) ON DELETE SET NULL
);
CREATE INDEX idx_posting_entry ON posting (entry_id);
CREATE INDEX idx_posting_account ON posting (account_id, currency);
CREATE INDEX idx_posting_category ON posting (category_id);

-- Vista unica da cui derivano registro, rendiconti, Sankey e patrimonio:
-- una sola definizione di "movimento", nessuna divergenza possibile.
CREATE VIEW v_posting_detail AS
SELECT
    p.rowid         AS booking_order,
    p.id            AS posting_id,
    p.entry_id      AS entry_id,
    e.booked_on     AS booked_on,
    e.value_on      AS value_on,
    e.memo          AS memo,
    e.status        AS status,
    e.source        AS source,
    p.account_id    AS account_id,
    a.kind          AS account_kind,
    a.name          AS account_name,
    a.currency      AS account_currency,
    p.amount_minor  AS amount_minor,
    p.currency      AS currency,
    p.category_id   AS category_id,
    c.name          AS category_name,
    c.kind          AS category_kind,
    c.essential     AS essential,
    e.payee_id      AS payee_id,
    pa.name         AS payee_name,
    p.quantity      AS quantity,
    p.unit_price    AS unit_price,
    p.lot_id        AS lot_id
FROM posting p
JOIN journal_entry e ON e.id = p.entry_id
JOIN account a ON a.id = p.account_id
LEFT JOIN category c ON c.id = p.category_id
LEFT JOIN payee pa ON pa.id = e.payee_id;
"#;

/// v2 — strumenti, lotti, prezzi, cambi, budget, pianificazione, import.
pub const MIGRATION_2: &str = r#"
CREATE TABLE security (
    id       TEXT PRIMARY KEY,
    isin     TEXT,
    ticker   TEXT,
    name     TEXT NOT NULL,
    kind     TEXT NOT NULL CHECK (kind IN ('stock', 'etf', 'bond', 'fund', 'crypto', 'other')),
    currency TEXT NOT NULL,
    ter      TEXT,
    domicile TEXT
);
CREATE INDEX idx_security_isin ON security (isin);
CREATE UNIQUE INDEX idx_security_ticker ON security (ticker) WHERE ticker IS NOT NULL;

CREATE TABLE lot (
    id              TEXT PRIMARY KEY,
    security_id     TEXT NOT NULL REFERENCES security(id) ON DELETE CASCADE,
    account_id      TEXT NOT NULL REFERENCES account(id) ON DELETE RESTRICT,
    opened_entry_id TEXT,
    qty_open        TEXT NOT NULL,
    unit_cost       TEXT NOT NULL,
    cost_currency   TEXT NOT NULL,
    acquired_on     TEXT NOT NULL,
    fees_minor      INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_lot_security ON lot (security_id, acquired_on);

CREATE TABLE lot_disposal (
    id          TEXT PRIMARY KEY,
    lot_id      TEXT NOT NULL REFERENCES lot(id) ON DELETE CASCADE,
    entry_id    TEXT,
    qty         TEXT NOT NULL,
    proceeds_minor INTEGER NOT NULL,
    currency    TEXT NOT NULL,
    method      TEXT NOT NULL CHECK (method IN ('fifo', 'lifo', 'average', 'specific')),
    disposed_on TEXT NOT NULL
);
CREATE INDEX idx_disposal_lot ON lot_disposal (lot_id);

CREATE TABLE price (
    security_id TEXT NOT NULL REFERENCES security(id) ON DELETE CASCADE,
    on_date     TEXT NOT NULL,
    value       TEXT NOT NULL,
    currency    TEXT NOT NULL,
    source      TEXT NOT NULL,
    fetched_at  TEXT,
    PRIMARY KEY (security_id, on_date, source)
);

CREATE TABLE fx_rate (
    on_date TEXT NOT NULL,
    base    TEXT NOT NULL,
    quote   TEXT NOT NULL,
    value   TEXT NOT NULL,
    source  TEXT NOT NULL,
    PRIMARY KEY (on_date, base, quote, source)
);

CREATE TABLE budget (
    id           TEXT PRIMARY KEY,
    category_id  TEXT NOT NULL REFERENCES category(id) ON DELETE CASCADE,
    period_start TEXT NOT NULL,
    months       INTEGER NOT NULL DEFAULT 1 CHECK (months > 0),
    amount_minor INTEGER NOT NULL,
    currency     TEXT NOT NULL,
    carry_over   INTEGER NOT NULL DEFAULT 0 CHECK (carry_over IN (0, 1))
);
CREATE UNIQUE INDEX idx_budget_period ON budget (category_id, period_start);

CREATE TABLE scheduled_item (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    currency    TEXT NOT NULL,
    next_on     TEXT NOT NULL,
    cadence     TEXT NOT NULL CHECK (cadence IN ('weekly', 'monthly', 'quarterly', 'yearly')),
    account_id  TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    category_id TEXT REFERENCES category(id) ON DELETE SET NULL,
    automatic   INTEGER NOT NULL DEFAULT 0 CHECK (automatic IN (0, 1)),
    active      INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))
);
CREATE INDEX idx_scheduled_next ON scheduled_item (next_on);

CREATE TABLE loan (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    kind         TEXT NOT NULL CHECK (kind IN ('mortgage', 'personal', 'auto')),
    principal_minor INTEGER NOT NULL,
    currency     TEXT NOT NULL,
    annual_rate  TEXT NOT NULL,
    months       INTEGER NOT NULL CHECK (months > 0),
    start_on     TEXT NOT NULL,
    fees_minor   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE asset_valuation (
    id           TEXT PRIMARY KEY,
    kind         TEXT NOT NULL CHECK (kind IN ('property', 'vehicle', 'pension', 'tfr', 'receivable', 'other')),
    label        TEXT NOT NULL,
    valued_on    TEXT NOT NULL,
    value_minor  INTEGER NOT NULL,
    currency     TEXT NOT NULL,
    source       TEXT NOT NULL
);
CREATE INDEX idx_valuation_date ON asset_valuation (valued_on);

CREATE TABLE goal (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    target_minor    INTEGER NOT NULL,
    currency        TEXT NOT NULL,
    target_on       TEXT NOT NULL,
    allocated_minor INTEGER NOT NULL DEFAULT 0,
    monthly_minor   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE allocation_target (
    id     TEXT PRIMARY KEY,
    label  TEXT NOT NULL UNIQUE,
    weight TEXT NOT NULL
);

CREATE TABLE import_batch (
    id          TEXT PRIMARY KEY,
    source_name TEXT NOT NULL,
    format      TEXT NOT NULL,
    imported_at TEXT NOT NULL,
    row_count   INTEGER NOT NULL DEFAULT 0,
    status      TEXT NOT NULL CHECK (status IN ('draft', 'committed', 'undone'))
);

CREATE TABLE import_row (
    id                    TEXT PRIMARY KEY,
    batch_id              TEXT NOT NULL REFERENCES import_batch(id) ON DELETE CASCADE,
    booked_on             TEXT NOT NULL,
    amount_minor          INTEGER NOT NULL,
    currency              TEXT NOT NULL,
    description           TEXT NOT NULL,
    payee                 TEXT NOT NULL DEFAULT '',
    candidate_category_id TEXT,
    fingerprint           TEXT NOT NULL,
    duplicate             INTEGER NOT NULL DEFAULT 0 CHECK (duplicate IN (0, 1))
);
CREATE INDEX idx_import_row_batch ON import_row (batch_id);
CREATE INDEX idx_import_row_fingerprint ON import_row (fingerprint);

CREATE TABLE category_rule (
    id          TEXT PRIMARY KEY,
    priority    INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('contains', 'starts_with', 'exact')),
    pattern     TEXT NOT NULL,
    category_id TEXT NOT NULL REFERENCES category(id) ON DELETE CASCADE,
    min_minor   INTEGER,
    max_minor   INTEGER,
    enabled     INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1))
);
CREATE INDEX idx_rule_priority ON category_rule (priority);
"#;

/// v3 — profili di mappatura riutilizzabili per gli estratti conto CSV.
pub const MIGRATION_3: &str = r#"
CREATE TABLE import_profile (
    signature    TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    profile_json TEXT NOT NULL,
    updated_at   TEXT NOT NULL
);
"#;

/// v4 — fatturazione gestionale: anagrafiche clienti e documenti non fiscali.
pub const MIGRATION_4: &str = r#"
CREATE TABLE customer (
    id   TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

CREATE TABLE invoice (
    id           TEXT PRIMARY KEY,
    customer_id  TEXT NOT NULL REFERENCES customer(id),
    number       TEXT NOT NULL UNIQUE,
    description  TEXT NOT NULL,
    issued_on    TEXT NOT NULL,
    due_on       TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    currency     TEXT NOT NULL,
    category_id  TEXT NOT NULL REFERENCES category(id),
    status       TEXT NOT NULL CHECK (status IN ('open', 'paid')),
    paid_on      TEXT,
    entry_id     TEXT
);
CREATE INDEX idx_invoice_due ON invoice (due_on);
CREATE INDEX idx_invoice_customer ON invoice (customer_id);
"#;

/// v5 — saldi giornalieri materializzati e fatti economici per la Panoramica.
///
/// `daily_balance` conserva il **delta** di ogni conto/valuta/giorno, non un
/// saldo cumulativo: inserimenti, modifiche e cancellazioni possono aggiornare
/// una sola riga senza riscrivere la storia. Il saldo a una data è la somma dei
/// delta fino a quella data.
///
/// `overview_fact` aggrega i posting per giorno, conto, categoria, beneficiario
/// e valuta. Conserva anche i metadati necessari a rendiconto, Sankey, budget,
/// insight e flusso mensile, così la Panoramica non rilegge 500k posting.
/// I trigger mantengono entrambe le tabelle nella stessa transazione del
/// posting; `materialized_state` registra la sequenza del change_log che ha
/// invalidato il modello, per diagnostica e test.
pub const MIGRATION_5: &str = r#"
CREATE TABLE daily_balance (
    account_id   TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    currency     TEXT NOT NULL,
    on_date      TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    PRIMARY KEY (account_id, currency, on_date)
);
CREATE INDEX idx_daily_balance_date ON daily_balance (on_date, account_id);

CREATE TABLE overview_fact (
    on_date      TEXT NOT NULL,
    account_id   TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    category_id  TEXT NOT NULL DEFAULT '',
    payee_id     TEXT NOT NULL DEFAULT '',
    currency     TEXT NOT NULL,
    amount_count INTEGER NOT NULL,
    sum_minor    INTEGER NOT NULL,
    min_minor    INTEGER NOT NULL,
    max_minor    INTEGER NOT NULL,
    first_on     TEXT NOT NULL,
    last_on      TEXT NOT NULL,
    PRIMARY KEY (on_date, account_id, category_id, payee_id, currency)
);
CREATE INDEX idx_overview_fact_date ON overview_fact (on_date, account_id);

CREATE TABLE materialized_state (
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    last_change_seq INTEGER NOT NULL DEFAULT 0
);
INSERT INTO materialized_state (id, last_change_seq)
VALUES (1, COALESCE((SELECT MAX(seq) FROM change_log), 0));

CREATE TRIGGER trg_change_log_materialized
AFTER INSERT ON change_log
BEGIN
    UPDATE materialized_state SET last_change_seq = NEW.seq WHERE id = 1;
END;

-- Le postings devono essere cancellate prima della testata: così i trigger di
-- daily_balance/overview_fact possono ancora leggere booked_on e payee_id.
CREATE TRIGGER trg_entry_postings_before_delete
BEFORE DELETE ON journal_entry
BEGIN
    DELETE FROM posting WHERE entry_id = OLD.id;
END;

CREATE TRIGGER trg_posting_daily_insert
AFTER INSERT ON posting
BEGIN
    INSERT INTO daily_balance (account_id, currency, on_date, amount_minor)
    VALUES (
        NEW.account_id,
        NEW.currency,
        (SELECT booked_on FROM journal_entry WHERE id = NEW.entry_id),
        NEW.amount_minor
    )
    ON CONFLICT(account_id, currency, on_date)
    DO UPDATE SET amount_minor = amount_minor + excluded.amount_minor;
END;

CREATE TRIGGER trg_posting_daily_delete
AFTER DELETE ON posting
BEGIN
    UPDATE daily_balance
       SET amount_minor = amount_minor - OLD.amount_minor
     WHERE account_id = OLD.account_id AND currency = OLD.currency
       AND on_date = (SELECT booked_on FROM journal_entry WHERE id = OLD.entry_id);
    DELETE FROM daily_balance
     WHERE account_id = OLD.account_id AND currency = OLD.currency
       AND on_date = (SELECT booked_on FROM journal_entry WHERE id = OLD.entry_id)
       AND amount_minor = 0;
END;

CREATE TRIGGER trg_posting_daily_update
AFTER UPDATE ON posting
BEGIN
    UPDATE daily_balance
       SET amount_minor = amount_minor - OLD.amount_minor
     WHERE account_id = OLD.account_id AND currency = OLD.currency
       AND on_date = (SELECT booked_on FROM journal_entry WHERE id = OLD.entry_id);
    DELETE FROM daily_balance
     WHERE account_id = OLD.account_id AND currency = OLD.currency
       AND on_date = (SELECT booked_on FROM journal_entry WHERE id = OLD.entry_id)
       AND amount_minor = 0;
    INSERT INTO daily_balance (account_id, currency, on_date, amount_minor)
    VALUES (
        NEW.account_id,
        NEW.currency,
        (SELECT booked_on FROM journal_entry WHERE id = NEW.entry_id),
        NEW.amount_minor
    )
    ON CONFLICT(account_id, currency, on_date)
    DO UPDATE SET amount_minor = amount_minor + excluded.amount_minor;
END;

CREATE TRIGGER trg_posting_fact_insert
AFTER INSERT ON posting
BEGIN
    INSERT INTO overview_fact
        (on_date, account_id, category_id, payee_id, currency, amount_count,
         sum_minor, min_minor, max_minor, first_on, last_on)
    VALUES (
        (SELECT booked_on FROM journal_entry WHERE id = NEW.entry_id),
        NEW.account_id,
        COALESCE(NEW.category_id, ''),
        COALESCE((SELECT payee_id FROM journal_entry WHERE id = NEW.entry_id), ''),
        NEW.currency,
        1,
        NEW.amount_minor,
        NEW.amount_minor,
        NEW.amount_minor,
        (SELECT booked_on FROM journal_entry WHERE id = NEW.entry_id),
        (SELECT booked_on FROM journal_entry WHERE id = NEW.entry_id)
    )
    ON CONFLICT(on_date, account_id, category_id, payee_id, currency)
    DO UPDATE SET
        amount_count = amount_count + 1,
        sum_minor = sum_minor + excluded.sum_minor,
        min_minor = MIN(min_minor, excluded.min_minor),
        max_minor = MAX(max_minor, excluded.max_minor),
        first_on = MIN(first_on, excluded.first_on),
        last_on = MAX(last_on, excluded.last_on);
END;

CREATE TRIGGER trg_posting_fact_delete
AFTER DELETE ON posting
BEGIN
    UPDATE overview_fact
       SET amount_count = amount_count - 1,
           sum_minor = sum_minor - OLD.amount_minor
     WHERE on_date = (SELECT booked_on FROM journal_entry WHERE id = OLD.entry_id)
       AND account_id = OLD.account_id
       AND category_id = COALESCE(OLD.category_id, '')
       AND payee_id = COALESCE((SELECT payee_id FROM journal_entry WHERE id = OLD.entry_id), '')
       AND currency = OLD.currency;
    DELETE FROM overview_fact WHERE amount_count <= 0;
END;

CREATE TRIGGER trg_posting_fact_update
AFTER UPDATE ON posting
BEGIN
    UPDATE overview_fact
       SET amount_count = amount_count - 1,
           sum_minor = sum_minor - OLD.amount_minor
     WHERE on_date = (SELECT booked_on FROM journal_entry WHERE id = OLD.entry_id)
       AND account_id = OLD.account_id
       AND category_id = COALESCE(OLD.category_id, '')
       AND payee_id = COALESCE((SELECT payee_id FROM journal_entry WHERE id = OLD.entry_id), '')
       AND currency = OLD.currency;
    DELETE FROM overview_fact WHERE amount_count <= 0;
    INSERT INTO overview_fact
        (on_date, account_id, category_id, payee_id, currency, amount_count,
         sum_minor, min_minor, max_minor, first_on, last_on)
    VALUES (
        (SELECT booked_on FROM journal_entry WHERE id = NEW.entry_id),
        NEW.account_id,
        COALESCE(NEW.category_id, ''),
        COALESCE((SELECT payee_id FROM journal_entry WHERE id = NEW.entry_id), ''),
        NEW.currency,
        1,
        NEW.amount_minor,
        NEW.amount_minor,
        NEW.amount_minor,
        (SELECT booked_on FROM journal_entry WHERE id = NEW.entry_id),
        (SELECT booked_on FROM journal_entry WHERE id = NEW.entry_id)
    )
    ON CONFLICT(on_date, account_id, category_id, payee_id, currency)
    DO UPDATE SET
        amount_count = amount_count + 1,
        sum_minor = sum_minor + excluded.sum_minor,
        min_minor = MIN(min_minor, excluded.min_minor),
        max_minor = MAX(max_minor, excluded.max_minor),
        first_on = MIN(first_on, excluded.first_on),
        last_on = MAX(last_on, excluded.last_on);
END;

-- Backfill dei database esistenti: stesse definizioni dei trigger, eseguite
-- una volta sola nella transazione della migrazione.
INSERT INTO daily_balance (account_id, currency, on_date, amount_minor)
SELECT p.account_id, p.currency, e.booked_on, SUM(p.amount_minor)
  FROM posting p JOIN journal_entry e ON e.id = p.entry_id
 GROUP BY p.account_id, p.currency, e.booked_on;

INSERT INTO overview_fact
    (on_date, account_id, category_id, payee_id, currency, amount_count,
     sum_minor, min_minor, max_minor, first_on, last_on)
SELECT e.booked_on,
       p.account_id,
       COALESCE(p.category_id, ''),
       COALESCE(e.payee_id, ''),
       p.currency,
       COUNT(*),
       SUM(p.amount_minor),
       MIN(p.amount_minor),
       MAX(p.amount_minor),
       MIN(e.booked_on),
       MAX(e.booked_on)
  FROM posting p JOIN journal_entry e ON e.id = p.entry_id
 GROUP BY e.booked_on, p.account_id, COALESCE(p.category_id, ''),
          COALESCE(e.payee_id, ''), p.currency;
"#;

/// v6 — benchmark importati dall'utente per il confronto di performance.
pub const MIGRATION_6: &str = r#"
CREATE TABLE benchmark (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    currency   TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX idx_benchmark_name ON benchmark (name COLLATE NOCASE);

CREATE TABLE benchmark_point (
    benchmark_id TEXT NOT NULL REFERENCES benchmark(id) ON DELETE CASCADE,
    on_date      TEXT NOT NULL,
    value        TEXT NOT NULL,
    source       TEXT NOT NULL,
    fetched_at   TEXT,
    PRIMARY KEY (benchmark_id, on_date, source)
);
CREATE INDEX idx_benchmark_point_date ON benchmark_point (benchmark_id, on_date);
"#;

/// v7 — proventi datati per il calendario del reddito passivo.
pub const MIGRATION_7: &str = r#"
CREATE TABLE income_event (
    id            TEXT PRIMARY KEY,
    security_id   TEXT REFERENCES security(id) ON DELETE CASCADE,
    account_id    TEXT NOT NULL REFERENCES account(id) ON DELETE RESTRICT,
    entry_id      TEXT REFERENCES journal_entry(id) ON DELETE SET NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('dividend', 'coupon', 'rent', 'other')),
    paid_on       TEXT NOT NULL,
    gross_minor   INTEGER NOT NULL CHECK (gross_minor > 0),
    currency      TEXT NOT NULL,
    memo          TEXT NOT NULL DEFAULT '',
    created_at    TEXT NOT NULL
);
CREATE INDEX idx_income_event_date ON income_event (paid_on);
CREATE INDEX idx_income_event_security ON income_event (security_id, paid_on);
"#;

/// v8 — indice dei prezzi al consumo per i valori reali dello stato patrimoniale.
///
/// L'indice è un dato versionato e datato, non una costante nel codice: la UI
/// mostra il valore reale solo quando esiste un'indice alla data richiesta.
pub const MIGRATION_8: &str = r#"
CREATE TABLE inflation_index (
    area        TEXT NOT NULL,
    on_date     TEXT NOT NULL,
    index_value TEXT NOT NULL,
    source      TEXT NOT NULL,
    PRIMARY KEY (area, on_date, source)
);
CREATE INDEX idx_inflation_date ON inflation_index (on_date);
"#;

/// v9 — metadati di allocazione e composizione trasparente dei fondi.
pub const MIGRATION_9: &str = r#"
ALTER TABLE security ADD COLUMN asset_class TEXT;
ALTER TABLE security ADD COLUMN region TEXT;
ALTER TABLE security ADD COLUMN sector TEXT;

CREATE TABLE security_exposure (
    security_id TEXT NOT NULL REFERENCES security(id) ON DELETE CASCADE,
    dimension   TEXT NOT NULL CHECK (dimension IN ('asset_class', 'region', 'sector')),
    label       TEXT NOT NULL,
    weight      TEXT NOT NULL,
    PRIMARY KEY (security_id, dimension, label)
);
CREATE INDEX idx_security_exposure_dimension ON security_exposure (dimension, label);
"#;

/// v10 — storia degli split e dei trasferimenti per lotto. La quantità iniziale
/// del lotto resta invariata; gli eventi permettono di ricostruire la posizione
/// a ogni data anche dopo uno scarico o un trasferimento parziale.
pub const MIGRATION_10: &str = r#"
CREATE TABLE lot_split (
    id         TEXT PRIMARY KEY,
    lot_id     TEXT NOT NULL REFERENCES lot(id) ON DELETE CASCADE,
    entry_id   TEXT,
    ratio      TEXT NOT NULL,
    on_date    TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX idx_lot_split_lot ON lot_split (lot_id, on_date);

CREATE TABLE lot_transfer (
    id          TEXT PRIMARY KEY,
    from_lot_id TEXT NOT NULL REFERENCES lot(id) ON DELETE CASCADE,
    to_lot_id   TEXT NOT NULL REFERENCES lot(id) ON DELETE CASCADE,
    qty         TEXT NOT NULL,
    on_date     TEXT NOT NULL,
    created_at  TEXT NOT NULL
);
CREATE INDEX idx_lot_transfer_from ON lot_transfer (from_lot_id, on_date);
"#;

/// v11 — costo di riferimento (PMC banca) per data, distinto dal prezzo di
/// mercato. Il foglio Portafoglio della banca ricalcola il PMC a ogni chiusura
/// annuale; senza questo dato uno stesso lotto non può quadrare con tutti e tre
/// gli anni del rendiconto.
pub const MIGRATION_11: &str = r#"
CREATE TABLE cost_point (
    security_id TEXT NOT NULL REFERENCES security(id) ON DELETE CASCADE,
    on_date     TEXT NOT NULL,
    value       TEXT NOT NULL,
    currency    TEXT NOT NULL,
    source      TEXT NOT NULL,
    PRIMARY KEY (security_id, on_date, source)
);
CREATE INDEX idx_cost_point_security ON cost_point (security_id, on_date);
"#;

/// v12 — tag liberi sulle categorie (deducibile, casa, viaggio…).
/// v13 — cadenza «una tantum» per scadenze e ricorrenze: il CHECK va ricreato.
/// v14 — emittente dichiarato dello strumento, per la concentrazione.
/// v17 — eventi pianificati della linea della vita (PIA-8).
/// Una riga per evento: tipo ed effetto in elenco chiuso, ricorrenza,
/// importo firmato in unità minori, inizio e fine facoltativa, obiettivo
/// collegato facoltativo (sola lettura: l'evento non modifica `goal`).
pub const MIGRATION_17: &str = r#"
CREATE TABLE life_event (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('retirement', 'job-change', 'home-purchase', 'child', 'one-off-expense', 'inheritance', 'other')),
    effect        TEXT NOT NULL CHECK (effect IN ('income', 'spending', 'capital')),
    recurrence    TEXT NOT NULL CHECK (recurrence IN ('once', 'recurring')),
    amount_minor  INTEGER NOT NULL,
    currency      TEXT NOT NULL,
    starts_on     TEXT NOT NULL,
    ends_on       TEXT,
    goal_id       TEXT REFERENCES goal(id) ON DELETE SET NULL,
    note          TEXT NOT NULL DEFAULT '',
    created_at    TEXT NOT NULL
);
CREATE INDEX idx_life_event_starts ON life_event (starts_on);
"#;

/// v21 — indice sulla data del registro delle modifiche (ARC-4).
/// Il registro esiste dalla v1 e resta append-only; qui si aggiunge solo
/// l'indice che il filtro di periodo e la cronologia leggono.
pub const MIGRATION_21: &str = r#"
CREATE INDEX idx_change_log_created ON change_log (created_at);
"#;

/// v22 — tag detraibile o deducibile su un movimento (FIS-5).
/// Un movimento porta al massimo un tag: la chiave primaria è il movimento.
/// Nessun importo qui: il prospetto lo deriva il motore dalle regole verificate.
pub const MIGRATION_22: &str = r#"
CREATE TABLE entry_deductible_tag (
    entry_id    TEXT PRIMARY KEY REFERENCES journal_entry(id) ON DELETE CASCADE,
    tag         TEXT NOT NULL CHECK (tag IN ('health', 'mortgage_interest', 'insurance', 'pension', 'other')),
    note        TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX idx_deductible_tag ON entry_deductible_tag (tag);
"#;

/// v20 — registro delle esportazioni (ARC-3).
/// Una riga per file prodotto: data, modalità della chiave, nome, dimensione,
/// impronta del file completo e conteggi per sezione. Nessun contenuto.
pub const MIGRATION_20: &str = r#"
CREATE TABLE export_job (
    id          TEXT PRIMARY KEY,
    created_at  TEXT NOT NULL,
    key_mode    TEXT NOT NULL CHECK (key_mode IN ('archive', 'passphrase')),
    file_name   TEXT NOT NULL,
    size_bytes  INTEGER NOT NULL CHECK (size_bytes >= 0),
    sha256      TEXT NOT NULL,
    counts_json TEXT NOT NULL
);
CREATE INDEX idx_export_job_created ON export_job (created_at);
"#;

/// v19 — cassaforte documenti (ARC-2): metadati e contenuto cifrato per file.
/// Il contenuto sta in una tabella separata, sigillato con la DEK: nessun
/// allegato in chiaro nel database. `sha256` e `size_bytes` sono calcolati sui
/// byte reali dallo store.
pub const MIGRATION_19: &str = r#"
CREATE TABLE vault_document (
    id         TEXT PRIMARY KEY,
    title      TEXT NOT NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('contract', 'policy', 'deed', 'certificate', 'tax', 'other')),
    link_kind  TEXT NOT NULL CHECK (link_kind IN ('none', 'account', 'property', 'policy')),
    link_ref   TEXT NOT NULL DEFAULT '',
    issued_on  TEXT,
    expires_on TEXT,
    note       TEXT NOT NULL DEFAULT '',
    file_name  TEXT NOT NULL,
    mime       TEXT NOT NULL,
    size_bytes INTEGER NOT NULL CHECK (size_bytes >= 0),
    sha256     TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX idx_vault_document_expires ON vault_document (expires_on);
CREATE TABLE vault_blob (
    document_id TEXT PRIMARY KEY REFERENCES vault_document(id) ON DELETE CASCADE,
    sealed      BLOB NOT NULL
);
"#;

/// v18 — scenari «e se…» (PIA-9).
/// Uno scenario salva solo gli shock: la base è sempre la linea della
/// vita corrente al momento del confronto (E5). Nome univoco
/// (case-insensitive); `pct` e `recovery_pct` come TEXT (Decimal esatto,
/// mai REAL: mai `f64` per tassi applicati a importi).
pub const MIGRATION_18: &str = r#"
CREATE TABLE scenario (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE COLLATE NOCASE,
    note       TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE TABLE scenario_shock (
    id             TEXT PRIMARY KEY,
    scenario_id    TEXT NOT NULL REFERENCES scenario(id) ON DELETE CASCADE,
    kind           TEXT NOT NULL CHECK (kind IN ('income-loss', 'spending-rise', 'one-off', 'market-crash', 'inflation-rise', 'return-drop')),
    amount_minor   INTEGER,
    currency       TEXT NOT NULL,
    pct            TEXT,
    start_year     INTEGER NOT NULL CHECK (start_year >= 1),
    duration_years INTEGER CHECK (duration_years IS NULL OR duration_years >= 1),
    recovery_pct   TEXT,
    recovery_year  INTEGER,
    created_at     TEXT NOT NULL
);
CREATE INDEX idx_scenario_shock_scenario ON scenario_shock (scenario_id);
"#;

/// v16 — risposte al questionario del profilo investitore (INV-11).
/// Una riga per compilazione: versione del questionario, data, risposte e
/// livello calcolato alla data (istantanea storica, non ricalcolata).
pub const MIGRATION_16: &str = r#"
CREATE TABLE investor_profile_response (
    id                    TEXT PRIMARY KEY,
    questionnaire_version INTEGER NOT NULL,
    completed_on          TEXT NOT NULL,
    answers_json          TEXT NOT NULL,
    profile_level         INTEGER NOT NULL,
    profile_label         TEXT NOT NULL,
    created_at            TEXT NOT NULL
);
CREATE INDEX idx_profile_response_completed ON investor_profile_response (completed_on);
"#;

/// v15 — polizze assicurative registrate dall'utente (INV-6, PAT-7).
pub const MIGRATION_15: &str = r#"
CREATE TABLE insurance_policy (
    id            TEXT PRIMARY KEY,
    kind          TEXT NOT NULL CHECK (kind IN ('life', 'disability', 'liability', 'home', 'other')),
    insurer       TEXT NOT NULL,
    capital_minor INTEGER NOT NULL,
    currency      TEXT NOT NULL,
    premium_minor INTEGER NOT NULL,
    starts_on     TEXT NOT NULL,
    expires_on    TEXT,
    note          TEXT NOT NULL DEFAULT ''
);
"#;

pub const MIGRATION_14: &str = r#"
ALTER TABLE security ADD COLUMN issuer TEXT;
"#;

pub const MIGRATION_13: &str = r#"
CREATE TABLE scheduled_item_new (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    currency    TEXT NOT NULL,
    next_on     TEXT NOT NULL,
    cadence     TEXT NOT NULL CHECK (cadence IN ('once', 'weekly', 'monthly', 'quarterly', 'yearly')),
    account_id  TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    category_id TEXT REFERENCES category(id) ON DELETE SET NULL,
    automatic   INTEGER NOT NULL DEFAULT 0 CHECK (automatic IN (0, 1)),
    active      INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))
);
INSERT INTO scheduled_item_new
    SELECT id, name, amount_minor, currency, next_on, cadence, account_id, category_id, automatic, active
    FROM scheduled_item;
DROP TABLE scheduled_item;
ALTER TABLE scheduled_item_new RENAME TO scheduled_item;
CREATE INDEX idx_scheduled_next ON scheduled_item (next_on);
"#;

pub const MIGRATION_12: &str = r#"
CREATE TABLE tag (
    id   TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);

CREATE TABLE category_tag (
    category_id TEXT NOT NULL REFERENCES category(id) ON DELETE CASCADE,
    tag_id      TEXT NOT NULL REFERENCES tag(id) ON DELETE CASCADE,
    PRIMARY KEY (category_id, tag_id)
);
CREATE INDEX idx_category_tag_tag ON category_tag (tag_id);
"#;

/// v23 — registro delle chiamate di rete (IMP-4). Una riga per tentativo, in
/// sola aggiunta: provider, scopo, simboli, esito, dettaglio e provenienza.
pub const MIGRATION_23: &str = r#"
CREATE TABLE network_call (
    id       TEXT PRIMARY KEY,
    at       TEXT NOT NULL,
    provider TEXT NOT NULL,
    purpose  TEXT NOT NULL CHECK (purpose IN ('quotes', 'fx', 'benchmark', 'ladder')),
    symbols  TEXT NOT NULL,
    outcome  TEXT NOT NULL CHECK (outcome IN ('ok', 'cached', 'denied', 'error')),
    detail   TEXT NOT NULL,
    origin   TEXT NOT NULL
);
CREATE INDEX idx_network_call_at ON network_call (at);

CREATE TRIGGER trg_network_call_no_update
BEFORE UPDATE ON network_call
BEGIN
    SELECT RAISE(ABORT, 'registro delle chiamate in sola aggiunta');
END;

CREATE TRIGGER trg_network_call_no_delete
BEFORE DELETE ON network_call
BEGIN
    SELECT RAISE(ABORT, 'registro delle chiamate in sola aggiunta');
END;
"#;
