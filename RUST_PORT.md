# Rust Port Guide — Ghaith Setup-1 Engine

This document describes how to port `src/engine.js` (and helpers) to idiomatic Rust.

## Module layout (proposed)

```
ghaith-engine/
├── Cargo.toml
├── src/
│   ├── lib.rs              # public exports
│   ├── types.rs            # Candle, Analysis, Decision, TradeResult, Params
│   ├── params.rs           # load_params() from JSON
│   ├── bias.rs             # detect_bias(), pivot_indices()
│   ├── breaksolid.rs       # GATE-2 logic, breaksolid confirmation
│   ├── entry.rs            # entry plan formation (fib 0.618, SL, TP ladder)
│   ├── backtest.rs         # simulate_trade() — TP ladder, BE+ sl_plus
│   ├── skip_rules.rs       # rule_matches(), fingerprint signatures
│   └── runner.rs           # binary entry point: read chart-data/case-*/, write analysis.json
└── tests/
    └── fixtures/
        └── case-2720/      # sample case for unit tests
```

## Type definitions (start here)

```rust
// types.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    pub time: i64,        // ms since epoch (UTC)
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Params {
    pub fib_entry: f64,                 // 0.618 (locked)
    pub fib_entry_allowed: Vec<f64>,    // [0.618, 0.788, 0.886, 1.0]
    pub fib_tp1: f64,                   // -0.55
    pub sl_pips_fixed: f64,             // 100 (HARD-LOCKED)
    pub sl_locked: bool,
    pub sl_plus_pips: f64,              // 3
    pub lot: f64,                       // 0.02
    pub wick_window: usize,             // 24 (LL-005)
    pub peak_k: usize,                  // 2
    pub wick_lookback: usize,           // 24
    pub enable_entry_2: bool,           // false (archived)
    pub pivot_enabled: bool,            // false
    pub reversal_no_reclaim: bool,      // false (LL-005 dropped)
    pub reversal_reclaim_window: usize, // 6
    pub reversal_one_shot_guard: bool,  // false (LL-005 dropped)
    pub major_k: usize,                 // 5
    pub major_lookback: usize,          // 200
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    Trade,
    Wait,
    NoTrade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeResult {
    Win,
    Loss,
    EntryNotTriggered,
    OpenOrExpired,
    NoTrade,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub case_id: String,
    pub decision: Decision,
    pub bias: String,            // "bullish" | "bearish" | "sideways"
    pub opening_zone: Option<(f64, f64)>,  // (low, high)
    pub entries: Vec<EntryPlan>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryPlan {
    pub entry_type: String,      // "buy_limit" | "sell_limit"
    pub direction: String,       // "long" | "short"
    pub entry_price: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub tp1: f64,
    pub tp_final: f64,
    pub fill_after_time: Option<i64>,
    pub result: TradeResult,
    pub net_pips: Option<f64>,
}
```

## Constants

```rust
// lib.rs
pub const PIP: f64 = 0.05;           // XAUUSD: 1 pip = $0.05 move
pub const SL_FIXED_PIPS: f64 = 100.0;  // hard-locked, never widen
pub const PARTIAL_CLOSE_FRACTION: f64 = 0.5;
pub const ROLLOVER_DAYS: i64 = 7;     // pending-order lifetime (post-LL-004)
```

## Function-by-function mapping

| JS function | Rust module | Notes |
|---|---|---|
| `loadParams()` | `params::load()` | Use `serde_json` |
| `loadActiveSkipRules()` | `skip_rules::load()` | Empty Vec if file missing |
| `round2(v)` | `f64::round() * 100.0 / 100.0` | Or `format!("{:.2}", v).parse()` |
| `utcParts(ms)` | `chrono::DateTime::from_timestamp_millis(ms)` | Or `time` crate |
| `sameDay(a, b)` | Compare `(y, mo, d)` tuples | |
| `pivotIndices(arr, k, type)` | `bias::pivot_indices()` | Pure function, easy port |
| `detectBias(candles)` | `bias::detect_bias()` | Pure function |
| `ruleMatches(rule, plan)` | `skip_rules::matches()` | Pure function |
| `signatureFromAnalysis(plan)` | Derive `Hash` on `EntryPlan` | |
| `analyzeCase(caseDir, opts)` | `runner::analyze_case()` | Side-effecting (read+write) |

## Pitfalls during port

1. **PIP definition**: XAUUSD PIP = 0.05, NOT 0.0001 like forex majors. Don't apply forex pip math.

2. **Floating-point equality**: Use `approx` crate or epsilon comparison for fib levels (0.618 != 0.6179999...).

3. **Optional chaining**: Avoid `?.` patterns. Use `match` or `map(...).transpose()`.

4. **JSON I/O**: Use `serde_json` + `tokio::fs` for async; for backtest batch, sync is fine.

5. **Time zones**: All timestamps are UTC ms. Be careful when converting to `NaiveDateTime` vs `DateTime<Utc>`.

6. **Hard-locked SL**: `sl_pips_fixed = 100.0` is NOT user-tunable. Enforce in `Params::validate()`:

```rust
impl Params {
    pub fn validate(&self) -> Result<(), String> {
        if self.sl_locked && self.sl_pips_fixed != 100.0 {
            return Err("SL is hard-locked at 100 pips".into());
        }
        if !self.fib_entry_allowed.contains(&self.fib_entry) {
            return Err(format!("fib_entry {} not in allowed list", self.fib_entry));
        }
        Ok(())
    }
}
```

## Validation strategy

1. **Unit tests**: Port 5-10 known cases (e.g. case-2720, case-1058, case-1525). Assert Rust output === JS output for same input.

2. **Property test**: Generate 100 random mini-scenarios (1-3 candles), compare Rust vs JS verdict.

3. **Full backtest parity**: Run Rust engine on all 5,637 cases. Verify:
   - Total WIN + LOSS + NT = 5,637
   - WR within ±0.5pp of 88.23%
   - NET pips within ±5% of +273,292.6

4. **Regression on key cases**: case-1525 (partial-TP), case-1730 (reversal), case-2720 (ENT).

## Out of scope (for now)

- Live MT5 bridge (Rust `mt5` crate later)
- Real-time tick data
- Telegram reporting bot
- Equity ledger integration

## References

- Method spec: `docs/method.md` (Setup-1 H1 Intraday, Ghaith v1)
- Engine code: `src/engine.js`
- Final params: `config/params.json` (LL-005)
- Backtest report: see Ghaith-Agent repo (`reports/ent-reeval-20260624.json`)