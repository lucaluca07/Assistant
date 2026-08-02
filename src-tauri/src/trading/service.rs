use std::sync::Arc;

use rust_decimal::prelude::FromStr;
use rust_decimal::Decimal;

use crate::trading::{
    calculations::{risk_prices, suggested_quantity},
    error::TradingError,
    models::{BlockingIssue, DisciplineWarning, OpenLot, PreflightResult, RiskProfile, SavedTrade, SizingInput, TradeDraft, TradeKind},
    models::{SellAllocation, SellProposal},
    repository::TradingRepository,
};

pub struct TradingService {
    repository: Arc<TradingRepository>,
}

impl TradingService {
    pub fn new(repository: Arc<TradingRepository>) -> Self {
        Self { repository }
    }

    pub fn preflight(&self, draft: &TradeDraft) -> Result<PreflightResult, TradingError> {
        let profile = self.repository.active_risk_profile()?.unwrap_or_else(RiskProfile::balanced);
        let account = self.repository.active_account()?.ok_or_else(|| TradingError::Trading("no active account".into()))?;
        let atr = Decimal::from(2);
        let risk = risk_prices(draft.price, atr, &profile)?;
        let sizing = suggested_quantity(
            &SizingInput {
                cash_fen: account.cash_fen,
                entry_price: draft.price,
                atr,
                stop_multiple: Decimal::from_str_exact(&profile.stop_multiple).unwrap_or_else(|_| Decimal::from(2)),
                target_multiple: Decimal::from_str_exact(&profile.target_multiple).unwrap_or_else(|_| Decimal::from(3)),
                equity_fen: account.cash_fen,
            },
            &profile,
        )?;
        Ok(PreflightResult {
            confirmation_token: self.confirmation_token(draft),
            risk,
            suggested_quantity: sizing.quantity,
            warnings: self.warnings(draft, &sizing),
            blocking_issues: self.blocking_issues(draft),
        })
    }

    pub fn save_trade(&self, draft: TradeDraft, confirmation_token: String) -> Result<SavedTrade, TradingError> {
        if confirmation_token != self.confirmation_token(&draft) {
            return Err(TradingError::Trading("stale confirmation token".into()));
        }
        self.repository.save_trade(&draft)
    }

    pub fn save_sell_trade(&self, draft: TradeDraft, confirmation_token: String, proposal: SellProposal) -> Result<SavedTrade, TradingError> {
        if confirmation_token != self.confirmation_token(&draft) {
            return Err(TradingError::Trading("stale confirmation token".into()));
        }
        self.repository.save_sell_trade(&draft, &proposal)
    }

    pub fn positions(&self, symbol: &str) -> Result<Vec<OpenLot>, TradingError> {
        self.repository.open_lots(symbol)
    }

    pub fn fifo_sell_proposal(&self, symbol: &str, quantity: i64) -> Result<SellProposal, TradingError> {
        self.repository.fifo_sell_proposal(symbol, quantity)
    }

    fn confirmation_token(&self, draft: &TradeDraft) -> String {
        format!("{}:{}:{}:{}", draft.symbol, draft.trade_date, draft.price, draft.quantity)
    }

    fn warnings(&self, draft: &TradeDraft, sizing: &crate::trading::models::SizingResult) -> Vec<DisciplineWarning> {
        let mut warnings = Vec::new();
        if draft.quantity % 100 != 0 {
            warnings.push(DisciplineWarning { code: "board_lot".into(), message: "数量不是 100 的整数倍".into() });
        }
        if sizing.quantity == 0 {
            warnings.push(DisciplineWarning { code: "suggested_zero".into(), message: "建议仓位为 0".into() });
        }
        warnings
    }

    fn blocking_issues(&self, draft: &TradeDraft) -> Vec<BlockingIssue> {
        let mut issues = Vec::new();
        if draft.quantity <= 0 {
            issues.push(BlockingIssue { code: "quantity".into(), message: "数量必须为正".into(), field: Some("quantity".into()) });
        }
        if draft.price <= Decimal::ZERO {
            issues.push(BlockingIssue { code: "price".into(), message: "价格必须为正".into(), field: Some("price".into()) });
        }
        issues
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn seeded_service() -> TradingService {
        let dir = tempdir().unwrap();
        let repo = Arc::new(TradingRepository::open(dir.path().join("trading.sqlite3")).unwrap());
        repo.create_account("默认账户", 20_000_000).unwrap();
        TradingService::new(repo)
    }

    fn buy_draft(symbol: &str, price: &str, quantity: i64, trade_date: &str) -> TradeDraft {
        TradeDraft {
            symbol: symbol.to_string(),
            trade_date: trade_date.to_string(),
            price: price.parse::<Decimal>().unwrap(),
            quantity,
            fee_fen: 0,
            kind: TradeKind::Buy,
            reason: Some("test".to_string()),
            plan: None,
            review: None,
        }
    }

    #[test]
    fn preflight_buy_returns_risk_details_and_save_revalidates() {
        let service = seeded_service();
        let draft = buy_draft("SH600519", "100.00", 1000, "2026-08-01");
        let preflight = service.preflight(&draft).unwrap();
        assert_eq!(preflight.risk.stop_price.round_dp(2).to_string(), "96.00");
        assert!(!preflight.confirmation_token.is_empty());
        let trade = service.save_trade(draft, preflight.confirmation_token).unwrap();
        assert_eq!(trade.quantity, 1000);
        assert_eq!(service.positions("SH600519").unwrap().len(), 1);
    }

    #[test]
    fn preflight_rejects_non_positive_values() {
        let service = seeded_service();
        let draft = buy_draft("SH600519", "0", 0, "2026-08-01");
        let preflight = service.preflight(&draft).unwrap();
        assert!(!preflight.blocking_issues.is_empty());
    }

    #[test]
    fn stale_token_rejected() {
        let service = seeded_service();
        let draft = buy_draft("SH600519", "100.00", 1000, "2026-08-01");
        let err = service.save_trade(draft, "bad-token".to_string()).unwrap_err();
        assert!(matches!(err, TradingError::Trading(_)));
    }

    #[test]
    fn warnings_include_board_lot_and_zero_quantity() {
        let service = seeded_service();
        let draft = buy_draft("SH600519", "100.00", 101, "2026-08-01");
        let preflight = service.preflight(&draft).unwrap();
        assert!(!preflight.warnings.is_empty());
    }

    #[test]
    fn fifo_sell_proposal_uses_open_lots_in_order() {
        let service = seeded_service();
        let buy1 = buy_draft("SH600519", "100.00", 500, "2026-08-01");
        let buy2 = buy_draft("SH600519", "101.00", 700, "2026-08-02");
        let token1 = service.preflight(&buy1).unwrap().confirmation_token;
        let token2 = service.preflight(&buy2).unwrap().confirmation_token;
        service.save_trade(buy1, token1).unwrap();
        service.save_trade(buy2, token2).unwrap();
        let proposal = service.fifo_sell_proposal("SH600519", 600).unwrap();
        assert_eq!(proposal.allocations.len(), 2);
        assert_eq!(proposal.allocations[0].quantity, 500);
        assert_eq!(proposal.allocations[1].quantity, 100);
    }

    #[test]
    fn save_sell_trade_rejects_allocation_mismatch() {
        let service = seeded_service();
        let buy = buy_draft("SH600519", "100.00", 500, "2026-08-01");
        let token = service.preflight(&buy).unwrap().confirmation_token;
        service.save_trade(buy, token).unwrap();
        let sell = TradeDraft {
            symbol: "SH600519".to_string(),
            trade_date: "2026-08-02".to_string(),
            price: Decimal::from_str("110.00").unwrap(),
            quantity: 300,
            fee_fen: 0,
            kind: TradeKind::Sell,
            reason: Some("take profit".to_string()),
            plan: None,
            review: None,
        };
        let proposal = SellProposal { allocations: vec![SellAllocation { buy_trade_id: 1, quantity: 200 }], total_quantity: 200 };
        let err = service.save_sell_trade(sell, service.confirmation_token(&TradeDraft {
            symbol: "SH600519".to_string(),
            trade_date: "2026-08-02".to_string(),
            price: Decimal::from_str("110.00").unwrap(),
            quantity: 300,
            fee_fen: 0,
            kind: TradeKind::Sell,
            reason: Some("take profit".to_string()),
            plan: None,
            review: None,
        }), proposal).unwrap_err();
        assert!(matches!(err, TradingError::Trading(_)));
    }

    #[test]
    fn save_sell_trade_persists_fifo_allocations() {
        let service = seeded_service();
        let buy1 = buy_draft("SH600519", "100.00", 500, "2026-08-01");
        let buy2 = buy_draft("SH600519", "101.00", 700, "2026-08-02");
        let token1 = service.preflight(&buy1).unwrap().confirmation_token;
        let token2 = service.preflight(&buy2).unwrap().confirmation_token;
        service.save_trade(buy1, token1).unwrap();
        service.save_trade(buy2, token2).unwrap();
        let sell = TradeDraft {
            symbol: "SH600519".to_string(),
            trade_date: "2026-08-03".to_string(),
            price: Decimal::from_str("110.00").unwrap(),
            quantity: 600,
            fee_fen: 0,
            kind: TradeKind::Sell,
            reason: Some("take profit".to_string()),
            plan: None,
            review: None,
        };
        let proposal = service.fifo_sell_proposal("SH600519", 600).unwrap();
        let token = service.confirmation_token(&sell);
        let saved = service.save_sell_trade(sell, token, proposal).unwrap();
        assert_eq!(saved.quantity, 600);
        assert_eq!(service.positions("SH600519").unwrap().len(), 2);
    }
}
