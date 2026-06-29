#!/usr/bin/env node
"use strict";

// =============================================================================
// M5 Intraday Box — Engine M5 DETERMINISTIC engine — Ghaith XAUUSD
// =============================================================================
//
// Per-hour box breakout strategy on M5 (5-minute) timeframe.
//
// Strategy summary:
//   TF = M5 (5-min). Zone = first M5 candle of each hour (HH:00 candle, high/low).
//   Active for the entire hour (HH:00 to HH:59).
//   Wick crosses zone (high > zhi OR low < zlo). Both-sides wick = skip (spike).
//   Confirm = 6 M5 candles (30 min) outside zone.
//   After confirm, draw fibo of breaksolid move:
//     fib 0 = breakout candle extreme (high for buy, low for sell)
//     fib 1 = zone edge (zhi for buy, zlo for sell)
//     fib 0.618 = retrace 61.8% from breakout toward zone → ENTRY
//     fib -0.272 = extension 27.2% beyond breakout → TP
//   SL = FIXED 30 pips ($3.00, 1 pip = $0.10). Hard-locked.
//   Multi-entry per box allowed.
//   Lifetime cap = HH:59:55 (end of hour). Pending limit killed at hour close.
//
// Final state (Engine M5, Ghaith ACC 29 Jun 2026):
//   - Spec: same entry mechanism as H1/H4 (pending limit at fib retrace),
//     different TP/SL and TF. Boxes defined hourly, not daily/weekly.
//   - Backtest: TBD (engine promoted from spec, awaiting historical backtest).
//
// =============================================================================
// RUST PORT NOTES (see RUST_PORT.md for full conversion guide)
// =============================================================================
// Pure functions (no I/O, no Date.now): round2, isMondayHour, isWeekend,
//   groupCandlesByHour, findZoneCandle, isSpike, detectSignals,
//   computeLevels, simulateTrade.
// Side-effecting (need I/O wrapper in Rust):
//   - loadParams()    → load config/params-m5.json
//   - analyzeCase()   → reads forward/ohlc-5.json + case-meta.json,
//                       returns per-hour results
//
// Type mapping (JS → Rust):
//   number (price)     → f64
//   number (pips)      → f64  (note: XAUUSD PIP = 0.10 here, same as H4)
//   string             → &str / String
//   { time, o/h/l/c }  → struct Candle { time: i64 (ms), open/high/low/close: f64 }
//   result enum        → enum HourOutcome { WinFull, Loss, NoFill, Open, Weekend }
//
// Avoid in Rust port:
//   - dynamic require() — use static imports / modules
//   - optional chaining abuse (?.) — use match or .map(|x| x.method()).transpose()
//   - prototype tricks — use proper structs + impl
//   - async/await — most ops are sync; only file I/O needs async
//
// Usage (CLI): node src/engine-m5.js chart-data/<case-folder>
// Usage (module): const { analyzeCase } = require("./engine-m5.js");
//                 analyzeCase(caseDir, { quiet: true })
// =============================================================================

const fs = require("fs");
const path = require("path");

// ---- Tunable parameters (mirror H1/H4 config style) ----
const PARAMS = {
  fib_entry: 0.618,
  fib_tp: -0.272,
  sl_pips_fixed: 30,        // hard-locked 30 pips = $3.00
  sl_locked: true,
  lot: 0.02,
  confirm_window: 6,         // 6 M5 candles = 30 min outside zone
  pip: 0.10,                 // XAUUSD pip for M5 (matches H4 = $0.10)
  lifetime_minutes: 60,      // 1 hour per box
  hour_anchor_hour_utc: 0,   // box anchored at HH:00 UTC
};

const P = PARAMS;
const PIP = P.pip;
const FIB_ENTRY = P.fib_entry;
const FIB_TP = P.fib_tp;
const SL_PIPS = P.sl_pips_fixed;
const SL_DOLLAR = SL_PIPS * PIP;  // $3.00
const CONFIRM_WINDOW = P.confirm_window;
const LIFETIME_MS = P.lifetime_minutes * 60 * 1000;

// ---- Pure helpers (Rust-portable: no I/O, no Date.now side effects beyond construction) ----

function round2(v) {
  return Math.round(v * 100) / 100;
}

function candleMs(c) {
  return Date.parse(c.time);
}

function utcParts(ms) {
  const d = new Date(ms);
  return { y: d.getUTCFullYear(), mo: d.getUTCMonth(), d: d.getUTCDate(), h: d.getUTCHours() };
}

// Returns the ms timestamp of HH:00:00 UTC for the hour containing the given ms.
function hourAnchorMs(ms) {
  const p = utcParts(ms);
  return Date.UTC(p.y, p.mo, p.d, p.h, 0, 0, 0);
}

// Weekend: Saturday (6) or Sunday (0).
function isWeekend(ms) {
  const dow = new Date(ms).getUTCDay();
  return dow === 0 || dow === 6;
}

// Group consecutive M5 candles into hour buckets keyed by HH:00:00 ms.
function groupCandlesByHour(candles) {
  const hours = new Map();
  for (const k of candles) {
    const ms = candleMs(k);
    if (isWeekend(ms)) continue;
    const anchorMs = hourAnchorMs(ms);
    if (!hours.has(anchorMs)) hours.set(anchorMs, []);
    hours.get(anchorMs).push(k);
  }
  return hours;
}

// Find the HH:00 M5 candle in an hour bucket. Returns idx or -1.
function findZoneCandle(hourCandles) {
  // First M5 candle in the hour = candle at HH:00:00 (ms).
  if (hourCandles.length === 0) return -1;
  // Verify it's at HH:00:00 (the first M5 candle of the hour).
  const first = hourCandles[0];
  const ms = candleMs(first);
  const p = utcParts(ms);
  if (p.h !== new Date(hourAnchorMs(ms)).getUTCHours()) return -1;
  if (first.high <= first.low) return -1;  // invalid zone
  return 0;  // index within hourCandles
}

// Spike: both sides wick in single candle (high > zhi AND low < zlo).
function isSpike(candle, zlo, zhi) {
  return candle.high > zhi && candle.low < zlo;
}

// Detect M5 break-solid signals within an hour bucket.
// Returns array of {dir, wick_idx, confirm_idx}.
// Mirrors H4 sweep logic but with confirm_window = 6 instead of 24.
function detectSignals(hourCandles, zoneIdx, endIdx, zlo, zhi) {
  const signals = [];
  const pending = [];
  for (let i = zoneIdx + 1; i < endIdx; i++) {
    const k = hourCandles[i];

    // 1) Check pending first (6-candle confirmation window)
    for (let p = pending.length - 1; p >= 0; p--) {
      const age = i - pending[p].idx;
      if (age >= CONFIRM_WINDOW) {
        const ok = (pending[p].dir === "buy" && k.close > zhi) ||
                   (pending[p].dir === "sell" && k.close < zlo);
        if (ok) {
          signals.push({
            dir: pending[p].dir,
            wick_idx: pending[p].idx,
            wick_candle: pending[p].wick_candle,
            confirm_idx: i,
          });
        }
        pending.splice(p, 1);
      }
    }

    // 2) Detect new wick (skip spike = both sides touched)
    if (isSpike(k, zlo, zhi)) continue;
    const wicksUp = k.high > zhi;
    const wicksDown = k.low < zlo;
    if (wicksUp) {
      pending.push({ idx: i, dir: "buy", wick_candle: k });
    } else if (wicksDown) {
      pending.push({ idx: i, dir: "sell", wick_candle: k });
    }
  }
  return signals;
}

// Compute entry/SL/TP from breaksolid candle and zone.
//   fib 0   = breakout candle extreme (high for buy, low for sell)
//   fib 1   = zone edge (zhi for buy, zlo for sell)
//   fib 0.618 = retrace 61.8% from breakout toward zone → ENTRY (pending limit)
//   fib -0.272 = extension 27.2% beyond breakout (in breakout direction) → TP
//   SL = 30 pips fixed from entry
function computeLevels(signal, zlo, zhi) {
  const dir = signal.dir;
  const wick = signal.wick_candle;
  let entry, sl, tp, breakoutExtreme, zoneEdge;

  if (dir === "buy") {
    breakoutExtreme = wick.high;
    zoneEdge = zhi;
    entry = breakoutExtreme + FIB_ENTRY * (zoneEdge - breakoutExtreme);
    tp = breakoutExtreme + FIB_TP * (zoneEdge - breakoutExtreme);
    sl = entry - SL_DOLLAR;
  } else { // sell
    breakoutExtreme = wick.low;
    zoneEdge = zlo;
    entry = breakoutExtreme + FIB_ENTRY * (zoneEdge - breakoutExtreme);
    tp = breakoutExtreme + FIB_TP * (zoneEdge - breakoutExtreme);
    sl = entry + SL_DOLLAR;
  }

  return { entry, sl, tp, breakoutExtreme, zoneEdge };
}

// Simulate one signal's TP/SL execution through remaining hour candles.
// Returns {outcome, pips, exit_label, fill_idx}.
function simulateTrade(signal, hourCandles, zoneIdx, zlo, zhi) {
  const dir = signal.dir;
  const { entry, sl, tp } = computeLevels(signal, zlo, zhi);

  // 1) Find fill idx (entry touch after wick — pending limit until hour end)
  // The fill window starts after wick_idx (zone+wick already passed) and ends at hour close.
  let fillIdx = null;
  for (let i = signal.wick_idx + 1; i < hourCandles.length; i++) {
    const k = hourCandles[i];
    if (k.low <= entry && entry <= k.high) { fillIdx = i; break; }
  }
  if (fillIdx === null) {
    return { outcome: "NoFill", pips: 0, exit_label: "NO_FILL", fill_idx: null };
  }

  // 2) Walk forward from fill_idx+1, check SL vs TP
  let pips = 0;
  let exit_label = "EXPIRED";

  for (let i = fillIdx + 1; i < hourCandles.length; i++) {
    const k = hourCandles[i];
    let slHit, tpHit;
    if (dir === "buy") {
      slHit = k.low <= sl;
      tpHit = k.high >= tp;
    } else {
      slHit = k.high >= sl;
      tpHit = k.low <= tp;
    }

    // Same-candle both hit → conservative SL first (single-leg M5, no partial)
    if (slHit && tpHit) {
      exit_label = "LOSS_BOTH_SAME";
      pips = dir === "buy" ? (sl - entry) / PIP : (entry - sl) / PIP;
      return { outcome: "Loss", pips: round2(pips), exit_label, fill_idx: fillIdx };
    }
    if (slHit) {
      exit_label = "LOSS";
      pips = dir === "buy" ? (sl - entry) / PIP : (entry - sl) / PIP;
      return { outcome: "Loss", pips: round2(pips), exit_label, fill_idx: fillIdx };
    }
    if (tpHit) {
      exit_label = "WIN";
      pips = dir === "buy" ? (tp - entry) / PIP : (entry - tp) / PIP;
      return { outcome: "Win", pips: round2(pips), exit_label, fill_idx: fillIdx };
    }
  }

  // End of hour without exit → mark-to-market at last candle
  const lastClose = hourCandles[hourCandles.length - 1].close;
  exit_label = "EXPIRED_OPEN";
  pips = dir === "buy" ? (lastClose - entry) / PIP : (entry - lastClose) / PIP;
  return { outcome: "Open", pips: round2(pips), exit_label, fill_idx: fillIdx };
}

// ---- I/O wrapper ----

function loadCandles(filePath) {
  if (!fs.existsSync(filePath)) return [];
  let parsed;
  try { parsed = JSON.parse(fs.readFileSync(filePath, "utf8")); }
  catch (e) { return []; }
  return (parsed.candles || [])
    .map(c => ({
      time: c.time,
      ms: Date.parse(c.time),
      open: Number(c.open),
      high: Number(c.high != null ? c.high : c.max),
      low: Number(c.low != null ? c.low : c.min),
      close: Number(c.close),
    }))
    .filter(c => Number.isFinite(c.ms) && Number.isFinite(c.open) &&
                  Number.isFinite(c.high) && Number.isFinite(c.low) &&
                  Number.isFinite(c.close))
    .sort((a, b) => a.ms - b.ms);
}

// Main analysis entry point. Returns array of per-hour results.
function analyzeCase(caseDir, opts) {
  opts = opts || {};
  const quiet = opts.quiet;

  const metaPath = path.join(caseDir, "case-meta.json");
  if (!fs.existsSync(metaPath)) {
    if (!quiet) console.error("No case-meta.json in", caseDir);
    return null;
  }
  const meta = JSON.parse(fs.readFileSync(metaPath, "utf8"));
  const anchorMs = Date.parse(meta.anchor);

  const fwdPath = path.join(caseDir, "forward", "ohlc-5.json");
  const allCandles = loadCandles(fwdPath);
  if (allCandles.length === 0) {
    return { case_id: meta.case_id, hours: [], reason: "no_m5_data" };
  }

  // Group candles by hour
  const hoursMap = groupCandlesByHour(allCandles);
  const sortedHourAnchors = Array.from(hoursMap.keys()).sort((a, b) => a - b);

  const results = [];
  for (const hourAnchor of sortedHourAnchors) {
    const hourCandles = hoursMap.get(hourAnchor);
    if (!hourCandles || hourCandles.length < 2) continue;

    // Find zone (HH:00 M5 candle)
    const zoneIdx = findZoneCandle(hourCandles);
    if (zoneIdx < 0) continue;
    const zone = hourCandles[zoneIdx];
    const zlo = zone.low, zhi = zone.high;
    const width = zhi - zlo;
    if (width <= 0) continue;

    // Detect break-solid signals (6-candle confirm within this hour)
    const signals = detectSignals(hourCandles, zoneIdx, hourCandles.length, zlo, zhi);

    // Simulate each signal
    const hourResults = [];
    for (const sig of signals) {
      const sim = simulateTrade(sig, hourCandles, zoneIdx, zlo, zhi);
      hourResults.push({
        dir: sig.dir,
        wick_time: sig.wick_candle.time,
        confirm_time: hourCandles[sig.confirm_idx].time,
        zone_lo: round2(zlo),
        zone_hi: round2(zhi),
        zone_width: round2(width),
        entry: round2(sim.fill_idx !== null ? computeLevels(sig, zlo, zhi).entry : null),
        outcome: sim.outcome,
        pips: sim.pips,
        exit_label: sim.exit_label,
      });
    }

    results.push({
      hour_utc: new Date(hourAnchor).toISOString(),
      zone_lo: round2(zlo),
      zone_hi: round2(zhi),
      zone_width: round2(width),
      signals: hourResults,
    });
  }

  return {
    case_id: meta.case_id,
    anchor: meta.anchor,
    hours: results,
  };
}

// ---- Module exports ----

module.exports = {
  // Pure functions (Rust-portable)
  round2,
  candleMs,
  utcParts,
  hourAnchorMs,
  isWeekend,
  groupCandlesByHour,
  findZoneCandle,
  isSpike,
  detectSignals,
  computeLevels,
  simulateTrade,
  // I/O wrapper
  analyzeCase,
  loadCandles,
  // Constants
  PARAMS,
  PIP,
  FIB_ENTRY,
  FIB_TP,
  SL_PIPS,
  SL_DOLLAR,
  CONFIRM_WINDOW,
  LIFETIME_MS,
};

// ---- CLI ----
if (require.main === module) {
  const caseDir = process.argv[2];
  if (!caseDir) {
    console.error("Usage: node src/engine-m5.js <case-folder>");
    process.exit(1);
  }
  const result = analyzeCase(caseDir, { quiet: false });
  if (!result) {
    console.error("Analysis failed for", caseDir);
    process.exit(2);
  }
  // For CLI, only print hours with signals to keep output manageable
  const activeHours = result.hours.filter(h => h.signals.length > 0);
  console.log(JSON.stringify({
    case_id: result.case_id,
    total_hours: result.hours.length,
    active_hours: activeHours.length,
    hours_with_signals: activeHours,
  }, null, 2));
}