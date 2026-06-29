# Ghaith XAUUSD Methods

Final, clean copy of the **Ghaith trading methods** for XAUUSD:
- **Engine H1**: Setup-1 (Intraday Opening Zone) on H1 timeframe (LL-005)
- **Engine H4**: Weekly breakout on H4 timeframe (Senin-only, ACC 29 Jun 2026)
- **Engine M5**: Per-hour box breakout on M5 timeframe (ACC 29 Jun 2026)
- **Engine M15**: Per-4H box breakout on M15 timeframe (ACC 30 Jun 2026)
- **Engine M1**: Per-15min box breakout on M1 timeframe (ACC 30 Jun 2026)

This is the **production method only** — research artifacts, working scripts, and backtest infrastructure live in the separate [`Ghaith-Agent`](https://github.com/wildanibnthahaa/Ghaith-Agent) repo.

---

## Headline performance

### Engine H1 — Setup-1 Intraday (LL-005, post-ENT-re-eval)

Backtest: **5,637 cases**, XAUUSD H1, 2004-2026 (full walk-forward, anti-leak).

| Metric | Value |
|---|---|
| **WIN** | **3,814** |
| **LOSS** | **509** |
| **NO_TRADE** | **1,313** |
| **Win Rate** | **88.23%** |
| **NET pips** | **+273,292.6** |
| **TRADE total** | **4,323** |

The 386 cases that hit `ENTRY_NOT_TRIGGERED` (entry placed, expired at 7-day rollover) were re-evaluated by extending the window. **96.84% would have been wins** (368 → WIN, 12 → LOSS, 6 → UNK). The +6,679.2p delta from that re-eval is merged into the headline numbers above.

### Engine H4 — Weekly Setup-1 (Senin-only, 29 Jun 2026)

Backtest: **830 signals** across 557 Senin cases (5,622 historical, 2004-2026).

| Metric | Value |
|---|---|
| **WIN** | **726** (655 FULL + 71 PARTIAL) |
| **LOSS** | **38** |
| **NO_FILL** | 61 (signal fired, no retrace to fib 0.618) |
| **NO_SWING** | 5 (fill but no forward pivot) |
| **Win Rate** | **95.03%** |
| **NET pips** | **+174,399.2** |
| **Avg pips/trade** | **+226.8** |

H4 weekly fires 1× per Senin (49.6% of Senin have ≥1 break-solid). Each trade averages 3.6× more pips than H1.

### Engine M5 — Per-Hour Box (29 Jun 2026, full backtest)

Backtest: **5,622 cases**, XAUUSD M5, 2004-2026, **2,674,725 signals**.

| Metric | Value |
|---|---|
| Total signals | 2,674,725 (avg 476/case) |
| Filled | 2,101,663 |
| **WIN** | **1,881,356** |
| **LOSS** | **209,214** |
| OPEN (max 24h hold) | 11,093 |
| NO_FILL | 573,062 |
| **Win Rate** | **89.99%** |
| **NET pips** | **+8,636,266.2** |
| Avg WIN pips | +8.0 |
| Avg LOSS pips | -30.0 |
| EV per trade | +4.2 pips |
| Runtime | 72 seconds |

Carry-forward: signals hold across hours until SL/TP hit OR 24h max hold (mark-to-market at expiry). Multi-position allowed (each signal runs independently).

⚠️ **Caveat**: TP at fib -0.272 of breaksolid move is small (typically $0.05-0.50). SL = 30 pips = $3.00 fixed is much larger than typical TP. Method works because WR is high (~90%); TP hits more often than SL. If pip convention differs in production, results will change.

### Engine M15 — Per-4H Box + Carry-Forward (30 Jun 2026, full backtest)

Backtest: **5,622 cases**, XAUUSD M15, 2004-2026, **1,347,684 signals**.

| Metric | Value |
|---|---|
| Total signals | 1,347,684 (avg 240/case) |
| Filled | 1,009,738 (74.92% fill rate) |
| **WIN** | **799,948** |
| **LOSS** | **195,433** |
| OPEN (24h max hold) | 14,357 |
| NO_FILL | 337,946 |
| **Win Rate** | **79.22%** |
| **NET pips** | **+5,890,562.3** |
| Avg WIN pips | +14.65 |
| Avg LOSS pips | -30.00 |
| EV per trade | +5.83 pips |
| Runtime | 27 seconds |

6 boxes per day (UTC 00/04/08/12/16/20). Zones are FRESH per 4H window (no zone carry-forward). **Signals CARRY-FORWARD across windows** until SL/TP or 24h max hold (mirror M5 v2). Multi-position allowed.

All years 2004-2025 NET positive. 2025 shows WR drop to 58.6% (Loss 19K vs 6-13K earlier years) but still profitable (+454K pips).

### Engine M1 — Per-15min Box + Carry-Forward (30 Jun 2026, full backtest)

Backtest: **5,622 cases**, XAUUSD M1, 2004-2026, **20,819,208 signals**.

| Metric | Value |
|---|---|
| Total signals | 20,819,208 (avg 3,704/case) |
| Filled | 14,273,815 (68.56% fill rate) |
| **WIN** | **12,991,886** |
| **LOSS** | **1,240,014** |
| OPEN (24h max hold) | 41,915 |
| NO_FILL | 6,545,393 |
| **Win Rate** | **91.29%** |
| **NET pips** | **+24,570,616.7** |
| EV per trade | +1.72 pips |
| Runtime | 422 seconds (7 min) |

96 boxes per day (every 15 min). Confirm 5 M1 (5 min). Wick window 5 M1 (5 min). Signals carry-forward 24h max (mirror M5/M15). ⚠️ Avg +1.72 pips/trade — spread/slippage on M1 could erode edge. Designed for algorithmic execution, not manual.

---

## Repo layout

```
.
├── README.md            ← you are here
├── RUST_PORT.md         ← Rust conversion guide (module layout, types, validation)
├── docs/
│   ├── method.md        ← canonical Setup-1 H1 method spec (7-step entry)
│   ├── method-h4.md     ← Engine H4 weekly method spec (Senin-only breakout)
│   ├── method-m5.md     ← Engine M5 per-hour box method spec (M5 box breakout)
│   ├── method-m15.md    ← Engine M15 per-4H box method spec (M15 box + carry-forward)
│   └── method-m1.md     ← Engine M1 per-15min box method spec (M1 box + carry-forward)
├── config/
│   ├── params.json      ← LL-005 final params (SL locked at 100p, fib 0.618)
│   ├── params-h4.json   ← Engine H4 params (H4-specific: PROXY zone, Friday close)
│   ├── params-m5.json   ← Engine M5 params (per-hour box, 30p SL, fib -0.272 TP)
│   ├── params-m15.json  ← Engine M15 params (per-4H box, 30p SL, fib -0.272 TP, 24h carry)
│   └── params-m1.json   ← Engine M1 params (per-15min box, 30p SL, fib -0.272 TP, 24h carry)
└── src/
    ├── engine.js        ← Engine H1 (Setup-1 intraday, deterministic, no LLM)
    ├── engine-h4.js     ← Engine H4 (weekly breakout, Senin-only, multi-signal)
    ├── engine-m5.js     ← Engine M5 (per-hour box, M5 multi-signal)
    │   ├── engine-m15.js    ← Engine M15 (per-4H box, carry-forward 24h)
    │   └── engine-m1.js     ← Engine M1 (per-15min box, carry-forward 24h)
```

---

## Method summary

### Engine H1 — Setup-1 (Intraday Opening Zone) — H1 timeframe

1. **Mark opening zone** = day-open 01:00 UTC H1 candle (Low → High), valid intraday.
2. **Wait for breaksolid** = H1 close *beyond* the zone (not wick touch).
3. **Validate break** — close strong vs close-then-thin (GATE-2, wick_window = 24 candles).
4. **Pullback to fib 0.618** of the breaksolid move.
5. **Resting limit** (buy_limit or sell_limit) at fib 0.618.
6. **Stop loss** = FIXED 100 pips (hard-locked, never widen).
7. **TP ladder**:
   - TP1 = fib -0.55 → close 50% (lot 0.01) + move SL to BE+3p
   - Runner targets next swing high/low forward (post-break)

See `docs/method.md` for the full 7-step spec with all rules.

### Engine H4 — Weekly Setup-1 — H4 timeframe (Senin-only)

1. **Mark Zone** = Monday's first H4 candle (PROXY Senin 08:00-12:00 due to data gap).
2. **Wick crosses zone** (high > zhi or low < zlo).
3. **Confirm 24 H4 candles** (4 days outside zone).
4. **Pending limit** at fib 0.618 of zone (retrace required).
5. **SL = 100 pips fixed** (hard-locked, mirror H1).
6. **TP ladder**:
   - **TP_final** = next_swing_fwd: first swing HIGH (BUY) / LOW (SELL) after fill.
   - **TP1** = fib -0.55 from swing extreme (skip partial if TP_final is closer).
   - After TP1 hit: SL → BE+3 ($0.30), runner to TP_final.
7. **Lifetime cap** = Friday 20:00 UTC.

See `docs/method-h4.md` for the full spec with caveats.

### Engine M5 — Per-Hour Box — M5 timeframe

1. **Mark Zone** = first M5 candle of each hour (HH:00:00 UTC), high → low.
2. **Wick crosses zone** (high > zhi or low < zlo). Both-sides wick = skip (spike).
3. **Confirm 6 M5 candles** (30 min outside zone).
4. **Fibo of breaksolid move**: 0 = breakout extreme, 1 = zone edge.
5. **Entry** = fib 0.618 = retrace 61.8% from breakout toward zone.
6. **TP** = fib -0.272 = extension 27.2% beyond breakout (in breakout direction).
7. **SL = 30 pips fixed** ($3.00).
8. **Lifetime cap** = HH:59:55 (end of hour).

See `docs/method-m5.md` for the full spec with caveats (high OPEN rate, loose SL).

### Engine M15 — Per-4H Box + Carry-Forward — M15 timeframe

1. **Mark Zone** = first M15 candle of each 4H window (UTC 00:00, 04:00, 08:00, 12:00, 16:00, 20:00), high → low. 6 boxes per day.
2. **Wick crosses zone** (high > zhi or low < zlo). Both-sides wick = skip (spike).
3. **Confirm 6 M15 candles** (90 min outside zone).
4. **Wick window 16 M15 candles** (4 hours lookback = 1 window).
5. **Fibo of breaksolid move**: 0 = breakout extreme, 1 = zone edge.
6. **Entry** = fib 0.618 = retrace 61.8% from breakout toward zone.
7. **TP** = fib -0.272 = extension 27.2% beyond breakout (in breakout direction).
8. **SL = 30 pips fixed** ($3.00).
9. **Zone carry-forward**: NO (fresh zone per 4H window).
10. **Signal carry-forward**: YES (signal holds across windows until SL/TP or 24h max from fill).

See `docs/method-m15.md` for the full spec with per-year breakdown and 2025 anomaly notes.

### Engine M1 — Per-15min Box + Carry-Forward — M1 timeframe

1. **Mark Zone** = first M1 candle of each 15min window (UTC 00:00, 00:15, 00:30, 00:45, ...), high → low. 96 boxes per day.
2. **Wick crosses zone** (high > zhi or low < zlo). Both-sides wick = skip (spike).
3. **Confirm 5 M1 candles** (5 min outside zone).
4. **Wick window 5 M1 candles** (5 min).
5. **Fibo of breaksolid move**: 0 = breakout extreme, 1 = zone edge.
6. **Entry** = fib 0.618 = retrace 61.8% from breakout toward zone.
7. **TP** = fib -0.272 = extension 27.2% beyond breakout (in breakout direction).
8. **SL = 30 pips fixed** ($3.00).
9. **Zone carry-forward**: NO (fresh zone per 15min window).
10. **Signal carry-forward**: YES (signal holds across windows until SL/TP or 24h max from fill).

See `docs/method-m1.md` for the full spec.

---

## Engines

`src/engine.js`, `src/engine-h4.js`, `src/engine-m5.js`, `src/engine-m15.js`, and `src/engine-m1.js` are deterministic, no LLM. Read `ohlc/<tf>.json` / `forward/ohlc-<tf>.json`, write `analysis.json` / per-signal results. Tunable parameters loaded from `config/params*.json`.

```bash
# Engine H1 CLI
node src/engine.js chart-data/<case-folder>

# Engine H4 CLI
node src/engine-h4.js chart-data/<case-folder>

# Engine M5 CLI
node src/engine-m5.js chart-data/<case-folder>

# Engine M15 CLI
node src/engine-m15.js chart-data/<case-folder>

# Engine M1 CLI
node src/engine-m1.js chart-data/<case-folder>

# As modules
const { analyzeCase: analyzeH1 } = require("./src/engine.js");
const { analyzeCase: analyzeH4 } = require("./src/engine-h4.js");
const { analyzeCase: analyzeM5 } = require("./src/engine-m5.js");
const { analyzeCase: analyzeM15 } = require("./src/engine-m15.js");
const { analyzeCase: analyzeM1 } = require("./src/engine-m1.js");
analyzeH1(caseDir, { quiet: true });
analyzeH4(caseDir, { quiet: true });
analyzeM5(caseDir, { quiet: true });
analyzeM15(caseDir, { quiet: true });
analyzeM1(caseDir, { quiet: true });
```

All engines are refactored for Rust conversion (clean headers, type-mapping notes, `// TODO(rust):` markers). Logic identical to working copies in `Ghaith-Agent`.

---

## Versions & lineage

| Tag | Date | Engine | Note |
|---|---|---|---|
| LL-001 | pre-Jun 17 | H1 | Baseline (research workspace only) |
| LL-002 | Jun 17 | H1 | Reversal guards (close-beyond, anti-reclaim, one-shot-sweep) — **DROPPED in LL-005** |
| LL-003 | Jun 21 | H1 | next_swing_fwd TP picker (post-break), 7-day rollover |
| LL-004 | Jun 22 | H1 | 7-day pending-order lifetime (was 1-day) |
| **LL-005** | **Jun 23** | **H1** | **wick_window 2→24, drop LL-002 guards. +115k pips, +2pp WR.** |
| **v1** | **Jun 29** | **H4** | First H4 weekly spec — TP from zone-fib (max $1.70). WR 94.28%, NET +54.8k. |
| **v2** | **Jun 29** | **H4** | **TP from next_swing_fwd (mirror H1 mechanism). WR 95.03%, NET +174.4k.** |
| **v1** | **Jun 29** | **M5** | First M5 spec — per-hour box, 30p SL, fib -0.272 TP. Smoke test 50 cases: 8008 signals, WR 100% resolved, +15.5k pips. ⚠️ 26% OPEN, 0 LOSS (loose SL). Full backtest TBD. |
| **v2** | **Jun 29** | **M5** | **Carry-forward + 24h max hold. Full backtest 5,622 cases: 2.67M signals, WR 89.99%, NET +8,636,266.2 pips, +4.2 pips EV/trade.** |
| **v1** | **Jun 30** | **M15** | First M15 spec — per-4H box, 30p SL, fib -0.272 TP. Window-bound 4H. WR 66.71%, NET +5.95M (23% OPEN unresolved). |
| **v2** | **Jun 30** | **M15** | **Carry-forward 24h. Full backtest 5,622 cases: 1.35M signals, WR 79.22%, NET +5,890,562 pips, +5.83 pips EV/trade. OPEN 1.42%.** |
| **v1** | **Jun 30** | **M1** | **Per-15min box, 30p SL, fib -0.272 TP, carry-forward 24h. Full backtest 5,622 cases: 20.8M signals, WR 91.29%, NET +24,570,617 pips, +1.72 pips EV/trade. OPEN 0.29%.** |

This repo = LL-005 (H1) + Engine H4 v2 + Engine M5 v2 + Engine M15 v2 + Engine M1 v1.

---

## License

Private. Not for redistribution. © Ghaith.