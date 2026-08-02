use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub cash_fen: i64,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskProfile {
    pub risk_per_trade_bps: i64,
    pub individual_position_bps: i64,
    pub total_position_bps: i64,
    pub atr_period: i64,
    pub stop_multiple: String,
    pub target_multiple: String,
    pub active: bool,
}

impl RiskProfile {
    pub fn balanced() -> Self {
        Self {
            risk_per_trade_bps: 100,
            individual_position_bps: 2000,
            total_position_bps: 8000,
            atr_period: 14,
            stop_multiple: "2".to_string(),
            target_multiple: "3".to_string(),
            active: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyBar {
    pub date: String,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenLot {
    pub id: i64,
    pub quantity: i64,
    pub price: Decimal,
    pub fee_fen: i64,
    pub trade_date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trade {
    pub id: i64,
    pub quantity: i64,
    pub price: Decimal,
    pub fee_fen: i64,
    pub trade_date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub quantity: i64,
    pub cost: Decimal,
    pub market_value: Option<Decimal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSummary {
    pub cash_fen: i64,
    pub equity_fen: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskPrices {
    pub stop_price: Decimal,
    pub target_price: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeKind {
    Opening,
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeDraft {
    pub symbol: String,
    pub trade_date: String,
    pub price: Decimal,
    pub quantity: i64,
    pub fee_fen: i64,
    pub kind: TradeKind,
    pub reason: Option<String>,
    pub plan: Option<String>,
    pub review: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightResult {
    pub confirmation_token: String,
    pub risk: RiskPrices,
    pub suggested_quantity: i64,
    pub warnings: Vec<DisciplineWarning>,
    pub blocking_issues: Vec<BlockingIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedTrade {
    pub id: i64,
    pub quantity: i64,
    pub price: Decimal,
    pub fee_fen: i64,
    pub trade_date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SellAllocation {
    pub buy_trade_id: i64,
    pub quantity: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SellProposal {
    pub allocations: Vec<SellAllocation>,
    pub total_quantity: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockingIssue {
    pub code: String,
    pub message: String,
    pub field: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisciplineWarning {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizingInput {
    pub cash_fen: i64,
    pub entry_price: Decimal,
    pub atr: Decimal,
    pub stop_multiple: Decimal,
    pub target_multiple: Decimal,
    pub equity_fen: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizingResult {
    pub quantity: i64,
    pub limiting_factor: SizingLimit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SizingLimit {
    RiskBudget,
    Cash,
    IndividualPosition,
    TotalPosition,
    Zero,
}

impl SizingInput {
    pub fn from_strings(
        cash_fen: &str,
        entry_price: &str,
        atr: &str,
        stop_multiple: &str,
        target_multiple: &str,
        equity_fen: &str,
    ) -> Result<Self, crate::trading::error::TradingError> {
        let parse = |value: &str| {
            value
                .parse::<Decimal>()
                .map_err(|err| crate::trading::error::TradingError::Calculation(err.to_string()))
        };
        let parse_i64 = |value: &str| {
            value
                .parse::<i64>()
                .map_err(|err| crate::trading::error::TradingError::Calculation(err.to_string()))
        };
        Ok(Self {
            cash_fen: parse_i64(cash_fen)?,
            entry_price: parse(entry_price)?,
            atr: parse(atr)?,
            stop_multiple: parse(stop_multiple)?,
            target_multiple: parse(target_multiple)?,
            equity_fen: parse_i64(equity_fen)?,
        })
    }
}
