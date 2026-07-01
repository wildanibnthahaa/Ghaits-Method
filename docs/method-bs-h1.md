# Breaksolid H1 Method — Ghaith XAUUSD (Engine BS-H1)

## Overview

Breaksolid-only H1 engine. No zone, no fib entry — pure breaksolid detection on H1 timeframe.

**Key difference from other engines:** This engine does NOT use zone-based entry or fib 0.618 pullback. It detects breaksolid events and places pending limits directly at the broken level.

## Strategy Rules

### 1. Breaksolid Detection
- **Buy break:** Current H1 candle CLOSE > previous H1 candle HIGH
- **Sell break:** Current H1 candle CLOSE < previous H1 candle LOW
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
- **TP = nearest swing H1** after the breaksolid candle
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

**5,622 cases, XAUUSD H1, 2004-2026**

| Metric | Value |
|---|---|
| Total levels | 532,095 |
| Filled | 530,685 |
| Unfilled | 1,410 |
| **Win** | **438,392** |
| **Loss** | **92,291** |
| **Win Rate** | **82.61%** |
| **Net pips** | **+20,402,848** |
| **Avg pips/trade** | **+38.45** |

## Comparison BS-H1 vs BS-H4

| Metric | BS-H1 | BS-H4 |
|---|---|---|
| Levels | 532,095 | 148,207 |
| Filled | 530,685 | 147,484 |
| **WR** | **82.61%** | 79.24% |
| **Net pips** | **+20.4M** | ~12.3M |
| Avg/trade | +38.45 | **~93.4** |

H1 lebih banyak signal (3.6x) dan WR lebih tinggi (+3.4pp). Tapi H4 avg/trade lebih besar (2.4x) karena H4 candle lebih besar = swing TP lebih jauh.

## Caveats

1. **Single TF H1** — no multi-TF confirmation. Pure price action on H1.
2. **No zone, no fib** — different from H1/H4 weekly engines. Entry is at the broken level, not at fib 0.618 pullback.
3. **Fresh = 0 touch** — level deleted after 1 touch. If price touches but doesn't fill → gone.
4. **Multi-position** — can have multiple active trades. Risk management needed.
5. **No expiry** — trades can stay open indefinitely until SL/TP hit.
6. **Higher signal count** — H1 generates 3.6x more signals than H4. More trades = more commission/slippage.

## File Pointers

- **Engine:** `src/engine-bs-h1.js`
- **Params:** `config/params-bs-h1.json`
- **Method spec:** `docs/method-bs-h1.md` (this file)
- **Backtest source:** `Hermes-Ghaits/method/production-final/engine-bs-h4.js` (adapted for H1)
