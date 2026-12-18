//! Import di un archivio Microsoft Money `.mny` senza password.
//!
//! Il lettore vive in `cifra-import`; qui il contenuto viene tradotto nelle
//! entità normali di Cifra, così dopo l'import ogni movimento resta
//! modificabile con il CRUD esistente. L'archivio di origine non viene mai
//! scritto. Un file protetto da password viene rifiutato dal lettore.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use cifra_domain::{
    Account, AccountId, AccountKind, Category, CategoryId, CategoryKind, EntryId, EntrySource,
    ImportBatch, ImportRow, JournalEntry, Lot, PayeeId, Posting, PricePoint, Security, SecurityId,
    SecurityKind,
};
use cifra_import::mny::{
    read_book, MnyBook, MnyCategory, MnyError, MnyLot, MnySecurity, MnyTransaction,
};
use cifra_money::{Currency, Money, RoundingPolicy};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{base64_decode, bundle_for, Api, ApiError, ImportResultDto};

/// Anteprima dell'import `.mny`: conteggi reali e possibili problemi, senza
/// aver scritto nulla nell'archivio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MnyPreviewDto {
    pub file_name: String,
    pub account_count: usize,
    pub category_count: usize,
    pub payee_count: usize,
    pub security_count: usize,
    pub transaction_count: usize,
    pub investment_count: usize,
    pub transfer_count: usize,
    pub lot_count: usize,
    pub price_count: usize,
    pub new_accounts: usize,
    pub new_categories: usize,
    pub new_payees: usize,
    pub new_securities: usize,
    pub new_count: usize,
    pub duplicate_count: usize,
    pub rejected_count: usize,
    pub warnings: Vec<String>,
}

pub(crate) struct PreparedMny {
    batch_id: Uuid,
    new_accounts: Vec<Account>,
    new_categories: Vec<Category>,
    new_payees: Vec<(PayeeId, String)>,
    new_securities: Vec<Security>,
    entries: Vec<JournalEntry>,
    lots: Vec<Lot>,
    prices: Vec<PricePoint>,
    rows: Vec<ImportRow>,
    payee_count: usize,
    security_count: usize,
    duplicate_count: usize,
    rejected_count: usize,
    warnings: Vec<String>,
}

impl Api {
    /// Legge e traduce un `.mny`, senza scrivere nell'archivio.
    pub fn preview_mny_import(
        &self,
        file_name: &str,
        content_base64: &str,
    ) -> Result<MnyPreviewDto, ApiError> {
        let book = decode_book(content_base64)?;
        let prepared = self.prepare_mny(&book, file_name, Uuid::now_v7())?;
        Ok(MnyPreviewDto {
            file_name: file_name.to_string(),
            account_count: book.accounts.len(),
            category_count: book.categories.len(),
            payee_count: prepared.payee_count,
            security_count: prepared.security_count,
            transaction_count: book.transactions.len(),
            investment_count: book
                .transactions
                .iter()
                .filter(|txn| txn.security_id.is_some())
                .count(),
            transfer_count: book
                .transactions
                .iter()
                .filter(|txn| txn.transfer_to.is_some())
                .count()
                / 2,
            lot_count: prepared.lots.len(),
            price_count: prepared.prices.len(),
            new_accounts: prepared.new_accounts.len(),
            new_categories: prepared.new_categories.len(),
            new_payees: prepared.new_payees.len(),
            new_securities: prepared.new_securities.len(),
            new_count: prepared.entries.len(),
            duplicate_count: prepared.duplicate_count,
            rejected_count: prepared.rejected_count,
            warnings: prepared.warnings.clone(),
        })
    }

    /// Importa il `.mny` in un unico comando annullabile. Se una qualsiasi
    /// scrittura fallisce, lo snapshot riporta l'archivio esattamente a prima.
    pub fn commit_mny_import(
        &mut self,
        file_name: &str,
        content_base64: &str,
    ) -> Result<ImportResultDto, ApiError> {
        let book = decode_book(content_base64)?;
        let batch_id = Uuid::now_v7();
        let prepared = self.prepare_mny(&book, file_name, batch_id)?;
        let imported = prepared.entries.len();
        let duplicates = prepared.duplicate_count;
        let rejected = prepared.rejected_count;
        self.snapshot_command(|api| api.commit_mny_inner(prepared, file_name))?;
        Ok(ImportResultDto {
            batch_id: batch_id.to_string(),
            imported,
            duplicates,
            rejected,
            bundle: bundle_for(self, chrono::Utc::now().date_naive())?,
        })
    }

    fn commit_mny_inner(&mut self, prepared: PreparedMny, file_name: &str) -> Result<(), ApiError> {
        for account in &prepared.new_accounts {
            self.store.insert_account(account)?;
        }
        for category in &prepared.new_categories {
            self.store.insert_category(category)?;
        }
        for (id, name) in &prepared.new_payees {
            self.store.insert_payee(*id, name)?;
        }
        for security in &prepared.new_securities {
            self.store.insert_security(security)?;
        }
        let batch = ImportBatch {
            id: prepared.batch_id,
            source_name: file_name.to_string(),
            format: "mny".into(),
            imported_at: chrono::Utc::now().to_rfc3339(),
            row_count: prepared.rows.len() as u32,
            status: cifra_domain::BatchStatus::Draft,
        };
        self.store
            .commit_import_batch(&batch, &prepared.rows, &prepared.entries)?;
        for lot in &prepared.lots {
            self.store.insert_lot(lot)?;
        }
        for price in &prepared.prices {
            self.store.upsert_price(price)?;
        }
        Ok(())
    }

    fn prepare_mny(
        &self,
        book: &MnyBook,
        _file_name: &str,
        batch_id: Uuid,
    ) -> Result<PreparedMny, ApiError> {
        let existing_accounts = self.store.accounts()?;
        let existing_categories = self.store.categories()?;
        let existing_payees = self.store.payees()?;
        let existing_securities = self.store.securities()?;
        let known = self.store.known_fingerprints()?;

        let (new_categories, category_by_source) =
            plan_categories(book, &existing_categories, self.base)?;
        let mut builder = PlanBuilder {
            base: self.base,
            batch_id,
            existing_accounts,
            existing_categories,
            existing_payees,
            existing_securities,
            new_accounts: Vec::new(),
            new_categories,
            new_payees: Vec::new(),
            new_securities: Vec::new(),
            cash_by_source: HashMap::new(),
            holding_by_source: HashMap::new(),
            payee_by_source: HashMap::new(),
            payee_names: HashMap::new(),
            security_by_source: HashMap::new(),
            category_by_source,
            entries: Vec::new(),
            lots: Vec::new(),
            prices: Vec::new(),
            rows: Vec::new(),
            known: known.clone(),
            warnings: book.skipped.clone(),
            duplicate_count: 0,
            rejected_count: book.skipped.len(),
        };

        builder.map_accounts(book)?;
        builder.map_payees(book);
        builder.map_securities(book)?;
        builder.map_transactions(book, &known)?;
        builder.map_prices(book);
        builder.map_opening_balances(book)?;

        Ok(PreparedMny {
            batch_id,
            new_accounts: builder.new_accounts,
            new_categories: builder.new_categories,
            new_payees: builder.new_payees,
            new_securities: builder.new_securities,
            entries: builder.entries,
            lots: builder.lots,
            prices: builder.prices,
            rows: builder.rows,
            payee_count: builder.payee_by_source.len(),
            security_count: builder.security_by_source.len(),
            duplicate_count: builder.duplicate_count,
            rejected_count: builder.rejected_count,
            warnings: builder.warnings,
        })
    }
}

fn decode_book(content_base64: &str) -> Result<MnyBook, ApiError> {
    super::check_import_encoded(content_base64, "archivio .mny")?;
    let bytes = base64_decode(content_base64)?;
    if bytes.len() > super::MAX_IMPORT_FILE_BYTES {
        return Err(ApiError::Invalid(format!(
            "archivio .mny troppo grande: massimo {} MiB",
            super::MAX_IMPORT_FILE_BYTES / (1024 * 1024)
        )));
    }
    read_book(&bytes).map_err(map_mny_error)
}

fn map_mny_error(error: MnyError) -> ApiError {
    match error {
        MnyError::PasswordProtected => ApiError::Invalid(
            "L'archivio .mny è protetto da password. Cifra non può importarlo senza la password: esporta o usa un archivio non protetto."
                .into(),
        ),
        MnyError::NotMny => {
            ApiError::Invalid("Il file selezionato non è un archivio Microsoft Money.".into())
        }
        other => ApiError::Invalid(format!("Archivio .mny non leggibile: {other}")),
    }
}

struct PlanBuilder {
    base: Currency,
    batch_id: Uuid,
    existing_accounts: Vec<Account>,
    existing_categories: Vec<Category>,
    existing_payees: Vec<(PayeeId, String)>,
    existing_securities: Vec<Security>,
    new_accounts: Vec<Account>,
    new_categories: Vec<Category>,
    new_payees: Vec<(PayeeId, String)>,
    new_securities: Vec<Security>,
    cash_by_source: HashMap<i64, AccountId>,
    holding_by_source: HashMap<i64, AccountId>,
    payee_by_source: HashMap<i64, PayeeId>,
    payee_names: HashMap<i64, String>,
    security_by_source: HashMap<i64, SecurityId>,
    category_by_source: HashMap<i64, CategoryId>,
    entries: Vec<JournalEntry>,
    lots: Vec<Lot>,
    prices: Vec<PricePoint>,
    rows: Vec<ImportRow>,
    known: HashSet<String>,
    warnings: Vec<String>,
    duplicate_count: usize,
    rejected_count: usize,
}

impl PlanBuilder {
    fn map_accounts(&mut self, book: &MnyBook) -> Result<(), ApiError> {
        for source in &book.accounts {
            let currency = currency(&source.currency)?;
            let kind = if source.credit_card {
                AccountKind::Liability
            } else {
                AccountKind::Asset
            };
            let cash = self.ensure_account(
                kind,
                &source.name,
                currency,
                source.opened_on,
                source.closed_on,
            );
            self.cash_by_source.insert(source.source_id, cash);
            if source.investment {
                let holding = self.ensure_account(
                    AccountKind::SecurityHolding,
                    &format!("{} (titoli)", source.name),
                    currency,
                    source.opened_on,
                    source.closed_on,
                );
                self.holding_by_source.insert(source.source_id, holding);
            }
        }
        Ok(())
    }

    fn ensure_account(
        &mut self,
        kind: AccountKind,
        name: &str,
        currency: Currency,
        opened_on: NaiveDate,
        closed_on: Option<NaiveDate>,
    ) -> AccountId {
        let matches = |account: &Account| {
            account.kind == kind
                && account.name == name
                && account.currency == currency
                && account.closed_on == closed_on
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
        let mut account = Account::new(kind, name, currency, opened_on);
        account.closed_on = closed_on;
        let id = account.id;
        self.new_accounts.push(account);
        id
    }

    fn map_payees(&mut self, book: &MnyBook) {
        let used: HashSet<i64> = book
            .transactions
            .iter()
            .filter_map(|txn| txn.payee_id)
            .collect();
        for source in book.payees.iter().filter(|p| used.contains(&p.source_id)) {
            let name = source.name.trim();
            if name.is_empty() {
                continue;
            }
            let id = if let Some((id, _)) = self
                .existing_payees
                .iter()
                .find(|(_, existing)| existing.eq_ignore_ascii_case(name))
            {
                *id
            } else if let Some((id, _)) = self
                .new_payees
                .iter()
                .find(|(_, existing)| existing.eq_ignore_ascii_case(name))
            {
                *id
            } else {
                let id = PayeeId::new();
                self.new_payees.push((id, name.to_string()));
                id
            };
            self.payee_by_source.insert(source.source_id, id);
            self.payee_names.insert(source.source_id, name.to_string());
        }
    }

    fn map_securities(&mut self, book: &MnyBook) -> Result<(), ApiError> {
        let used: HashSet<i64> = book
            .transactions
            .iter()
            .filter_map(|txn| txn.security_id)
            .chain(book.lots.iter().map(|lot| lot.security_id))
            .collect();
        for source in book
            .securities
            .iter()
            .filter(|security| used.contains(&security.source_id))
        {
            let currency = currency(&source.currency)?;
            let ticker = source
                .ticker
                .as_deref()
                .map(str::trim)
                .filter(|ticker| !ticker.is_empty());
            let existing = self
                .existing_securities
                .iter()
                .find(|security| {
                    ticker.is_some_and(|ticker| {
                        security
                            .ticker
                            .as_deref()
                            .is_some_and(|value| value.eq_ignore_ascii_case(ticker))
                    }) || security.name.eq_ignore_ascii_case(&source.name)
                })
                .cloned();
            if let Some(security) = existing {
                self.security_by_source
                    .insert(source.source_id, security.id);
                continue;
            }
            if let Some(security) = self.new_securities.iter().find(|security| {
                ticker.is_some_and(|ticker| {
                    security
                        .ticker
                        .as_deref()
                        .is_some_and(|value| value.eq_ignore_ascii_case(ticker))
                }) || security.name.eq_ignore_ascii_case(&source.name)
            }) {
                self.security_by_source
                    .insert(source.source_id, security.id);
                continue;
            }
            let kind = security_kind(source);
            let mut security = Security::new(source.name.trim(), kind, currency);
            security.ticker = ticker.map(str::to_string);
            if security.name.is_empty() {
                security.name = ticker.unwrap_or("Strumento importato").to_string();
            }
            if kind == SecurityKind::Bond {
                security.asset_class = Some("Obbligazioni".into());
            }
            let id = security.id;
            self.new_securities.push(security);
            self.security_by_source.insert(source.source_id, id);
        }
        Ok(())
    }

    fn map_transactions(
        &mut self,
        book: &MnyBook,
        known: &HashSet<String>,
    ) -> Result<(), ApiError> {
        let by_id: HashMap<i64, &MnyTransaction> = book
            .transactions
            .iter()
            .map(|txn| (txn.source_id, txn))
            .collect();
        let lots_by_buy: HashMap<i64, &MnyLot> = book
            .lots
            .iter()
            .filter(|lot| lot.sell_transaction.is_none() && lot.closed_on.is_none())
            .filter_map(|lot| lot.buy_transaction.map(|buy| (buy, lot)))
            .collect();
        let buy_price: HashMap<i64, Decimal> = book
            .transactions
            .iter()
            .filter_map(|txn| {
                txn.investment
                    .as_ref()
                    .map(|investment| (txn.source_id, investment.unit_price))
            })
            .collect();
        let lot_by_sell: HashMap<i64, Vec<&MnyLot>> = {
            let mut map: HashMap<i64, Vec<&MnyLot>> = HashMap::new();
            for lot in &book.lots {
                if let Some(sell) = lot.sell_transaction {
                    map.entry(sell).or_default().push(lot);
                }
            }
            map
        };
        let transfer_sources: HashSet<i64> = book
            .transactions
            .iter()
            .filter_map(|txn| txn.transfer_to)
            .collect();
        let mut seen = HashSet::new();

        for txn in &book.transactions {
            let account = match self.cash_by_source.get(&txn.account_id) {
                Some(id) => *id,
                None => {
                    self.reject(format!(
                        "movimento {}: conto {} non riconosciuto",
                        txn.source_id, txn.account_id
                    ));
                    continue;
                }
            };
            let account_name = self
                .existing_accounts
                .iter()
                .chain(self.new_accounts.iter())
                .find(|row| row.id == account)
                .map(|row| row.name.clone())
                .unwrap_or_else(|| "Conto".into());
            let currency = self
                .existing_accounts
                .iter()
                .chain(self.new_accounts.iter())
                .find(|row| row.id == account)
                .map(|row| row.currency)
                .unwrap_or(self.base);
            let cash = decimal_money(txn.amount, currency)?;
            let payee = txn
                .payee_id
                .and_then(|id| self.payee_names.get(&id))
                .cloned()
                .unwrap_or_default();
            let description = if txn.memo.trim().is_empty() {
                if payee.is_empty() {
                    "Movimento Money".into()
                } else {
                    payee.clone()
                }
            } else {
                txn.memo.trim().to_string()
            };
            let fingerprint =
                cifra_import::fingerprint(&account_name, txn.date, cash, &description);
            let duplicate = known.contains(&fingerprint) || !seen.insert(fingerprint.clone());
            if duplicate {
                self.duplicate_count += 1;
            }
            self.rows.push(ImportRow {
                id: Uuid::now_v7(),
                batch_id: self.batch_id,
                booked_on: txn.date,
                amount: cash,
                description: description.clone(),
                payee,
                candidate_category_id: txn
                    .category_id
                    .and_then(|id| self.category_by_source.get(&id).copied()),
                fingerprint,
                duplicate,
            });
            if duplicate {
                continue;
            }

            if txn.transfer_to.is_none() && transfer_sources.contains(&txn.source_id) {
                // La gamba di origine di un trasferimento viene rappresentata
                // dalla gamba di destinazione, che punta a questa riga.
                continue;
            }
            if let Some(target_id) = txn.transfer_to {
                let target = match by_id.get(&target_id) {
                    Some(target) => target,
                    None => {
                        self.reject(format!(
                            "trasferimento {}: destinazione {} assente",
                            txn.source_id, target_id
                        ));
                        continue;
                    }
                };
                let target_account = match self.cash_by_source.get(&target.account_id) {
                    Some(id) => *id,
                    None => {
                        self.reject(format!(
                            "trasferimento {}: conto di destinazione assente",
                            txn.source_id
                        ));
                        continue;
                    }
                };
                if currency != self.account_currency(target_account) {
                    self.reject(format!(
                        "trasferimento {}: valute diverse non supportate",
                        txn.source_id
                    ));
                    continue;
                }
                let (from, to, amount) = if txn.amount.is_sign_negative() {
                    (account, target_account, cash)
                } else {
                    (
                        target_account,
                        account,
                        cash.checked_neg().map_err(|_| {
                            ApiError::Invalid("importo del trasferimento non valido".into())
                        })?,
                    )
                };
                let mut entry = JournalEntry::transfer(
                    txn.date,
                    from,
                    to,
                    amount,
                    format!("Trasferimento: {description}"),
                )
                .map_err(|error| ApiError::Invalid(error.to_string()))?;
                entry.source = EntrySource::Import;
                entry.import_batch_id = Some(self.batch_id);
                self.entries.push(entry);
                continue;
            }

            if txn.security_id.is_some() {
                match self.investment_entry(
                    txn,
                    account,
                    currency,
                    &lots_by_buy,
                    &buy_price,
                    &lot_by_sell,
                ) {
                    Ok(Some(entry)) => self.entries.push(entry),
                    Ok(None) => {}
                    Err(error) => self.reject(format!("movimento {}: {error}", txn.source_id)),
                }
                continue;
            }

            let category = self.category_for(txn, cash);
            let entry = self.cash_entry(txn, account, category, cash)?;
            self.entries.push(entry);
        }
        Ok(())
    }

    fn account_currency(&self, account: AccountId) -> Currency {
        self.existing_accounts
            .iter()
            .chain(self.new_accounts.iter())
            .find(|row| row.id == account)
            .map(|row| row.currency)
            .unwrap_or(self.base)
    }

    fn category_for(&mut self, txn: &MnyTransaction, amount: Money) -> CategoryId {
        if let Some(id) = txn
            .category_id
            .and_then(|source| self.category_by_source.get(&source).copied())
        {
            return id;
        }
        let kind = if amount.is_positive() {
            CategoryKind::Income
        } else {
            CategoryKind::Expense
        };
        self.fallback_category(kind)
    }

    fn fallback_category(&mut self, kind: CategoryKind) -> CategoryId {
        let name = if kind == CategoryKind::Income {
            "Altre entrate"
        } else {
            "Altre spese"
        };
        if let Some(category) = self
            .existing_categories
            .iter()
            .chain(self.new_categories.iter())
            .find(|category| category.name == name && category.kind == kind)
        {
            return category.id;
        }
        let category = Category::new(kind, name);
        let id = category.id;
        self.new_categories.push(category);
        id
    }

    fn cash_entry(
        &mut self,
        txn: &MnyTransaction,
        account: AccountId,
        category: CategoryId,
        amount: Money,
    ) -> Result<JournalEntry, ApiError> {
        let category_kind = self
            .existing_categories
            .iter()
            .chain(self.new_categories.iter())
            .find(|row| row.id == category)
            .map(|row| row.kind)
            .unwrap_or(CategoryKind::Expense);
        let counterpart_kind = if category_kind == CategoryKind::Income || amount.is_positive() {
            AccountKind::Income
        } else {
            AccountKind::Expense
        };
        let counterpart = self.ensure_system_account(counterpart_kind, amount.currency());
        let entry_id = EntryId::new();
        let payee = txn
            .payee_id
            .and_then(|id| self.payee_by_source.get(&id).copied());
        let memo = self
            .rows
            .last()
            .map(|row| row.description.clone())
            .unwrap_or_default();
        let entry = JournalEntry {
            id: entry_id,
            booked_on: txn.date,
            value_on: txn.date,
            payee_id: payee,
            memo,
            status: cifra_domain::EntryStatus::Cleared,
            source: EntrySource::Import,
            import_batch_id: Some(self.batch_id),
            postings: vec![
                Posting::new(entry_id, account, amount).with_category(category),
                Posting::new(
                    entry_id,
                    counterpart,
                    amount.checked_neg().map_err(|_| {
                        ApiError::Invalid("importo del movimento non valido".into())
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

    fn ensure_system_account(&mut self, kind: AccountKind, currency: Currency) -> AccountId {
        let base_name = if kind == AccountKind::Income {
            "Entrate"
        } else {
            "Spese"
        };
        let name = if currency == self.base {
            base_name.to_string()
        } else {
            format!("{base_name} {}", currency.code())
        };
        self.ensure_account(
            kind,
            &name,
            currency,
            NaiveDate::from_ymd_opt(2000, 1, 1).unwrap(),
            None,
        )
    }

    fn investment_entry(
        &mut self,
        txn: &MnyTransaction,
        cash_account: AccountId,
        cash_currency: Currency,
        lots_by_buy: &HashMap<i64, &MnyLot>,
        buy_price: &HashMap<i64, Decimal>,
        lot_by_sell: &HashMap<i64, Vec<&MnyLot>>,
    ) -> Result<Option<JournalEntry>, String> {
        let investment = txn.investment.as_ref().ok_or("dettaglio titolo assente")?;
        let security_source = txn.security_id.ok_or("titolo assente")?;
        let security = *self
            .security_by_source
            .get(&security_source)
            .ok_or("titolo non riconosciuto")?;
        let holding = *self
            .holding_by_source
            .get(&txn.account_id)
            .ok_or("conto titoli non riconosciuto")?;
        let security_currency = self
            .existing_securities
            .iter()
            .chain(self.new_securities.iter())
            .find(|row| row.id == security)
            .map(|row| row.currency)
            .ok_or("valuta del titolo assente")?;
        if security_currency != cash_currency {
            return Err(format!(
                "valuta del titolo {} diversa dal conto {}",
                security_currency.code(),
                cash_currency.code()
            ));
        }
        let cash = decimal_money(txn.amount, cash_currency).map_err(|error| error.to_string())?;
        let quantity = investment.quantity;
        let gross = decimal_money(quantity.abs() * investment.unit_price, security_currency)
            .map_err(|error| error.to_string())?;
        let entry_id = EntryId::new();
        let category = self.category_for(txn, cash);
        let payee = txn
            .payee_id
            .and_then(|id| self.payee_by_source.get(&id).copied());
        let memo = self
            .rows
            .last()
            .map(|row| row.description.clone())
            .unwrap_or_default();
        let mut postings = Vec::new();

        if quantity.is_sign_negative() {
            let cost = self.sell_cost_basis(txn, quantity.abs(), lot_by_sell, buy_price)?;
            let net_proceeds = cash;
            let fee = gross
                .checked_sub(net_proceeds)
                .map_err(|error| error.to_string())?;
            let gain = gross.checked_sub(cost).map_err(|error| error.to_string())?;
            postings.push(Posting::new(entry_id, cash_account, net_proceeds));
            postings.push(
                Posting::new(
                    entry_id,
                    holding,
                    cost.checked_neg().map_err(|error| error.to_string())?,
                )
                .with_security(quantity.abs(), investment.unit_price, None),
            );
            if !fee.is_zero() {
                let fee_account =
                    self.ensure_system_account(AccountKind::Expense, security_currency);
                postings.push(
                    Posting::new(entry_id, fee_account, fee)
                        .with_category(self.fallback_category(CategoryKind::Expense)),
                );
            }
            if !gain.is_zero() {
                let gain_account =
                    self.ensure_system_account(AccountKind::Income, security_currency);
                postings.push(
                    Posting::new(
                        entry_id,
                        gain_account,
                        gain.checked_neg().map_err(|error| error.to_string())?,
                    )
                    .with_category(category),
                );
            }
        } else {
            let cost = gross;
            let fee = cost
                .checked_add(cash)
                .map_err(|error| error.to_string())?
                .checked_neg()
                .map_err(|error| error.to_string())?;
            let lot = lots_by_buy.get(&txn.source_id).map(|source| {
                let mut lot = Lot::new(
                    security,
                    holding,
                    source.quantity,
                    investment.unit_price,
                    security_currency,
                    source.acquired_on,
                );
                lot.opened_entry_id = Some(entry_id);
                (lot.id, lot)
            });
            let mut lot_id = None;
            if let Some((id, lot)) = lot {
                lot_id = Some(id);
                self.lots.push(lot);
            }
            postings.push(Posting::new(entry_id, cash_account, cash));
            postings.push(Posting::new(entry_id, holding, cost).with_security(
                quantity.abs(),
                investment.unit_price,
                lot_id,
            ));
            if !fee.is_zero() {
                let fee_account =
                    self.ensure_system_account(AccountKind::Expense, security_currency);
                postings.push(
                    Posting::new(entry_id, fee_account, fee)
                        .with_category(self.fallback_category(CategoryKind::Expense)),
                );
            }
        }

        let entry = JournalEntry {
            id: entry_id,
            booked_on: txn.date,
            value_on: txn.date,
            payee_id: payee,
            memo,
            status: cifra_domain::EntryStatus::Cleared,
            source: EntrySource::Import,
            import_batch_id: Some(self.batch_id),
            postings,
        };
        entry.validate().map_err(|error| error.to_string())?;
        Ok(Some(entry))
    }

    fn sell_cost_basis(
        &self,
        txn: &MnyTransaction,
        quantity: Decimal,
        lot_by_sell: &HashMap<i64, Vec<&MnyLot>>,
        buy_price: &HashMap<i64, Decimal>,
    ) -> Result<Money, String> {
        let currency = txn
            .investment
            .as_ref()
            .map(|_| self.security_currency(txn.security_id))
            .unwrap_or(self.base);
        let lots = lot_by_sell.get(&txn.source_id);
        let mut remaining = quantity;
        let mut total = Decimal::ZERO;
        if let Some(lots) = lots {
            for lot in lots {
                if remaining <= Decimal::ZERO {
                    break;
                }
                let qty = lot.quantity.min(remaining);
                let price = lot
                    .buy_transaction
                    .and_then(|buy| buy_price.get(&buy).copied())
                    .or_else(|| {
                        txn.investment
                            .as_ref()
                            .map(|investment| investment.unit_price)
                    })
                    .unwrap_or(Decimal::ZERO);
                total += qty * price;
                remaining -= qty;
            }
        }
        if remaining > Decimal::ZERO {
            return Err("costo di acquisto del lotto venduto non disponibile".into());
        }
        decimal_money(total, currency).map_err(|error| error.to_string())
    }

    fn security_currency(&self, source: Option<i64>) -> Currency {
        source
            .and_then(|id| self.security_by_source.get(&id).copied())
            .and_then(|id| {
                self.existing_securities
                    .iter()
                    .chain(self.new_securities.iter())
                    .find(|row| row.id == id)
                    .map(|row| row.currency)
            })
            .unwrap_or(self.base)
    }

    fn map_prices(&mut self, book: &MnyBook) {
        let mut seen = HashSet::new();
        for price in &book.prices {
            let Some(security) = self.security_by_source.get(&price.security_id).copied() else {
                continue;
            };
            if !seen.insert((security, price.on)) {
                continue;
            }
            let currency = self.security_currency(Some(price.security_id));
            self.prices.push(PricePoint {
                security_id: security,
                on: price.on,
                value: price.value,
                currency,
                source: "Import".into(),
                fetched_at: None,
            });
        }
    }

    fn map_opening_balances(&mut self, book: &MnyBook) -> Result<(), ApiError> {
        for source in &book.accounts {
            if source.opening_balance.is_zero() {
                continue;
            }
            let Some(account) = self.cash_by_source.get(&source.source_id).copied() else {
                continue;
            };
            let currency = currency(&source.currency)?;
            let amount = decimal_money(source.opening_balance, currency)?;
            let account_name = self
                .existing_accounts
                .iter()
                .chain(self.new_accounts.iter())
                .find(|row| row.id == account)
                .map(|row| row.name.clone())
                .unwrap_or_else(|| "Conto".into());
            let fingerprint = cifra_import::fingerprint(
                &account_name,
                source.opened_on,
                amount,
                "Saldo iniziale",
            );
            let duplicate = self.known.contains(&fingerprint);
            if duplicate {
                self.duplicate_count += 1;
            } else {
                self.known.insert(fingerprint.clone());
            }
            self.rows.push(ImportRow {
                id: Uuid::now_v7(),
                batch_id: self.batch_id,
                booked_on: source.opened_on,
                amount,
                description: "Saldo iniziale".into(),
                payee: String::new(),
                candidate_category_id: None,
                fingerprint,
                duplicate,
            });
            if duplicate {
                continue;
            }
            let equity = self.ensure_account(
                AccountKind::Equity,
                "Saldo iniziale",
                currency,
                source.opened_on,
                None,
            );
            let mut entry =
                JournalEntry::transfer(source.opened_on, account, equity, amount, "Saldo iniziale")
                    .map_err(|error| ApiError::Invalid(error.to_string()))?;
            entry.source = EntrySource::Import;
            entry.import_batch_id = Some(self.batch_id);
            self.entries.push(entry);
        }
        Ok(())
    }

    fn reject(&mut self, warning: String) {
        self.rejected_count += 1;
        if self.warnings.len() < 50 {
            self.warnings.push(warning);
        }
    }
}

fn plan_categories(
    book: &MnyBook,
    existing: &[Category],
    _base: Currency,
) -> Result<(Vec<Category>, HashMap<i64, CategoryId>), ApiError> {
    let by_id: HashMap<i64, &MnyCategory> = book
        .categories
        .iter()
        .map(|cat| (cat.source_id, cat))
        .collect();
    let mut created = Vec::new();
    let mut mapped = HashMap::new();
    let mut visiting = HashSet::new();
    for category in &book.categories {
        plan_category(
            category.source_id,
            &by_id,
            existing,
            &mut created,
            &mut mapped,
            &mut visiting,
        );
    }
    Ok((created, mapped))
}

fn plan_category(
    source_id: i64,
    by_id: &HashMap<i64, &MnyCategory>,
    existing: &[Category],
    created: &mut Vec<Category>,
    mapped: &mut HashMap<i64, CategoryId>,
    visiting: &mut HashSet<i64>,
) -> Option<CategoryId> {
    if let Some(id) = mapped.get(&source_id) {
        return Some(*id);
    }
    let source = by_id.get(&source_id)?;
    if !visiting.insert(source_id) {
        return None;
    }
    let parent = source
        .parent_id
        .and_then(|parent| plan_category(parent, by_id, existing, created, mapped, visiting));
    let kind = if source.income {
        CategoryKind::Income
    } else {
        CategoryKind::Expense
    };
    let name = if source.name.trim().is_empty() {
        "Senza nome".to_string()
    } else {
        source.name.trim().to_string()
    };
    let id = if let Some(category) = existing
        .iter()
        .chain(created.iter())
        .find(|category| {
            category.name.eq_ignore_ascii_case(&name)
                && category.kind == kind
                && category.parent_id == parent
        })
        .cloned()
    {
        category.id
    } else {
        let mut category = Category::new(kind, name);
        category.parent_id = parent;
        let id = category.id;
        created.push(category);
        id
    };
    mapped.insert(source_id, id);
    visiting.remove(&source_id);
    Some(id)
}

fn currency(code: &str) -> Result<Currency, ApiError> {
    Currency::from_code(code.trim())
        .map_err(|error| ApiError::Invalid(format!("valuta .mny non valida: {error}")))
}

fn decimal_money(value: Decimal, currency: Currency) -> Result<Money, ApiError> {
    Money::from_major(value, currency, RoundingPolicy::HalfEven)
        .map_err(|error| ApiError::Invalid(format!("importo .mny non valido: {error}")))
}

fn security_kind(source: &MnySecurity) -> SecurityKind {
    let name = source.name.to_lowercase();
    if name.contains("etf") || name.contains("ucits") {
        SecurityKind::Etf
    } else if name.contains("btp")
        || name.contains("bond")
        || name.contains("obbligaz")
        || name.contains("bond")
    {
        SecurityKind::Bond
    } else if name.contains("fondo") || name.contains("fund") {
        SecurityKind::Fund
    } else if source.kind == 0 || source.kind == 3 {
        SecurityKind::Stock
    } else {
        SecurityKind::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_kind_recognizes_common_names() {
        let etf = MnySecurity {
            source_id: 1,
            name: "Vanguard FTSE All-World ETF".into(),
            ticker: Some("VWCE.DE".into()),
            kind: 3,
            currency: "EUR".into(),
        };
        assert_eq!(security_kind(&etf), SecurityKind::Etf);
        let bond = MnySecurity {
            source_id: 2,
            name: "BTP 2037".into(),
            ticker: Some("BTP10.MI".into()),
            kind: 0,
            currency: "EUR".into(),
        };
        assert_eq!(security_kind(&bond), SecurityKind::Bond);
    }

    /// Prova end-to-end sul file reale fornito dall'utente. Non fa parte della
    /// CI: il file non vive nel repository.
    #[test]
    #[ignore = "richiede CIFRA_MNY_FIXTURE"]
    fn imports_an_external_archive_end_to_end() {
        let path = std::env::var("CIFRA_MNY_FIXTURE")
            .expect("imposta CIFRA_MNY_FIXTURE con il percorso di un archivio .mny");
        let bytes = std::fs::read(path).unwrap();
        let content = super::super::base64_encode(&bytes);
        let mut api = super::super::Api::new(
            cifra_store::Store::in_memory(cifra_crypto::SecretKey::from_bytes([73_u8; 32]))
                .unwrap(),
            Currency::EUR,
        );
        let preview = api
            .preview_mny_import("Money prova 3 anni.mny", &content)
            .unwrap();
        assert_eq!(preview.account_count, 5);
        assert_eq!(preview.transaction_count, 1127);
        assert_eq!(preview.investment_count, 76);
        assert_eq!(preview.security_count, 8);
        assert_eq!(preview.lot_count, 68);
        assert!(preview.price_count > 5000);
        assert_eq!(preview.new_count, 989);
        let first = api
            .commit_mny_import("Money prova 3 anni.mny", &content)
            .unwrap();
        assert_eq!(first.imported, 989);
        assert_eq!(first.rejected, 0);
        let accounts = api
            .accounts(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap())
            .unwrap();
        assert!(accounts
            .iter()
            .any(|account| account.name == "Investimenti (titoli)"));
        let batches = api.import_batches().unwrap();
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].format, "mny");
        assert!(batches[0].row_count > 1000);
        assert_eq!(api.store().lots(None).unwrap().len(), 68);

        let again = api
            .commit_mny_import("Money prova 3 anni.mny", &content)
            .unwrap();
        assert_eq!(again.imported, 0);
        assert!(again.duplicates >= 1127);
        api.undo_import(&first.batch_id).unwrap();
        assert_eq!(api.store().lots(None).unwrap().len(), 0);
    }
}
