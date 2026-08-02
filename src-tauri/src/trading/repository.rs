use std::{path::Path, sync::Mutex};

use rusqlite::Connection;
use rust_decimal::prelude::FromStr;
use rust_decimal::Decimal;

use crate::trading::{
    error::TradingError,
    migrations,
    models::{Account, OpenLot, RiskProfile, SavedTrade, SellAllocation, SellProposal, Trade, TradeDraft, TradeKind},
};

pub struct TradingRepository {
    conn: Mutex<Connection>,
}

impl TradingRepository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, TradingError> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent).map_err(|err| TradingError::Database(err.to_string()))?;
        }
        let mut conn = Connection::open(path).map_err(|err| TradingError::Database(err.to_string()))?;
        conn.pragma_update(None, "foreign_keys", 1i64)
            .map_err(|err| TradingError::Database(err.to_string()))?;
        migrations::migrate(&mut conn)?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    pub fn with_connection<T>(&self, f: impl FnOnce(&Connection) -> Result<T, TradingError>) -> Result<T, TradingError> {
        let guard = self
            .conn
            .lock()
            .map_err(|err| TradingError::Database(err.to_string()))?;
        f(&guard)
    }

    pub fn with_connection_mut<T>(&self, f: impl FnOnce(&mut Connection) -> Result<T, TradingError>) -> Result<T, TradingError> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|err| TradingError::Database(err.to_string()))?;
        f(&mut guard)
    }

    pub fn create_account(&self, name: &str, cash_fen: i64) -> Result<(), TradingError> {
        let guard = self
            .conn
            .lock()
            .map_err(|err| TradingError::Database(err.to_string()))?;
        let active_count: i64 = guard
            .query_row("SELECT COUNT(*) FROM accounts WHERE active = 1", [], |row| row.get(0))
            .map_err(|err| TradingError::Database(err.to_string()))?;
        if active_count > 0 {
            return Err(TradingError::AccountAlreadyExists);
        }
        guard
            .execute(
                "INSERT INTO accounts (name, cash_fen, active) VALUES (?1, ?2, 1)",
                (name, cash_fen),
            )
            .map_err(|err| TradingError::Database(err.to_string()))?;
        Ok(())
    }

    pub fn active_account_cash_fen(&self) -> Result<i64, TradingError> {
        self.with_connection(|conn| {
            conn.query_row("SELECT cash_fen FROM accounts WHERE active = 1", [], |row| row.get(0))
                .map_err(|err| TradingError::Database(err.to_string()))
        })
    }

    pub fn active_account(&self) -> Result<Option<Account>, TradingError> {
        self.with_connection(|conn| {
            let mut stmt = conn
                .prepare("SELECT id, name, cash_fen, active FROM accounts WHERE active = 1 LIMIT 1")
                .map_err(|err| TradingError::Database(err.to_string()))?;
            let mut rows = stmt.query([]).map_err(|err| TradingError::Database(err.to_string()))?;
            if let Some(row) = rows.next().map_err(|err| TradingError::Database(err.to_string()))? {
                Ok(Some(Account {
                    id: row.get(0).map_err(|err| TradingError::Database(err.to_string()))?,
                    name: row.get(1).map_err(|err| TradingError::Database(err.to_string()))?,
                    cash_fen: row.get(2).map_err(|err| TradingError::Database(err.to_string()))?,
                    active: row.get::<_, i64>(3).map_err(|err| TradingError::Database(err.to_string()))? == 1,
                }))
            } else {
                Ok(None)
            }
        })
    }

    pub fn active_risk_profile(&self) -> Result<Option<RiskProfile>, TradingError> {
        self.with_connection(|conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT risk_per_trade_bps, individual_position_bps, total_position_bps, atr_period, stop_multiple, target_multiple, active FROM risk_profiles WHERE active = 1 LIMIT 1",
                )
                .map_err(|err| TradingError::Database(err.to_string()))?;
            let mut rows = stmt.query([]).map_err(|err| TradingError::Database(err.to_string()))?;
            if let Some(row) = rows.next().map_err(|err| TradingError::Database(err.to_string()))? {
                Ok(Some(RiskProfile {
                    risk_per_trade_bps: row.get(0).map_err(|err| TradingError::Database(err.to_string()))?,
                    individual_position_bps: row.get(1).map_err(|err| TradingError::Database(err.to_string()))?,
                    total_position_bps: row.get(2).map_err(|err| TradingError::Database(err.to_string()))?,
                    atr_period: row.get(3).map_err(|err| TradingError::Database(err.to_string()))?,
                    stop_multiple: row.get(4).map_err(|err| TradingError::Database(err.to_string()))?,
                    target_multiple: row.get(5).map_err(|err| TradingError::Database(err.to_string()))?,
                    active: row.get::<_, i64>(6).map_err(|err| TradingError::Database(err.to_string()))? == 1,
                }))
            } else {
                Ok(None)
            }
        })
    }

    pub fn save_trade(&self, draft: &TradeDraft) -> Result<SavedTrade, TradingError> {
        self.with_connection_mut(|conn| {
            let account_id: i64 = conn
                .query_row("SELECT id FROM accounts WHERE active = 1 LIMIT 1", [], |row| row.get(0))
                .map_err(|err| TradingError::Database(err.to_string()))?;
            let instrument_id = self.upsert_instrument(conn, &draft.symbol)?;
            let kind = match draft.kind {
                TradeKind::Opening => "opening",
                TradeKind::Buy => "buy",
                TradeKind::Sell => "sell",
            };
            conn.execute(
                "INSERT INTO trades (account_id, instrument_id, kind, trade_date, quantity, price, fee_fen, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                (
                    account_id,
                    instrument_id,
                    kind,
                    &draft.trade_date,
                    draft.quantity,
                    draft.price.to_string(),
                    draft.fee_fen,
                    draft.reason.as_deref().unwrap_or(""),
                ),
            )
            .map_err(|err| TradingError::Database(err.to_string()))?;
            let id = conn.last_insert_rowid();
            Ok(SavedTrade {
                id,
                quantity: draft.quantity,
                price: draft.price,
                fee_fen: draft.fee_fen,
                trade_date: draft.trade_date.clone(),
            })
        })
    }

    pub fn save_sell_trade(&self, draft: &TradeDraft, proposal: &SellProposal) -> Result<SavedTrade, TradingError> {
        self.with_connection_mut(|conn| {
            if draft.kind != TradeKind::Sell {
                return Err(TradingError::Trading("sell draft required".into()));
            }
            let account_id: i64 = conn
                .query_row("SELECT id FROM accounts WHERE active = 1 LIMIT 1", [], |row| row.get(0))
                .map_err(|err| TradingError::Database(err.to_string()))?;
            let instrument_id = self.upsert_instrument(conn, &draft.symbol)?;
            let transaction = conn
                .transaction()
                .map_err(|err| TradingError::Database(err.to_string()))?;
            let sell_trade_id = {
                transaction
                    .execute(
                        "INSERT INTO trades (account_id, instrument_id, kind, trade_date, quantity, price, fee_fen, note) VALUES (?1, ?2, 'sell', ?3, ?4, ?5, ?6, ?7)",
                        (
                            account_id,
                            instrument_id,
                            &draft.trade_date,
                            draft.quantity,
                            draft.price.to_string(),
                            draft.fee_fen,
                            draft.reason.as_deref().unwrap_or(""),
                        ),
                    )
                    .map_err(|err| TradingError::Database(err.to_string()))?;
                transaction.last_insert_rowid()
            };
            if proposal.total_quantity != draft.quantity {
                return Err(TradingError::Trading("allocation mismatch".into()));
            }
            for allocation in &proposal.allocations {
                transaction
                    .execute(
                        "INSERT INTO sell_allocations (sell_trade_id, buy_trade_id, quantity) VALUES (?1, ?2, ?3)",
                        (sell_trade_id, allocation.buy_trade_id, allocation.quantity),
                    )
                    .map_err(|err| TradingError::Database(err.to_string()))?;
            }
            transaction.commit().map_err(|err| TradingError::Database(err.to_string()))?;
            Ok(SavedTrade {
                id: sell_trade_id,
                quantity: draft.quantity,
                price: draft.price,
                fee_fen: draft.fee_fen,
                trade_date: draft.trade_date.clone(),
            })
        })
    }

    pub fn open_lots(&self, symbol: &str) -> Result<Vec<OpenLot>, TradingError> {
        self.with_connection(|conn| {
            if symbol.len() != 8 {
                return Err(TradingError::Trading("invalid symbol".into()));
            }
            let (exchange, code) = symbol.split_at(2);
            let mut stmt = conn
                .prepare(
                    r#"
                    SELECT t.id, t.quantity, t.price, t.fee_fen, t.trade_date
                    FROM trades t
                    JOIN instruments i ON i.id = t.instrument_id
                    WHERE i.exchange = ?1 AND i.code = ?2 AND t.kind IN ('opening', 'buy')
                    ORDER BY t.trade_date ASC, t.id ASC
                    "#,
                )
                .map_err(|err| TradingError::Database(err.to_string()))?;
            let rows = stmt
                .query_map((exchange, code), |row| {
                    Ok(OpenLot {
                        id: row.get(0)?,
                        quantity: row.get(1)?,
                        price: Decimal::from_str_exact(&row.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                        fee_fen: row.get(3)?,
                        trade_date: row.get(4)?,
                    })
                })
                .map_err(|err| TradingError::Database(err.to_string()))?;
            rows.collect::<Result<Vec<_>, _>>().map_err(|err| TradingError::Database(err.to_string()))
        })
    }

    pub fn journal(&self) -> Result<Vec<Trade>, TradingError> {
        self.with_connection(|conn| {
            let mut stmt = conn
                .prepare("SELECT id, quantity, price, fee_fen, trade_date FROM trades ORDER BY trade_date ASC, id ASC")
                .map_err(|err| TradingError::Database(err.to_string()))?;
            let rows = stmt
                .query_map([], |row| {
                    Ok(Trade {
                        id: row.get(0)?,
                        quantity: row.get(1)?,
                        price: Decimal::from_str_exact(&row.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                        fee_fen: row.get(3)?,
                        trade_date: row.get(4)?,
                    })
                })
                .map_err(|err| TradingError::Database(err.to_string()))?;
            rows.collect::<Result<Vec<_>, _>>().map_err(|err| TradingError::Database(err.to_string()))
        })
    }

    pub fn fifo_sell_proposal(&self, symbol: &str, quantity: i64) -> Result<SellProposal, TradingError> {
        let lots = self.open_lots(symbol)?;
        let mut remaining = quantity;
        let mut allocations = Vec::new();
        for lot in lots {
            if remaining <= 0 {
                break;
            }
            let alloc = remaining.min(lot.quantity);
            allocations.push(SellAllocation { buy_trade_id: lot.id, quantity: alloc });
            remaining -= alloc;
        }
        if remaining > 0 {
            return Err(TradingError::Trading("oversell".into()));
        }
        Ok(SellProposal { allocations, total_quantity: quantity })
    }

    fn upsert_instrument(&self, conn: &Connection, symbol: &str) -> Result<i64, TradingError> {
        if symbol.len() != 8 {
            return Err(TradingError::Trading("invalid symbol".into()));
        }
        let (exchange, code) = symbol.split_at(2);
        conn.execute(
            "INSERT OR IGNORE INTO instruments (exchange, code, name) VALUES (?1, ?2, ?3)",
            (exchange, code, symbol),
        )
        .map_err(|err| TradingError::Database(err.to_string()))?;
        conn.query_row(
            "SELECT id FROM instruments WHERE exchange = ?1 AND code = ?2",
            (exchange, code),
            |row| row.get(0),
        )
        .map_err(|err| TradingError::Database(err.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn create_account_once_and_reopen_retains_it() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("trading.sqlite3");
        let repo = TradingRepository::open(&path).unwrap();
        repo.create_account("默认账户", 20_000_000).unwrap();
        assert_eq!(repo.active_account_cash_fen().unwrap(), 20_000_000);
        assert_eq!(repo.active_account().unwrap().unwrap().name, "默认账户");
        assert_eq!(repo.active_risk_profile().unwrap().unwrap(), RiskProfile::balanced());
        assert!(matches!(repo.create_account("第二账户", 1), Err(TradingError::AccountAlreadyExists)));
        drop(repo);

        let repo = TradingRepository::open(&path).unwrap();
        assert_eq!(repo.active_account_cash_fen().unwrap(), 20_000_000);
    }
}
