use rust_decimal::Decimal;

use crate::trading::{
    market::types::{MarketBar, MarketProviderError, Symbol},
};

fn invalid(msg: impl Into<String>) -> MarketProviderError {
    MarketProviderError::new("baidu", msg)
}

pub fn normalize_daily_rows(text: &str, symbol: &Symbol) -> Result<Vec<MarketBar>, MarketProviderError> {
    let mut bars = Vec::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() < 6 {
            return Err(invalid("bar payload too short"));
        }
        let open = fields[1].parse::<Decimal>().map_err(|_| invalid("invalid bar"))?;
        let high = fields[2].parse::<Decimal>().map_err(|_| invalid("invalid bar"))?;
        let low = fields[3].parse::<Decimal>().map_err(|_| invalid("invalid bar"))?;
        let close = fields[4].parse::<Decimal>().map_err(|_| invalid("invalid bar"))?;
        if open <= Decimal::ZERO || high <= Decimal::ZERO || low <= Decimal::ZERO || close <= Decimal::ZERO {
            return Err(invalid("invalid bar"));
        }
        if !(low <= open && low <= close && open <= high && close <= high) {
            return Err(invalid("invalid bar"));
        }
        bars.push(MarketBar {
            symbol: symbol.clone(),
            date: fields[0].to_string(),
            open,
            high,
            low,
            close,
            source: "baidu".to_string(),
        });
    }
    if bars.is_empty() {
        return Err(invalid("empty bar payload"));
    }
    for pair in bars.windows(2) {
        if pair[0].date >= pair[1].date {
            return Err(invalid("bars must be increasing"));
        }
    }
    Ok(bars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_rows_and_preserves_order() {
        let symbol = Symbol::parse("SH600519").unwrap();
        let ok = normalize_daily_rows("2026-07-30,10,11,9,10,1\n2026-07-31,11,12,10,11,1", &symbol).unwrap();
        assert_eq!(ok.len(), 2);
        assert!(normalize_daily_rows("2026-07-31,11,12,10,11,1\n2026-07-30,10,11,9,10,1", &symbol).is_err());
    }
}
