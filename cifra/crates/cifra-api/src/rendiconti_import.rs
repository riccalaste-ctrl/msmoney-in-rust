//! Import dei rendiconti mensili da un foglio di calcolo `.xlsx`.
//!
//! Il file viene letto in memoria e non viene mai modificato. Le righe del
//! foglio `contabilità` sono già divise per conto e per entrata/uscita: qui
//! vengono tradotte in movimenti Cifra normali, con categorie e contropartite
//! reali. I giroconti tra due conti vengono accoppiati e diventano trasferimenti
//! (una sola scrittura, non due movimenti di reddito/spesa).

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::str::FromStr;

use calamine::{open_workbook_auto_from_rs, Data, ExcelDateTime, ExcelDateTimeType, Reader};
use chrono::NaiveDate;
use cifra_domain::{
    Account, AccountId, AccountKind, Category, CategoryId, CategoryKind, EntryId, EntrySource,
    ImportBatch, ImportRow, JournalEntry, PayeeId, Period, Posting,
};
use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{base64_decode, bundle_for, Api, ApiError, ImportResultDto, MoneyDto};

/// Un conto del foglio, con il nome Cifra su cui è stato mappato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RendicontiAccountDto {
    pub source: String,
    pub account_name: String,
    pub rows: usize,
    pub new_count: usize,
    pub duplicate_count: usize,
    pub net: MoneyDto,
    pub created: bool,
}

/// Anteprima dell'import di un rendiconto mensile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RendicontiPreviewDto {
    pub file_name: String,
    pub account_count: usize,
    pub transaction_count: usize,
    pub transfer_count: usize,
    pub new_count: usize,
    pub duplicate_count: usize,
    pub rejected_count: usize,
    pub new_accounts: usize,
    pub new_categories: usize,
    pub new_payees: usize,
    pub period_start: Option<String>,
    pub period_end: Option<String>,
    pub accounts: Vec<RendicontiAccountDto>,
    pub warnings: Vec<String>,
}

struct PreparedRendiconti {
    batch_id: Uuid,
    new_accounts: Vec<Account>,
    new_categories: Vec<Category>,
    new_payees: Vec<(PayeeId, String)>,
    entries: Vec<JournalEntry>,
    rows: Vec<ImportRow>,
    duplicate_count: usize,
    rejected_count: usize,
    transfer_count: usize,
    warnings: Vec<String>,
    accounts: Vec<RendicontiAccountDto>,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
}

impl Api {
    /// Legge il foglio e prepara l'anteprima, senza scrivere nell'archivio.
    pub fn preview_rendiconti_import(
        &self,
        file_name: &str,
        content_base64: &str,
    ) -> Result<RendicontiPreviewDto, ApiError> {
        let parsed = parse_workbook(content_base64)?;
        let prepared = self.prepare_rendiconti(&parsed, file_name, Uuid::now_v7())?;
        Ok(RendicontiPreviewDto {
            file_name: file_name.to_string(),
            account_count: prepared.accounts.len(),
            transaction_count: parsed.rows.len(),
            transfer_count: prepared.transfer_count,
            new_count: prepared.entries.len(),
            duplicate_count: prepared.duplicate_count,
            rejected_count: prepared.rejected_count,
            new_accounts: prepared.new_accounts.len(),
            new_categories: prepared.new_categories.len(),
            new_payees: prepared.new_payees.len(),
            period_start: prepared.period_start.map(format_date),
            period_end: prepared.period_end.map(format_date),
            accounts: prepared.accounts.clone(),
            warnings: prepared.warnings.clone(),
        })
    }

    /// Importa il foglio in un'unica operazione annullabile.
    pub fn commit_rendiconti_import(
        &mut self,
        file_name: &str,
        content_base64: &str,
    ) -> Result<ImportResultDto, ApiError> {
        let parsed = parse_workbook(content_base64)?;
        let batch_id = Uuid::now_v7();
        let prepared = self.prepare_rendiconti(&parsed, file_name, batch_id)?;
        if prepared.entries.is_empty() {
            return Err(ApiError::Conflict(
                "nessun nuovo movimento da importare: il rendiconto è già presente".into(),
            ));
        }
        let imported = prepared.entries.len();
        let duplicates = prepared.duplicate_count;
        let rejected = prepared.rejected_count;
        self.snapshot_command(|api| api.commit_rendiconti_inner(prepared, file_name))?;
        Ok(ImportResultDto {
            batch_id: batch_id.to_string(),
            imported,
            duplicates,
            rejected,
            bundle: bundle_for(self, chrono::Utc::now().date_naive())?,
        })
    }

    fn commit_rendiconti_inner(
        &mut self,
        prepared: PreparedRendiconti,
        file_name: &str,
    ) -> Result<(), ApiError> {
        for account in &prepared.new_accounts {
            self.store.insert_account(account)?;
        }
        for category in &prepared.new_categories {
            self.store.insert_category(category)?;
        }
        for (id, name) in &prepared.new_payees {
            self.store.insert_payee(*id, name)?;
        }
        let batch = ImportBatch {
            id: prepared.batch_id,
            source_name: file_name.to_string(),
            format: "xlsx".into(),
            imported_at: chrono::Utc::now().to_rfc3339(),
            row_count: prepared.rows.len() as u32,
            status: cifra_domain::BatchStatus::Draft,
        };
        self.store
            .commit_import_batch(&batch, &prepared.rows, &prepared.entries)?;
        Ok(())
    }

    fn prepare_rendiconti(
        &self,
        parsed: &ParsedRendiconti,
        _file_name: &str,
        batch_id: Uuid,
    ) -> Result<PreparedRendiconti, ApiError> {
        let existing_accounts = self.store.accounts()?;
        let existing_categories = self.store.categories()?;
        let existing_payees = self.store.payees()?;
        let existing_counts = existing_balance_counts(self, parsed)?;
        let known_fingerprints = self.store.known_fingerprints()?;

        let mut builder = PlanBuilder {
            base: self.base,
            batch_id,
            existing_accounts,
            existing_categories,
            existing_payees,
            new_accounts: Vec::new(),
            new_categories: Vec::new(),
            new_payees: Vec::new(),
            account_by_source: HashMap::new(),
            account_created: HashMap::new(),
            category_by_key: HashMap::new(),
            payee_by_name: HashMap::new(),
            existing_counts,
            known_fingerprints,
            entries: Vec::new(),
            rows: Vec::new(),
            duplicate_count: 0,
            rejected_count: parsed.rejected_count,
            transfer_count: 0,
            warnings: parsed.warnings.clone(),
            stats: HashMap::new(),
        };
        builder.map_accounts(parsed)?;
        builder.map_payees(parsed);
        builder.map_rows(parsed)?;

        let stats = std::mem::take(&mut builder.stats);
        let mut accounts: Vec<_> = stats
            .into_iter()
            .map(|(source, stat)| RendicontiAccountDto {
                source: source.clone(),
                account_name: builder
                    .account_name(source.as_str())
                    .unwrap_or_else(|| source.clone()),
                rows: stat.rows,
                new_count: stat.new_count,
                duplicate_count: stat.duplicate_count,
                net: MoneyDto::from(&Money::from_minor(stat.net_minor, Currency::EUR)),
                created: builder
                    .account_created
                    .get(&source)
                    .copied()
                    .unwrap_or(false),
            })
            .collect();
        accounts.sort_by(|a, b| a.source.cmp(&b.source));

        Ok(PreparedRendiconti {
            batch_id,
            new_accounts: builder.new_accounts,
            new_categories: builder.new_categories,
            new_payees: builder.new_payees,
            entries: builder.entries,
            rows: builder.rows,
            duplicate_count: builder.duplicate_count,
            rejected_count: builder.rejected_count,
            transfer_count: builder.transfer_count,
            warnings: builder.warnings,
            accounts,
            period_start: parsed.period_start,
            period_end: parsed.period_end,
        })
    }
}

struct ParsedRendiconti {
    rows: Vec<SourceRow>,
    warnings: Vec<String>,
    rejected_count: usize,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
}

#[derive(Debug, Clone)]
struct SourceRow {
    source: String,
    date: NaiveDate,
    amount: Money,
    category: String,
    memo: String,
    payee: String,
}

#[derive(Default, Clone)]
struct AccountStat {
    rows: usize,
    new_count: usize,
    duplicate_count: usize,
    net_minor: i64,
}

struct PlanBuilder {
    base: Currency,
    batch_id: Uuid,
    existing_accounts: Vec<Account>,
    existing_categories: Vec<Category>,
    existing_payees: Vec<(PayeeId, String)>,
    new_accounts: Vec<Account>,
    new_categories: Vec<Category>,
    new_payees: Vec<(PayeeId, String)>,
    account_by_source: HashMap<String, AccountId>,
    account_created: HashMap<String, bool>,
    category_by_key: HashMap<(String, bool), CategoryId>,
    payee_by_name: HashMap<String, PayeeId>,
    existing_counts: HashMap<(AccountId, NaiveDate, i64), usize>,
    known_fingerprints: HashSet<String>,
    entries: Vec<JournalEntry>,
    rows: Vec<ImportRow>,
    duplicate_count: usize,
    rejected_count: usize,
    transfer_count: usize,
    warnings: Vec<String>,
    stats: HashMap<String, AccountStat>,
}

impl PlanBuilder {
    fn map_accounts(&mut self, parsed: &ParsedRendiconti) -> Result<(), ApiError> {
        let mut names: Vec<String> = parsed.rows.iter().map(|row| row.source.clone()).collect();
        names.sort();
        names.dedup();
        for source in names {
            let opened_on = parsed
                .rows
                .iter()
                .filter(|row| row.source == source)
                .map(|row| row.date)
                .min()
                .unwrap_or_else(|| chrono::Utc::now().date_naive());
            let existing = match_account(&self.existing_accounts, &source);
            let (id, created) = if let Some(account) = existing {
                (account.id, false)
            } else {
                let name = display_account_name(&source);
                let account = Account::new(AccountKind::Asset, &name, self.base, opened_on);
                let id = account.id;
                self.new_accounts.push(account);
                (id, true)
            };
            self.account_by_source.insert(source.clone(), id);
            self.account_created.insert(source.clone(), created);
            self.stats.entry(source).or_default();
        }
        Ok(())
    }

    fn map_payees(&mut self, parsed: &ParsedRendiconti) {
        for row in &parsed.rows {
            let name = row.payee.trim();
            if name.is_empty() || self.payee_by_name.contains_key(&name.to_lowercase()) {
                continue;
            }
            let id = self
                .existing_payees
                .iter()
                .find(|(_, existing)| existing.eq_ignore_ascii_case(name))
                .map(|(id, _)| *id)
                .or_else(|| {
                    self.new_payees
                        .iter()
                        .find(|(_, existing)| existing.eq_ignore_ascii_case(name))
                        .map(|(id, _)| *id)
                });
            let id = if let Some(id) = id {
                id
            } else {
                let id = PayeeId::new();
                self.new_payees.push((id, name.to_string()));
                id
            };
            self.payee_by_name.insert(name.to_lowercase(), id);
        }
    }

    fn map_rows(&mut self, parsed: &ParsedRendiconti) -> Result<(), ApiError> {
        let used = pair_transfers(&parsed.rows);
        let mut paired = vec![false; parsed.rows.len()];
        let mut target_of = vec![None; parsed.rows.len()];
        for pair in &used {
            paired[pair.from] = true;
            paired[pair.to] = true;
            target_of[pair.from] = Some(pair.to);
        }

        for (index, row) in parsed.rows.iter().enumerate() {
            let account = *self.account_by_source.get(&row.source).ok_or_else(|| {
                ApiError::Invalid(format!("conto {} non riconosciuto", row.source))
            })?;
            if let Some(target) = target_of[index] {
                let target_row = &parsed.rows[target];
                self.push_duplicate_row(row, account, "Giroconto (seconda gamba)");
                self.stats.entry(row.source.clone()).or_default().rows += 1;
                self.stats
                    .entry(target_row.source.clone())
                    .or_default()
                    .rows += 1;
                continue;
            }
            if paired[index] {
                continue;
            }
            self.stats.entry(row.source.clone()).or_default().rows += 1;
            let fingerprint = fingerprint(account, row.date, row.amount.minor(), &row.memo);
            let known = self.known_fingerprints.contains(&fingerprint);
            let duplicate = self.take_existing(account, row.date, row.amount.minor()) > 0 || known;
            if duplicate {
                self.stats
                    .entry(row.source.clone())
                    .or_default()
                    .duplicate_count += 1;
                self.push_row(row, account, duplicate, fingerprint);
                continue;
            }
            let category = self.ensure_category(&row.category, row.amount.is_positive())?;
            let entry = self.cash_entry(row, account, category)?;
            self.entries.push(entry);
            let stat = self.stats.entry(row.source.clone()).or_default();
            stat.new_count += 1;
            stat.net_minor = stat.net_minor.saturating_add(row.amount.minor());
            self.push_row(row, account, false, fingerprint);
        }

        for pair in used {
            let from_row = &parsed.rows[pair.from];
            let to_row = &parsed.rows[pair.to];
            let from = *self
                .account_by_source
                .get(&from_row.source)
                .ok_or_else(|| {
                    ApiError::Invalid(format!("conto {} non riconosciuto", from_row.source))
                })?;
            let to = *self.account_by_source.get(&to_row.source).ok_or_else(|| {
                ApiError::Invalid(format!("conto {} non riconosciuto", to_row.source))
            })?;
            let fingerprint =
                fingerprint(from, from_row.date, from_row.amount.minor(), &from_row.memo);
            let known = self.known_fingerprints.contains(&fingerprint);
            let duplicate =
                self.take_existing(from, from_row.date, from_row.amount.minor()) > 0 || known;
            if duplicate {
                self.stats
                    .entry(from_row.source.clone())
                    .or_default()
                    .duplicate_count += 1;
                self.push_row(from_row, from, true, fingerprint);
                continue;
            }
            let memo = transfer_memo(from_row, to_row);
            let mut entry = JournalEntry::transfer(from_row.date, from, to, from_row.amount, memo)?;
            entry.source = EntrySource::Import;
            entry.import_batch_id = Some(self.batch_id);
            self.entries.push(entry);
            self.transfer_count += 1;
            let stat = self.stats.entry(from_row.source.clone()).or_default();
            stat.new_count += 1;
            stat.net_minor = stat.net_minor.saturating_add(from_row.amount.minor());
            let target_stat = self.stats.entry(to_row.source.clone()).or_default();
            target_stat.new_count += 1;
            target_stat.net_minor = target_stat.net_minor.saturating_add(to_row.amount.minor());
            self.push_row(from_row, from, false, fingerprint);
        }
        Ok(())
    }

    fn ensure_category(&mut self, name: &str, income: bool) -> Result<CategoryId, ApiError> {
        let normalized = normalize_category(name);
        let key = (normalized.to_lowercase(), income);
        if let Some(id) = self.category_by_key.get(&key) {
            return Ok(*id);
        }
        let kind = if income {
            CategoryKind::Income
        } else {
            CategoryKind::Expense
        };
        let id = self
            .existing_categories
            .iter()
            .chain(self.new_categories.iter())
            .find(|category| {
                category.kind == kind && category.name.eq_ignore_ascii_case(&normalized)
            })
            .map(|category| category.id)
            .unwrap_or_else(|| {
                let category = Category::new(kind, &normalized);
                let id = category.id;
                self.new_categories.push(category);
                id
            });
        self.category_by_key.insert(key, id);
        Ok(id)
    }

    fn cash_entry(
        &mut self,
        row: &SourceRow,
        account: AccountId,
        category: CategoryId,
    ) -> Result<JournalEntry, ApiError> {
        let category_kind = self
            .existing_categories
            .iter()
            .chain(self.new_categories.iter())
            .find(|entry| entry.id == category)
            .map(|entry| entry.kind)
            .unwrap_or(CategoryKind::Expense);
        let counterpart_kind = if category_kind == CategoryKind::Income || row.amount.is_positive()
        {
            AccountKind::Income
        } else {
            AccountKind::Expense
        };
        let counterpart = self.ensure_system_account(counterpart_kind);
        let entry_id = EntryId::new();
        let payee = self.payee_by_name.get(&row.payee.to_lowercase()).copied();
        let entry = JournalEntry {
            id: entry_id,
            booked_on: row.date,
            value_on: row.date,
            payee_id: payee,
            memo: row.memo.clone(),
            status: cifra_domain::EntryStatus::Cleared,
            source: EntrySource::Import,
            import_batch_id: Some(self.batch_id),
            postings: vec![
                Posting::new(entry_id, account, row.amount).with_category(category),
                Posting::new(
                    entry_id,
                    counterpart,
                    row.amount.checked_neg().map_err(|_| {
                        ApiError::Invalid("importo del rendiconto non valido".into())
                    })?,
                )
                .with_category(category),
            ],
        };
        entry
            .validate()
            .map_err(|error| ApiError::Invalid(error.to_string()))?;
        Ok(entry)
    }

    fn ensure_system_account(&mut self, kind: AccountKind) -> AccountId {
        let name = if kind == AccountKind::Income {
            "Entrate"
        } else {
            "Spese"
        };
        let matches = |account: &Account| {
            account.kind == kind && account.currency == self.base && account.name == name
        };
        if let Some(account) = self.new_accounts.iter().find(|account| matches(account)) {
            return account.id;
        }
        if let Some(account) = self
            .existing_accounts
            .iter()
            .find(|account| matches(account))
        {
            return account.id;
        }
        let account = Account::new(
            kind,
            name,
            self.base,
            NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or_default(),
        );
        let id = account.id;
        self.new_accounts.push(account);
        id
    }

    fn take_existing(&mut self, account: AccountId, date: NaiveDate, minor: i64) -> usize {
        let key = (account, date, minor);
        let Some(count) = self.existing_counts.get_mut(&key) else {
            return 0;
        };
        if *count == 0 {
            return 0;
        }
        *count -= 1;
        1
    }

    fn push_row(
        &mut self,
        row: &SourceRow,
        _account: AccountId,
        duplicate: bool,
        fingerprint: String,
    ) {
        self.rows.push(ImportRow {
            id: Uuid::now_v7(),
            batch_id: self.batch_id,
            booked_on: row.date,
            amount: row.amount,
            description: row.memo.clone(),
            payee: row.payee.clone(),
            candidate_category_id: self
                .category_by_key
                .get(&(
                    normalize_category(&row.category).to_lowercase(),
                    row.amount.is_positive(),
                ))
                .copied(),
            fingerprint,
            duplicate,
        });
        if duplicate {
            self.duplicate_count += 1;
        }
    }

    fn push_duplicate_row(&mut self, row: &SourceRow, account: AccountId, memo: &str) {
        let fingerprint = fingerprint(account, row.date, row.amount.minor(), memo);
        self.rows.push(ImportRow {
            id: Uuid::now_v7(),
            batch_id: self.batch_id,
            booked_on: row.date,
            amount: row.amount,
            description: memo.to_string(),
            payee: row.payee.clone(),
            candidate_category_id: None,
            fingerprint,
            duplicate: true,
        });
        self.duplicate_count += 1;
        self.stats
            .entry(row.source.clone())
            .or_default()
            .duplicate_count += 1;
    }

    fn account_name(&self, source: &str) -> Option<String> {
        let id = self.account_by_source.get(source)?;
        self.existing_accounts
            .iter()
            .chain(self.new_accounts.iter())
            .find(|account| account.id == *id)
            .map(|account| account.name.clone())
    }
}

fn existing_balance_counts(
    api: &Api,
    parsed: &ParsedRendiconti,
) -> Result<HashMap<(AccountId, NaiveDate, i64), usize>, ApiError> {
    let mut counts = HashMap::new();
    let (Some(start), Some(end)) = (parsed.period_start, parsed.period_end) else {
        return Ok(counts);
    };
    let period = Period::new(start, end).map_err(|error| ApiError::Invalid(error.to_string()))?;
    for posting in api.store.postings_detail(Some(period))? {
        if !matches!(
            posting.account_kind,
            AccountKind::Asset | AccountKind::Liability
        ) {
            continue;
        }
        *counts
            .entry((
                posting.account_id,
                posting.booked_on,
                posting.amount.minor(),
            ))
            .or_insert(0) += 1;
    }
    Ok(counts)
}

struct TransferPair {
    from: usize,
    to: usize,
}

fn pair_transfers(rows: &[SourceRow]) -> Vec<TransferPair> {
    let mut used = vec![false; rows.len()];
    let mut pairs = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if used[index]
            || !row.category.eq_ignore_ascii_case("Giroconto")
            || row.amount.is_positive()
        {
            continue;
        }
        for (target, candidate) in rows.iter().enumerate() {
            if used[target]
                || target == index
                || candidate.source == row.source
                || !candidate.category.eq_ignore_ascii_case("Giroconto")
                || !candidate.amount.is_positive()
            {
                continue;
            }
            if candidate.amount.minor() != row.amount.minor().saturating_neg() {
                continue;
            }
            if (candidate.date - row.date).num_days().unsigned_abs() > 3 {
                continue;
            }
            used[index] = true;
            used[target] = true;
            pairs.push(TransferPair {
                from: index,
                to: target,
            });
            break;
        }
    }
    pairs
}

fn transfer_memo(from: &SourceRow, to: &SourceRow) -> String {
    if !from.memo.trim().is_empty() {
        return from.memo.clone();
    }
    if !to.memo.trim().is_empty() {
        return to.memo.clone();
    }
    "Giroconto".into()
}

fn fingerprint(account: AccountId, date: NaiveDate, minor: i64, memo: &str) -> String {
    format!(
        "{}|{}|{}|{}",
        account,
        date,
        minor,
        memo.trim().to_lowercase()
    )
}

fn match_account<'a>(accounts: &'a [Account], source: &str) -> Option<&'a Account> {
    let source = source.to_uppercase();
    let aliases: &[&str] = match source.as_str() {
        "FINECO" => &["fineco", "conto corrente"],
        "POSTEPAY" => &["postepay", "postepay evolution"],
        "REVOLUT" => &["revolut"],
        _ => &[source.as_str()],
    };
    let cash: Vec<&Account> = accounts
        .iter()
        .filter(|account| matches!(account.kind, AccountKind::Asset | AccountKind::Liability))
        .collect();
    cash.iter()
        .find(|account| {
            aliases
                .iter()
                .any(|alias| account.name.eq_ignore_ascii_case(alias))
        })
        .copied()
        .or_else(|| {
            cash.iter()
                .find(|account| {
                    let name = account.name.to_lowercase();
                    aliases.iter().any(|alias| name.contains(alias))
                })
                .copied()
        })
}

fn display_account_name(source: &str) -> String {
    match source.to_uppercase().as_str() {
        "FINECO" => "Fineco".into(),
        "POSTEPAY" => "Postepay".into(),
        "REVOLUT" => "Revolut".into(),
        _ => source.to_string(),
    }
}

fn normalize_category(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        return "Altre".into();
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or_default().to_uppercase().to_string();
    let rest = chars.as_str().to_lowercase();
    format!("{first}{rest}")
}

fn format_date(date: NaiveDate) -> String {
    date.format("%d/%m/%Y").to_string()
}

/// Dimensione massima dichiarata dal contenuto decompresso di un `.xlsx`:
/// 256 MiB. Un foglio di calcolo reale sta molto sotto; un archivio che
/// dichiara di più è una bomba di decompressione.
const MAX_ZIP_UNCOMPRESSED_BYTES: u64 = 256 * 1024 * 1024;

/// Controlla il catalogo ZIP **prima** di passare il file al lettore di fogli,
/// così una bomba di decompressione viene rifiutata senza espandere nulla.
///
/// Se il catalogo non è leggibile si lascia decidere al lettore: questo
/// controllo serve a fermare un contenuto dichiarato enorme, non a validare
/// l'archivio.
fn check_zip_bomb(bytes: &[u8]) -> Result<(), ApiError> {
    const EOCD_SIG: u32 = 0x0605_4b50;
    const ENTRY_SIG: u32 = 0x0201_4b50;
    let read_u32 = |at: usize| -> Option<u32> {
        bytes
            .get(at..at + 4)
            .map(|slice| u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    };
    let read_u16 = |at: usize| -> Option<u16> {
        bytes
            .get(at..at + 2)
            .map(|slice| u16::from_le_bytes([slice[0], slice[1]]))
    };
    // L'indice finale (EOCD) sta in fondo, dopo il catalogo centrale.
    let window = bytes.len().saturating_sub(22 + 65_535);
    let mut eocd = None;
    let mut at = bytes.len();
    while at > window {
        at -= 1;
        if read_u32(at) == Some(EOCD_SIG) {
            eocd = Some(at);
            break;
        }
    }
    let Some(eocd) = eocd else {
        return Ok(());
    };
    let (Some(entries), Some(directory_offset)) = (read_u16(eocd + 10), read_u32(eocd + 16)) else {
        return Ok(());
    };
    let mut cursor = directory_offset as usize;
    let mut total: u64 = 0;
    for _ in 0..entries {
        if read_u32(cursor) != Some(ENTRY_SIG) {
            return Ok(());
        }
        let (Some(compressed), Some(uncompressed)) =
            (read_u32(cursor + 20), read_u32(cursor + 24))
        else {
            return Ok(());
        };
        if compressed == u32::MAX || uncompressed == u32::MAX {
            // Zip64: la dimensione vera è in un campo aggiuntivo. Per un foglio
            // di calcolo non serve: si rifiuta invece di indovinare.
            return Err(zip_bomb_error());
        }
        total = total.saturating_add(u64::from(uncompressed));
        if total > MAX_ZIP_UNCOMPRESSED_BYTES {
            return Err(zip_bomb_error());
        }
        let name = read_u16(cursor + 28).unwrap_or(0) as usize;
        let extra = read_u16(cursor + 30).unwrap_or(0) as usize;
        let comment = read_u16(cursor + 32).unwrap_or(0) as usize;
        let Some(next) = cursor.checked_add(46 + name + extra + comment) else {
            return Ok(());
        };
        cursor = next;
    }
    Ok(())
}

fn zip_bomb_error() -> ApiError {
    ApiError::Invalid(format!(
        "foglio di calcolo troppo grande una volta decompresso: dichiara più di {} MiB. Salva il foglio senza formattazione e riprova.",
        MAX_ZIP_UNCOMPRESSED_BYTES / (1024 * 1024)
    ))
}

fn parse_workbook(content_base64: &str) -> Result<ParsedRendiconti, ApiError> {
    super::check_import_encoded(content_base64, "foglio di calcolo")?;
    let bytes = base64_decode(content_base64)?;
    if bytes.len() > super::MAX_IMPORT_FILE_BYTES {
        return Err(ApiError::Invalid(format!(
            "foglio di calcolo troppo grande: massimo {} MiB",
            super::MAX_IMPORT_FILE_BYTES / (1024 * 1024)
        )));
    }
    check_zip_bomb(&bytes)?;
    let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes))
        .map_err(|error| ApiError::Invalid(format!("foglio di calcolo non leggibile: {error}")))?;
    let names = workbook.sheet_names();
    let sheet = names
        .iter()
        .find(|name| {
            let name = name.to_lowercase();
            name.contains("contabilit") && !name.contains("stack")
        })
        .or_else(|| {
            names
                .iter()
                .find(|name| name.to_lowercase().contains("contabilit"))
        })
        .cloned()
        .ok_or_else(|| {
            ApiError::Invalid(
                "foglio «contabilità» non trovato: il file deve contenere i rendiconti mensili"
                    .into(),
            )
        })?;
    let range = workbook
        .worksheet_range(&sheet)
        .map_err(|error| ApiError::Invalid(format!("foglio non leggibile: {error}")))?;
    let (start_row, start_col) = range.start().unwrap_or((0, 0));
    let mut rows: Vec<Vec<Data>> = Vec::new();
    rows.resize(start_row as usize, Vec::new());
    for source_row in range.rows() {
        let mut row = vec![Data::Empty; start_col as usize];
        row.extend(source_row.iter().cloned());
        rows.push(row);
    }
    let mut parsed = ParsedRendiconti {
        rows: Vec::new(),
        warnings: Vec::new(),
        rejected_count: 0,
        period_start: None,
        period_end: None,
    };
    for month in 0..12 {
        let base = month * 157;
        if base + 5 >= rows.len() {
            break;
        }
        for (start, source, positive) in [
            (1, "FINECO", true),
            (8, "FINECO", false),
            (15, "POSTEPAY", true),
            (22, "POSTEPAY", false),
            (29, "REVOLUT", true),
            (36, "REVOLUT", false),
        ] {
            for row in rows
                .iter()
                .take((base + 157).min(rows.len()))
                .skip(base + 5)
            {
                let date = cell(row, start).and_then(parse_date);
                let amount = cell(row, start + 5).and_then(parse_amount);
                let (Some(date), Some(amount)) = (date, amount) else {
                    parsed.rejected_count +=
                        usize::from(cell(row, start).is_some() || cell(row, start + 5).is_some());
                    continue;
                };
                if amount.is_zero() {
                    continue;
                }
                let signed = if positive {
                    amount
                } else {
                    amount.checked_neg().map_err(|_| {
                        ApiError::Invalid("importo del rendiconto non valido".into())
                    })?
                };
                let category = cell_text(row, start + 1).unwrap_or_default();
                let subcategory = cell_text(row, start + 2).unwrap_or_default();
                let note = cell_text(row, start + 3).unwrap_or_default();
                let payee = cell_text(row, start + 4).unwrap_or_default();
                let memo = if !note.is_empty() {
                    note
                } else if !subcategory.is_empty() {
                    subcategory
                } else {
                    category.clone()
                };
                parsed.rows.push(SourceRow {
                    source: source.into(),
                    date,
                    amount: signed,
                    category: if category.is_empty() {
                        if signed.is_positive() {
                            "Altre entrate".into()
                        } else {
                            "Altre spese".into()
                        }
                    } else {
                        category
                    },
                    memo,
                    payee,
                });
                parsed.period_start =
                    Some(parsed.period_start.map_or(date, |value| value.min(date)));
                parsed.period_end = Some(parsed.period_end.map_or(date, |value| value.max(date)));
            }
        }
    }
    if parsed.rows.is_empty() {
        return Err(ApiError::Invalid(
            "il foglio non contiene movimenti leggibili nella sezione contabilità".into(),
        ));
    }
    if parsed.rejected_count > 0 {
        parsed.warnings.push(format!(
            "{} righe del foglio non hanno data o importo e sono state ignorate",
            parsed.rejected_count
        ));
    }
    Ok(parsed)
}

fn cell(row: &[Data], index: usize) -> Option<&Data> {
    row.get(index).filter(|cell| !matches!(cell, Data::Empty))
}

fn cell_text(row: &[Data], index: usize) -> Option<String> {
    let value = cell(row, index)?;
    let text = match value {
        Data::String(text) => text.trim().to_string(),
        Data::Int(value) => value.to_string(),
        Data::Float(value) => value.to_string(),
        _ => return None,
    };
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn parse_date(value: &Data) -> Option<NaiveDate> {
    match value {
        Data::DateTime(date) => date.as_datetime().map(|date| date.date()),
        Data::DateTimeIso(text) => parse_date_text(text),
        Data::Float(serial) => ExcelDateTime::new(*serial, ExcelDateTimeType::DateTime, false)
            .as_datetime()
            .map(|date| date.date()),
        Data::Int(serial) => ExcelDateTime::new(*serial as f64, ExcelDateTimeType::DateTime, false)
            .as_datetime()
            .map(|date| date.date()),
        Data::String(text) => parse_date_text(text),
        _ => None,
    }
}

fn parse_date_text(text: &str) -> Option<NaiveDate> {
    let text = text.trim();
    for format in [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d",
        "%d/%m/%Y %H:%M:%S",
        "%d/%m/%Y",
    ] {
        if let Ok(date) = NaiveDate::parse_from_str(text, format) {
            return Some(date);
        }
        if let Ok(date) = chrono::NaiveDateTime::parse_from_str(text, format) {
            return Some(date.date());
        }
    }
    None
}

fn parse_amount(value: &Data) -> Option<Money> {
    let decimal = match value {
        Data::Float(value) => Decimal::from_f64_retain(*value)?.round_dp(2),
        Data::Int(value) => Decimal::from(*value),
        Data::String(text) => {
            let text = text.trim().replace('\u{a0}', "").replace(',', ".");
            Decimal::from_str(&text).ok()?.round_dp(2)
        }
        _ => return None,
    };
    Money::from_major(decimal, Currency::EUR, RoundingPolicy::HalfEven).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(source: &str, date: &str, amount: &str, category: &str) -> SourceRow {
        let amount = Decimal::from_str(amount).unwrap();
        SourceRow {
            source: source.into(),
            date: NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap(),
            amount: Money::from_major(amount, Currency::EUR, RoundingPolicy::HalfEven).unwrap(),
            category: category.into(),
            memo: category.into(),
            payee: String::new(),
        }
    }

    #[test]
    fn category_normalization_merges_case_variants() {
        assert_eq!(normalize_category("cibo"), "Cibo");
        assert_eq!(normalize_category("Cibo"), "Cibo");
        assert_eq!(normalize_category("Bollo cc"), "Bollo cc");
    }

    #[test]
    fn opposite_giroconti_become_one_transfer() {
        let rows = vec![
            row("FINECO", "2025-01-03", "-100", "giroconto"),
            row("REVOLUT", "2025-01-03", "100", "giroconto"),
            row("REVOLUT", "2025-01-04", "10", "cibo"),
        ];
        let pairs = pair_transfers(&rows);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].from, 0);
        assert_eq!(pairs[0].to, 1);
    }

    #[test]
    fn same_account_giroconto_is_not_paired() {
        let rows = vec![
            row("FINECO", "2025-01-03", "-100", "giroconto"),
            row("FINECO", "2025-01-03", "100", "giroconto"),
        ];
        assert!(pair_transfers(&rows).is_empty());
    }

    /// Un archivio che dichiara 400 MiB di contenuto decompresso deve essere
    /// rifiutato prima dell'apertura: è la forma di una bomba di decompressione.
    #[test]
    fn un_archivio_che_dichiara_troppo_contenuto_e_rifiutato() {
        let mut file = Vec::new();
        file.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        file.extend_from_slice(&[0_u8; 16]);
        file.extend_from_slice(&100_u32.to_le_bytes()); // compresso
        file.extend_from_slice(&(400_u32 * 1024 * 1024).to_le_bytes()); // dichiarato
        file.extend_from_slice(&[0_u8; 18]); // nome, extra, commento
        let directory_size = file.len() as u32;
        file.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
        file.extend_from_slice(&[0_u8; 6]);
        file.extend_from_slice(&1_u16.to_le_bytes());
        file.extend_from_slice(&1_u16.to_le_bytes());
        file.extend_from_slice(&directory_size.to_le_bytes());
        file.extend_from_slice(&0_u32.to_le_bytes());
        file.extend_from_slice(&0_u16.to_le_bytes());
        let error = super::check_zip_bomb(&file).unwrap_err();
        assert!(error.to_string().contains("decompresso"), "{error}");
    }

    /// Un archivio senza indice non fa scattare il controllo: decide il lettore
    /// di fogli, che restituisce comunque un errore leggibile.
    #[test]
    fn un_file_senza_indice_zip_non_viene_bocciato_dal_controllo() {
        assert!(super::check_zip_bomb(b"non un archivio zip").is_ok());
        assert!(super::check_zip_bomb(&[]).is_ok());
    }

    /// Prova sui tre rendiconti reali forniti dall'utente. Il percorso non
    /// vive nel repository e il test è quindi opt-in.
    ///
    /// I totali attesi non vengono dal motore: sono la somma delle colonne
    /// «IMPORTO» del foglio `contabilità`, calcolata a parte con
    /// `apps/cifra-desktop/scripts/controllo-rendiconti.py` (openpyxl, script
    /// indipendente). Se i due numeri divergono, l'import ha perso o spostato
    /// righe.
    #[test]
    #[ignore = "richiede CIFRA_RENDICONTI_DIR"]
    fn imports_external_workbooks_end_to_end() {
        let dir = std::env::var("CIFRA_RENDICONTI_DIR")
            .expect("imposta CIFRA_RENDICONTI_DIR con la cartella dei rendiconti");
        let mut api = super::super::Api::new(
            cifra_store::Store::in_memory(cifra_crypto::SecretKey::from_bytes([74_u8; 32]))
                .unwrap(),
            Currency::EUR,
        );
        let mut expected = 0;
        // (anno, entrate, uscite, netto) in centesimi, dal foglio di calcolo.
        let checks: [(i32, i64, i64, i64); 3] = [
            (2024, 1_501_272, 1_454_879, 46_393),
            (2025, 432_577, 401_552, 31_025),
            (2026, 423_297, 482_673, -59_376),
        ];
        for (file, (year, income, expenses, net)) in [
            "gestione denaro 2024.xlsx",
            "gestione denaro 2025.xlsx",
            "gestione denaro 2026.xlsx",
        ]
        .into_iter()
        .zip(checks)
        {
            let bytes = std::fs::read(format!("{dir}/{file}")).unwrap();
            let content = super::super::base64_encode(&bytes);
            let preview = api.preview_rendiconti_import(file, &content).unwrap();
            println!("{file}: {preview:?}");
            assert_eq!(preview.rejected_count, 0);
            expected += preview.new_count;
            let imported = api.commit_rendiconti_import(file, &content).unwrap();
            assert_eq!(imported.imported, preview.new_count);
            assert!(
                api.preview_rendiconti_import(file, &content)
                    .unwrap()
                    .new_count
                    == 0
            );
            let start = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
            let end = NaiveDate::from_ymd_opt(year, 12, 31).unwrap();
            let statement = api
                .report(Period::new(start, end).unwrap())
                .unwrap()
                .statement;
            // I giroconti che non trovano la seconda gamba restano movimenti
            // normali: qui si confronta il reddito esterno, come fa lo script.
            let external = |rows: &[super::super::CategoryDto]| -> i64 {
                rows.iter()
                    .filter(|row| !row.name.eq_ignore_ascii_case("giroconto"))
                    .map(|row| row.total.minor)
                    .sum()
            };
            assert_eq!(external(&statement.income), income, "entrate {year}");
            assert_eq!(external(&statement.expenses), expenses, "uscite {year}");
            assert_eq!(
                external(&statement.income) - external(&statement.expenses),
                net,
                "netto {year}"
            );
        }
        assert_eq!(expected, 1098);
        let batches = api.import_batches().unwrap();
        assert_eq!(batches.len(), 3);
        assert!(batches.iter().all(|batch| batch.format == "xlsx"));
    }
}
