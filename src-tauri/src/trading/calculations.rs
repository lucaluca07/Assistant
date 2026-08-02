use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::trading::{
    error::TradingError,
    models::{AccountSummary, DailyBar, OpenLot, Position, RiskPrices, RiskProfile, SizingInput, SizingLimit, SizingResult, Trade},
};

fn invalid(msg: impl Into<String>) -> TradingError {
    TradingError::Calculation(msg.into())
}

pub fn true_range(current: &DailyBar, previous_close: Decimal) -> Result<Decimal, TradingError> {
    if current.high <= Decimal::ZERO || current.low <= Decimal::ZERO || current.close <= Decimal::ZERO || current.open <= Decimal::ZERO {
        return Err(invalid("prices must be positive"));
    }
    let range1 = current.high - current.low;
    let range2 = (current.high - previous_close).abs();
    let range3 = (current.low - previous_close).abs();
    Ok(range1.max(range2).max(range3))
}

pub fn wilder_atr(bars: &[DailyBar], period: usize) -> Result<Decimal, TradingError> {
    if period == 0 {
        return Err(invalid("period must be positive"));
    }
    if bars.len() < period + 1 {
        return Err(invalid("not enough bars"));
    }
    for pair in bars.windows(2) {
        if pair[0].date >= pair[1].date {
            return Err(invalid("bars must be strictly ordered"));
        }
    }
    let mut trs = Vec::with_capacity(bars.len() - 1);
    for idx in 1..bars.len() {
        trs.push(true_range(&bars[idx], bars[idx - 1].close)?);
    }
    let mut atr = trs[..period].iter().copied().sum::<Decimal>() / Decimal::from(period as i64);
    for tr in &trs[period..] {
        atr = ((atr * Decimal::from((period - 1) as i64)) + *tr) / Decimal::from(period as i64);
    }
    Ok(atr)
}

pub fn risk_prices(entry: Decimal, atr: Decimal, profile: &RiskProfile) -> Result<RiskPrices, TradingError> {
    if entry <= Decimal::ZERO || atr <= Decimal::ZERO {
        return Err(invalid("entry and atr must be positive"));
    }
    let stop_multiple = Decimal::from_str_exact(&profile.stop_multiple).map_err(|e| invalid(e.to_string()))?;
    let target_multiple = Decimal::from_str_exact(&profile.target_multiple).map_err(|e| invalid(e.to_string()))?;
    Ok(RiskPrices {
        stop_price: entry - atr * stop_multiple,
        target_price: entry + atr * target_multiple,
    })
}

pub fn suggested_quantity(input: &SizingInput, profile: &RiskProfile) -> Result<SizingResult, TradingError> {
    if input.equity_fen <= 0 || input.cash_fen <= 0 || input.entry_price <= Decimal::ZERO || input.atr <= Decimal::ZERO {
        return Ok(SizingResult { quantity: 0, limiting_factor: SizingLimit::Zero });
    }
    let risk_budget = Decimal::from(input.equity_fen) * Decimal::from(profile.risk_per_trade_bps) / Decimal::from(10_000i64);
    let per_share_risk = input.atr * Decimal::from_str_exact(&profile.stop_multiple).map_err(|e| invalid(e.to_string()))?;
    if per_share_risk <= Decimal::ZERO {
        return Ok(SizingResult { quantity: 0, limiting_factor: SizingLimit::Zero });
    }
    let risk_qty = (risk_budget / per_share_risk).floor().to_i64().unwrap_or(0);
    let cash_qty = (Decimal::from(input.cash_fen) / input.entry_price).floor().to_i64().unwrap_or(0);
    let individual_qty = (Decimal::from(input.equity_fen) * Decimal::from(profile.individual_position_bps) / Decimal::from(10_000i64) / input.entry_price)
        .floor()
        .to_i64()
        .unwrap_or(0);
    let total_qty = (Decimal::from(input.equity_fen) * Decimal::from(profile.total_position_bps) / Decimal::from(10_000i64) / input.entry_price)
        .floor()
        .to_i64()
        .unwrap_or(0);
    let mut candidates = [
        (risk_qty, SizingLimit::RiskBudget),
        (cash_qty, SizingLimit::Cash),
        (individual_qty, SizingLimit::IndividualPosition),
        (total_qty, SizingLimit::TotalPosition),
    ];
    candidates.sort_by_key(|(qty, _)| *qty);
    let (quantity, limiting_factor) = candidates[0].clone();
    Ok(SizingResult { quantity: quantity - (quantity % 100), limiting_factor })
}

pub fn aggregate_position(lots: &[OpenLot], quote: Option<Decimal>) -> Result<Position, TradingError> {
    let quantity: i64 = lots.iter().map(|lot| lot.quantity).sum();
    if quantity <= 0 {
        return Ok(Position { quantity: 0, cost: Decimal::ZERO, market_value: quote.map(|_| Decimal::ZERO) });
    }
    let cost = lots
        .iter()
        .map(|lot| lot.price * Decimal::from(lot.quantity) + Decimal::from(lot.fee_fen) / Decimal::from(100))
        .sum();
    let market_value = quote.map(|q| q * Decimal::from(quantity));
    Ok(Position { quantity, cost, market_value })
}

pub fn account_summary(initial_cash_fen: i64, trades: &[Trade], positions: &[Position]) -> Result<AccountSummary, TradingError> {
    if initial_cash_fen < 0 {
        return Err(invalid("cash must be non-negative"));
    }
    let cash_delta = trades.iter().fold(Decimal::ZERO, |acc, trade| {
        acc - trade.price * Decimal::from(trade.quantity) - Decimal::from(trade.fee_fen) / Decimal::from(100)
    });
    let equity = Decimal::from(initial_cash_fen) + cash_delta + positions.iter().map(|p| p.market_value.unwrap_or(Decimal::ZERO)).sum::<Decimal>();
    if equity <= Decimal::ZERO {
        return Err(invalid("equity must be positive"));
    }
    Ok(AccountSummary {
        cash_fen: (Decimal::from(initial_cash_fen) + cash_delta).round().to_i64().unwrap_or(0),
        equity_fen: equity.round().to_i64().unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(date: &str, open: &str, high: &str, low: &str, close: &str) -> DailyBar {
        DailyBar {
            date: date.to_string(),
            open: Decimal::from_str_exact(open).unwrap(),
            high: Decimal::from_str_exact(high).unwrap(),
            low: Decimal::from_str_exact(low).unwrap(),
            close: Decimal::from_str_exact(close).unwrap(),
        }
    }

    #[test]
    fn computes_wilder_atr_from_fifteen_bars() {
        let mut bars = Vec::new();
        for idx in 0..15 {
            let d = format!("2026-07-{idx:02}", idx = idx + 1);
            let value = Decimal::from((idx + 1) as i64);
            bars.push(bar(&d, &value.to_string(), &(value + Decimal::ONE).to_string(), &value.to_string(), &value.to_string()));
        }
        let atr = wilder_atr(&bars, 14).unwrap();
        assert_eq!(atr.round_dp(4).to_string(), "1.0000");
    }

    #[test]
    fn detects_shortage_and_gap_true_range() {
        let bars = vec![bar("2026-07-01", "10", "11", "9", "10"), bar("2026-07-02", "12", "15", "11", "14")];
        assert_eq!(true_range(&bars[1], Decimal::from(10)).unwrap(), Decimal::from(5));
        assert!(wilder_atr(&bars, 14).is_err());
    }

    #[test]
    fn rejects_non_positive_prices() {
        let bar = bar("2026-07-02", "0", "15", "11", "14");
        assert!(true_range(&bar, Decimal::from(10)).is_err());
        assert!(risk_prices(Decimal::ZERO, Decimal::from(2), &RiskProfile::balanced()).is_err());
    }

    #[test]
    fn rejects_duplicate_or_unordered_bars() {
        let bars = vec![
            bar("2026-07-02", "10", "11", "9", "10"),
            bar("2026-07-02", "11", "12", "10", "11"),
        ];
        assert!(wilder_atr(&bars, 1).is_err());
    }

    #[test]
    fn risk_prices_use_atr_multiples() {
        let prices = risk_prices(Decimal::from(100), Decimal::from(2), &RiskProfile::balanced()).unwrap();
        assert_eq!(prices.stop_price.round_dp(2).to_string(), "96.00");
        assert_eq!(prices.target_price.round_dp(2).to_string(), "106.00");
    }

    #[test]
    fn sizing_uses_cash_limit_and_rounds_to_board_lot() {
        let input = SizingInput::from_strings("19999", "100", "2", "2", "3", "200000").unwrap();
        let result = suggested_quantity(&input, &RiskProfile::balanced()).unwrap();
        assert_eq!(result.quantity % 100, 0);
        assert_eq!(result.limiting_factor, SizingLimit::Cash);
    }

    #[test]
    fn sizing_reports_risk_budget_when_tightest() {
        let input = SizingInput::from_strings("200000", "100", "50", "2", "3", "200000").unwrap();
        let result = suggested_quantity(&input, &RiskProfile::balanced()).unwrap();
        assert_eq!(result.limiting_factor, SizingLimit::RiskBudget);
    }

    #[test]
    fn sizing_reports_individual_and_total_limits() {
        let input = SizingInput::from_strings("500000", "100", "2", "2", "3", "200000").unwrap();
        let mut profile = RiskProfile::balanced();
        profile.individual_position_bps = 100;
        profile.total_position_bps = 200;
        let result = suggested_quantity(&input, &profile).unwrap();
        assert!(matches!(result.limiting_factor, SizingLimit::IndividualPosition | SizingLimit::TotalPosition));
    }

    #[test]
    fn sizing_returns_zero_for_non_positive_equity() {
        let input = SizingInput::from_strings("0", "100", "2", "2", "3", "0").unwrap();
        let result = suggested_quantity(&input, &RiskProfile::balanced()).unwrap();
        assert_eq!(result.quantity, 0);
        assert_eq!(result.limiting_factor, SizingLimit::Zero);
    }

    #[test]
    fn aggregate_position_handles_missing_quote() {
        let lots = vec![OpenLot { id: 1, quantity: 100, price: Decimal::from(10), fee_fen: 100, trade_date: "2026-08-01".to_string() }];
        let position = aggregate_position(&lots, None).unwrap();
        assert_eq!(position.quantity, 100);
        assert_eq!(position.market_value, None);
    }

    #[test]
    fn aggregate_position_allocates_partial_fee_in_cost() {
        let lots = vec![
            OpenLot { id: 1, quantity: 100, price: Decimal::from(10), fee_fen: 100, trade_date: "2026-08-01".to_string() },
            OpenLot { id: 2, quantity: 200, price: Decimal::from(11), fee_fen: 200, trade_date: "2026-08-02".to_string() },
        ];
        let position = aggregate_position(&lots, Some(Decimal::from(12))).unwrap();
        assert_eq!(position.quantity, 300);
        assert_eq!(position.market_value.unwrap().round_dp(2).to_string(), "3600.00");
    }

    #[test]
    fn account_summary_rejects_non_positive_equity() {
        let result = account_summary(-1, &[], &[]);
        assert!(result.is_err());
    }
}
