# Ghaith XAUUSD Methods

Final, clean copy of the **Ghaith trading methods** for XAUUSD:
- **Engine H1**: Setup-1 (Intraday Opening Zone) on H1 timeframe (LL-005)
- **Engine H4**: Weekly breakout on H4 timeframe (Senin-only, ACC 29 Jun 2026)
- **Engine M5**: Per-hour box breakout on M5 timeframe (ACC 29 Jun 2026)
- **Engine M15**: Per-4H box breakout on M15 timeframe (ACC 30 Jun 2026)
- **Engine M1**: Per-15min box breakout on M1 timeframe (ACC 30 Jun 2026)
- **Engine BS-H4**: Breaksolid H4 (pure breaksolid, wick SL + swing TP, ACC 1 Jul 2026)
- **Engine BS-H1**: Breaksolid H1 (pure breaksolid, wick SL + swing TP, ACC 1 Jul 2026)
- **Engine BS-M30**: Breaksolid M30 (pure breaksolid, wick SL + swing TP, ACC 1 Jul 2026)
- **Engine BS-M15**: Breaksolid M15 (pure breaksolid, wick SL + swing TP, ACC 1 Jul 2026)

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

### Engine M5 — Per-Hour Box + Partial TP (30 Jun 2026, v3, full backtest)

Backtest: **5,622 cases**, XAUUSD M5, 2004-2026, **2,101,663 filled signals**.

| Metric | Value |
|---|---|
| Filled | 2,101,663 |
| **WIN** | **2,534,943** (per-leg) |
| **LOSS** | **724,734** (per-leg) |
| OPEN (24h max hold) | 122,623 |
| **Win Rate** | **77.77%** (per-leg) |
| **NET pips** | **+54,581,146** |
| Avg pips/signal | +25.97 |
| Runtime | 98 seconds |

Partial TP: TP1 at +30 pips (close 50%, Leg A), SL moves to BE+3. TP_final at +50 pips (Leg B). SL = 30 pips fixed. Carry-forward 24h.

### Engine M1 — Per-15min Box + Partial TP (30 Jun 2026, v2, full backtest)

Backtest: **5,622 cases**, XAUUSD M1, 2004-2026, **14,273,815 filled signals**.

| Metric | Value |
|---|---|
| Filled | 14,273,815 |
| **WIN** | **15,047,368** (per-leg) |
| **LOSS** | **6,136,109** (per-leg) |
| OPEN (24h max hold) | 682,516 |
| **Win Rate** | **71.03%** (per-leg) |
| **NET pips** | **+271,670,730** |
| Avg pips/signal | +19.03 |
| Runtime | 660 seconds |

Partial TP: TP1 at +30 pips (close 50%, Leg A), SL moves to BE+3. TP_final at +50 pips (Leg B). SL = 30 pips fixed. 96 boxes/day. Carry-forward 24h. ⚠️ Designed for algorithmic execution — spread on M1 could erode edge.
6 boxes/day. **Partial TP**: TP1 +50p (close 50%, SL→BE+3), TP_final +100p. SL = 50 pips ($5.00). Signals carry-forward 24h. Multi-position allowed. **v3 vs v2: NET +584%** (+40.3M vs +5.9M).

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
│   ├── method-m1.md     ← Engine M1 per-15min box method spec (M1 box + carry-forward)
│   ├── method-bs-h4.md  ← Engine BS-H4 breaksolid method spec (pure breaksolid)
│   ├── method-bs-h1.md  ← Engine BS-H1 breaksolid method spec (pure breaksolid)
│   ├── method-bs-m30.md ← Engine BS-M30 breaksolid method spec (pure breaksolid)
│   └── method-bs-m15.md ← Engine BS-M15 breaksolid method spec (pure breaksolid)
├── config/
│   ├── params.json      ← LL-005 final params (SL locked at 100p, fib 0.618)
│   ├── params-h4.json   ← Engine H4 params (H4-specific: PROXY zone, Friday close)
│   ├── params-m5.json   ← Engine M5 params (per-hour box, partial TP: TP1=30, TP=50, SL=30)
│   ├── params-m15.json  ← Engine M15 params (per-4H box, partial TP: TP1=50, TP=100, SL=50)
│   ├── params-m1.json   ← Engine M1 params (per-15min box, partial TP: TP1=30, TP=50, SL=30)
│   ├── params-bs-h4.json ← Engine BS-H4 params (breaksolid, wick SL, swing TP)
│   ├── params-bs-h1.json ← Engine BS-H1 params (breaksolid, wick SL, swing TP)
│   ├── params-bs-m30.json ← Engine BS-M30 params (breaksolid, wick SL, swing TP)
│   └── params-bs-m15.json ← Engine BS-M15 params (breaksolid, wick SL, swing TP)
└── src/
    ├── engine.js        ← Engine H1 (Setup-1 intraday, deterministic, no LLM)
    ├── engine-h4.js     ← Engine H4 (weekly breakout, Senin-only, multi-signal)
    ├── engine-m5.js     ← Engine M5 (per-hour box, M5 multi-signal)
    │   ├── engine-m15.js    ← Engine M15 (per-4H box, carry-forward 24h)
    │   └── engine-m1.js     ← Engine M1 (per-15min box, carry-forward 24h)
    │   └── engine-bs-h4.js  ← Engine BS-H4 (breaksolid H4, wick SL + swing TP)
    │   └── engine-bs-h1.js  ← Engine BS-H1 (breaksolid H1, wick SL + swing TP)
    │   ├── engine-bs-m30.js ← Engine BS-M30 (breaksolid M30, wick SL + swing TP)
│   └── engine-bs-m15.js ← Engine BS-M15 (breaksolid M15, wick SL + swing TP)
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

### Engine BS-H4 — Breaksolid H4 (1 Jul 2026, v1, full backtest)

Backtest: **5,622 cases**, XAUUSD H4, 2004-2026, **147,484 filled levels**.

| Metric | Value |
|---|---|
| Filled | 147,484 |
| **WIN** | **104,411** |
| **LOSS** | **27,354** |
| Unfilled | 723 |
| **Win Rate** | **79.24%** |
| **NET pips** | **~12.3M** |
| Avg pips/trade | ~93.4 |
| Avg SL | 41.8 pips |
| Avg TP | 128.8 pips |
| **RR** | **1:4.39** |

Pure breaksolid detection on H4. Wick SL (breaksolid candle wick + 2 pip buffer) + swing TP (nearest H4 swing). Multi-position, no expiry. No zone, no fib entry.

### Engine BS-H1 — Breaksolid H1 (1 Jul 2026, v1, full backtest)

Backtest: **5,622 cases**, XAUUSD H1, 2004-2026, **530,685 filled levels**.

| Metric | Value |
|---|---|
| Filled | 530,685 |
| **WIN** | **438,392** |
| **LOSS** | **92,291** |
| Unfilled | 1,410 |
| **Win Rate** | **82.61%** |
| **NET pips** | **+20,402,848** |
| Avg pips/trade | +38.45 |

Pure breaksolid detection on H1. Wick SL (breaksolid candle wick + 2 pip buffer) + swing TP (nearest H1 swing). Multi-position, no expiry. No zone, no fib entry. 3.6x more signals than H4, WR +3.4pp higher.

### Engine BS-M30 — Breaksolid M30 (1 Jul 2026, v1, full backtest)

Backtest: **5,622 cases**, XAUUSD M30, 2004-2026, **1,083,377 filled levels**.

| Metric | Value |
|---|---|
| Filled | 1,083,377 |
| **WIN** | **925,434** |
| **LOSS** | **157,939** |
| Unfilled | 2,674 |
| **Win Rate** | **85.42%** |
| **NET pips** | **+24,960,494** |
| Avg pips/trade | +23.04 |

Pure breaksolid detection on M30. Wick SL (breaksolid candle wick + 2 pip buffer) + swing TP (nearest M30 swing). Multi-position, no expiry. No zone, no fib entry. Highest WR (85.42%) and net pips (+24.96M) among BS engines.

### Engine BS-M15 — Breaksolid M15 (1 Jul 2026, v1, full backtest)

Backtest: **5,622 cases**, XAUUSD M15, 2004-2026, **2,205,218 filled levels**.

| Metric | Value |
|---|---|
| Filled | 2,205,218 |
| **WIN** | **1,927,899** |
| **LOSS** | **277,303** |
| Unfilled | 5,250 |
| **Win Rate** | **87.43%** |
| **NET pips** | **+30,551,395** |
| Avg pips/trade | +13.85 |

Pure breaksolid detection on M15. Wick SL + swing TP. Highest WR (87.43%) and net pips (+30.55M) among all BS engines.

### Engine BS-H4 — Breaksolid H4 — H4 timeframe (pure breaksolid)

1. **Detect breaksolid** = H4 close > prev candle HIGH (buy) or < prev candle LOW (sell).
2. **Fresh level** = 0 touch on the broken level (MAX_TOUCH = 1).
3. **Pending limit** at the broken level (entry = breaksolid level).
4. **SL** = breaksolid candle wick + 2 pip buffer (~41.8p avg).
5. **TP** = nearest swing H4 (structural level, period = 3, ~128.8p avg).
6. **Multi-position** — multiple signals can be active simultaneously.
7. **No expiry** — signal holds until SL/TP hit.

See `docs/method-bs-h4.md` for the full spec with caveats.

### Engine BS-H1 — Breaksolid H1 — H1 timeframe (pure breaksolid)

1. **Detect breaksolid** = H1 close > prev candle HIGH (buy) or < prev candle LOW (sell).
2. **Fresh level** = 0 touch on the broken level (MAX_TOUCH = 1).
3. **Pending limit** at the broken level (entry = breaksolid level).
4. **SL** = breaksolid candle wick + 2 pip buffer.
5. **TP** = nearest swing H1 (structural level, period = 3).
6. **Multi-position** — multiple signals can be active simultaneously.
7. **No expiry** — signal holds until SL/TP hit.

See `docs/method-bs-h1.md` for the full spec with caveats.

### Engine BS-M30 — Breaksolid M30 — M30 timeframe (pure breaksolid)

1. **Detect breaksolid** = M30 close > prev candle HIGH (buy) or < prev candle LOW (sell).
2. **Fresh level** = 0 touch on the broken level (MAX_TOUCH = 1).
3. **Pending limit** at the broken level (entry = breaksolid level).
4. **SL** = breaksolid candle wick + 2 pip buffer.
5. **TP** = nearest swing M30 (structural level, period = 3).
6. **Multi-position** — multiple signals can be active simultaneously.
7. **No expiry** — signal holds until SL/TP hit.

See `docs/method-bs-m30.md` for the full spec with caveats.

### Engine BS-M15 — Breaksolid M15 — M15 timeframe (pure breaksolid)

1. **Detect breaksolid** = M15 close > prev candle HIGH (buy) or < prev candle LOW (sell).
2. **Fresh level** = 0 touch on the broken level (MAX_TOUCH = 1).
3. **Pending limit** at the broken level (entry = breaksolid level).
4. **SL** = breaksolid candle wick + 2 pip buffer.
5. **TP** = nearest swing M15 (structural level, period = 3).
6. **Multi-position** — multiple signals can be active simultaneously.
7. **No expiry** — signal holds until SL/TP hit.

See `docs/method-bs-m15.md` for the full spec with caveats.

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

# Engine BS-H4 CLI
node src/engine-bs-h4.js chart-data/<case-folder>

# Engine BS-H1 CLI
node src/engine-bs-h1.js chart-data/<case-folder>

# Engine BS-M30 CLI
node src/engine-bs-m30.js chart-data/<case-folder>

# Engine BS-M15 CLI
node src/engine-bs-m15.js chart-data/<case-folder>

# As modules
const { analyzeCase: analyzeH1 } = require("./src/engine.js");
const { analyzeCase: analyzeH4 } = require("./src/engine-h4.js");
const { analyzeCase: analyzeM5 } = require("./src/engine-m5.js");
const { analyzeCase: analyzeM15 } = require("./src/engine-m15.js");
const { analyzeCase: analyzeM1 } = require("./src/engine-m1.js");
const { analyzeCase: analyzeBSH4 } = require("./src/engine-bs-h4.js");
const { analyzeCase: analyzeBSH1 } = require("./src/engine-bs-h1.js");
const { analyzeCase: analyzeBSM30 } = require("./src/engine-bs-m30.js");
const { analyzeCase: analyzeBSM15 } = require("./src/engine-bs-m15.js");
analyzeH1(caseDir, { quiet: true });
analyzeH4(caseDir, { quiet: true });
analyzeM5(caseDir, { quiet: true });
analyzeM15(caseDir, { quiet: true });
analyzeM1(caseDir, { quiet: true });
analyzeBSH4(caseDir);
analyzeBSH1(caseDir);
analyzeBSM30(caseDir);
analyzeBSM15(caseDir);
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
| **v2** | **Jun 30** | **M15** | **Carry-forward 24h. Full backtest: 1.35M signals, WR 79.22%, NET +5,890,562 pips, +5.83 pips EV/trade.** |
| **v3** | **Jun 30** | **M15** | **Partial TP: TP1 +50p, TP_final +100p, SL 50p, SL+3. Full backtest: WR 77.35%, NET +40,303,668 pips, +39.91 pips/signal. +584% vs v2.** |
| **v1** | **Jun 30** | **M1** | **Per-15min box, 30p SL, fib -0.272 TP, carry-forward 24h. Full backtest 5,622 cases: 20.8M signals, WR 91.29%, NET +24,570,617 pips, +1.72 pips EV/trade. OPEN 0.29%.** |
| **v2** | **Jun 30** | **M1** | **Partial TP: TP1 +30p, TP_final +50p, SL 30p, SL+3. Full backtest: 14.3M filled, WR 71.03%, NET +271,670,730 pips, +19.03 pips/signal.** |
|| **v3** | **Jun 30** | **M5** | **Partial TP: TP1 +30p, TP_final +50p, SL 30p, SL+3. Full backtest: 2.1M filled, WR 77.77%, NET +54,581,146 pips, +25.97 pips/signal.** ||
|| **v1** | **Jul 1** | **BS-H4** | **Breaksolid H4, wick SL + swing TP. Full backtest: 147,484 filled, WR 79.24%, ~12.3M net pips, ~93.4 avg pips/trade, RR 1:4.39.** ||
|| **v1** | **Jul 1** | **BS-H1** | **Breaksolid H1, wick SL + swing TP. Full backtest: 530,685 filled, WR 82.61%, +20.4M net pips, +38.45 avg pips/trade.** ||
|| **v1** | **Jul 1** | **BS-M30** | **Breaksolid M30, wick SL + swing TP. Full backtest: 1,083,377 filled, WR 85.42%, +24.96M net pips, +23.04 avg pips/trade.** ||
|| **v1** | **Jul 1** | **BS-M15** | **Breaksolid M15, wick SL + swing TP. Full backtest: 2,205,218 filled, WR 87.43%, +30.55M net pips, +13.85 avg pips/trade.** ||

This repo = LL-005 (H1) + Engine H4 v2 + Engine M5 v3 + Engine M15 v3 + Engine M1 v2 + Engine BS-H4 v1 + Engine BS-H1 v1 + Engine BS-M30 v1 + Engine BS-M15 v1.

---

## License

Private. Not for redistribution. © Ghaith.