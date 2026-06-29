# Rust Port Guide — Ghaith Engines (H1 + H4)

This document describes how to port both engines in this repo to idiomatic Rust:
- `src/engine.js` (Engine H1 — Setup-1 Intraday, LL-005)
- `src/engine-h4.js` (Engine H4 — Weekly breakout, v2 Senin-only)

## Module layout (proposed)

```
ghaith-engine/
├── Cargo.toml
├── src/
│   ├── lib.rs              # public exports
│   ├── types.rs            # Candle, Analysis, Decision, TradeResult, Params, H4Signal
│   ├── params.rs           # load_params() from JSON (H1 + H4)
│   ├── time_utils.rs       # utc_parts(), same_day(), is_monday(), friday_close_ms()
│   ├── pivot.rs            # pivot_indices() — shared by H1 and H4
│   ├── zone.rs             # find_zone_candle(), find_proxy_zone()
│   ├── signal.rs           # detect_signals() — H4 weekly break-solid detection
│   ├── entry.rs            # entry plan formation (fib 0.618, SL, TP ladder)
│   ├── backtest.rs         # simulate_trade() — TP ladder, BE+ sl_plus, next_swing_fwd
│   ├── bias.rs             # detect_bias() — H1 only (H4 doesn't gate on bias)
│   ├── breaksolid.rs       # GATE-2 logic, breaksolid confirmation (H1)
│   ├── skip_rules.rs       # rule_matches(), fingerprint signatures (H1)
│   ├── runner_h1.rs        # binary entry point: H1 case folder → analysis.json
│   └── runner_h4.rs        # binary entry point: H4 case folder → per-signal results
└── tests/
    └── fixtures/
        ├── case-2720/      # H1 sample case
        └── case-0026/      # H4 sample case (Senin 2004-07-19, WIN_FULL +38.4p)
```

## Type definitions (start here)

```rust
// types.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    pub time: String,    // ISO 8601 UTC, also parse to ms
    pub ms: i64,         // ms since epoch (UTC)
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

// ===== Engine H1 params (LL-005) =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamsH1 {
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
    pub major_lookback: usize,          // 200,
}

// ===== Engine H4 params (v2) =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamsH4 {
    pub fib_entry: f64,                 // 0.618
    pub fib_tp1: f64,                   // -0.55
    pub sl_pips_fixed: f64,             // 100 (HARD-LOCKED, mirror H1)
    pub sl_locked: bool,
    pub sl_plus_pips: f64,              // 3
    pub lot: f64,                       // 0.02
    pub wick_window: usize,             // 24 (24 H4 candles = 4 days)
    pub peak_k: usize,                  // 2
    pub pip: f64,                       // 0.10 (H4 pip, NOT 0.05 like H1)
    pub proxy_zone_hour_utc: u32,       // 8 (Senin 08:00-12:00 PROXY)
    pub friday_close_hour_utc: u32,     // 20 (lifetime cap),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    Trade,
    Wait,
    NoTrade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeResult {
    Win,                  // legacy single-result (H1)
    WinFull,              // H4: TP1 + TP_final or direct TP_final
    WinPartial,           // H4: TP1 then SL BE+3
    Loss,
    EntryNotTriggered,    // H1 legacy
    NoFill,               // H4: entry limit never touched
    NoSwing,              // H4: fill but no forward pivot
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

// ===== H4-specific signal result =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct H4Signal {
    pub dir: String,             // "buy" | "sell"
    pub wick_idx: usize,
    pub confirm_idx: usize,
    pub wick_time: String,
    pub confirm_time: String,
    pub entry: Option<f64>,
    pub zone_lo: f64,
    pub zone_hi: f64,
    pub zone_width: f64,
    pub outcome: TradeResult,
    pub net_pips: f64,
    pub pips_a: f64,             // Leg A (TP1 or single close)
    pub pips_b: f64,             // Leg B (TP_final runner) or BE+3 partial
    pub exit_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct H4Analysis {
    pub case_id: String,
    pub is_monday: bool,         // false = non-Senin, signals=[]
    pub zone_proxy: bool,        // true if Senin 04:00 candle missing, used 08:00-12:00
    pub zone_lo: Option<f64>,
    pub zone_hi: Option<f64>,
    pub zone_width: Option<f64>,
    pub signals: Vec<H4Signal>,
}
```

## Constants

```rust
// lib.rs

// Engine H1 constants
pub const PIP_H1: f64 = 0.05;           // XAUUSD H1: 1 pip = $0.05 move
pub const SL_FIXED_PIPS: f64 = 100.0;   // hard-locked, never widen (both engines)
pub const PARTIAL_CLOSE_FRACTION: f64 = 0.5;
pub const ROLLOVER_DAYS: i64 = 7;        // H1 pending-order lifetime

// Engine H4 constants
pub const PIP_H4: f64 = 0.10;           // XAUUSD H4: 1 pip = $0.10 move (different from H1!)
pub const WICK_WINDOW_H4: usize = 24;    // 24 H4 candles = 4 days confirmation
pub const PEAK_K_H4: usize = 2;          // swing pivot beats 2 candles each side
```

## Function-by-function mapping

| JS function | Rust module | Notes |
|---|---|---|
| H1: `loadParams()` | `params::load_h1()` | Use `serde_json` |
| H4: hardcoded PARAMS | `params::load_h4()` | Load from `config/params-h4.json` |
| `round2(v)` | `f64::round() * 100.0 / 100.0` | Or `format!("{:.2}", v).parse()` |
| `utcParts(ms)` | `time_utils::utc_parts()` | chrono or `time` crate |
| `sameDay(a, b)` | `time_utils::same_day()` | Compare (y, mo, d) tuples |
| `isMonday(ms)` | `time_utils::is_monday()` | H4 only |
| `fridayCloseMs(anchorMs)` | `time_utils::friday_close_ms()` | H4 only |
| `pivotIndices(arr, k, type)` | `pivot::pivot_indices()` | Pure function, shared |
| H4: `findZoneCandle()` | `zone::find_zone_candle()` | H4 only |
| H4: `findProxyZone()` | `zone::find_proxy_zone()` | H4 only |
| H4: `detectSignals()` | `signal::detect_signals()` | H4 only (24-candle confirm) |
| H4: `computeLevels()` | `entry::compute_levels_h4()` | Pure function |
| H4: `simulateTrade()` | `backtest::simulate_trade_h4()` | TP ladder + same-candle bug fix |
| H1: `detectBias()` | `bias::detect_bias()` | H1 only |
| H1: GATE-2 logic | `breaksolid::validate()` | H1 only |
| H1: `ruleMatches()` | `skip_rules::matches()` | H1 only |
| H1: `signatureFromAnalysis()` | Derive `Hash` on `EntryPlan` | H1 only |
| H1: `analyzeCase()` | `runner_h1::analyze_case()` | Side-effecting (read+write) |
| H4: `analyzeCase()` | `runner_h4::analyze_case()` | Side-effecting (read+write) |

## Pitfalls during port

1. **PIP definition differs per engine**:
   - H1: `PIP = 0.05` (1 pip = $0.05 move)
   - H4: `PIP = 0.10` (1 pip = $0.10 move)
   - NOT 0.0001 like forex majors. Don't apply forex pip math.

2. **Floating-point equality**: Use `approx` crate or epsilon comparison for fib levels (0.618 != 0.6179999...).

3. **Optional chaining**: Avoid `?.` patterns. Use `match` or `map(...).transpose()`.

4. **JSON I/O**: Use `serde_json` + `tokio::fs` for async; for backtest batch, sync is fine.

5. **Time zones**: All timestamps are UTC ms. Be careful when converting to `NaiveDateTime` vs `DateTime<Utc>`.

6. **Hard-locked SL**: `sl_pips_fixed = 100.0` is NOT user-tunable in BOTH engines. Enforce in `Params::validate()`:

```rust
impl ParamsH1 {
    pub fn validate(&self) -> Result<(), String> {
        if self.sl_locked && self.sl_pips_fixed != 100.0 {
            return Err("H1 SL is hard-locked at 100 pips".into());
        }
        if !self.fib_entry_allowed.contains(&self.fib_entry) {
            return Err(format!("fib_entry {} not in allowed list", self.fib_entry));
        }
        Ok(())
    }
}

impl ParamsH4 {
    pub fn validate(&self) -> Result<(), String> {
        if self.sl_locked && self.sl_pips_fixed != 100.0 {
            return Err("H4 SL is hard-locked at 100 pips".into());
        }
        if self.pip != 0.10 {
            return Err("H4 pip must be 0.10 (matches $10 SL / 100p)".into());
        }
        Ok(())
    }
}
```

7. **H4 same-candle bug fix**: When both TP1 and TP_final hit on the same candle pre-TP1, classify as `WinFull` (better exit) — NOT `WinPartial`. See `src/engine-h4.js` line ~270.

8. **H4 Senin-only**: Non-Monday anchors return empty `signals[]` with `is_monday: false`. Don't iterate signal detection for non-Senin.

## Validation strategy

1. **Unit tests per engine**:
   - H1: Port 5-10 known cases (e.g. case-2720, case-1058, case-1525). Assert Rust output === JS output.
   - H4: Port Senin case-0026 (2004-07-19, WIN_FULL +38.4p) as primary fixture. Also case-0001 (WIN_PARTIAL_BE) and a LOSS case.

2. **Property test**: Generate 100 random mini-scenarios (1-3 candles), compare Rust vs JS verdict.

3. **Full backtest parity**:
   - H1: Run Rust on all 5,637 cases. Verify:
     - Total WIN + LOSS + NT = 5,637
     - WR within ±0.5pp of 88.23%
     - NET pips within ±5% of +273,292.6
   - H4: Run Rust on all 5,622 cases (Senin-only effective). Verify:
     - Total signals = 830
     - WR within ±0.5pp of 95.03%
     - NET pips within ±5% of +174,399.2

4. **Regression on key cases**:
   - H1: case-1525 (partial-TP), case-1730 (reversal), case-2720 (ENT).
   - H4: case-0026 (Senin 2004-07-19, WIN_FULL TP1+TP_final same candle, +38.4p).

## Out of scope (for now)

- Live MT5 bridge (Rust `mt5` crate later)
- Real-time tick data
- Telegram reporting bot
- Equity ledger integration

## References

### Engine H1
- Method spec: `docs/method.md` (Setup-1 H1 Intraday, Ghaith v1)
- Engine code: `src/engine.js`
- Final params: `config/params.json` (LL-005)
- Backtest report: see Ghaith-Agent repo (`reports/ent-reeval-20260624.json`)

### Engine H4
- Method spec: `docs/method-h4.md` (Weekly Setup-1, Senin-only, Ghaith v2)
- Engine code: `src/engine-h4.js`
- Final params: `config/params-h4.json`
- Backtest report: see Ghaith-Agent repo (`logs/h4-weekly-sim-results-v2.json`)
- Sample WIN chart: `logs/h4-weekly-chart-0026-v2.png` (Senin 2004-07-19, +38.4p)