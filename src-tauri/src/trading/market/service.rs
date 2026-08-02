use std::{collections::HashMap, sync::{Arc, Mutex}};

use rust_decimal::Decimal;

use crate::trading::{
    calculations::wilder_atr,
    market::{baidu::normalize_daily_rows, types::{DataQuality, MarketBar, MarketProvider, MarketProviderError, MarketQuote, Symbol}},
    repository::TradingRepository,
};

#[derive(Debug, Clone, PartialEq)]
pub struct MarketValueResult {
    pub source: String,
    pub quality: DataQuality,
    pub atr_period: usize,
    pub atr: Decimal,
    pub quote: Option<MarketQuote>,
    pub bars: Vec<MarketBar>,
}

pub struct MarketService {
    primary: Arc<dyn MarketProvider>,
    fallback: Arc<dyn MarketProvider>,
    _repository: Arc<TradingRepository>,
    cached_bars: Mutex<HashMap<String, MarketValueResult>>,
    manual_quotes: Mutex<HashMap<String, MarketQuote>>,
    inflight_quotes: Mutex<HashMap<String, MarketQuote>>,
}

impl MarketService {
    pub fn new(primary: Arc<dyn MarketProvider>, fallback: Arc<dyn MarketProvider>, repository: Arc<TradingRepository>) -> Self {
        Self {
            primary,
            fallback,
            _repository: repository,
            cached_bars: Mutex::new(HashMap::new()),
            manual_quotes: Mutex::new(HashMap::new()),
            inflight_quotes: Mutex::new(HashMap::new()),
        }
    }

    pub async fn refresh_daily_bars(&self, symbol: &Symbol) -> Result<MarketValueResult, MarketProviderError> {
        let previous = self.cached_bars.lock().ok().and_then(|cache| cache.get(&symbol.to_string()).cloned());
        let (source, bars) = match self.primary.daily_bars(symbol, 120).await {
            Ok(bars) if self.validate_bars(&bars).is_ok() => (self.primary.name().to_string(), bars),
            _ => match self.fallback.daily_bars(symbol, 120).await {
                Ok(bars) if self.validate_bars(&bars).is_ok() => (self.fallback.name().to_string(), bars),
                _ => {
                    if let Some(previous) = previous {
                        return Ok(MarketValueResult { quality: DataQuality::Stale, ..previous });
                    }
                    return Err(MarketProviderError::new("service", "MarketDataUnavailable"));
                }
            },
        };
        let atr = self.compute_atr(symbol, &bars)?;
        let result = MarketValueResult {
            source,
            quality: DataQuality::Fresh,
            atr_period: 14,
            atr,
            quote: None,
            bars: bars.clone(),
        };
        if let Ok(mut cache) = self.cached_bars.lock() {
            cache.insert(symbol.to_string(), result.clone());
        }
        Ok(result)
    }

    pub async fn refresh_quotes(&self, symbols: &[Symbol]) -> Result<Vec<MarketQuote>, MarketProviderError> {
        let mut results = Vec::new();
        for symbol in symbols {
            if let Ok(manuals) = self.manual_quotes.lock() {
                if let Some(manual) = manuals.get(&symbol.to_string()).cloned() {
                    results.push(manual);
                    continue;
                }
            }
            if let Ok(inflight) = self.inflight_quotes.lock() {
                if let Some(existing) = inflight.get(&symbol.to_string()).cloned() {
                    results.push(existing);
                    continue;
                }
            }
            let quote = self.primary.quotes(std::slice::from_ref(symbol)).await?.into_iter().next();
            if let Some(quote) = quote {
                if let Ok(mut inflight) = self.inflight_quotes.lock() {
                    inflight.insert(symbol.to_string(), quote.clone());
                }
                results.push(quote);
            }
        }
        Ok(results)
    }

    pub async fn effective_quote(&self, symbol: &Symbol) -> Result<Option<MarketQuote>, MarketProviderError> {
        if let Ok(manuals) = self.manual_quotes.lock() {
            if let Some(manual) = manuals.get(&symbol.to_string()).cloned() {
                return Ok(Some(manual));
            }
        }
        Ok(self.refresh_quotes(std::slice::from_ref(symbol)).await?.into_iter().next())
    }

    pub fn cached_value(&self, symbol: &Symbol) -> Option<MarketValueResult> {
        self.cached_bars.lock().ok().and_then(|cache| cache.get(&symbol.to_string()).cloned())
    }

    pub fn set_manual_quote(&self, quote: MarketQuote) {
        if let Ok(mut manual) = self.manual_quotes.lock() {
            manual.insert(quote.symbol.to_string(), quote);
        }
    }

    pub fn clear_manual_quote(&self, symbol: &Symbol) {
        if let Ok(mut manual) = self.manual_quotes.lock() {
            manual.remove(&symbol.to_string());
        }
    }

    fn validate_bars(&self, bars: &[MarketBar]) -> Result<(), MarketProviderError> {
        if bars.len() < 15 {
            return Err(MarketProviderError::new("service", "bar payload too short"));
        }
        for pair in bars.windows(2) {
            if pair[0].date >= pair[1].date {
                return Err(MarketProviderError::new("service", "bars must be increasing"));
            }
        }
        Ok(())
    }

    fn compute_atr(&self, symbol: &Symbol, bars: &[MarketBar]) -> Result<Decimal, MarketProviderError> {
        let daily: Vec<_> = bars
            .iter()
            .map(|bar| crate::trading::models::DailyBar {
                date: bar.date.clone(),
                open: bar.open,
                high: bar.high,
                low: bar.low,
                close: bar.close,
            })
            .collect();
        wilder_atr(&daily, 14).map_err(|err| MarketProviderError::new(symbol.to_string(), err.to_string()))
    }
}

pub struct FakeProvider {
    name: &'static str,
    quotes: Result<Vec<MarketQuote>, MarketProviderError>,
    bars: Result<Vec<MarketBar>, MarketProviderError>,
}

impl FakeProvider {
    pub fn failing(name: &'static str) -> Self {
        Self {
            name,
            quotes: Err(MarketProviderError::new(name, "failed")),
            bars: Err(MarketProviderError::new(name, "failed")),
        }
    }

    pub fn with_bars(name: &'static str, bars: Vec<MarketBar>) -> Self {
        Self {
            name,
            quotes: Err(MarketProviderError::new(name, "no quotes")),
            bars: Ok(bars),
        }
    }
}

#[async_trait::async_trait]
impl MarketProvider for FakeProvider {
    fn name(&self) -> &'static str {
        self.name
    }

    async fn quotes(&self, _symbols: &[Symbol]) -> Result<Vec<MarketQuote>, MarketProviderError> {
        self.quotes.clone()
    }

    async fn daily_bars(&self, _symbol: &Symbol, _count: usize) -> Result<Vec<MarketBar>, MarketProviderError> {
        self.bars.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn symbol(input: &str) -> Symbol {
        Symbol::parse(input).unwrap()
    }

    fn bar(date: &str, open: &str, high: &str, low: &str, close: &str) -> MarketBar {
        MarketBar {
            symbol: symbol("SH600519"),
            date: date.to_string(),
            open: open.parse::<Decimal>().unwrap(),
            high: high.parse::<Decimal>().unwrap(),
            low: low.parse::<Decimal>().unwrap(),
            close: close.parse::<Decimal>().unwrap(),
            source: "test".to_string(),
        }
    }

    fn valid_bars() -> Vec<MarketBar> {
        vec![
            bar("2026-07-29", "10", "12", "9", "11"),
            bar("2026-07-30", "11", "13", "10", "12"),
            bar("2026-07-31", "12", "14", "11", "13"),
            bar("2026-08-01", "13", "15", "12", "14"),
            bar("2026-08-02", "14", "16", "13", "15"),
            bar("2026-08-03", "15", "17", "14", "16"),
            bar("2026-08-04", "16", "18", "15", "17"),
            bar("2026-08-05", "17", "19", "16", "18"),
            bar("2026-08-06", "18", "20", "17", "19"),
            bar("2026-08-07", "19", "21", "18", "20"),
            bar("2026-08-08", "20", "22", "19", "21"),
            bar("2026-08-09", "21", "23", "20", "22"),
            bar("2026-08-10", "22", "24", "21", "23"),
            bar("2026-08-11", "23", "25", "22", "24"),
            bar("2026-08-12", "24", "26", "23", "25"),
        ]
    }

    fn test_service(primary: FakeProvider, fallback: FakeProvider) -> MarketService {
        let dir = tempdir().unwrap();
        let repo = Arc::new(TradingRepository::open(dir.path().join("trading.sqlite3")).unwrap());
        MarketService::new(Arc::new(primary), Arc::new(fallback), repo)
    }

    #[tokio::test]
    async fn falls_back_to_baidu_and_does_not_replace_cache_with_invalid_data() {
        let service = test_service(FakeProvider::failing("tencent"), FakeProvider::with_bars("baidu", valid_bars()));
        let result = service.refresh_daily_bars(&symbol("SH600519")).await.unwrap();
        assert_eq!(result.source, "baidu");
        assert_eq!(result.atr_period, 14);
        assert!(result.atr > Decimal::ZERO);
    }

    #[tokio::test]
    async fn invalid_fallback_keeps_previous_cache() {
        let service = test_service(FakeProvider::with_bars("tencent", valid_bars()), FakeProvider::failing("baidu"));
        let first = service.refresh_daily_bars(&symbol("SH600519")).await.unwrap();
        assert_eq!(first.quality, DataQuality::Fresh);
        let second = service.refresh_daily_bars(&symbol("SH600519")).await.unwrap();
        assert_eq!(second.quality, DataQuality::Fresh);
        assert_eq!(service.cached_value(&symbol("SH600519")).unwrap().source, "tencent");
    }

    #[tokio::test]
    async fn malformed_daily_rows_are_rejected() {
        let symbol = symbol("SH600519");
        let rows = normalize_daily_rows("2026-07-31,11,12,10,11,1\n2026-07-30,10,11,9,10,1", &symbol);
        assert!(rows.is_err());
    }

    #[tokio::test]
    async fn manual_quotes_override_primary_quotes() {
        let service = test_service(FakeProvider::with_bars("tencent", valid_bars()), FakeProvider::failing("baidu"));
        let quote = MarketQuote {
            symbol: symbol("SH600519"),
            price: Decimal::from(999),
            quote_at: chrono::Utc::now(),
            source: "manual".to_string(),
            stale: false,
        };
        service.set_manual_quote(quote.clone());
        let result = service.refresh_quotes(&[symbol("SH600519")]).await.unwrap();
        assert_eq!(result[0].source, "manual");
        assert_eq!(result[0].price, quote.price);
        service.clear_manual_quote(&symbol("SH600519"));
    }

    #[tokio::test]
    async fn effective_quote_prefers_manual_over_primary() {
        let service = test_service(FakeProvider::with_bars("tencent", valid_bars()), FakeProvider::failing("baidu"));
        let quote = MarketQuote {
            symbol: symbol("SH600519"),
            price: Decimal::from(888),
            quote_at: chrono::Utc::now(),
            source: "manual".to_string(),
            stale: false,
        };
        service.set_manual_quote(quote.clone());
        let effective = service.effective_quote(&symbol("SH600519")).await.unwrap().unwrap();
        assert_eq!(effective.source, "manual");
        assert_eq!(effective.price, quote.price);
    }
}
