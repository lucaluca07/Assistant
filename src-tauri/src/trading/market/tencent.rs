use chrono::{DateTime, TimeZone, Utc};
use rust_decimal::Decimal;
use reqwest::Client;

use crate::trading::{
    error::TradingError,
    market::types::{MarketBar, MarketProvider, MarketProviderError, MarketQuote, Symbol},
};

fn invalid(msg: impl Into<String>) -> MarketProviderError {
    MarketProviderError::new("tencent", msg)
}

pub fn parse_quotes(text: &str, now: DateTime<Utc>) -> Result<Vec<MarketQuote>, MarketProviderError> {
    let mut quotes = Vec::new();
    for row in text.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<&str> = row.split('~').collect();
        if fields.len() < 6 {
            return Err(invalid("quote payload too short"));
        }
        let symbol = Symbol::parse(fields[0]).map_err(|err| invalid(err.to_string()))?;
        let price = fields[3]
            .parse::<Decimal>()
            .map_err(|_| invalid("invalid price"))?;
        if price <= Decimal::ZERO {
            return Err(invalid("invalid price"));
        }
        let quote_at = now;
        quotes.push(MarketQuote { symbol, price, quote_at, source: "tencent".to_string(), stale: false });
    }
    if quotes.is_empty() {
        return Err(invalid("empty quote payload"));
    }
    Ok(quotes)
}

pub fn parse_daily_bars(text: &str, symbol: Symbol) -> Result<Vec<MarketBar>, MarketProviderError> {
    let mut bars = Vec::new();
    for row in text.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<&str> = row.split(',').collect();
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
            source: "tencent".to_string(),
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

pub fn quote_url(symbols: &[Symbol]) -> String {
    let list = symbols.iter().map(Symbol::provider_code).collect::<Vec<_>>().join(",");
    format!("https://qt.gtimg.cn/q={list}")
}

pub fn daily_url(symbol: &Symbol, count: usize) -> String {
    format!("https://web.ifzq.gtimg.cn/appstock/app/fqkline/get?param={},day,,,{count},fq", symbol.provider_code())
}

pub struct TencentProvider {
    client: Client,
}

impl TencentProvider {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}

#[async_trait::async_trait]
impl MarketProvider for TencentProvider {
    fn name(&self) -> &'static str {
        "tencent"
    }

    async fn quotes(&self, symbols: &[Symbol]) -> Result<Vec<MarketQuote>, MarketProviderError> {
        let _ = symbols;
        Err(invalid("network not implemented"))
    }

    async fn daily_bars(&self, symbol: &Symbol, count: usize) -> Result<Vec<MarketBar>, MarketProviderError> {
        let _ = (symbol, count);
        Err(invalid("network not implemented"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXED_NOW: &str = "2026-08-01T09:30:00Z";

    #[test]
    fn parses_batch_quote_and_preserves_market_identity() {
        let text = include_str!("../../../tests/fixtures/tencent_quote.txt");
        let now = DateTime::parse_from_rfc3339(FIXED_NOW).unwrap().with_timezone(&Utc);
        let quotes = parse_quotes(text, now).unwrap();
        assert_eq!(quotes.len(), 2);
        assert_eq!(quotes[0].symbol.to_string(), "SH600519");
        assert!(quotes[0].price > Decimal::ZERO);
    }

    #[test]
    fn routes_ambiguous_and_beijing_codes_explicitly() {
        assert_eq!(Symbol::parse("SH000001").unwrap().provider_code(), "sh000001");
        assert_eq!(Symbol::parse("SZ000001").unwrap().provider_code(), "sz000001");
        assert_eq!(Symbol::parse("BJ920982").unwrap().provider_code(), "bj920982");
        assert!(Symbol::parse("BJ832982").is_err());
    }

    #[test]
    fn builds_tencent_urls_from_symbol_lists() {
        let symbols = vec![Symbol::parse("SH600519").unwrap(), Symbol::parse("SZ000001").unwrap()];
        assert!(quote_url(&symbols).contains("sh600519,sz000001"));
        assert!(daily_url(&symbols[0], 120).contains("sh600519"));
    }

    #[test]
    fn parses_front_adjusted_daily_bars() {
        let text = include_str!("../../../tests/fixtures/tencent_daily.json");
        let symbol = Symbol::parse("SH600519").unwrap();
        let payload = text.replace("{\"data\":[[", "").replace("]]}", "");
        let bars = parse_daily_bars(&payload, symbol).unwrap();
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[0].date, "2026-07-30");
        assert!(bars[1].close > Decimal::ZERO);
    }
}
