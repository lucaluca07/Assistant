use rusqlite::Connection;

use crate::trading::error::TradingError;

pub fn migrate(conn: &mut Connection) -> Result<(), TradingError> {
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS accounts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            cash_fen INTEGER NOT NULL CHECK (cash_fen >= 0),
            active INTEGER NOT NULL DEFAULT 0 CHECK (active IN (0, 1))
        );
        CREATE TABLE IF NOT EXISTS risk_profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            risk_per_trade_bps INTEGER NOT NULL,
            individual_position_bps INTEGER NOT NULL,
            total_position_bps INTEGER NOT NULL,
            atr_period INTEGER NOT NULL,
            stop_multiple TEXT NOT NULL,
            target_multiple TEXT NOT NULL,
            active INTEGER NOT NULL DEFAULT 0 CHECK (active IN (0, 1))
        );
        CREATE TABLE IF NOT EXISTS instruments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            exchange TEXT NOT NULL,
            code TEXT NOT NULL,
            name TEXT,
            UNIQUE(exchange, code)
        );
        CREATE TABLE IF NOT EXISTS trades (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            account_id INTEGER NOT NULL,
            instrument_id INTEGER NOT NULL,
            kind TEXT NOT NULL,
            trade_date TEXT NOT NULL,
            quantity INTEGER NOT NULL CHECK (quantity > 0),
            price TEXT NOT NULL,
            fee_fen INTEGER NOT NULL DEFAULT 0,
            note TEXT,
            FOREIGN KEY(account_id) REFERENCES accounts(id) ON DELETE RESTRICT,
            FOREIGN KEY(instrument_id) REFERENCES instruments(id) ON DELETE RESTRICT
        );
        CREATE TABLE IF NOT EXISTS sell_allocations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            sell_trade_id INTEGER NOT NULL,
            buy_trade_id INTEGER NOT NULL,
            quantity INTEGER NOT NULL CHECK (quantity > 0),
            FOREIGN KEY(sell_trade_id) REFERENCES trades(id) ON DELETE RESTRICT,
            FOREIGN KEY(buy_trade_id) REFERENCES trades(id) ON DELETE RESTRICT
        );
        CREATE TABLE IF NOT EXISTS market_bars (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            exchange TEXT NOT NULL,
            code TEXT NOT NULL,
            bar_date TEXT NOT NULL,
            open TEXT NOT NULL,
            high TEXT NOT NULL,
            low TEXT NOT NULL,
            close TEXT NOT NULL,
            volume INTEGER,
            source TEXT NOT NULL,
            UNIQUE(exchange, code, bar_date)
        );
        CREATE TABLE IF NOT EXISTS market_quotes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            exchange TEXT NOT NULL,
            code TEXT NOT NULL,
            quote_at TEXT NOT NULL,
            price TEXT NOT NULL,
            source TEXT NOT NULL,
            UNIQUE(exchange, code)
        );
        CREATE TABLE IF NOT EXISTS market_overrides (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            exchange TEXT NOT NULL,
            code TEXT NOT NULL,
            field TEXT NOT NULL,
            value TEXT NOT NULL,
            active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
            UNIQUE(exchange, code, field)
        );
        "#,
    )
    .map_err(|err| TradingError::Database(err.to_string()))?;

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM risk_profiles WHERE active = 1", [], |row| row.get(0))
        .map_err(|err| TradingError::Database(err.to_string()))?;
    if count == 0 {
        conn.execute(
            "INSERT INTO risk_profiles (risk_per_trade_bps, individual_position_bps, total_position_bps, atr_period, stop_multiple, target_multiple, active) VALUES (100, 2000, 8000, 14, '2', '3', 1)",
            [],
        )
        .map_err(|err| TradingError::Database(err.to_string()))?;
    }
    conn.pragma_update(None, "user_version", 1i64)
        .map_err(|err| TradingError::Database(err.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn migrates_empty_database_and_seeds_balanced_profile() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        let risk_bps: i64 = conn
            .query_row(
                "SELECT risk_per_trade_bps FROM risk_profiles WHERE active = 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(version, 1);
        assert_eq!(risk_bps, 100);
    }
}
