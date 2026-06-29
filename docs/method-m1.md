# M1 M15-Box — Method Ghaith v1 (Engine M1)

**Source:** Engine M1 promoted from spec, ACC Ghaith 2026-06-30.
**Status:** DEFINITIF. Same engine family as H1/H4/M5/M15, but M1 timeframe with 15min windows and carry-forward.

**Production repo:** [`Ghaith-Method`](https://github.com/wildanibnthahaa/Ghaith-Method) (this repo)
**Research repo:** [`Ghaith-Agent`](https://github.com/wildanibnthahaa/Ghaith-Agent) (Ghaits-Hermes)

---

## Core Method (M1 Per-15min Box + Carry-Forward)

### Setup Rules
- **15 minutes = 1 box = 1-N entries** (multi-entry OK per box)
- Multi-direction OK across signals within same window
- Zone = first M1 candle of each 15min window (UTC 00:00, 00:15, 00:30, 00:45, ...)
- 96 boxes per day
- **Zone is FRESH per window** (no zone carry-forward)
- **Signals CARRY-FORWARD across windows** (mirror M5/M15 v2): filled signal holds until SL/TP or 24h max

### Steps
1. **Mark Zone** = first M1 candle of each 15min window, high → low.
2. **Tunggu Break-solid**: M1 wick crosses zone (high > zhi OR low < zlo)
   - Both sides wick same candle → skip (spike)
3. **Validate break-solid (5-candle confirm)**:
   - 5 M1 candles (5 min) outside zone
   - Close > zhi (buy) / close < zlo (sell) at age 5
4. **Fibo of breaksolid move** (after confirm):
   - **fib 0** = breakout candle extreme (high for buy, low for sell)
   - **fib 1** = zone edge (zhi for buy, zlo for sell)
5. **Entry** = fib 0.618 = retrace 61.8% from breakout toward zone
6. **TP** = fib -0.272 = extension 27.2% BEYOND breakout (in breakout direction)
7. **SL** = FIXED 30 pips ($3.00) from entry (hard-locked)
8. **Carry-forward**: filled signal holds across windows until SL/TP hit or 24h max from fill
   - New box can fire new signal while old signal still holding

---

## Performance (30 Jun 2026, full backtest 5,622 cases, v1 carry-forward)

### Aggregate

| Metric | Value |
|---|---|
| Cases | 5,622 |
| Total signals | 20,819,208 (avg 3,704/case) |
| Filled | 14,273,815 (68.56% fill rate) |
| WIN | 12,991,886 |
| LOSS | 1,240,014 |
| OPEN (24h max hold) | 41,915 |
| NO_FILL | 6,545,393 |
| **WR (resolved)** | **91.29%** (12,991,886W / 1,240,014L) |
| **NET pips** | **+24,570,616.7** |
| Avg WIN pips | ~+2.1 |
| Avg LOSS pips | -30.0 |
| EV per trade | +1.72 pips |
| Runtime | 422 seconds (7 min) |

### Carry-forward behavior
- **OPEN rate 0.29%** (excellent). Carry-forward lets positions resolve across windows.
- **Max hold 24h** from entry fill. After 24h, mark-to-market at last close.

---

## Comparison vs H1, H4, M5, M15

| Metric | Engine M1 | Engine M5 | Engine M15 | Engine H4 | Engine H1 |
|---|---|---|---|---|---|
| Timeframe | M1 (1-min) | M5 (5-min) | M15 (15-min) | H4 (4-hour) | H1 (1-hour) |
| Zone anchor | every 15min M1 | HH:00 M5 | UTC 00/04/08/12/16/20 M15 | Senin 08:00-12:00 | Day-open 01:00 UTC |
| Boxes/day | 96 | 24 | 6 | 1/week | 1 |
| Confirm | 5 M1 (5 min) | 6 M5 (30 min) | 6 M15 (90 min) | 24 H4 (4 days) | 24 H1 (24 hours) |
| Wick window | 5 M1 (5 min) | 2 M5 (10 min) | 16 M15 (4 hours) | 24 H4 (4 days) | 24 H1 (24 hours) |
| Entry | fib 0.618 | fib 0.618 | fib 0.618 | fib 0.618 | fib 0.618 |
| TP | fib -0.272 | fib -0.272 | fib -0.272 | next_swing_fwd | next_swing_fwd |
| SL | 30 pips ($3) | 30 pips ($3) | 30 pips ($3) | 100 pips ($10) | 100 pips ($10) |
| Filled | 14.3M | 2.1M | 1.0M | 769 | 4,321 |
| **WR** | **91.29%** | 89.99% | 79.22% | 95.03% | 88.22% |
| NET pips | +24.6M | +8.6M | +5.9M | +174K | +273K |
| Avg/trade | +1.72 | +4.2 | +5.83 | +226.8 | +63.2 |
| Runtime | 7 min | 72 sec | 27 sec | <1 sec | <1 sec |

---

## Caveats & Open Questions

1. **Volume**: M1 generates 14.3M trades (6.8x M5). Execution in live would be extremely high-frequency. Not practical for manual trading — designed for algorithmic execution.

2. **Avg pips/trade +1.72** is small. Realistic spread/slippage on M1 could erode profitability. Spread on XAUUSD is typically 2-5 pips ($0.20-0.50). At +1.72 avg, spread could eat most of the edge.

3. **2025 anomaly**: Needs year-by-year analysis (not run yet due to 7-min runtime).

4. **Confirm/wick window 5 min each**: Very aggressive. May produce many false breakouts. Higher confirm window (e.g., 10-15 M1) could filter better but reduce signal count.

5. **Pip size**: 1 pip = $0.10 assumed (matches M5/M15).

---

## KEY DEFINITIONS

| Istilah | Definisi |
|---|---|
| **OZ (zone)** | First M1 candle of each 15min window, high → low |
| **Box** | Per-15min zone, replaced every 15 minutes |
| **Break-solid** | M1 wick crosses zone AND stays outside 5 candles (5 min) |
| **Spike** | Both sides wick in single candle → skip |
| **Breaksolid move** | Candle range from breakout extreme to zone edge |
| **Entry** | Fib 0.618 = retrace 61.8% from breakout toward zone |
| **TP** | Fib -0.272 = extension 27.2% beyond breakout |
| **SL** | 30 pips fixed from entry |
| **Window lifetime** | 15 minutes (zone dies at next window anchor) |
| **Signal lifetime** | 24h max from entry fill (carry-forward) |

---

## Files (this repo)

- **Engine**: `src/engine-m1.js` (clean JS, Rust-portable)
- **Params**: `config/params-m1.json`
- **Method**: `docs/method-m1.md` (this file)

## Next Steps

1. ✅ Full backtest across all 5,622 cases (DONE 30 Jun 2026)
2. Year-by-year analysis (needs ~7 min runtime)
3. Test with higher confirm window (10-15 M1) to compare WR/NET
4. Consider spread/slippage impact on +1.72 avg pips/trade
5. Port to Rust (see RUST_PORT.md)