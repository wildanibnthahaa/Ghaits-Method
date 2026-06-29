# Ghaith XAUUSD Methods

Final, clean copy of the **Ghaith trading methods** for XAUUSD:
- **Engine H1**: Setup-1 (Intraday Opening Zone) on H1 timeframe (LL-005)
- **Engine H4**: Weekly breakout on H4 timeframe (Senin-only, ACC 29 Jun 2026)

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

---

## Repo layout

```
.
├── README.md            ← you are here
├── RUST_PORT.md         ← Rust conversion guide (module layout, types, validation)
├── docs/
│   ├── method.md        ← canonical Setup-1 H1 method spec (7-step entry)
│   └── method-h4.md     ← Engine H4 weekly method spec (Senin-only breakout)
├── config/
│   ├── params.json      ← LL-005 final params (SL locked at 100p, fib 0.618)
│   └── params-h4.json   ← Engine H4 params (H4-specific: PROXY zone, Friday close)
└── src/
    ├── engine.js        ← Engine H1 (Setup-1 intraday, deterministic, no LLM)
    └── engine-h4.js     ← Engine H4 (weekly breakout, Senin-only, multi-signal)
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

---

## Engines

`src/engine.js` and `src/engine-h4.js` are deterministic, no LLM. Read `ohlc/<tf>.json` / `forward/ohlc-240.json`, write `analysis.json` / per-signal results. Tunable parameters loaded from `config/params.json` / `config/params-h4.json`.

```bash
# Engine H1 CLI
node src/engine.js chart-data/<case-folder>

# Engine H4 CLI
node src/engine-h4.js chart-data/<case-folder>

# As modules
const { analyzeCase: analyzeH1 } = require("./src/engine.js");
const { analyzeCase: analyzeH4 } = require("./src/engine-h4.js");
analyzeH1(caseDir, { quiet: true });
analyzeH4(caseDir, { quiet: true });
```

Both engines are refactored for Rust conversion (clean headers, type-mapping notes, `// TODO(rust):` markers). Logic identical to working copies in `Ghaith-Agent`.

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

This repo = LL-005 (H1) + Engine H4 v2.

---

## License

Private. Not for redistribution. © Ghaith.