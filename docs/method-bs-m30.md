# Breaksolid M30 Method — Ghaith XAUUSD (Engine BS-M30)

## Overview

Breaksolid-only M30 engine. No zone, no fib entry — pure breaksolid detection on M30 timeframe.

**Key difference from other engines:** This engine does NOT use zone-based entry or fib 0.618 pullback. It detects breaksolid events and places pending limits directly at the broken level.

## Strategy Rules

### 1. Breaksolid Detection
- **Buy break:** Current M30 candle CLOSE > previous M30 candle HIGH
- **Sell break:** Current M30 candle CLOSE < previous M30 candle LOW
- The broken level = previous candle's HIGH (buy) or LOW (sell)

### 2. Fresh Level (0 Touch)
- A breaksolid level is "fresh" if it has been touched 0 times
- MAX_TOUCH = 1: level is deleted after 1 touch
- If the touch fills the pending limit → trade activates
- If the touch does NOT fill → level is deleted (no second chance)

### 3. Entry
- **Pending limit** at the broken level (entry price = breaksolid level)
- Buy limit: price must touch from above (low <= level)
- Sell limit: price must touch from below (high >= level)

### 4. Stop Loss (Wick-based)
- **SL = breaksolid candle wick + buffer**
- Buy: SL = breaksolid candle LOW - 2 pips buffer
- Sell: SL = breaksolid candle HIGH + 2 pips buffer

### 5. Take Profit (Swing-based)
- **TP = nearest swing M30** after the breaksolid candle
- Swing detection: period = 3 (candle beats 3 candles on each side)
- Buy: nearest swing HIGH above entry
- Sell: nearest swing LOW below entry

### 6. Multi-Position
- Multiple breaksolid signals can be active simultaneously
- Each signal has its own entry, SL, TP
- No conflict between signals

### 7. Lifetime
- **No expiry** — signal holds until SL/TP hit
- Full forward data walk (no time cap)

## Backtest Results

**5,622 cases, XAUUSD M30, 2004-2026**

| Metric | Value |
|---|---|
| Total levels | 1,086,051 |
| Filled | 1,083,377 |
| Unfilled | 2,674 |
| **Win** | **925,434** |
| **Loss** | **157,939** |
| **Win Rate** | **85.42%** |
| **Net pips** | **+24,960,494** |
| **Avg pips/trade** | **+23.04** |

## Comparison BS-M30 vs BS-H1 vs BS-H4

| TF | Levels | WR | Net pips | Avg/trade |
|---|---|---|---|---|
| **M30** 🏆 | 1,083,377 | **85.42%** | **+24.96M** | +23.04 |
| H1 | 530,685 | 82.61% | +20.4M | +38.45 |
| H4 | 147,484 | 79.24% | ~12.3M | **~93.4** |

M30 punya WR tertinggi (85.42%) dan net pips terbesar (+24.96M). Tapi avg/trade paling kecil (+23.04) karena lebih banyak signal kecil.

## Caveats

1. **Single TF M30** — no multi-TF confirmation. Pure price action on M30.
2. **No zone, no fib** — different from H1/H4 weekly engines. Entry is at the broken level, not at fib 0.618 pullback.
3. **Fresh = 0 touch** — level deleted after 1 touch. If price touches but doesn't fill → gone.
4. **Multi-position** — can have multiple active trades. Risk management needed.
5. **No expiry** — trades can stay open indefinitely until SL/TP hit.
6. **Higher signal count** — M30 generates 2x more signals than H1, 7x more than H4. More trades = more commission/slippage.

## File Pointers

- **Engine:** `src/engine-bs-m30.js`
- **Params:** `config/params-bs-m30.json`
- **Method spec:** `docs/method-bs-m30.md` (this file)
- **Backtest source:** `Hermes-Ghaits/method/production-final/engine-bs-h4.js` (adapted for M30)
