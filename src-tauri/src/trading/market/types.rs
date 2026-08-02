use std::fmt;

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

use crate::trading::error::TradingError;

#[async_trait::async_trait]
pub trait MarketProvider: Send + Sync {
    fn name(&self) -> &'static str;
    async fn quotes(&self, symbols: &[Symbol]) -> Result<Vec<MarketQuote>, MarketProviderError>;
    async fn daily_bars(&self, symbol: &Symbol, count: usize) -> Result<Vec<MarketBar>, MarketProviderError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Exchange {
    Shanghai,
    Shenzhen,
    Beijing,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Symbol {
    pub exchange: Exchange,
    pub code: String,
}

impl Symbol {
    pub fn parse(input: &str) -> Result<Self, TradingError> {
        let upper = input.to_ascii_uppercase();
        if upper.len() != 8 {
            return Err(TradingError::Calculation("invalid symbol".into()));
        }
        let (prefix, code) = upper.split_at(2);
        if code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
            return Err(TradingError::Calculation("invalid symbol".into()));
        }
        let exchange = match prefix.as_str() {
            "SH" => Exchange::Shanghai,
            "SZ" => Exchange::Shenzhen,
            "BJ" => {
                if code.starts_with("43") || code.starts_with("83") || code.starts_with("87") {
                    return Err(TradingError::Calculation("legacy beijing code".into()));
                }
                Exchange::Beijing
            }
            _ => return Err(TradingError::Calculation("invalid symbol prefix".into())),
        };
        Ok(Self { exchange, code })
    }

    pub fn provider_code(&self) -> String {
        let prefix = match self.exchange {
            Exchange::Shanghai => "sh",
            Exchange::Shenzhen => "sz",
            Exchange::Beijing => "bj",
        };
        format!("{}{}", prefix, self.code)
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = match self.exchange {
            Exchange::Shanghai => "SH",
            Exchange::Shenzhen => "SZ",
            Exchange::Beijing => "BJ",
        };
        write!(f, "{}{}", prefix, self.code)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarketQuote {
    pub symbol: Symbol,
    pub price: Decimal,
    pub quote_at: DateTime<Utc>,
    pub source: String,
    pub stale: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarketBar {
    pub symbol: Symbol,
    pub date: String,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataQuality {
    Fresh,
    Cached,
    Stale,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketProviderError {
    pub source: String,
    pub message: String,
}

impl MarketProviderError {
    pub fn new(source: impl Into<String>, message: impl Into<String>) -> Self {
        Self { source: source.into(), message: message.into() }
    }
}
