# Breaksolid H4 Method — Ghaith XAUUSD (Engine BS-H4)

## Overview

Breaksolid-only H4 engine. No zone, no fib entry — pure breaksolid detection on H4 timeframe.

**Key difference from other engines:** This engine does NOT use zone-based entry or fib 0.618 pullback. It detects breaksolid events and places pending limits directly at the broken level.

## Strategy Rules

### 1. Breaksolid Detection
- **Buy break:** Current H4 candle CLOSE > previous H4 candle HIGH
- **Sell break:** Current H4 candle CLOSE < previous H4 candle LOW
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
- Average SL distance: ~41.8 pips

### 5. Take Profit (Swing-based)
- **TP = nearest swing H4** after the breaksolid candle
- Swing detection: period = 3 (candle beats 3 candles on each side)
- Buy: nearest swing HIGH above entry
- Sell: nearest swing LOW below entry
- Average TP distance: ~128.8 pips

### 6. Multi-Position
- Multiple breaksolid signals can be active simultaneously
- Each signal has its own entry, SL, TP
- No conflict between signals

### 7. Lifetime
- **No expiry** — signal holds until SL/TP hit
- Full forward data walk (no time cap)

## Backtest Results

**5,622 cases, XAUUSD H4, 2004-2026**

| Metric | Value |
|---|---|
| Total levels | 148,207 |
| Filled | 147,484 |
| Unfilled | 723 |
| **Win** | **104,411** |
| **Loss** | **27,354** |
| **Win Rate** | **79.24%** |
| Avg SL | 41.8 pips |
| Avg TP | 128.8 pips |
| **RR** | **1:4.39** |
| **Net pips** | **~12.3M** |
| **Avg pips/trade** | **~93.4** |

## Comparison vs Other Configs

| Config | WR | Net pips | Avg/trade | RR |
|---|---|---|---|---|
| **Wick SL + swing TP** 🏆 | **79.24%** | **~12.3M** | **~93.4** | **1:4.39** |
| Wick SL + TP100 | 49.74% | +4.8M | +34.8 | 1:2.4 |
| SL100 TP200 | 41.56% | ? | ? | 1:2.0 |
| SL100 TP300 | 28.92% | +1.6M | +15.66 | 1:3.0 |

**Why swing TP > fixed TP:** Swing TP is adaptive — target matches market structure. Fixed TP (100-300 pips) is too far, many trades hit SL before reaching TP.

## Caveats

1. **Single TF H4** — no multi-TF confirmation. Pure price action on H4.
2. **No zone, no fib** — different from H1/H4 weekly engines. Entry is at the broken level, not at fib 0.618 pullback.
3. **Fresh = 0 touch** — level deleted after 1 touch. If price touches but doesn't fill → gone.
4. **Multi-position** — can have multiple active trades. Risk management needed.
5. **No expiry** — trades can stay open indefinitely until SL/TP hit.

## File Pointers

- **Engine:** `src/engine-bs-h4.js`
- **Params:** `config/params-bs-h4.json`
- **Method spec:** `docs/method-bs-h4.md` (this file)
- **Backtest source:** `Hermes-Ghaits/method/production-final/engine-bs-h4.js`
