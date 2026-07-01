# Rust Port Guide — Ghaith Engines (H1 + H4 + M5 + M15 + BS-H4)

This document describes how to port all engines in this repo to idiomatic Rust:
- `src/engine.js` (Engine H1 — Setup-1 Intraday, LL-005)
- `src/engine-h4.js` (Engine H4 — Weekly breakout, v2 Senin-only)
- `src/engine-m5.js` (Engine M5 — Per-hour box, v2 carry-forward 24h)
- `src/engine-m15.js` (Engine M15 — Per-4H box, v2 carry-forward 24h)
- `src/engine-bs-h4.js` (Engine BS-H4 — Breaksolid H4, wick SL + swing TP)
- `src/engine-bs-h1.js` (Engine BS-H1 — Breaksolid H1, wick SL + swing TP)
- `src/engine-bs-m30.js` (Engine BS-M30 — Breaksolid M30, wick SL + swing TP)
- `src/engine-bs-m15.js` (Engine BS-M15 — Breaksolid M15, wick SL + swing TP)

## Module layout (proposed)

```
ghaith-engine/
├── Cargo.toml
├── src/
│   ├── lib.rs              # public exports
│   ├── types.rs            # Candle, Analysis, Decision, TradeResult, Params, H4Signal, M5Signal, M15Signal
│   ├── params.rs           # load_params() from JSON (H1 + H4 + M5 + M15)
│   ├── time_utils.rs       # utc_parts(), same_day(), is_monday(), friday_close_ms(), window_anchor_ms()
│   ├── pivot.rs            # pivot_indices() — shared by H1 and H4
│   ├── zone.rs             # find_zone_candle(), find_proxy_zone()
│   ├── signal.rs           # detect_signals() — H4 weekly break-solid detection
│   ├── entry.rs            # entry plan formation (fib 0.618, SL, TP ladder)
│   ├── backtest.rs         # simulate_trade() — TP ladder, BE+ sl_plus, next_swing_fwd
│   ├── bias.rs             # detect_bias() — H1 only (H4 doesn't gate on bias)
│   ├── breaksolid.rs       # GATE-2 logic, breaksolid confirmation (H1)
│   ├── skip_rules.rs       # rule_matches(), fingerprint signatures (H1)
│   ├── m5_engine.rs        # Engine M5 logic: per-hour box detection + carry-forward simulate
│   ├── m15_engine.rs       # Engine M15 logic: per-4H window detection + carry-forward simulate
│   ├── bs_h4_engine.rs     # Engine BS-H4 logic: breaksolid detection + swing TP simulate
│   ├── bs_h1_engine.rs     # Engine BS-H1 logic: breaksolid detection + swing TP simulate
│   ├── bs_m30_engine.rs    # Engine BS-M30 logic: breaksolid detection + swing TP simulate
│   ├── bs_m15_engine.rs    # Engine BS-M15 logic: breaksolid detection + swing TP simulate
│   ├── runner_h1.rs        # binary entry point: H1 case folder → analysis.json
│   ├── runner_h4.rs        # binary entry point: H4 case folder → per-signal results
│   ├── runner_m5.rs        # binary entry point: M5 case folder → per-signal results
│   ├── runner_m15.rs       # binary entry point: M15 case folder → per-signal results
│   ├── runner_bs_h4.rs     # binary entry point: BS-H4 case folder → per-signal results
│   ├── runner_bs_h1.rs     # binary entry point: BS-H1 case folder → per-signal results
│   ├── runner_bs_m30.rs    # binary entry point: BS-M30 case folder → per-signal results
│   └── runner_bs_m15.rs    # binary entry point: BS-M15 case folder → per-signal results
└── tests/
    └── fixtures/
        ├── case-2720/      # H1 sample case
        ├── case-0026/      # H4 sample case (Senin 2004-07-19, WIN_FULL +38.4p)
        └── case-0001/      # M5/M15 sample case (any case with M5 and M15 forward data)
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

// ===== Engine M5 params (v2 carry-forward) =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamsM5 {
    pub fib_entry: f64,                 // 0.618 (locked)
    pub fib_tp: f64,                    // -0.272 (extension BEYOND breakout)
    pub sl_pips_fixed: f64,             // 30 (HARD-LOCKED)
    pub sl_locked: bool,
    pub confirm_window: usize,          // 6 (M5 candles = 30 min)
    pub pip: f64,                       // 0.10 (M5 pip = $0.10)
    pub lifetime_minutes: u32,          // 60 (box lifetime)
    pub max_hold_hours: u32,            // 24 (carry-forward max)
    pub hour_anchor_hour_utc: u32,      // 0 (HH:00 UTC)
}

// ===== Engine M15 params (v2 carry-forward) =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamsM15 {
    pub fib_entry: f64,                 // 0.618 (locked)
    pub fib_tp: f64,                    // -0.272 (extension BEYOND breakout)
    pub sl_pips_fixed: f64,             // 30 (HARD-LOCKED)
    pub sl_locked: bool,
    pub confirm_window: usize,          // 6 (M15 candles = 90 min)
    pub wick_window: usize,             // 16 (M15 candles = 4 hours = 1 window)
    pub pip: f64,                       // 0.10 (M15 pip = $0.10)
    pub window_hours: u32,              // 4 (zone window size)
    pub window_anchors_utc: Vec<u32>,   // [0, 4, 8, 12, 16, 20] (6 boxes/day)
    pub max_hold_hours: u32,            // 24 (carry-forward max)
}

// ===== Engine BS-H4 params (breaksolid, wick SL + swing TP) =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamsBsH4 {
    pub pip: f64,                       // 0.10 (H4 pip = $0.10)
    pub buffer_pips: f64,               // 2 (buffer above/below wick for SL)
    pub swing_period: usize,            // 3 (candles left/right for swing detection)
    pub max_touch: usize,               // 1 (delete after 1 touch, fresh = 0)
    pub sl_type: String,                // "wick" (SL from breaksolid candle wick)
    pub tp_type: String,                // "swing" (TP from nearest swing H4)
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
pub const SL_FIXED_PIPS: f64 = 100.0;   // hard-locked, never widen (H1/H4)
pub const PARTIAL_CLOSE_FRACTION: f64 = 0.5;
pub const ROLLOVER_DAYS: i64 = 7;        // H1 pending-order lifetime

// Engine H4 constants
pub const PIP_H4: f64 = 0.10;           // XAUUSD H4: 1 pip = $0.10 move (different from H1!)
pub const WICK_WINDOW_H4: usize = 24;    // 24 H4 candles = 4 days confirmation
pub const PEAK_K_H4: usize = 2;          // swing pivot beats 2 candles each side

// Engine M5 constants
pub const PIP_M5: f64 = 0.10;           // XAUUSD M5: 1 pip = $0.10 move (same as H4)
pub const SL_FIXED_PIPS_M5: f64 = 30.0; // 30 pips = $3.00 hard-locked
pub const CONFIRM_WINDOW_M5: usize = 6;  // 6 M5 candles = 30 min
pub const FIB_ENTRY: f64 = 0.618;        // locked
pub const FIB_TP: f64 = -0.272;          // extension BEYOND breakout (negative = beyond fib 0)

// Engine M15 constants
pub const PIP_M15: f64 = 0.10;          // XAUUSD M15: 1 pip = $0.10 move (same as M5)
pub const SL_FIXED_PIPS_M15: f64 = 30.0;// 30 pips = $3.00 hard-locked
pub const CONFIRM_WINDOW_M15: usize = 6; // 6 M15 candles = 90 min
pub const WICK_WINDOW_M15: usize = 16;   // 16 M15 candles = 4 hours (1 window lookback)
pub const WINDOW_HOURS_M15: u32 = 4;    // zone window size
pub const MAX_HOLD_HOURS_M15: u32 = 24; // carry-forward max hold

// Engine BS-H4 constants
pub const PIP_BS_H4: f64 = 0.10;        // XAUUSD H4: 1 pip = $0.10 move
pub const BUFFER_PIPS_BS_H4: f64 = 2.0; // buffer above/below wick for SL
pub const SWING_PERIOD_BS_H4: usize = 3; // candles left/right for swing detection
pub const MAX_TOUCH_BS_H4: usize = 1;    // delete after 1 touch (fresh = 0)
```

## Function-by-function mapping

| JS function | Rust module | Notes |
|---|---|---|
| H1: `loadParams()` | `params::load_h1()` | Use `serde_json` |
| H4: hardcoded PARAMS | `params::load_h4()` | Load from `config/params-h4.json` |
| M5: PARAMS const | `params::load_m5()` | Load from `config/params-m5.json` |
| M15: PARAMS const | `params::load_m15()` | Load from `config/params-m15.json` |
| `round2(v)` | `f64::round() * 100.0 / 100.0` | Or `format!("{:.2}", v).parse()` |
| `utcParts(ms)` | `time_utils::utc_parts()` | chrono or `time` crate |
| `sameDay(a, b)` | `time_utils::same_day()` | Compare (y, mo, d) tuples |
| `isMonday(ms)` | `time_utils::is_monday()` | H4 only |
| `fridayCloseMs(anchorMs)` | `time_utils::friday_close_ms()` | H4 only |
| `windowAnchorMs(ms)` | `time_utils::window_anchor_ms()` | M15 only (4H window boundary) |
| `groupCandlesByHour/M15Window` | `time_utils::group_candles_by_*()` | M5/M15 zone construction |
| `isWeekend(ms)` | `time_utils::is_weekend()` | M5/M15 (Sat/Sun UTC) |
| `pivotIndices(arr, k, type)` | `pivot::pivot_indices()` | Pure function, shared |
| H4: `findZoneCandle()` | `zone::find_zone_candle()` | H4 only |
| H4: `findProxyZone()` | `zone::find_proxy_zone()` | H4 only |
| M5: `findZoneCandle()` | `m5_engine::find_zone_candle()` | First M5 of hour |
| M15: `findZoneCandle()` | `m15_engine::find_zone_candle()` | First M15 of window |
| `isSpike(candle, zlo, zhi)` | `*_engine::is_spike()` | Both sides wick check |
| H4: `detectSignals()` | `signal::detect_signals()` | H4 only (24-candle confirm) |
| M5: `detectSignals()` | `m5_engine::detect_signals()` | Per-hour box detection |
| M15: `detectSignals()` | `m15_engine::detect_signals()` | Per-4H window detection |
| `computeLevels(signal, zlo, zhi)` | `entry::compute_levels_*()` | Per-engine wrapper, fib 0.618 entry + fib -0.272 TP |
| H4: `simulateTrade()` | `backtest::simulate_trade_h4()` | TP ladder + same-candle bug fix |
| M5: `simulateSignals()` | `m5_engine::simulate_signals_carry_forward()` | 24h max hold, multi-position |
| M15: `simulateSignalsCarryForward()` | `m15_engine::simulate_signals_carry_forward()` | 24h max hold, multi-position |
| BS-H4: `loadH4Candles()` | `bs_h4_engine::load_h4_candles()` | Load forward/ohlc-240.json |
| BS-H4: `detectSwings()` | `bs_h4_engine::detect_swings()` | Swing detection, period = 3 |
| BS-H4: `findNearestSwingAbove/Below()` | `bs_h4_engine::find_nearest_swing()` | Nearest swing after breaksolid |
| BS-H4: `analyzeCase()` | `runner_bs_h4::analyze_case()` | Side-effecting (read+write) |
| BS-H1: `loadH1Candles()` | `bs_h1_engine::load_h1_candles()` | Load forward/ohlc-60.json |
| BS-H1: `detectSwings()` | `bs_h1_engine::detect_swings()` | Swing detection, period = 3 |
| BS-H1: `findNearestSwingAbove/Below()` | `bs_h1_engine::find_nearest_swing()` | Nearest swing after breaksolid |
| BS-H1: `analyzeCase()` | `runner_bs_h1::analyze_case()` | Side-effecting (read+write) |
| BS-M30: `loadM30Candles()` | `bs_m30_engine::load_m30_candles()` | Load forward/ohlc-30.json |
| BS-M30: `detectSwings()` | `bs_m30_engine::detect_swings()` | Swing detection, period = 3 |
| BS-M30: `findNearestSwingAbove/Below()` | `bs_m30_engine::find_nearest_swing()` | Nearest swing after breaksolid |
| BS-M30: `analyzeCase()` | `runner_bs_m30::analyze_case()` | Side-effecting (read+write) |
| BS-M15: `loadM15Candles()` | `bs_m15_engine::load_m15_candles()` | Load forward/ohlc-15.json |
| BS-M15: `detectSwings()` | `bs_m15_engine::detect_swings()` | Swing detection, period = 3 |
| BS-M15: `findNearestSwingAbove/Below()` | `bs_m15_engine::find_nearest_swing()` | Nearest swing after breaksolid |
| BS-M15: `analyzeCase()` | `runner_bs_m15::analyze_case()` | Side-effecting (read+write) |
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

6. **Hard-locked SL differs per engine family**:
   - H1/H4: `sl_pips_fixed = 100.0` (hard-locked, never widen)
   - M5/M15: `sl_pips_fixed = 30.0` (hard-locked, $3.00)
   - Enforce in `Params::validate()`:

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

impl ParamsM5 {
    pub fn validate(&self) -> Result<(), String> {
        if self.sl_locked && self.sl_pips_fixed != 30.0 {
            return Err("M5 SL is hard-locked at 30 pips".into());
        }
        if self.pip != 0.10 {
            return Err("M5 pip must be 0.10".into());
        }
        Ok(())
    }
}

impl ParamsM15 {
    pub fn validate(&self) -> Result<(), String> {
        if self.sl_locked && self.sl_pips_fixed != 30.0 {
            return Err("M15 SL is hard-locked at 30 pips".into());
        }
        if self.pip != 0.10 {
            return Err("M15 pip must be 0.10".into());
        }
        if self.window_hours != 4 {
            return Err("M15 window_hours must be 4".into());
        }
        if self.max_hold_hours != 24 {
            return Err("M15 max_hold_hours must be 24".into());
        }
        Ok(())
    }
}

impl ParamsBsH4 {
    pub fn validate(&self) -> Result<(), String> {
        if self.pip != 0.10 {
            return Err("BS-H4 pip must be 0.10".into());
        }
        if self.buffer_pips != 2.0 {
            return Err("BS-H4 buffer_pips must be 2".into());
        }
        if self.swing_period != 3 {
            return Err("BS-H4 swing_period must be 3".into());
        }
        if self.max_touch != 1 {
            return Err("BS-H4 max_touch must be 1".into());
        }
        if self.sl_type != "wick" {
            return Err("BS-H4 sl_type must be 'wick'".into());
        }
        if self.tp_type != "swing" {
            return Err("BS-H4 tp_type must be 'swing'".into());
        }
        Ok(())
    }
}
```

7. **H4 same-candle bug fix**: When both TP1 and TP_final hit on the same candle pre-TP1, classify as `WinFull` (better exit) — NOT `WinPartial`. See `src/engine-h4.js` line ~270.

8. **H4 Senin-only**: Non-Monday anchors return empty `signals[]` with `is_monday: false`. Don't iterate signal detection for non-Senin.

9. **M5/M15 carry-forward**: Both engines use `simulateSignalsCarryForward()`. Position holds across windows/hours until SL/TP or 24h max. Key: `findGlobalIdx(allCandles, fillMs)` maps local fill to global candle index. Zone is NOT carried forward (fresh per window), only the SIGNAL is carried.

10. **M15 window-anchor alignment**: M15 groups candles by 4H window anchors (00/04/08/12/16/20 UTC). The `windowAnchorMs()` function must use `<= h` comparison (not `< h`) to include the anchor candle itself as index 0 of the window.

## Validation strategy

1. **Unit tests per engine**:
   - H1: Port 5-10 known cases (e.g. case-2720, case-1058, case-1525). Assert Rust output === JS output.
   - H4: Port Senin case-0026 (2004-07-19, WIN_FULL +38.4p) as primary fixture. Also case-0001 (WIN_PARTIAL_BE) and a LOSS case.
   - M5: Port any case (e.g. case-0001). Verify carry-forward works: 1 signal fills at HH:00, holds across hour boundary, SL/TP or 24h exit matches JS.
   - M15: Port case-0001. Verify 4H window alignment + carry-forward. Expected: 175 signals, 139 filled, 5 Loss (v2 carry-forward), NET +533.4p (single case).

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
   - M5: Run Rust on all 5,622 cases. Verify:
     - Total filled ≈ 2,101,663
     - WR within ±0.5pp of 89.99%
     - NET pips within ±5% of +8,636,266
   - M15: Run Rust on all 5,622 cases. Verify:
     - Total filled ≈ 1,009,738
     - WR within ±0.5pp of 79.22%
     - NET pips within ±5% of +5,890,562

4. **Regression on key cases**:
   - H1: case-1525 (partial-TP), case-1730 (reversal), case-2720 (ENT).
   - H4: case-0026 (Senin 2004-07-19, WIN_FULL TP1+TP_final same candle, +38.4p).
   - M5: case-0001 (M5 smoke: 476 signals, 362 filled).
   - M15: case-0001 (M15 v2: 175 signals, 139 filled, 5 Loss, NET +533.4p).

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

### Engine M5
- Method spec: `docs/method-m5.md` (Per-hour box, carry-forward 24h, Ghaith v2)
- Engine code: `src/engine-m5.js`
- Final params: `config/params-m5.json`
- Backtest: 5,622 cases, 2.67M signals, WR 89.99%, NET +8,636,266 pips

### Engine M15
- Method spec: `docs/method-m15.md` (Per-4H box, carry-forward 24h, Ghaith v2)
- Engine code: `src/engine-m15.js`
- Final params: `config/params-m15.json`
- Backtest: 5,622 cases, 1.35M signals, WR 79.22%, NET +5,890,562 pips

### Engine BS-H4
- Method spec: `docs/method-bs-h4.md` (Breaksolid H4, wick SL + swing TP, Ghaith v1)
- Engine code: `src/engine-bs-h4.js`
- Final params: `config/params-bs-h4.json`
- Backtest: 5,622 cases, 147,484 filled, WR 79.24%, ~12.3M net pips, RR 1:4.39

### Engine BS-H1
- Method spec: `docs/method-bs-h1.md` (Breaksolid H1, wick SL + swing TP, Ghaith v1)
- Engine code: `src/engine-bs-h1.js`
- Final params: `config/params-bs-h1.json`
- Backtest: 5,622 cases, 530,685 filled, WR 82.61%, +20.4M net pips, +38.45 avg pips/trade

### Engine BS-M30
- Method spec: `docs/method-bs-m30.md` (Breaksolid M30, wick SL + swing TP, Ghaith v1)
- Engine code: `src/engine-bs-m30.js`
- Final params: `config/params-bs-m30.json`
- Backtest: 5,622 cases, 1,083,377 filled, WR 85.42%, +24.96M net pips, +23.04 avg pips/trade

### Engine BS-M15
- Method spec: `docs/method-bs-m15.md` (Breaksolid M15, wick SL + swing TP, Ghaith v1)
- Engine code: `src/engine-bs-m15.js`
- Final params: `config/params-bs-m15.json`
- Backtest: 5,622 cases, 2,205,218 filled, WR 87.43%, +30.55M net pips, +13.85 avg pips/trade

### Engine M1
- Method spec: `docs/method-m1.md` (Per-15min box, carry-forward 24h, Ghaith v1)
- Engine code: `src/engine-m1.js`
- Final params: `config/params-m1.json`
- Backtest: 5,622 cases, 20.8M signals, WR 91.29%, NET +24,570,617 pips