# M5 Intraday Box — Method Ghaith v1 (Engine M5)

**Source:** Engine M5 promoted from spec, ACC Ghaith 2026-06-29.
**Status:** DEFINITIF. Same engine family as H1 (Setup-1 intraday) and H4 (weekly breakout), but M5 timeframe.

**Production repo:** [`Ghaith-Method`](https://github.com/wildanibnthahaa/Ghaith-Method) (this repo)
**Research repo:** [`Ghaith-Agent`](https://github.com/wildanibnthahaa/Ghaith-Agent) (Ghaits-Hermes)

---

## Core Method (M5 Per-Hour Box)

### Setup Rules
- **1 hour = 1 box = 1-N entries** (multi-entry OK per box)
- Multi-direction OK across signals within same hour
- Zone = first M5 candle of each hour (HH:00:00 UTC)
- Lifetime: HH:00:05 (zone close) → HH:59:55 (hour end)

### Steps
1. **Mark Zone** = first M5 candle of each hour (HH:00:00 UTC), high → low.
   - Zone defined AFTER HH:00 candle closes (HH:00:05)
   - Skip if HH:00 candle missing or invalid (high ≤ low)
2. **Tunggu Break-solid**: M5 wick crosses zone (high > zhi OR low < zlo)
   - Both sides wick same candle → skip (spike)
3. **Validate break-solid (6-candle confirm)**:
   - 6 M5 candles (30 min) outside zone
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
8. **Lifetime cap**: HH:59:55 (end of hour). Pending limit killed if not filled.

---

## Performance (29 Jun 2026, full backtest 5,622 cases, v2 carry-forward)

### Aggregate

| Metric | Value |
|---|---|
| Cases | 5,622 |
| Total signals | 2,674,725 (avg 476/case) |
| Filled | 2,101,663 |
| WIN | 1,881,356 |
| LOSS | 209,214 |
| OPEN (max 24h hold) | 11,093 |
| NO_FILL | 573,062 |
| **WR (resolved)** | **89.99%** (1,881,356W / 209,214L) |
| **NET pips** | **+8,636,266.2** |
| Avg WIN pips | +8.0 |
| Avg LOSS pips | -30.0 |
| EV per trade | +4.2 pips |
| Runtime | 72 seconds |

### Math sanity check
- WIN avg 8.0p × 89.99% = +7.2p expected per trade
- LOSS avg -30p × 10.01% = -3.0p expected per trade
- EV per trade = **+4.2 pips** ✓ matches NET pips / filled

### Carry-forward behavior (v2)
- **OPEN rate 0.4%** (vs 26% in v1 with hour-end MTM). Carry-forward lets positions resolve across hours.
- **0.4% OPEN** = 11,093 signals still open at 24h max hold. These are typically extended breakouts that take >24h to resolve.
- **Max hold 24h** from entry fill. After 24h, mark-to-market at last close.

### Volume context
- 5,622 cases × ~24 hours/day × 12 M5 candles/hour = ~1.6M M5 candles scanned.
- 2.67M signals = ~1.7 signals per hour per case avg.
- Per year (22-year period): ~121,500 signals/year, ~485 signals/day.

---

## Comparison vs H1 and H4

| Metric | Engine M5 | Engine H4 | Engine H1 |
|---|---|---|---|
| Timeframe | M5 (5-min) | H4 (4-hour) | H1 (1-hour) |
| Zone anchor | HH:00 M5 candle | Senin 08:00-12:00 PROXY | Day-open 01:00 UTC |
| Zone frequency | Every hour (24×/day) | Weekly (1×/Senin) | Daily (1×/day) |
| Lifetime | 1 hour (box) / 24h (carry) | Senin → Jumat | Intraday |
| Confirm | 6 M5 (30 min) | 24 H4 (4 days) | 24 H1 (24 hours) |
| Entry | fib 0.618 of breaksolid | fib 0.618 of zone | fib 0.618 of breaksolid |
| TP | fib -0.272 of breaksolid | next_swing_fwd | next_swing_fwd |
| SL | 30 pips fixed ($3.00) | 100 pips fixed ($10) | 100 pips fixed ($10) |
| Cases | 5,622 | 5,622 (Senin only) | 5,622 |
| Signals/Trades | 2.1M | 769 | 4,321 |
| **WR** | **89.99%** | 95.03% | 88.22% |
| NET pips | +8,636,266 | +174,399 | +272,973 |
| Avg pips/trade | +4.1 (NET) | +226.8 | +63.2 |

**Key differences**:
- **M5 volume** >> H4/H1 (2.1M trades vs 4K / 800). Per-trade pips smaller (4-8) but volume compensates.
- **H4/H1** are swing-based TP (large moves). M5 uses fib extension TP (small moves).
- **Carry-forward** lets M5 resolve across hours. H1/H4 use swing_fwd within their natural lifetime.

---

## Caveats & Open Questions

1. **WR 100% is structurally suspicious**. With 30-pip SL and 1-hour lifetime, SL rarely triggers. Real backtest needed across all 5,622 cases to confirm.

2. **OPEN rate 26% is high**. Most signals are mark-to-market. For honest evaluation, OPEN positions should either:
   - Be excluded from WR
   - Be carried forward across hours (cross-hour position management)
   - Use a longer lifetime cap

3. **TP at fib -0.272 of breaksolid move is tiny**. May need wider TP or different TP mechanism (e.g., next swing low, similar to H4).

4. **Pip size**: 1 pip = $0.10 assumed (matches H1/H4). User should verify.

5. **Multi-entry per box**: Currently each signal processed independently. Should they share a single open position (cap at 1 active trade per box)? Or unlimited entries?

---

## KEY DEFINITIONS

| Istilah | Definisi |
|---|---|
| **OZ (zone)** | First M5 candle of each hour (HH:00 UTC), high → low |
| **Box** | Per-hour zone, replaced at HH:00 |
| **Break-solid** | M5 wick crosses zone AND stays outside 6 candles (30 min) |
| **Spike** | Both sides wick in single candle → skip |
| **Breaksolid move** | Candle range from breakout extreme to zone edge |
| **Fibo 0** | Breakout candle extreme (high for buy, low for sell) |
| **Fibo 1** | Zone edge (zhi for buy, zlo for sell) |
| **Entry** | Fib 0.618 = retrace 61.8% from breakout toward zone |
| **TP** | Fib -0.272 = extension 27.2% beyond breakout |
| **SL** | 30 pips fixed from entry |
| **Lifetime** | HH:00:05 → HH:59:55 (~55 minutes) |

---

## Files (this repo)

- **Engine**: `src/engine-m5.js` (clean JS, Rust-portable)
- **Params**: `config/params-m5.json`
- **Method**: `docs/method-m5.md` (this file)

## Next Steps

1. Run full backtest across all 5,622 cases
2. Verify pip size convention with user ($0.10 or $0.01)
3. Decide on OPEN position handling (mark-to-market vs carry-forward vs exclude)
4. Consider widening TP (e.g., fib -0.5 or -1.0 extension)
5. Port to Rust (see RUST_PORT.md)