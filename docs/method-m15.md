# M15 4H Box — Method Ghaith v3 (Engine M15, Partial TP)

**Source:** Engine M15 updated, ACC Ghaith 2026-06-30.
**Status:** DEFINITIF. Partial TP mechanism: TP1 +50p (close 50%), SL→BE+3, TP_final +100p. SL = 50 pips ($5.00).

**Production repo:** [`Ghaith-Method`](https://github.com/wildanibnthahaa/Ghaith-Method) (this repo)

---

## Core Method (M15 Per-4H Box + Partial TP + Carry-Forward)

### Setup Rules
- **4 hours = 1 box = 1-N entries** (multi-entry OK per box)
- Zone = first M15 candle of each 4H window (UTC 00/04/08/12/16/20)
- 6 boxes per day. Zone is FRESH per window.
- **Signals CARRY-FORWARD across windows** until SL/TP or 24h max.

### Entry Steps
1. **Mark Zone** = first M15 candle of each 4H window, high → low.
2. **Break-solid**: M15 wick crosses zone. Both-sides wick → skip (spike).
3. **Confirm 6 M15 candles** (90 min) outside zone.
4. **Entry** = fib 0.618 of breaksolid move (retrace toward zone).

### TP/SL Rules
5. **TP1** = +50 pips from entry → close 50% (Leg A = WIN +50p)
6. **SL moves to BE+3** (entry + 3 pips) after TP1 hit → Leg B risk-free
7. **TP_final** = +100 pips from entry → close remaining 50% (Leg B = WIN +100p)
8. **SL** = FIXED 50 pips ($5.00) from entry (before TP1 hit)

### Outcome Logic
- **SL hit before TP1**: both legs LOSS -50 pips
- **TP1 hit, then TP_final**: Leg A = +50p, Leg B = +100p
- **TP1 hit, then BE+3**: Leg A = +50p, Leg B = +3p
- **TP1 hit, max 24h**: Leg A = +50p, Leg B = mark-to-market

---

## Performance (30 Jun 2026, full backtest 5,622 cases, v3 partial TP)

### Aggregate

| Metric | Value |
|---|---|
| Cases | 5,622 |
| Filled | 1,009,738 |
| WIN (per-leg) | 1,075,062 |
| LOSS (per-leg) | 314,716 |
| OPEN (24h max hold) | 186,358 |
| **WR (per-leg)** | **77.35%** |
| **NET pips** | **+40,303,668** |
| **Avg per signal** | **+39.91 pips** |
| Runtime | 38 seconds |

### Key improvement vs v2 (single TP fib -0.272)

| Metric | v2 (single TP) | v3 (partial TP) | Δ |
|---|---|---|---|
| NET pips | +5,890,562 | +40,303,668 | **+584%** |
| Avg/signal | +5.83 | +39.91 | **+585%** |
| Loss count | 195,433 | 314,716 | +61% (SL wider) |
| Win count | 799,948 | 1,075,062 | +34% |

**Why partial TP works:** TP1 at +50p locks profit early. After TP1, SL+ makes Leg B risk-free. Wider SL (50p vs 30p) = more trades reach TP1 = more partial wins.

---

## Variant comparison (tested 30 Jun 2026)

| Variant | NET pips | Avg/signal | WR |
|---|---|---|---|
| v2 original (fib -0.272) | +5.9M | +5.83 | 80.36% |
| TP1=50 TP=100 SL=30 SL+3 | +34.6M | +34.25 | 67.00% |
| TP1=50 TP=75 SL=30 SL+5 | +34.3M | +33.99 | 67.59% |
| TP1=30 TP=50 SL=30 SL+3 | +28.1M | +27.84 | 79.84% |
| **TP1=50 TP=100 SL=50 SL+3** | **+40.3M** | **+39.91** | **77.35%** |

---

## Files (this repo)

- **Engine**: `src/engine-m15.js` (v3 partial TP, carry-forward 24h)
- **Params**: `config/params-m15.json`
- **Method**: `docs/method-m15.md` (this file)
