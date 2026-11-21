-- Schema del motore: si applica al database ricostruito dal seed JSON.

CREATE TABLE accounts(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'bank',
                currency TEXT NOT NULL DEFAULT 'ITL',
                opening_balance INTEGER NOT NULL DEFAULT 0,
                opening_balance_x4 INTEGER,
                number TEXT NOT NULL DEFAULT '',
                institution TEXT NOT NULL DEFAULT '',
                note TEXT NOT NULL DEFAULT '',
                closed INTEGER NOT NULL DEFAULT 0,
                taxable INTEGER NOT NULL DEFAULT 0,
                purchased_on TEXT,
                linked_account_id INTEGER,
                retirement INTEGER NOT NULL DEFAULT 0,
                phonetic TEXT NOT NULL DEFAULT ''
            );
CREATE TABLE archive(
                id INTEGER PRIMARY KEY,
                created TEXT NOT NULL,
                label TEXT NOT NULL DEFAULT '',
                payload TEXT NOT NULL
            );
CREATE TABLE budget_months(
                category_id INTEGER NOT NULL,
                year INTEGER NOT NULL,
                month INTEGER NOT NULL,
                amount_x4 INTEGER NOT NULL,
                PRIMARY KEY(category_id, year, month)
            );
CREATE TABLE budget_years(
                category_id INTEGER NOT NULL,
                year INTEGER NOT NULL,
                monthly_x4 INTEGER,
                occasional_x4 INTEGER,
                PRIMARY KEY(category_id, year)
            );
CREATE TABLE budgets(
                category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
                month TEXT NOT NULL,
                amount INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(category_id, month)
            );
CREATE TABLE categories(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'spesa',
                parent_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                vat_rate REAL NOT NULL DEFAULT 0,
                l_type INTEGER,
                hct INTEGER,
                n_level INTEGER,
                f_tax INTEGER NOT NULL DEFAULT 0
            );
CREATE TABLE currencies(
                id INTEGER PRIMARY KEY,
                iso_code TEXT NOT NULL DEFAULT '',
                name TEXT NOT NULL DEFAULT '',
                symbol TEXT NOT NULL DEFAULT '',
                lcid INTEGER
            );
CREATE TABLE exchange_rates(
                from_currency INTEGER NOT NULL,
                to_currency INTEGER NOT NULL,
                date TEXT NOT NULL,
                rate REAL NOT NULL,
                reversed INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(from_currency, to_currency, date)
            );
CREATE TABLE holdings(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                security_id INTEGER NOT NULL REFERENCES securities(id) ON DELETE CASCADE,
                shares REAL NOT NULL DEFAULT 0,
                cost_basis INTEGER NOT NULL DEFAULT 0,
                date TEXT NOT NULL
            );
CREATE TABLE investment_tx(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                security_id INTEGER NOT NULL REFERENCES securities(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'buy',
                shares REAL NOT NULL DEFAULT 0,
                price INTEGER NOT NULL DEFAULT 0,
                fee INTEGER NOT NULL DEFAULT 0,
                amount INTEGER NOT NULL DEFAULT 0,
                price_x4 INTEGER,
                shares_source REAL,
                memo TEXT NOT NULL DEFAULT '',
                tx_id INTEGER
            );
CREATE TABLE invoice_lines(
                id INTEGER PRIMARY KEY,
                invoice_id INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
                description TEXT NOT NULL DEFAULT '',
                quantity REAL NOT NULL DEFAULT 1,
                unit_price INTEGER NOT NULL DEFAULT 0,
                vat_rate REAL NOT NULL DEFAULT 22,
                unit_price_x4 INTEGER,
                line_balance_x4 INTEGER,
                item_code TEXT NOT NULL DEFAULT '',
                unit TEXT NOT NULL DEFAULT ''
            );
CREATE TABLE invoice_payments(
                id INTEGER PRIMARY KEY,
                invoice_id INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                amount_x4 INTEGER,
                account TEXT NOT NULL DEFAULT '',
                category TEXT NOT NULL DEFAULT '',
                subcategory TEXT NOT NULL DEFAULT '',
                tx_id INTEGER,
                hidden INTEGER NOT NULL DEFAULT 0
            );
CREATE TABLE invoices(
                id INTEGER PRIMARY KEY,
                kind TEXT NOT NULL DEFAULT 'sale',
                party_id INTEGER REFERENCES parties(id) ON DELETE SET NULL,
                number TEXT NOT NULL DEFAULT '',
                date TEXT NOT NULL,
                due_date TEXT NOT NULL,
                paid INTEGER NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT '',
                hidden INTEGER NOT NULL DEFAULT 0,
                total_x4 INTEGER,
                paid_x4 INTEGER
            );
CREATE TABLE loan_plan(
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                position INTEGER NOT NULL,
                date TEXT NOT NULL,
                payment INTEGER NOT NULL,
                expenses INTEGER NOT NULL DEFAULT 0,
                interest INTEGER NOT NULL,
                principal INTEGER NOT NULL,
                balance INTEGER NOT NULL,
                PRIMARY KEY(account_id, position)
            );
CREATE TABLE loan_terms(
                account_id INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
                principal INTEGER NOT NULL,
                annual_rate REAL NOT NULL,
                months INTEGER NOT NULL,
                method TEXT NOT NULL,
                start_date TEXT NOT NULL,
                extra_payment INTEGER NOT NULL DEFAULT 0,
                other_expenses INTEGER NOT NULL DEFAULT 0,
                paid INTEGER NOT NULL DEFAULT 0,
                rate_user REAL,
                payment INTEGER,
                balloon INTEGER,
                interest_category INTEGER,
                principal_category INTEGER,
                service_category INTEGER
            );
CREATE TABLE lots(
                id INTEGER PRIMARY KEY,
                buy_tx INTEGER,
                sell_tx INTEGER,
                quantity REAL NOT NULL DEFAULT 0,
                account_id INTEGER,
                security_id INTEGER,
                buy_date TEXT,
                sell_date TEXT,
                open_tx INTEGER,
                close_tx INTEGER,
                open_date TEXT,
                close_date TEXT,
                lot_type INTEGER NOT NULL DEFAULT 0,
                cost_x4 INTEGER,
                fee_x4 INTEGER
            );
CREATE TABLE ofx_import(
                account_id INTEGER NOT NULL,
                fitid TEXT NOT NULL,
                tx_id INTEGER,
                imported TEXT NOT NULL DEFAULT '',
                PRIMARY KEY(account_id, fitid)
            );
CREATE TABLE parties(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                vat_number TEXT NOT NULL DEFAULT '',
                tax_code TEXT NOT NULL DEFAULT '',
                address TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                supplier INTEGER NOT NULL DEFAULT 0,
                code TEXT NOT NULL DEFAULT '',
                hidden INTEGER NOT NULL DEFAULT 0
            );
CREATE TABLE payees(
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                data TEXT NOT NULL DEFAULT ''
            );
CREATE TABLE positions(
                id INTEGER PRIMARY KEY,
                security_id INTEGER NOT NULL,
                account_id INTEGER,
                quantity REAL NOT NULL DEFAULT 0,
                mco_id INTEGER,
                serial_date TEXT,
                updated INTEGER NOT NULL DEFAULT 0
            );
CREATE TABLE scheduled(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                due_date TEXT NOT NULL,
                amount INTEGER NOT NULL DEFAULT 0,
                amount_x4 INTEGER,
                payee TEXT NOT NULL DEFAULT '',
                category_id INTEGER,
                recurrence TEXT NOT NULL DEFAULT '',
                memo TEXT NOT NULL DEFAULT '',
                anchor_day INTEGER NOT NULL DEFAULT 0
            , every INTEGER NOT NULL DEFAULT 1, remaining INTEGER, auto INTEGER NOT NULL DEFAULT 0, notice INTEGER NOT NULL DEFAULT 7);
CREATE TABLE scheduled_occurrences(
                id INTEGER PRIMARY KEY,
                scheduled_id INTEGER REFERENCES scheduled(id) ON DELETE CASCADE,
                account_id INTEGER REFERENCES accounts(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                amount_x4 INTEGER,
                payee TEXT NOT NULL DEFAULT '',
                category_id INTEGER,
                registered INTEGER NOT NULL DEFAULT 0,
                memo TEXT NOT NULL DEFAULT ''
            );
CREATE TABLE scheduled_splits(
                id INTEGER PRIMARY KEY,
                scheduled_id INTEGER NOT NULL REFERENCES scheduled(id) ON DELETE CASCADE,
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                amount INTEGER NOT NULL DEFAULT 0,
                memo TEXT NOT NULL DEFAULT ''
            );
CREATE TABLE securities(
                id INTEGER PRIMARY KEY,
                symbol TEXT NOT NULL DEFAULT '',
                name TEXT NOT NULL DEFAULT '',
                kind TEXT NOT NULL DEFAULT 'titolo',
                price INTEGER NOT NULL DEFAULT 0,
                prev_close INTEGER NOT NULL DEFAULT 0,
                prev_year_close INTEGER NOT NULL DEFAULT 0
            );
CREATE TABLE security_details(
                security_id INTEGER PRIMARY KEY REFERENCES securities(id) ON DELETE CASCADE,
                data TEXT NOT NULL DEFAULT ''
            );
CREATE TABLE security_prices(
                id INTEGER PRIMARY KEY,
                security_id INTEGER NOT NULL REFERENCES securities(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                price_x4 INTEGER,
                price_milli INTEGER,
                price_raw REAL
            );
CREATE TABLE settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE transactions(
                id INTEGER PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                amount INTEGER NOT NULL,
                payee TEXT NOT NULL DEFAULT '',
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                memo TEXT NOT NULL DEFAULT '',
                number TEXT NOT NULL DEFAULT '',
                cleared INTEGER NOT NULL DEFAULT 0,
                transfer_account_id INTEGER,
                security_id INTEGER,
                shares REAL NOT NULL DEFAULT 0,
                vat INTEGER,
                vat_user INTEGER,
                dt_sent TEXT,
                dt_cleared TEXT,
                dt_post TEXT,
                payee_id INTEGER REFERENCES payees(id) ON DELETE SET NULL,
                amount_x4 INTEGER,
                vat_x4 INTEGER,
                vat_user_x4 INTEGER
            );
CREATE TABLE tx_split_orphans(
                id INTEGER PRIMARY KEY,
                transaction_id INTEGER NOT NULL,
                category_id INTEGER,
                amount INTEGER NOT NULL DEFAULT 0,
                amount_x4 INTEGER,
                memo TEXT NOT NULL DEFAULT ''
            );
CREATE TABLE tx_splits(
                id INTEGER PRIMARY KEY,
                transaction_id INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
                amount INTEGER NOT NULL,
                amount_x4 INTEGER,
                memo TEXT NOT NULL DEFAULT ''
            );
CREATE TABLE unmapped_rows(
                id INTEGER PRIMARY KEY,
                table_name TEXT NOT NULL,
                reason TEXT NOT NULL,
                data TEXT NOT NULL
            );
CREATE INDEX idx_exchange_rates_date
                ON exchange_rates(date);
CREATE INDEX idx_invest_account ON investment_tx(account_id, security_id, date);
CREATE INDEX idx_invoice_payments ON invoice_payments(invoice_id, date);
CREATE INDEX idx_lots_security ON lots(security_id, buy_date);
CREATE INDEX idx_positions_security ON positions(security_id, account_id);
CREATE INDEX idx_scheduled_occurrences
                ON scheduled_occurrences(scheduled_id, date);
CREATE INDEX idx_scheduled_splits ON scheduled_splits(scheduled_id);
CREATE INDEX idx_security_prices ON security_prices(security_id, date);
CREATE INDEX idx_tx_account_date ON transactions(account_id, date);
CREATE INDEX idx_tx_category ON transactions(category_id);
CREATE INDEX idx_tx_split_orphans
                ON tx_split_orphans(transaction_id);
CREATE INDEX idx_tx_splits ON tx_splits(transaction_id);
