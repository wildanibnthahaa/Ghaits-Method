# Ghaith XAUUSD H1 Setup-1 Method

Final, clean copy of the **Ghaith Setup-1 (Intraday Opening Zone)** method for XAUUSD on H1 timeframe.

This is the **production method only** — research artifacts, working scripts, and backtest infrastructure live in the separate [`Ghaith-Agent`](https://github.com/wildanibnthahaa/Ghaith-Agent) repo.

---

## Headline performance (LL-005, post-ENT-re-eval)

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

---

## Repo layout

```
.
├── README.md            ← you are here
├── RUST_PORT.md         ← Rust conversion guide (module layout, types, validation)
├── docs/
│   └── method.md        ← canonical Setup-1 H1 method spec (7-step entry)
├── config/
│   └── params.json      ← LL-005 final params (SL locked at 100p, fib 0.618)
└── src/
    └── engine.js        ← analysis engine (Node.js, deterministic, no LLM)
```

---

## Method summary

**Setup-1 (Intraday Opening Zone)** — H1 timeframe:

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

---

## Engine

`src/engine.js` — deterministic, no LLM. Reads `ohlc/<tf>.json`, writes `analysis.json`. Tunable parameters loaded from `config/params.json`.

```bash
# CLI
node src/engine.js chart-data/<case-folder>

# As module
const analyzeCase = require("./src/engine.js");
analyzeCase(caseDir, { quiet: true });
```

The engine is the **same source-of-truth** as `Ghaith-Agent/scripts/setup1-engine.js`. This copy has been refactored for Rust conversion (clean header, type-mapping notes, `// TODO(rust):` markers). Logic is identical.

---

## Versions & lineage

| Tag | Date | Note |
|---|---|---|
| LL-001 | pre-Jun 17 | Baseline (research workspace only) |
| LL-002 | Jun 17 | Reversal guards (close-beyond, anti-reclaim, one-shot-sweep) — **DROPPED in LL-005** |
| LL-003 | Jun 21 | next_swing_fwd TP picker (post-break), 7-day rollover |
| LL-004 | Jun 22 | 7-day pending-order lifetime (was 1-day) |
| **LL-005** | **Jun 23** | **wick_window 2→24, drop LL-002 guards. +115k pips, +2pp WR.** |

This repo = LL-005 final.

---

## License

Private. Not for redistribution. © Ghaith.