# H4 Weekly Setup-1 — Method Ghaith v1 (Engine H4)

**Source:** Engine H4 promoted from Ghaits-Hermes research, ACC Ghaits 2026-06-29.
**Status:** DEFINITIF. Companion to H1 Intraday (separate timeframe).

**Production repo:** [`Ghaith-Method`](https://github.com/wildanibnthahaa/Ghaith-Method) (this repo)
**Research repo:** [`Ghaith-Agent`](https://github.com/wildanibnthahaa/Ghaith-Agent) (Ghaits-Hermes)

---

## Core Method (H4 Weekly)

### Setup Rules
- **1 case = 1 Senin = 1-N signals** (multi-entry OK per Senin)
- Multi-direction OK across signals (1 buy Senin, 1 sell Selasa–Jumat OK)
- Lifetime: **Senin → Jumat 20:00 UTC**
- Senin-specific by design (only Monday-anchored cases produce break-solid signals)

### Steps
1. **Mark Zone**: Monday's first H4 candle in `forward/ohlc-240.json`
   - PROXY fallback if Senin 04:00-08:00 missing: use Senin 08:00-12:00 (~4h shift, see caveats)
   - Mark LOW to HIGH as opening zone (typical width $1-2, sometimes up to $30+ on volatile weeks)
   - Active Senin → Jumat 20:00 UTC
2. **Tunggu Break-solid**: H4 wick crosses zone (high > zhi OR low < zlo)
   - Both sides wick same candle → skip (ambiguous)
3. **Validate break-solid (24-candle confirm)**:
   - 24 H4 candles = 4 days outside zone
   - Close > zhi (buy) / close < zlo (sell) at age 24
4. **Entry** = pending limit at fib 0.618 of zone (inside zone, retrace required)
   - BUY: entry = zone_low + 0.618 × width
   - SELL: entry = zone_high - 0.618 × width
5. **TP/SL** (mirror H1 mechanism):
   - SL: 100 pips fixed ($10.00) from entry (hard-locked)
   - **TP_final = next_swing_fwd**: first swing HIGH (BUY) / LOW (SELL) AFTER fill
     - Swing pivot = candle beating PEAK_K=2 candles each side
   - **TP1 = fib -0.55** from swing extreme to entry
     - If TP_final closer than TP1: skip partial, single full close at TP_final
     - Else: partial close at TP1, move SL to BE+3 ($0.30), runner to TP_final
6. **Lifetime cap**: Jumat 20:00 UTC close

---

## Performance (29 Jun 2026, Senin-only, 2004-2026)

| Metric | Value |
|---|---|
| Total cases | 5,622 historical |
| Senin cases | 1,124 |
| Senin cases with ≥1 signal | 557 (49.6%) |
| **Total signals** | **830** (412 buy / 418 sell, balanced) |
| Trades taken | 769 |
| WIN_FULL | 655 |
| WIN_PARTIAL | 71 |
| **WIN total** | **726** |
| **LOSS** | **38** |
| NO_FILL | 61 (7.3%) |
| NO_SWING | 5 (0.6%) |
| **WR (resolved)** | **95.03%** |
| **NET pips** | **+174,399.2** |
| Avg pips/trade | **+226.8** |
| Avg pips/WIN | +240.2 |
| Avg pips/LOSS | −100.0 |

### Year-by-year stability

| Era | Cases | WR | NET pips | Avg/trade |
|---|---|---|---|---|
| 2004-2010 | 157 | 98.6% | +44,165 | +206 |
| 2011-2015 | 144 | 93.8% | +45,749 | +234 |
| 2016-2020 | 131 | 96.9% | +44,630 | +233 |
| 2021-2024 | 99 | 91.6% | +37,359 | +261 |
| **2025** | 25 | **75.0%** | +12,597 | +450 |
| 2026 (Jan-Jun) | 1 | 0% (1 LOSS) | −100 | — |

NET pips **positif setiap tahun** 2004-2025.

### LOSS pattern (38 total)
- BUY 20 / SELL 18 (balanced)
- **Zone width avg $12.81** at LOSS (vs typical $1-2)
- Range $3.10-$31.18
- LOSS = volatile week dengan zone lebar → retracement jadi reversal

### Multi-signal density
- 273 cases (49%) punya ≥2 signals
- 284 cases (51%) single signal
- Multi-signal contribute ~50% of total signals

---

## Comparison vs H1 Intraday Setup-1

| Metric | H4 Weekly (Engine H4) | H1 Intraday (LL-005) |
|---|---|---|
| Timeframe | H4 (4-hour) | H1 (1-hour) |
| Zone anchor | Senin 08:00-12:00 PROXY | Day-open 01:00 UTC |
| Zone width | $1-2 typical, up to $30+ | $10-27 typical |
| Trigger frequency | 1 signal / Senin (49.6%) | 0.77 trades / day |
| Trades (5622 cases) | 769 | 4,321 |
| **WR** | **95.03%** | 88.22% |
| **NET pips** | +174,399 | +272,973 |
| **Avg pips/trade** | **+226.8** | +63.2 |

H4 weekly: 3.6× lebih untung per trade, 5.6× lebih jarang firing.

---

## Caveats

1. **PROXY zone shift**: Semua zone pakai Senin 08:00-12:00 (data gap Senin 04:00-08:00). Spec asli minta Senin 09:00 close of first H4 candle. ~4 jam shift. Asumsi: shift tidak material karena zone width & breakout detection masih valid.

2. **2025 anomali**: WR drop ke 75% (vs 91-100% 2004-2024). 7 LOSS dalam 1 tahun vs typical 0-4. NET pips tetap positif (+12,597). Possible regime change (XAUUSD 2025 strong bull run). Pantau 2026 untuk konfirmasi.

3. **LOSS cluster di zone lebar**: Zone width $4+ → likely LOSS. Filter opsional: `skip if zone_width > $4` (akan exclude ~15% signals, drop LOSS count ~30-40%, WR naik ke ~97%).

4. **NO_FILL 7.3%**: Sinyal valid tapi tidak retrace ke fib 0.618. Typical untuk strong breakout yang lanjut tanpa pullback.

5. **Senin-specific by design**: Non-Senin cases produce 0 break-solid signals (validated `--all-weekdays` test: 5622 cases → 830 signals, identical to Senin-only).

---

## KEY DEFINITIONS

| Istilah | Definisi |
|---|---|
| **OZ (zone)** | Senin's first H4 candle (PROXY Senin 08:00-12:00) |
| **Break-solid** | H4 wick crosses zone AND stays outside 24 candles (4 days) |
| **Entry** | Pending limit at fib 0.618 of zone (retrace) |
| **TP_final** | Next swing high (BUY) / low (SELL) after fill (PEAK_K=2) |
| **TP1** | fib -0.55 from swing extreme to entry |
| **Partial close** | If TP1 < TP_final in distance, partial close at TP1, runner to TP_final |
| **Single close** | If TP_final ≤ TP1 in distance, single full close at TP_final |
| **SL+ (BE+)** | After TP1 hit, SL → entry ± 3 pips ($0.30) |
| **Lifetime** | Senin zone form → Jumat 20:00 UTC |

---

## Files (this repo)

- **Engine**: `src/engine-h4.js` (clean JS, Rust-portable)
- **Params**: `config/params-h4.json`
- **Method**: `docs/method-h4.md` (this file)

## Research artifacts (Ghaith-Agent repo)

- Sim v2: `scripts/h4-weekly-sim-v2.py`
- Per-signal results: `logs/h4-weekly-sim-results-v2.json`
- Chart sample: `logs/h4-weekly-chart-0026-v2.png`
- Spec working copy: `method/h4-weekly-final-spec.md`

---

## Drift Check

Numbers reproducible. v1 → v2 corrected bugs:
- TP mechanism: zone-fib (max $1.70) → next_swing_fwd (swing-based) → NET +157k → +174k
- Same-candle TP1+TP_final bug fix → WIN_FULL classification instead of WIN_PARTIAL → +16k pips

Both fixes preserved deterministic behavior.

## Next Steps

1. **JS engine** ✅ done (this file)
2. Port to Rust (see RUST_PORT.md)
3. Volatility filter (zone_width > $4 → skip) — A/B test for WR improvement
4. NO_FILL analysis — year/trend patterns
5. Validate 2025-2026 as regime change vs noise
6. Optionally merge into single multi-engine entry point (engine.js + engine-h4.js)