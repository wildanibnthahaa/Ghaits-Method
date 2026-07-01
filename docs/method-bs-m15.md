# Breaksolid M15 Method — Ghaith XAUUSD (Engine BS-M15)

## Overview

Breaksolid-only M15 engine. No zone, no fib entry — pure breaksolid detection on M15 timeframe.

## Strategy Rules

1. **Breaksolid:** M15 close > prev candle HIGH (buy) or < prev candle LOW (sell)
2. **Fresh level:** 0 touch (MAX_TOUCH = 1, deleted after 1 touch)
3. **Entry:** Pending limit at broken level
4. **SL:** breaksolid candle wick + 2 pip buffer
5. **TP:** nearest swing M15 (period = 3)
6. **Multi-position:** multiple signals active simultaneously
7. **No expiry:** signal holds until SL/TP hit

## Backtest Results

**5,622 cases, XAUUSD M15, 2004-2026**

| Metric | Value |
|---|---|
| Filled | 2,205,218 |
| **WIN** | **1,927,899** |
| **LOSS** | **277,303** |
| Unfilled | 5,250 |
| **Win Rate** | **87.43%** |
| **NET pips** | **+30,551,395** |
| Avg pips/trade | +13.85 |

## Comparison BS-M15 vs BS-M30 vs BS-H1 vs BS-H4

| TF | Filled | WR | Net pips | Avg/trade |
|---|---|---|---|---|
| **M15** | 2,205,218 | **87.43%** | **+30.55M** | +13.85 |
| M30 | 1,083,377 | 85.42% | +24.96M | +23.04 |
| H1 | 530,685 | 82.61% | +20.4M | +38.45 |
| H4 | 147,484 | 79.24% | ~12.3M | **~93.4** |

## File Pointers

- **Engine:** `src/engine-bs-m15.js`
- **Params:** `config/params-bs-m15.json`
- **Method spec:** `docs/method-bs-m15.md`
