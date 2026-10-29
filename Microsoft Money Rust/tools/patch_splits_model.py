# -*- coding: utf-8 -*-
import io

# ------------------------------------------------------------------ model.rs
p = 'src/model.rs'
s = io.open(p, encoding='utf-8', newline='').read()
anchor = '''/// Titolo quotato (azione, obbligazione, fondo).'''
addition = '''/// Riga di un'operazione frazionata: una quota dell'importo con la sua
/// categoria, come le righe di "Fraziona" di Microsoft Money.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SplitLine {
    pub id: i64,
    pub transaction_id: i64,
    pub category_id: Option<i64>,
    pub amount: Money,
    pub memo: String,
}

impl SplitLine {
    pub fn new(category_id: Option<i64>, amount: Money) -> Self {
        SplitLine {
            id: 0,
            transaction_id: 0,
            category_id,
            amount,
            memo: String::new(),
        }
    }
}

/// Titolo quotato (azione, obbligazione, fondo).'''
assert s.count(anchor) == 1
s = s.replace(anchor, addition, 1)
s = s.replace('''    pub transfer_name: String,
    pub running_balance: Money,
}''', '''    pub transfer_name: String,
    pub running_balance: Money,
    /// Righe di frazionamento; vuoto se l'operazione usa una sola categoria.
    pub splits: Vec<SplitLine>,
}''', 1)
io.open(p, 'w', encoding='utf-8', newline='').write(s)

# ---------------------------------------------------------------- storage.rs
p = 'src/storage.rs'
s = io.open(p, encoding='utf-8', newline='').read()

schema_anchor = '''            CREATE INDEX IF NOT EXISTS idx_tx_account_date ON transactions(account_id, date);'''
schema_add = '''            CREATE INDEX IF NOT EXISTS idx_tx_account_date ON transactions(account_id, date);
            CREATE TABLE IF NOT EXISTS tx_splits(
                id INTEGER PRIMARY KEY,
                transaction_id INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                amount INTEGER NOT NULL,
                memo TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_tx_splits ON tx_splits(transaction_id);'''
assert s.count(schema_anchor) == 1
s = s.replace(schema_anchor, schema_add, 1)

# metodi CRUD dopo row_to_tx
methods_anchor = '''    pub fn save_transaction(&self, t: &mut Transaction) -> Result<i64> {'''
methods = '''    /// Righe di frazionamento di un'operazione.
    pub fn splits_for(&self, transaction_id: i64) -> Result<Vec<SplitLine>> {
        let mut st = self.conn.prepare(
            "SELECT id,transaction_id,category_id,amount,memo FROM tx_splits
             WHERE transaction_id=?1 ORDER BY id",
        )?;
        let rows = st.query_map(params![transaction_id], |r| {
            Ok(SplitLine {
                id: r.get(0)?,
                transaction_id: r.get(1)?,
                category_id: r.get(2)?,
                amount: Money::from_cents(r.get(3)?),
                memo: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Tutti i frazionamenti, raggruppati per operazione.
    pub fn all_splits(&self) -> Result<HashMap<i64, Vec<SplitLine>>> {
        let mut st = self.conn.prepare(
            "SELECT id,transaction_id,category_id,amount,memo FROM tx_splits ORDER BY id",
        )?;
        let rows = st.query_map([], |r| {
            Ok(SplitLine {
                id: r.get(0)?,
                transaction_id: r.get(1)?,
                category_id: r.get(2)?,
                amount: Money::from_cents(r.get(3)?),
                memo: r.get(4)?,
            })
        })?;
        let mut out: HashMap<i64, Vec<SplitLine>> = HashMap::new();
        for row in rows {
            let line = row?;
            out.entry(line.transaction_id).or_default().push(line);
        }
        Ok(out)
    }

    /// Sostituisce le righe di frazionamento di un'operazione.
    pub fn set_splits(&self, transaction_id: i64, lines: &[SplitLine]) -> Result<()> {
        self.conn.execute(
            "DELETE FROM tx_splits WHERE transaction_id=?1",
            params![transaction_id],
        )?;
        for line in lines {
            self.conn.execute(
                "INSERT INTO tx_splits(transaction_id,category_id,amount,memo)
                 VALUES(?1,?2,?3,?4)",
                params![
                    transaction_id,
                    line.category_id,
                    line.amount.cents(),
                    line.memo
                ],
            )?;
        }
        Ok(())
    }

    pub fn save_transaction(&self, t: &mut Transaction) -> Result<i64> {'''
assert s.count(methods_anchor) == 1
s = s.replace(methods_anchor, methods, 1)

# popolamento viste
old = '''        let mut views: Vec<TransactionView> = Vec::with_capacity(txs.len());
        for tx in txs {
            let account_name = account_names.get(&tx.account_id).cloned().unwrap_or_default();
            let category_name = tx
                .category_id
                .and_then(|id| cat.get(&id))
                .map(|c| c.name.clone())
                .unwrap_or_default();'''
new = '''        let mut views: Vec<TransactionView> = Vec::with_capacity(txs.len());
        let split_map = self.all_splits()?;
        for tx in txs {
            let account_name = account_names.get(&tx.account_id).cloned().unwrap_or_default();
            let splits = split_map.get(&tx.id).cloned().unwrap_or_default();
            let category_name = if splits.is_empty() {
                tx.category_id
                    .and_then(|id| cat.get(&id))
                    .map(|c| c.name.clone())
                    .unwrap_or_default()
            } else if splits.len() == 1 {
                splits[0]
                    .category_id
                    .and_then(|id| cat.get(&id))
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "Frazionata".into())
            } else {
                format!("Frazionata ({} voci)", splits.len())
            };'''
assert s.count(old) == 1
s = s.replace(old, new, 1)

old = '''            views.push(TransactionView {
                tx,
                account_name,
                category_name,
                transfer_name,
                running_balance,
            });'''
new = '''            views.push(TransactionView {
                tx,
                account_name,
                category_name,
                transfer_name,
                running_balance,
                splits,
            });'''
assert s.count(old) == 1
s = s.replace(old, new, 1)

# totali per categoria: transazioni normali + righe frazionate
old = '''        let mut st = self.conn.prepare(
            "SELECT category_id, COALESCE(SUM(amount),0), COUNT(*) FROM transactions
             WHERE date>=?1 AND date<=?2 AND category_id IS NOT NULL GROUP BY category_id",
        )?;'''
new = '''        let mut st = self.conn.prepare(
            "SELECT category_id, COALESCE(SUM(amount),0), COUNT(*) FROM (
                 SELECT t.category_id AS category_id, t.amount AS amount
                 FROM transactions t
                 WHERE t.date>=?1 AND t.date<=?2 AND t.category_id IS NOT NULL
                   AND NOT EXISTS(SELECT 1 FROM tx_splits s WHERE s.transaction_id=t.id)
                 UNION ALL
                 SELECT s.category_id AS category_id, s.amount AS amount
                 FROM tx_splits s JOIN transactions t ON t.id=s.transaction_id
                 WHERE t.date>=?1 AND t.date<=?2 AND s.category_id IS NOT NULL
             ) GROUP BY category_id",
        )?;'''
assert s.count(old) == 1
s = s.replace(old, new, 1)

# test
test_anchor = '''    #[test]
    fn budget_e_totali() {'''
test = '''    #[test]
    fn frazionamento_conta_le_categorie() {
        let db = Db::memory(true).unwrap();
        let acc = db.accounts().unwrap().into_iter().next().unwrap();
        let cats = db.categories().unwrap();
        let spesa = cats.iter().find(|c| c.name == "SPESA").unwrap();
        let viaggi = cats.iter().find(|c| c.name == "Viaggi").unwrap();
        let mut tx = Transaction::new(
            acc.id,
            NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(),
            Money::from_units(-300),
        );
        tx.payee = "Vacanza".into();
        let id = db.save_transaction(&mut tx).unwrap();
        db.set_splits(
            id,
            &[
                SplitLine::new(Some(viaggi.id), Money::from_units(-200)),
                SplitLine::new(Some(spesa.id), Money::from_units(-100)),
            ],
        )
        .unwrap();
        let lines = db.splits_for(id).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines.iter().map(|l| l.amount).sum::<Money>(), Money::from_units(-300));

        let from = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
        let totals = db.category_totals(from, to).unwrap();
        let viaggi_tot = totals.iter().find(|t| t.category_id == viaggi.id).unwrap();
        assert_eq!(viaggi_tot.actual, Money::from_units(-200));
        assert_eq!(viaggi_tot.count, 1);

        let view = db
            .transactions(&TxFilter { account_id: Some(acc.id), ..Default::default() })
            .unwrap();
        let row = view.iter().find(|v| v.tx.id == id).unwrap();
        assert_eq!(row.splits.len(), 2);
        assert!(row.category_name.starts_with("Frazionata"));

        db.delete_transaction(id).unwrap();
        assert!(db.splits_for(id).unwrap().is_empty());
    }

    #[test]
    fn budget_e_totali() {'''
assert s.count(test_anchor) == 1
s = s.replace(test_anchor, test, 1)
io.open(p, 'w', encoding='utf-8', newline='').write(s)
print('modello e storage frazionamenti pronti')
