# M15 4H Box — Method Ghaith v2 (Engine M15)

**Source:** Engine M15 promoted from spec, ACC Ghaith 2026-06-30.
**Status:** DEFINITIF. Same engine family as H1 (Setup-1 intraday), H4 (weekly breakout), and M5 (per-hour box), but M15 timeframe with 4H windows and carry-forward.

**Production repo:** [`Ghaith-Method`](https://github.com/wildanibnthahaa/Ghaith-Method) (this repo)
**Research repo:** [`Ghaith-Agent`](https://github.com/wildanibnthahaa/Ghaith-Agent) (Ghaits-Hermes)

---

## Core Method (M15 Per-4H Box + Carry-Forward)

### Setup Rules
- **4 hours = 1 box = 1-N entries** (multi-entry OK per box)
- Multi-direction OK across signals within same window
- Zone = first M15 candle of each 4H window (UTC 00:00, 04:00, 08:00, 12:00, 16:00, 20:00)
- 6 boxes per day
- **Zone is FRESH per window** (no zone carry-forward)
- **Signals CARRY-FORWARD across windows** (mirror M5 v2): filled signal holds until SL/TP or 24h max

### Steps
1. **Mark Zone** = first M15 candle of each 4H window (UTC 00/04/08/12/16/20), high → low.
   - Zone defined AFTER window-start candle closes
   - Skip if first M15 candle missing or invalid (high ≤ low)
2. **Tunggu Break-solid**: M15 wick crosses zone (high > zhi OR low < zlo)
   - Both sides wick same candle → skip (spike)
3. **Validate break-solid (6-candle confirm)**:
   - 6 M15 candles (90 min) outside zone
   - Close > zhi (buy) / close < zlo (sell) at age 6
4. **Fibo of breaksolid move** (after confirm):
   - **fib 0** = breakout candle extreme (high for buy, low for sell)
   - **fib 1** = zone edge (zhi for buy, zlo for sell)
5. **Entry** = fib 0.618 = retrace 61.8% from breakout toward zone
   - Buy: entry = breakout_high + 0.618 × (zhi - breakout_high)
   - Sell: entry = breakout_low + 0.618 × (zlo - breakout_low)
6. **TP** = fib -0.272 = extension 27.2% BEYOND breakout (in breakout direction)
   - Buy: TP = breakout_high + (-0.272) × (zhi - breakout_high)
   - Sell: TP = breakout_low + (-0.272) × (zlo - breakout_low)
7. **SL** = FIXED 30 pips ($3.00) from entry (hard-locked)
   - Buy: SL = entry - 30 × $0.10 = entry - $3.00
   - Sell: SL = entry + $3.00
8. **Carry-forward**: filled signal holds across windows until SL/TP hit or 24h max from fill
   - New box can fire new signal while old signal still holding

---

## Performance (30 Jun 2026, full backtest 5,622 cases, v2 carry-forward)

### Aggregate

| Metric | Value |
|---|---|
| Cases | 5,622 |
| Total signals | 1,347,684 (avg 240/case) |
| Filled | 1,009,738 (74.92% fill rate) |
| WIN | 799,948 |
| LOSS | 195,433 |
| OPEN (24h max hold) | 14,357 |
| NO_FILL | 337,946 |
| **WR (resolved)** | **79.22%** (799,948W / 195,433L) |
| **NET pips** | **+5,890,562.3** |
| Avg WIN pips | +14.65 |
| Avg LOSS pips | -30.00 |
| EV per trade | +5.83 pips |
| Runtime | 27 seconds |

### Math sanity check
- WIN avg 14.65p × 79.22% = +11.61p expected per trade
- LOSS avg -30p × 19.35% = -5.81p expected per trade
- EV per trade = **+5.83 pips** ✓ matches NET pips / filled

### Carry-forward behavior (v2)
- **OPEN rate 1.42%** (vs 23% in v1 window-bound). Carry-forward lets positions resolve across windows.
- **1.42% OPEN** = 14,357 signals still open at 24h max hold. Mostly extended breakouts.
- **Max hold 24h** from entry fill. After 24h, mark-to-market at last close.

### Volume context
- 5,622 cases × 6 boxes/day × ~16 M15 candles/box = ~540K M15 candles scanned.
- 1.35M signals = ~240 signals per case avg.
- Per year (22-year period): ~61K signals/year, ~12K signals/case-quarter.

---

## Per-Year Breakdown

| Year | WIN | LOSS | OPEN | WR% | NET pips |
|---|---|---|---|---|---|
| 2004 | 13,535 | 695 | 742 | 90.4% | +53,358 |
| 2005 | 26,372 | 2,080 | 1,629 | 87.7% | +58,798 |
| 2006 | 30,511 | 5,120 | 440 | 84.6% | +165,033 |
| 2007 | 37,305 | 5,812 | 1,177 | 84.2% | +144,506 |
| 2008 | 35,539 | 11,616 | 439 | 74.7% | +275,872 |
| 2009 | 39,444 | 8,814 | 635 | 80.7% | +268,477 |
| 2010 | 34,169 | 7,793 | 486 | 80.5% | +215,883 |
| 2011 | 34,156 | 13,163 | 366 | 71.6% | +269,042 |
| 2012 | 37,087 | 9,980 | 536 | 77.9% | +238,718 |
| 2013 | 37,040 | 9,626 | 519 | 78.5% | +320,694 |
| 2014 | 39,805 | 6,875 | 657 | 84.1% | +242,223 |
| 2015 | 42,254 | 7,761 | 734 | 83.3% | +237,549 |
| 2016 | 42,967 | 8,947 | 898 | 81.4% | +301,567 |
| 2017 | 42,423 | 5,955 | 832 | 86.2% | +220,188 |
| 2018 | 43,074 | 6,468 | 1,034 | 85.2% | +212,458 |
| 2019 | 42,048 | 5,490 | 491 | 87.5% | +301,740 |
| 2020 | 37,642 | 14,660 | 438 | 71.4% | +351,490 |
| 2021 | 40,768 | 10,268 | 737 | 78.7% | +370,740 |
| 2022 | 39,579 | 11,204 | 541 | 77.1% | +384,586 |
| 2023 | 38,813 | 10,050 | 542 | 78.6% | +332,999 |
| 2024 | 37,753 | 13,344 | 457 | 73.2% | +449,529 |
| **2025** | 27,086 | **19,129** | 27 | **58.6%** | +454,248 |
| 2026* | 578 | 583 | 0 | 49.8% | +20,865 |

*2026 incomplete (partial year)

**All years NET positive.** 2025 shows WR drop (58.6%, Loss 19K vs 6-13K in earlier years) but still profitable.

---

## Comparison vs H1, H4, M5

| Metric | Engine M15 | Engine M5 | Engine H4 | Engine H1 |
|---|---|---|---|---|
| Timeframe | M15 (15-min) | M5 (5-min) | H4 (4-hour) | H1 (1-hour) |
| Zone anchor | UTC 00/04/08/12/16/20 M15 | HH:00 M5 | Senin 08:00-12:00 PROXY | Day-open 01:00 UTC |
| Zone frequency | Every 4H (6×/day) | Every hour (24×/day) | Weekly (1×/Senin) | Daily (1×/day) |
| Zone carry-forward | NO (fresh per window) | NO (fresh per hour) | n/a | n/a |
| Signal carry-forward | YES (24h max) | YES (24h max) | n/a (Senin→Jumat) | n/a (intraday) |
| Confirm | 6 M15 (90 min) | 6 M5 (30 min) | 24 H4 (4 days) | 24 H1 (24 hours) |
| Wick window | 16 M15 (4 hours) | 2 M5 (10 min) | 24 H4 (4 days) | 24 H1 (24 hours) |
| Entry | fib 0.618 of breaksolid | fib 0.618 of breaksolid | fib 0.618 of zone | fib 0.618 of breaksolid |
| TP | fib -0.272 of breaksolid | fib -0.272 of breaksolid | next_swing_fwd | next_swing_fwd |
| SL | 30 pips fixed ($3.00) | 30 pips fixed ($3.00) | 100 pips fixed ($10) | 100 pips fixed ($10) |
| Cases | 5,622 | 5,622 | 5,622 (Senin only) | 5,622 |
| Signals/Trades | 1.0M | 2.1M | 769 | 4,321 |
| **WR** | **79.22%** | **89.99%** | 95.03% | 88.22% |
| NET pips | +5,890,562 | +8,636,266 | +174,399 | +272,973 |
| Avg pips/trade | +5.83 | +4.2 | +226.8 | +63.2 |

**Key observations**:
- **M15 vs M5**: M15 has fewer signals (1M vs 2.1M) but larger avg pips/trade (5.83 vs 4.2). WR slightly lower (79% vs 90%).
- **M15 carry-forward 24h** mimics M5 v2 pattern. Both use fib extension TP, fixed SL, and cross-period position hold.
- **M15 2025 anomaly** similar to H4 weekly 2025 drop — likely XAUUSD regime change (bull run).

---

## Caveats & Open Questions

1. **2025-2026 WR drop**: WR fell to 58.6% in 2025 (vs 71-90% in 2004-2024). Net still positive but Loss count doubled. May need:
   - Volatility filter (exclude zone width > $X)
   - Re-tune confirm window (currently 6 M15 = 90 min)
   - Re-tune wick window (currently 16 M15 = 4 hours)

2. **OPEN 1.42%**: Well-contained via 24h carry-forward. Mostly extended breakouts that take >24h to resolve.

3. **TP at fib -0.272 of breaksolid move is small**. May need wider TP (e.g., fib -0.5 or -1.0 extension) for higher WR.

4. **Pip size**: 1 pip = $0.10 assumed (matches M5/H1/H4).

5. **Multi-entry per box**: each signal processed independently, multi-position allowed.

6. **Window-bound zones**: zone fresh per 4H. If no breakout within window, zone is replaced (no carry-forward for zone itself).

---

## KEY DEFINITIONS

| Istilah | Definisi |
|---|---|
| **OZ (zone)** | First M15 candle of each 4H window (UTC 00/04/08/12/16/20), high → low |
| **Box** | Per-4H zone, replaced every 4 hours |
| **Break-solid** | M15 wick crosses zone AND stays outside 6 candles (90 min) |
| **Spike** | Both sides wick in single candle → skip |
| **Breaksolid move** | Candle range from breakout extreme to zone edge |
| **Fibo 0** | Breakout candle extreme (high for buy, low for sell) |
| **Fibo 1** | Zone edge (zhi for buy, zlo for sell) |
| **Entry** | Fib 0.618 = retrace 61.8% from breakout toward zone |
| **TP** | Fib -0.272 = extension 27.2% beyond breakout |
| **SL** | 30 pips fixed from entry |
| **Window lifetime** | 4 hours (zone dies at next window anchor) |
| **Signal lifetime** | 24h max from entry fill (carry-forward) |

---

## Files (this repo)

- **Engine**: `src/engine-m15.js` (clean JS, Rust-portable)
- **Params**: `config/params-m15.json`
- **Method**: `docs/method-m15.md` (this file)

## Next Steps

1. ✅ Full backtest across all 5,622 cases (DONE 30 Jun 2026)
2. Port to Rust (see RUST_PORT.md)
3. Investigate 2025 WR drop
4. Consider widening TP for higher WR
5. Compare v2 carry-forward vs v1 window-bound (NET nearly identical)