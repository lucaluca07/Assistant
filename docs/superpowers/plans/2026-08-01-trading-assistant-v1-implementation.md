# Trading Assistant V1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a local, single-account A-share trading discipline module to the existing Tauri app, with SQLite-backed trades, derived positions, automatic quotes/daily bars, local ATR/risk calculations, fallback data handling, and no regression to NGA features.

**Architecture:** Keep NGA JSON storage and commands intact. Add a Rust `trading` domain with SQLite repositories, deterministic calculations, and market-provider adapters; expose use cases through separate Tauri commands. Build a React application shell with isolated NGA and trading stores, then deliver the workflow vertically from account setup through buy/sell and risk review.

**Tech Stack:** Tauri 2, Rust 2021, rusqlite (bundled SQLite), rust_decimal, reqwest, React 18, TypeScript, Zustand, Tailwind CSS, Vitest, React Testing Library.

---

## File map

### Rust files

- Modify `src-tauri/Cargo.toml`: SQLite, decimal, error and test dependencies.
- Modify `src-tauri/src/main.rs`: initialize trading state and register trading commands.
- Modify `src-tauri/tauri.conf.json`: resizable 900×650 window with minimum size.
- Create `src-tauri/src/trading/mod.rs`: public module surface and `TradingState`.
- Create `src-tauri/src/trading/error.rs`: stable structured error codes.
- Create `src-tauri/src/trading/models.rs`: database and API DTOs.
- Create `src-tauri/src/trading/migrations.rs`: versioned SQLite schema.
- Create `src-tauri/src/trading/repository.rs`: transactional persistence and queries.
- Create `src-tauri/src/trading/calculations.rs`: ATR, account, position, P&L and sizing functions.
- Create `src-tauri/src/trading/service.rs`: account, preflight, buy/sell and query use cases.
- Create `src-tauri/src/trading/market/mod.rs`: provider interface and market service exports.
- Create `src-tauri/src/trading/market/types.rs`: normalized quote/bar/provider types.
- Create `src-tauri/src/trading/market/tencent.rs`: Tencent quote and daily-bar parser/client.
- Create `src-tauri/src/trading/market/baidu.rs`: Baidu daily-bar fallback parser/client.
- Create `src-tauri/src/trading/market/service.rs`: caching, validation, deduplication and fallback.
- Create `src-tauri/src/trading_commands.rs`: Tauri command DTO boundary.
- Create `src-tauri/tests/fixtures/tencent_quote.txt`: recorded GBK-decoded quote response.
- Create `src-tauri/tests/fixtures/tencent_daily.json`: recorded Tencent daily bars.
- Create `src-tauri/tests/fixtures/baidu_daily.json`: recorded Baidu daily bars.

### Frontend files

- Modify `package.json`: frontend test scripts and dependencies.
- Modify `vite.config.ts`: Vitest jsdom configuration.
- Create `src-ui/test/setup.ts`: Testing Library matchers.
- Create `src-ui/types/trading.ts`: command DTO types.
- Create `src-ui/lib/tradingBindings.ts`: typed Tauri invokes.
- Create `src-ui/lib/tradingStore.ts`: isolated trading state/actions.
- Modify `src-ui/App.tsx`: shared application shell.
- Create `src-ui/components/shell/AppShell.tsx`: primary sidebar and module routing.
- Create `src-ui/components/shell/Sidebar.tsx`: NGA/trading/settings navigation.
- Create `src-ui/components/trading/TradingLayout.tsx`: bottom sub-navigation.
- Create `src-ui/components/trading/OverviewPage.tsx`: account summary and warnings.
- Create `src-ui/components/trading/AccountSetup.tsx`: initial account form.
- Create `src-ui/components/trading/PositionsPage.tsx`: positions and quote status.
- Create `src-ui/components/trading/PositionDetail.tsx`: lots and sell entry.
- Create `src-ui/components/trading/TradeForm.tsx`: opening/buy/sell form and preflight.
- Create `src-ui/components/trading/LotAllocationEditor.tsx`: editable FIFO allocation.
- Create `src-ui/components/trading/JournalPage.tsx`: trade log and filters.
- Create `src-ui/components/trading/RulesPage.tsx`: risk profile editor.
- Create `src-ui/components/trading/TradingSettings.tsx`: refresh, backup and restore controls.
- Create focused `*.test.tsx` files next to each component/store under test.

## Shared conventions

- Store money in integer fen (`i64`) and prices/ATR as scaled decimal strings at the Tauri boundary. Convert to `rust_decimal::Decimal` in Rust.
- Store share quantities as positive `i64`; buy-entry suggestions round down to lots of 100 shares.
- Serialize dates as `YYYY-MM-DD` and timestamps as RFC 3339 UTC strings.
- Return command failures as `CommandError { code, message, field }`; never expose raw SQL or HTTP errors.
- Use fixture-driven provider tests. Real-network smoke checks are ignored tests and never gate `cargo test`.
- Before every commit run the focused test named in the task; before handoff run all Rust and frontend tests plus the production build.

---

### Task 1: Establish test harness and application shell

**Files:**
- Modify: `package.json`
- Modify: `vite.config.ts`
- Modify: `src-tauri/tauri.conf.json`
- Modify: `src-ui/App.tsx`
- Create: `src-ui/test/setup.ts`
- Create: `src-ui/components/shell/AppShell.tsx`
- Create: `src-ui/components/shell/Sidebar.tsx`
- Create: `src-ui/components/shell/AppShell.test.tsx`

- [ ] **Step 1: Add the failing shell test**

```tsx
// src-ui/components/shell/AppShell.test.tsx
import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { AppShell } from './AppShell';

describe('AppShell', () => {
  it('switches between NGA and trading without unmounting global settings access', () => {
    render(<AppShell nga={<div>NGA content</div>} trading={<div>Trading content</div>} />);
    expect(screen.getByText('NGA content')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: '交易助手' }));
    expect(screen.getByText('Trading content')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: '设置' })).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Install the test dependencies and verify failure**

Add scripts `"test": "vitest run"` and `"test:watch": "vitest"`, then run:

```bash
npm install --save-dev vitest jsdom @testing-library/react @testing-library/jest-dom @testing-library/user-event
```

Run: `npm test -- src-ui/components/shell/AppShell.test.tsx`

Expected: FAIL because `AppShell` does not exist.

- [ ] **Step 3: Implement the minimal shell**

```tsx
// src-ui/components/shell/AppShell.tsx
import { ReactNode, useState } from 'react';
import { Sidebar } from './Sidebar';

type Module = 'nga' | 'trading';

export function AppShell({ nga, trading }: { nga: ReactNode; trading: ReactNode }) {
  const [active, setActive] = useState<Module>('nga');
  return (
    <div className="flex h-screen bg-slate-50">
      <Sidebar active={active} onSelect={setActive} onSettings={() => window.dispatchEvent(new Event('open-settings'))} />
      <main className="min-w-0 flex-1">{active === 'nga' ? nga : trading}</main>
    </div>
  );
}
```

Implement `Sidebar` with accessible buttons named `NGA 动态`, `交易助手`, and `设置`. Update `App.tsx` to render the existing `Content` and a temporary `<div>交易助手即将开放</div>` through `AppShell`, while preserving the existing login/settings overlays and Tauri event listeners.

- [ ] **Step 4: Configure Vitest and window dimensions**

Configure `vite.config.ts` with `test: { environment: 'jsdom', setupFiles: ['./src-ui/test/setup.ts'], globals: true }`. Import `@testing-library/jest-dom/vitest` in the setup file. Change the Tauri window to width 900, height 650, `resizable: true`, `minWidth: 760`, and `minHeight: 560`.

- [ ] **Step 5: Verify and commit**

Run: `npm test -- src-ui/components/shell/AppShell.test.tsx && npm run build`

Expected: test PASS and production build succeeds.

```bash
git add package.json package-lock.json vite.config.ts src-tauri/tauri.conf.json src-ui/App.tsx src-ui/test src-ui/components/shell
git commit -m "feat: add shared application shell"
```

---

### Task 2: Add SQLite migrations and default account persistence

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/main.rs`
- Create: `src-tauri/src/trading/mod.rs`
- Create: `src-tauri/src/trading/error.rs`
- Create: `src-tauri/src/trading/models.rs`
- Create: `src-tauri/src/trading/migrations.rs`
- Create: `src-tauri/src/trading/repository.rs`

- [ ] **Step 1: Add the failing migration test**

```rust
// bottom of src-tauri/src/trading/migrations.rs
#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn migrates_empty_database_and_seeds_balanced_profile() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        let risk_bps: i64 = conn.query_row(
            "SELECT risk_per_trade_bps FROM risk_profiles WHERE active = 1", [], |r| r.get(0)
        ).unwrap();
        assert_eq!(version, 1);
        assert_eq!(risk_bps, 100);
    }
}
```

- [ ] **Step 2: Add dependencies and verify failure**

Add `rusqlite = { version = "0.32", features = ["bundled", "chrono", "backup"] }`, `rust_decimal = { version = "1", features = ["serde-with-str"] }`, `thiserror = "2"`, and dev dependency `tempfile = "3"`.

Run: `cd src-tauri && cargo test trading::migrations::tests::migrates_empty_database_and_seeds_balanced_profile`

Expected: FAIL because the trading module and `migrate` do not exist.

- [ ] **Step 3: Implement schema version 1**

Implement `migrate(&mut Connection)` as one transaction creating `accounts`, `instruments`, `trades`, `sell_allocations`, `market_bars`, `market_quotes`, `market_overrides`, and `risk_profiles` exactly as specified in the design. Use integer fen for account cash/fees, decimal text for prices, foreign keys with `ON DELETE RESTRICT`, `CHECK(quantity > 0)`, unique `(exchange, code)`, and unique market-bar keys. Seed an active profile with 100/2000/8000 basis points, ATR period 14, stop multiple `2`, target multiple `3`, then set `PRAGMA user_version = 1`.

- [ ] **Step 4: Add repository creation and state initialization**

```rust
// src-tauri/src/trading/mod.rs
pub mod error;
pub mod migrations;
pub mod models;
pub mod repository;

use repository::TradingRepository;
use std::sync::Arc;

pub struct TradingState {
    pub repository: Arc<TradingRepository>,
}
```

`TradingRepository::open(path)` must create the parent directory, enable foreign keys, run migrations, and wrap one connection in `Mutex<Connection>`. In `main.rs`, create `trading.sqlite3` beside `config.json` and manage `TradingState` independently from the existing NGA `AppState`.

- [ ] **Step 5: Add and pass account repository tests**

Test that `create_account("默认账户", 20_000_000)` succeeds once, returns fen unchanged, and a second active account returns `TradingError::AccountAlreadyExists`. Test reopening a temp-file database retains the account.

Run: `cd src-tauri && cargo test trading::`

Expected: all trading migration/repository tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/Cargo.toml src-tauri/src/main.rs src-tauri/src/trading
git commit -m "feat: add trading sqlite foundation"
```

---

### Task 3: Implement ATR, account aggregation and position sizing

**Files:**
- Create: `src-tauri/src/trading/calculations.rs`
- Modify: `src-tauri/src/trading/mod.rs`
- Modify: `src-tauri/src/trading/models.rs`

- [ ] **Step 1: Write failing ATR and sizing tests**

```rust
#[test]
fn computes_wilder_atr_from_fifteen_bars() {
    let bars = fixture_bars_with_true_ranges(&[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]);
    let atr = wilder_atr(&bars, 14).unwrap();
    assert_eq!(atr.round_dp(4).to_string(), "8.0000");
}

#[test]
fn suggestion_uses_tightest_limit_and_rounds_to_board_lot() {
    let input = SizingInput::from_strings("200000", "100", "2", "0", "0", "200000").unwrap();
    let result = suggested_quantity(&input, &RiskProfile::balanced()).unwrap();
    assert_eq!(result.quantity, 1000);
    assert_eq!(result.limiting_factor, SizingLimit::RiskBudget);
}
```

- [ ] **Step 2: Run tests to confirm failure**

Run: `cd src-tauri && cargo test trading::calculations`

Expected: FAIL because calculation functions are missing.

- [ ] **Step 3: Implement deterministic calculations**

Add `DailyBar`, `RiskProfile`, `SizingInput`, `SizingResult`, `SizingLimit`, `OpenLot`, `Position`, and `AccountSummary` types. Implement:

```rust
pub fn true_range(current: &DailyBar, previous_close: Decimal) -> Result<Decimal, TradingError>;
pub fn wilder_atr(bars: &[DailyBar], period: usize) -> Result<Decimal, TradingError>;
pub fn risk_prices(entry: Decimal, atr: Decimal, profile: &RiskProfile) -> Result<RiskPrices, TradingError>;
pub fn suggested_quantity(input: &SizingInput, profile: &RiskProfile) -> Result<SizingResult, TradingError>;
pub fn aggregate_position(lots: &[OpenLot], quote: Option<Decimal>) -> Result<Position, TradingError>;
pub fn account_summary(initial_cash_fen: i64, trades: &[Trade], positions: &[Position]) -> Result<AccountSummary, TradingError>;
```

Reject non-positive prices/ATR, unordered or duplicate bars, fewer than `period + 1` bars, and non-positive equity. Use `Decimal` throughout calculations; only round display values at DTO serialization.

- [ ] **Step 4: Add boundary tests**

Add tests for sample shortage, gap true range, cash/individual/total-position limiting factors, suggestion zero, 100-share rounding, partial-lot fee allocation, missing quote, and non-positive equity.

Run: `cd src-tauri && cargo test trading::calculations`

Expected: all calculation tests PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/trading/calculations.rs src-tauri/src/trading/models.rs src-tauri/src/trading/mod.rs
git commit -m "feat: add trading risk calculations"
```

---

### Task 4: Implement normalized market types and Tencent parsing

**Files:**
- Create: `src-tauri/src/trading/market/mod.rs`
- Create: `src-tauri/src/trading/market/types.rs`
- Create: `src-tauri/src/trading/market/tencent.rs`
- Create: `src-tauri/tests/fixtures/tencent_quote.txt`
- Create: `src-tauri/tests/fixtures/tencent_daily.json`
- Modify: `src-tauri/src/trading/mod.rs`

- [ ] **Step 1: Save minimal recorded fixtures and failing parser tests**

Fixtures must contain one Shanghai stock and one Shenzhen stock, with names replaced by stable test names but field positions preserved. Add tests:

```rust
#[test]
fn parses_batch_quote_and_preserves_market_identity() {
    let text = include_str!("../../../tests/fixtures/tencent_quote.txt");
    let quotes = parse_quotes(text, FIXED_NOW).unwrap();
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
```

- [ ] **Step 2: Verify failure**

Run: `cd src-tauri && cargo test trading::market::tencent`

Expected: FAIL because market types and parser do not exist.

- [ ] **Step 3: Implement symbols and parsers**

Define `Exchange`, `Symbol`, `MarketQuote`, `MarketBar`, `DataQuality`, and `MarketProviderError`. `Symbol::parse` requires an explicit exchange prefix at the domain boundary and rejects Beijing legacy 43/83/87 prefixes. Implement Tencent GBK quote parsing with minimum field count, positive price, provider timestamp, stale detection, and daily-bar parsing for front-adjusted bars. Keep endpoint construction in pure functions so it can be asserted without network.

- [ ] **Step 4: Add HTTP client behind an interface**

```rust
#[async_trait::async_trait]
pub trait MarketProvider: Send + Sync {
    fn name(&self) -> &'static str;
    async fn quotes(&self, symbols: &[Symbol]) -> Result<Vec<MarketQuote>, MarketProviderError>;
    async fn daily_bars(&self, symbol: &Symbol, count: usize) -> Result<Vec<MarketBar>, MarketProviderError>;
}
```

Add `async-trait = "0.1"` to Cargo dependencies. `TencentProvider` uses the existing `reqwest` stack, a 10-second timeout, browser-like user agent, batched quote URL, and no unbounded retry loop.

- [ ] **Step 5: Verify and commit**

Run: `cd src-tauri && cargo test trading::market::tencent`

Expected: parser, routing and URL tests PASS without network.

```bash
git add src-tauri/Cargo.toml src-tauri/src/trading src-tauri/tests/fixtures/tencent_*
git commit -m "feat: add Tencent market adapter"
```

---

### Task 5: Add Baidu fallback, cache and local ATR refresh

**Files:**
- Create: `src-tauri/src/trading/market/baidu.rs`
- Create: `src-tauri/src/trading/market/service.rs`
- Create: `src-tauri/tests/fixtures/baidu_daily.json`
- Modify: `src-tauri/src/trading/market/mod.rs`
- Modify: `src-tauri/src/trading/repository.rs`

- [ ] **Step 1: Write failing fallback test with fake providers**

```rust
#[tokio::test]
async fn falls_back_to_baidu_and_does_not_replace_cache_with_invalid_data() {
    let primary = FakeProvider::failing("tencent");
    let fallback = FakeProvider::with_bars("baidu", valid_bars());
    let service = test_service(primary, fallback);
    let result = service.refresh_daily_bars(&symbol("SH600519")).await.unwrap();
    assert_eq!(result.source, "baidu");
    assert_eq!(result.atr_period, 14);
    assert!(result.atr > Decimal::ZERO);
}
```

- [ ] **Step 2: Verify failure**

Run: `cd src-tauri && cargo test trading::market::service`

Expected: FAIL because fallback service is missing.

- [ ] **Step 3: Implement Baidu normalization and validation**

Parse `newMarketData.keys` plus semicolon-separated rows into normalized daily bars by field name, not hard-coded output order. Validate increasing unique dates, positive OHLC, `low <= open/close <= high`, and complete daily bars. Return a provider error rather than an empty success.

- [ ] **Step 4: Implement market service and cache methods**

`MarketService` receives primary/fallback providers, repository and a per-symbol in-flight map. Implement `refresh_quotes`, `refresh_daily_bars`, `effective_quote`, and `effective_atr`. Upsert only validated data. Automatic values are superseded by active manual overrides; return `MarketValueStatus::{Fresh, Cached, Stale, Manual}` with source and timestamp.

Set daily-bar refresh to fetch at least 120 bars, compute the latest complete 14-day Wilder ATR locally, and persist bars before exposing the computed result. If all sources fail, return the last valid cache as stale; if no cache exists, return `MarketDataUnavailable`.

- [ ] **Step 5: Test invalid cache replacement, deduplication and fallback**

Add tests proving malformed fallback data is rejected, existing good cache is retained, concurrent requests for the same symbol share one provider call, and manual overrides win.

Run: `cd src-tauri && cargo test trading::market`

Expected: all provider and service tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/trading/market src-tauri/src/trading/repository.rs src-tauri/tests/fixtures/baidu_daily.json
git commit -m "feat: add resilient market data service"
```

---

### Task 6: Implement transaction preflight, buy and opening-position workflow

**Files:**
- Create: `src-tauri/src/trading/service.rs`
- Modify: `src-tauri/src/trading/repository.rs`
- Modify: `src-tauri/src/trading/models.rs`
- Modify: `src-tauri/src/trading/mod.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Write failing service test**

```rust
#[test]
fn preflight_buy_returns_risk_details_and_save_revalidates() {
    let service = seeded_service();
    let draft = buy_draft("SH600519", "100.00", 1000, "2026-08-01");
    let preflight = service.preflight(&draft).unwrap();
    assert_eq!(preflight.risk.stop_price, "96.00");
    assert!(!preflight.confirmation_token.is_empty());
    let trade = service.save_trade(draft, preflight.confirmation_token).unwrap();
    assert_eq!(trade.quantity, 1000);
    assert_eq!(service.positions().unwrap()[0].quantity, 1000);
}
```

- [ ] **Step 2: Verify failure**

Run: `cd src-tauri && cargo test trading::service::tests::preflight_buy`

Expected: FAIL because `TradingService` does not exist.

- [ ] **Step 3: Implement use-case DTOs and preflight**

Define `TradeKind::{Opening, Buy, Sell}`, `TradeDraft`, `PreflightResult`, `BlockingIssue`, `DisciplineWarning`, `RiskPreview`, and `SavedTrade`. Opening trades create lots but do not require an ATR; buys require an effective ATR and quote/date status. Preflight computes risk prices, suggested quantity and warnings for individual/total/risk/cash constraints.

Generate a short-lived confirmation token from a canonical draft plus current account/rule version. On save, recompute the preflight inside the repository lock and reject a stale or mismatched token. Save the complete rule snapshot and confirmed warning codes.

- [ ] **Step 4: Implement atomic repository save and derived queries**

Within one SQLite transaction, upsert the instrument and insert the trade. Add queries for open lots, positions, journal and account summary. Do not persist positions. Opening and buy trades must immediately appear as derived lots after commit.

Change `TradingState` to hold `Arc<TradingService>`. In `main.rs`, construct `TencentProvider`, `BaiduProvider`, `MarketService`, and `TradingService` once during setup and manage that state. Provider clients share one configured `reqwest::Client`; commands must not create clients or repositories per invocation.

- [ ] **Step 5: Add invalid and warning tests**

Cover negative/zero values, non-board-lot buy warning, insufficient cash warning, stale market warning, confirmed warning persistence, stale token rejection, and rollback after an injected repository error.

Run: `cd src-tauri && cargo test trading::service`

Expected: all preflight and buy/opening tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/trading src-tauri/src/main.rs
git commit -m "feat: add trade preflight and buy workflow"
```

---

### Task 7: Implement sell FIFO allocation and realized P&L

**Files:**
- Modify: `src-tauri/src/trading/service.rs`
- Modify: `src-tauri/src/trading/repository.rs`
- Modify: `src-tauri/src/trading/calculations.rs`
- Modify: `src-tauri/src/trading/models.rs`

- [ ] **Step 1: Write failing FIFO and partial-sale tests**

```rust
#[test]
fn proposes_fifo_but_saves_valid_user_allocation() {
    let service = service_with_two_lots(500, 700);
    let draft = sell_draft("SH600519", "120.00", 600);
    let preflight = service.preflight(&draft).unwrap();
    assert_eq!(preflight.allocations, vec![(first_lot_id(), 500), (second_lot_id(), 100)]);
    let adjusted = vec![(first_lot_id(), 100), (second_lot_id(), 500)];
    service.save_sell(draft, adjusted, preflight.confirmation_token).unwrap();
    assert_eq!(service.positions().unwrap()[0].quantity, 600);
}
```

- [ ] **Step 2: Verify failure**

Run: `cd src-tauri && cargo test trading::service::tests::proposes_fifo`

Expected: FAIL because sell allocation is incomplete.

- [ ] **Step 3: Implement FIFO proposal and allocation validation**

Sort lots by trade date then ID. Allocate until the requested sell quantity is met. Validate adjusted allocation IDs belong to the symbol/account, each quantity is positive and within remaining lot quantity, no lot appears twice, and total allocation equals sell quantity. Selling more than the position is a blocking error.

- [ ] **Step 4: Implement realized P&L and transactional save**

Insert the sell trade and all allocations in one transaction. Allocate original buy fee proportionally by sold shares, apply sell fee once, and expose realized P&L per sell and in journal totals. Ensure open-lot queries subtract allocations rather than mutating buy records.

- [ ] **Step 5: Verify edge cases and commit**

Add tests for partial sale, full close, oversell, duplicate allocation, non-conserving allocation, same-day deterministic ordering and fee rounding conservation.

Run: `cd src-tauri && cargo test trading::service trading::calculations`

Expected: all sell and calculation tests PASS.

```bash
git add src-tauri/src/trading
git commit -m "feat: add sell lot allocation workflow"
```

---

### Task 8: Expose typed Tauri commands and frontend trading store

**Files:**
- Create: `src-tauri/src/trading_commands.rs`
- Modify: `src-tauri/src/main.rs`
- Create: `src-ui/types/trading.ts`
- Create: `src-ui/lib/tradingBindings.ts`
- Create: `src-ui/lib/tradingStore.ts`
- Create: `src-ui/lib/tradingStore.test.ts`

- [ ] **Step 1: Write failing store test with mocked bindings**

```ts
it('loads dashboard data as one coherent refresh', async () => {
  vi.mocked(api.getDashboard).mockResolvedValue(dashboardFixture);
  await useTradingStore.getState().loadDashboard();
  expect(useTradingStore.getState().dashboard).toEqual(dashboardFixture);
  expect(useTradingStore.getState().error).toBeNull();
});
```

- [ ] **Step 2: Verify failure**

Run: `npm test -- src-ui/lib/tradingStore.test.ts`

Expected: FAIL because trading bindings/store do not exist.

- [ ] **Step 3: Add Rust commands**

Expose commands: `trading_get_status`, `trading_create_account`, `trading_get_dashboard`, `trading_get_positions`, `trading_get_journal`, `trading_get_risk_profile`, `trading_update_risk_profile`, `trading_preflight_trade`, `trading_save_trade`, `trading_refresh_market`, `trading_set_market_override`, and `trading_clear_market_override`. Each command maps `TradingError` to `CommandError` and delegates to `TradingService`; register all commands in `main.rs` without changing NGA handlers.

- [ ] **Step 4: Add exact TypeScript DTOs and invokes**

Mirror Rust camelCase DTO fields in `types/trading.ts`. `tradingBindings.ts` contains one typed `invoke` wrapper per command. Keep raw invoke names in this file only.

- [ ] **Step 5: Implement isolated Zustand store**

State contains `status`, `dashboard`, `positions`, `journal`, `riskProfile`, loading flags, `error`, and actions matching the use cases. A successful save reloads dashboard, positions and journal. A failed action preserves prior successful data and stores the structured error.

- [ ] **Step 6: Verify and commit**

Run: `cd src-tauri && cargo test && cd .. && npm test -- src-ui/lib/tradingStore.test.ts && npm run build`

Expected: Rust tests, store test and build PASS.

```bash
git add src-tauri/src/main.rs src-tauri/src/trading_commands.rs src-ui/types src-ui/lib/tradingBindings.ts src-ui/lib/tradingStore.ts src-ui/lib/tradingStore.test.ts
git commit -m "feat: expose trading command boundary"
```

---

### Task 9: Build trading navigation, account setup and overview

**Files:**
- Create: `src-ui/components/trading/TradingLayout.tsx`
- Create: `src-ui/components/trading/AccountSetup.tsx`
- Create: `src-ui/components/trading/OverviewPage.tsx`
- Create: `src-ui/components/trading/TradingLayout.test.tsx`
- Modify: `src-ui/App.tsx`

- [ ] **Step 1: Write failing navigation/account test**

```tsx
it('shows setup before initialization and overview after account creation', async () => {
  render(<TradingLayout />);
  expect(await screen.findByRole('heading', { name: '初始化交易账户' })).toBeInTheDocument();
  await userEvent.type(screen.getByLabelText('初始资金'), '200000');
  await userEvent.click(screen.getByRole('button', { name: '创建账户' }));
  expect(await screen.findByRole('heading', { name: '交易概览' })).toBeInTheDocument();
});
```

- [ ] **Step 2: Verify failure**

Run: `npm test -- src-ui/components/trading/TradingLayout.test.tsx`

Expected: FAIL because trading components do not exist.

- [ ] **Step 3: Implement layout and account setup**

Render account setup when `status.initialized` is false. Validate initial cash as positive with at most two decimals, convert yuan to fen in the binding helper, and prevent duplicate submission. After creation load dashboard.

Add accessible bottom navigation buttons named `概览`, `持仓`, `日志`, and `规则`; keep the selected page in component state. Render the overview with account metrics, data freshness, discipline warnings, recent trades, `记录交易`, and `刷新行情` actions.

- [ ] **Step 4: Connect app shell and preserve NGA**

Replace the temporary trading placeholder in `App.tsx` with `TradingLayout`. Verify existing `Content`, `Settings`, `LoginWebView`, tray settings event and login flow remain wired exactly once.

- [ ] **Step 5: Verify and commit**

Run: `npm test -- src-ui/components/shell/AppShell.test.tsx src-ui/components/trading/TradingLayout.test.tsx && npm run build`

Expected: shell and trading layout tests PASS; build succeeds.

```bash
git add src-ui/App.tsx src-ui/components/trading
git commit -m "feat: add trading overview experience"
```

---

### Task 10: Build positions, trade preflight and lot allocation UI

**Files:**
- Create: `src-ui/components/trading/PositionsPage.tsx`
- Create: `src-ui/components/trading/PositionDetail.tsx`
- Create: `src-ui/components/trading/TradeForm.tsx`
- Create: `src-ui/components/trading/LotAllocationEditor.tsx`
- Create: `src-ui/components/trading/TradeForm.test.tsx`
- Modify: `src-ui/components/trading/TradingLayout.tsx`

- [ ] **Step 1: Write failing preflight-confirmation test**

```tsx
it('requires explicit confirmation for discipline warnings', async () => {
  render(<TradeForm mode="buy" onClose={vi.fn()} />);
  await fillValidBuy(userEvent.setup());
  await userEvent.click(screen.getByRole('button', { name: '预检交易' }));
  expect(await screen.findByText('将超过个股仓位上限')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: '确认并保存' })).toBeDisabled();
  await userEvent.click(screen.getByLabelText('我确认忽略以上警告'));
  expect(screen.getByRole('button', { name: '确认并保存' })).toBeEnabled();
});
```

- [ ] **Step 2: Verify failure**

Run: `npm test -- src-ui/components/trading/TradeForm.test.tsx`

Expected: FAIL because the trade UI is missing.

- [ ] **Step 3: Implement positions and details**

Display symbol/name, quantity, weighted cost, quote, market value, unrealized P&L, ATR date/source and risk state. Clearly label `Fresh`, `Cached`, `Stale`, and `Manual`. Position detail lists open lots and their stop/target values, and opens a sell form scoped to the symbol.

- [ ] **Step 4: Implement opening/buy/sell form**

Use one form with mode-specific fields. Require symbol, date, price, quantity and optional fee/reason/plan/review. First submit calls preflight only. Show blocking issues separately from warnings, plus ATR, stop, target, suggested quantity and limiting factor. Save requires a current confirmation token and explicit checkbox when warnings exist.

For sells, render `LotAllocationEditor` initialized from FIFO proposal. Keep a visible allocated/required total; prevent save until exact conservation. On successful save close the form and refresh store data.

- [ ] **Step 5: Add unsaved-change protection**

While the form is dirty, intercept modal close, trading sub-navigation changes, primary-module changes, and `beforeunload`. Present one confirmation dialog; clear the guard after save or explicit discard.

- [ ] **Step 6: Verify and commit**

Add tests for blocking errors, no-warning direct save, stale token response, FIFO adjustment totals, manual market status, and unsaved close confirmation.

Run: `npm test -- src-ui/components/trading/TradeForm.test.tsx && npm run build`

Expected: trade form tests PASS and build succeeds.

```bash
git add src-ui/components/trading src-ui/lib/tradingStore.ts
git commit -m "feat: add position and trade workflows"
```

---

### Task 11: Build journal, rules and market refresh settings

**Files:**
- Create: `src-ui/components/trading/JournalPage.tsx`
- Create: `src-ui/components/trading/RulesPage.tsx`
- Create: `src-ui/components/trading/TradingSettings.tsx`
- Create: `src-ui/components/trading/RulesPage.test.tsx`
- Modify: `src-ui/components/trading/TradingLayout.tsx`
- Modify: `src-ui/components/Settings.tsx`

- [ ] **Step 1: Write failing rules-history test**

```tsx
it('updates future rules without changing a historical snapshot', async () => {
  render(<RulesPage />);
  expect(screen.getByLabelText('单笔风险上限')).toHaveValue(1);
  await userEvent.clear(screen.getByLabelText('单笔风险上限'));
  await userEvent.type(screen.getByLabelText('单笔风险上限'), '0.5');
  await userEvent.click(screen.getByRole('button', { name: '保存规则' }));
  expect(api.updateRiskProfile).toHaveBeenCalledWith(expect.objectContaining({ riskPerTradePct: '0.5' }));
  expect(journalFixture[0].riskSnapshot.riskPerTradePct).toBe('1');
});
```

- [ ] **Step 2: Verify failure**

Run: `npm test -- src-ui/components/trading/RulesPage.test.tsx`

Expected: FAIL because pages do not exist.

- [ ] **Step 3: Implement journal and rule forms**

Journal filters locally loaded entries by symbol, kind and inclusive date range. Detail view displays reasons, plan, review, confirmed warnings, allocations and immutable rule snapshot. Rules page edits risk %, individual %, total %, ATR period, stop multiple and target multiple with cross-field validation (`individual <= total <= 100`, positive ATR/multiples).

- [ ] **Step 4: Add trading settings and scheduled refresh**

Add a trading section to Settings for quote refresh interval, default 60 seconds and allowed 30–600. In `TradingLayout`, refresh only while trading is active and `document.visibilityState === 'visible'`; refresh immediately on entry and listen for the existing tray `refresh` event. Do not cause NGA refresh listeners to fire twice.

Expose manual override set/clear controls per symbol, showing effective source and date.

- [ ] **Step 5: Verify and commit**

Run: `npm test -- src-ui/components/trading src-ui/components/shell && npm run build`

Expected: all trading/shell tests PASS and build succeeds.

```bash
git add src-ui/components/trading src-ui/components/Settings.tsx
git commit -m "feat: add trading journal and rules"
```

---

### Task 12: Add backup/restore, regression coverage and final verification

**Files:**
- Modify: `src-tauri/src/trading/repository.rs`
- Modify: `src-tauri/src/trading/service.rs`
- Modify: `src-tauri/src/trading_commands.rs`
- Modify: `src-ui/lib/tradingBindings.ts`
- Modify: `src-ui/components/trading/TradingSettings.tsx`
- Create: `src-tauri/tests/trading_backup.rs`
- Create: `src-ui/App.test.tsx`
- Modify: `README.md`
- Modify: `.gitignore`

- [ ] **Step 1: Write failing backup round-trip integration test**

```rust
#[test]
fn backup_restore_round_trip_preserves_trades_and_creates_safety_copy() {
    let env = TestDatabase::new();
    env.seed_account_and_trade();
    let backup = env.service.export_backup(env.export_dir()).unwrap();
    env.service.delete_all_for_test().unwrap();
    let result = env.service.restore_backup(&backup).unwrap();
    assert_eq!(env.service.journal().unwrap().len(), 1);
    assert!(result.pre_restore_backup.exists());
}
```

- [ ] **Step 2: Verify failure**

Run: `cd src-tauri && cargo test --test trading_backup`

Expected: FAIL because backup operations are absent.

- [ ] **Step 3: Implement safe backup and restore**

Use `rusqlite::backup::Backup` (enabled in Task 2) for both the requested export and timestamped pre-restore safety copy. `TradingRepository` must retain its database path and provide a closure that holds the connection mutex for the full operation. Restore must: open the candidate read-only, validate the SQLite header implicitly by opening it, check `PRAGMA user_version <= 1`, require `PRAGMA integrity_check = 'ok'`, create the safety copy, copy the candidate into the live connection through `Backup::new`, rerun migrations, and return both paths. Reject invalid or newer databases before creating or changing live state.

Expose `trading_export_backup` and `trading_restore_backup` commands using explicit user-selected paths from Tauri dialogs or validated paths supplied by the UI. Add the required dialog plugin/capability only if the implementation uses native dialogs.

- [ ] **Step 4: Add frontend backup controls and app regression test**

Trading settings provides `导出备份` and `恢复备份`; restore requires confirmation and reloads all trading state. `App.test.tsx` mocks Tauri APIs and verifies NGA content renders initially, settings opens once, switching to trading works, and switching back preserves NGA access.

- [ ] **Step 5: Document runtime behavior and ignore visual sessions**

Update README with trading features, data-source caveat, local database/backup location, manual override, and development/test commands. Add `.superpowers/` to `.gitignore`; do not delete the user's existing visual session files.

- [ ] **Step 6: Run complete verification**

Run:

```bash
cd src-tauri && cargo fmt --check && cargo test
cd .. && npm test && npm run build
```

Expected: formatting check passes; all Rust and React tests pass; TypeScript/Vite production build succeeds.

Run the ignored real-network smoke test manually:

```bash
cd src-tauri && cargo test market_network_smoke -- --ignored --nocapture
```

Expected: returns a positive quote and at least 15 valid daily bars for one Shanghai and one Shenzhen fixture symbol. If an upstream endpoint is unavailable, record the provider error and verify automatic fallback rather than weakening parser validation.

- [ ] **Step 7: Perform desktop smoke test**

Run: `npm run tauri:dev`

Verify manually:

1. NGA login/settings/refresh still work.
2. Account can be initialized.
3. Quote and ATR show source/time.
4. Opening position, warned buy, FIFO sell and adjusted sell all save correctly.
5. Dashboard, position and journal totals agree.
6. Rule edits do not change historical snapshots.
7. Simulated provider failure shows cache/manual fallback.
8. Backup/restore round trip succeeds.

- [ ] **Step 8: Commit**

```bash
git add .gitignore README.md src-tauri src-ui package.json package-lock.json
git commit -m "feat: complete trading assistant v1"
```

---

## Completion criteria

- Every task commit exists in order and contains only its scoped files.
- `cargo fmt --check`, `cargo test`, `npm test`, and `npm run build` pass from a clean checkout.
- No live-network call is required for automated tests.
- NGA features pass the regression smoke test.
- Positions and P&L are derived from trades and allocations, never edited snapshots.
- Invalid market data never replaces valid cache; source/time/quality is visible.
- Automatic market failure degrades to cache and then explicit manual override.
- Historical trades retain their original risk snapshot and confirmed warnings.
