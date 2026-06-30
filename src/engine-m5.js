#!/usr/bin/env node
"use strict";

// =============================================================================
// M5 Intraday Box — Engine M5 DETERMINISTIC engine — Ghaith XAUUSD (v2)
// =============================================================================
//
// Per-hour box breakout strategy on M5 (5-minute) timeframe. Carry-forward
// positions: OPEN signals continue holding until SL/TP or max lifetime.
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
//   Multi-position allowed: each signal holds independently.
//   Carry-forward: OPEN signal at hour close continues holding until SL/TP
//     or max lifetime (24h from fill, default).
//   New box at HH:00 can fire new signal while old signal still holding.
//
// =============================================================================
// RUST PORT NOTES (see RUST_PORT.md for full conversion guide)
// =============================================================================
// Pure functions (no I/O, no Date.now): round2, isWeekend,
//   groupCandlesByHour, findZoneCandle, isSpike, detectSignals,
//   computeLevels, simulateSignals.
// Side-effecting (need I/O wrapper in Rust):
//   - loadParams()    → load config/params-m5.json
//   - analyzeCase()   → reads forward/ohlc-5.json + case-meta.json,
//                       returns per-signal results (carry-forward aware)
//
// =============================================================================

const fs = require("fs");
const path = require("path");

// ---- Tunable parameters ----
const PARAMS = {
  fib_entry: 0.618,
  fib_tp: -0.272,
  sl_pips_fixed: 30,
  sl_locked: true,
  lot: 0.02,
  confirm_window: 6,
  pip: 0.10,
  lifetime_minutes: 60,         // box lifetime (1 hour)
  max_hold_hours: 24,           // max hold from entry fill (24h = 1 trading day)
  hour_anchor_hour_utc: 0,
};

const P = PARAMS;
const PIP = P.pip;
const FIB_ENTRY = P.fib_entry;
const FIB_TP = P.fib_tp;
const SL_PIPS = P.sl_pips_fixed;
const SL_DOLLAR = 30 * PIP;
const TP1_PIPS = 30;
const TP_FINAL_PIPS = 50;
const SL_PLUS_PIPS = 3;
const CONFIRM_WINDOW = P.confirm_window;
const LIFETIME_MS = P.lifetime_minutes * 60 * 1000;
const MAX_HOLD_MS = P.max_hold_hours * 60 * 60 * 1000;

// ---- Pure helpers ----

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

function hourAnchorMs(ms) {
  const p = utcParts(ms);
  return Date.UTC(p.y, p.mo, p.d, p.h, 0, 0, 0);
}

function isWeekend(ms) {
  const dow = new Date(ms).getUTCDay();
  return dow === 0 || dow === 6;
}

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

function findZoneCandle(hourCandles) {
  if (hourCandles.length === 0) return -1;
  const first = hourCandles[0];
  if (first.high <= first.low) return -1;
  return 0;
}

function isSpike(candle, zlo, zhi) {
  return candle.high > zhi && candle.low < zlo;
}

// Detect M5 break-solid signals within an hour bucket.
function detectSignals(hourCandles, zoneIdx, zlo, zhi) {
  const signals = [];
  const pending = [];
  for (let i = zoneIdx + 1; i < hourCandles.length; i++) {
    const k = hourCandles[i];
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
function computeLevels(signal, zlo, zhi) {
  const dir = signal.dir;
  const wick = signal.wick_candle;
  let entry, sl, tp1, tp_final, breakoutExtreme, zoneEdge;

  if (dir === "buy") {
    breakoutExtreme = wick.high;
    zoneEdge = zhi;
    entry = breakoutExtreme + FIB_ENTRY * (zoneEdge - breakoutExtreme);
    tp1 = entry + TP1_PIPS * PIP;
    tp_final = entry + TP_FINAL_PIPS * PIP;
    sl = entry - SL_DOLLAR;
  } else {
    breakoutExtreme = wick.low;
    zoneEdge = zlo;
    entry = breakoutExtreme + FIB_ENTRY * (zoneEdge - breakoutExtreme);
    tp1 = entry - TP1_PIPS * PIP;
    tp_final = entry - TP_FINAL_PIPS * PIP;
    sl = entry + SL_DOLLAR;
  }
  return { entry, sl, tp1, tp_final, breakoutExtreme, zoneEdge };
}

// Find entry fill within the hour. Returns fill_idx or null.
function findFillIdx(hourCandles, signal, entry) {
  for (let i = signal.wick_idx + 1; i < hourCandles.length; i++) {
    const k = hourCandles[i];
    if (k.low <= entry && entry <= k.high) return i;
  }
  return null;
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

// Simulate all filled signals with carry-forward + partial TP + SL+.
// Each signal has 2 legs:
//   Leg A: 50% at TP1 (+30 pips), SL moves to BE+3 after TP1 hit
//   Leg B: 50% at TP_final (+50 pips) OR stopped at BE+3 after TP1 hit
function simulateSignals(openSignals, allCandles, startIdx) {
  const results = [];
  for (const sig of openSignals) {
    let exited = false;
    const fillMs = allCandles[sig.fill_idx].ms;
    const maxExitMs = fillMs + MAX_HOLD_MS;
    const isBuy = sig.dir === "buy";
    const slPlus = isBuy ? sig.entry + SL_PLUS_PIPS * PIP : sig.entry - SL_PLUS_PIPS * PIP;
    let tp1Hit = false;

    for (let i = sig.fill_idx + 1; i < allCandles.length; i++) {
      const k = allCandles[i];

      if (!tp1Hit) {
        // ---- Before TP1: check SL first (conservative), then TP1 ----
        const slHit = isBuy ? k.low <= sig.sl : k.high >= sig.sl;
        const tp1HitNow = isBuy ? k.high >= sig.tp1 : k.low <= sig.tp1;

        if (slHit) {
          const pips = isBuy ? (sig.sl - sig.entry) / PIP : (sig.entry - sig.sl) / PIP;
          results.push({ ...sig, outcome: "Loss", pips: round2(pips), exit_label: "LOSS", leg: "A+B", exit_idx: i });
          exited = true; break;
        }
        if (tp1HitNow) {
          tp1Hit = true;
          const pipsA = isBuy ? (sig.tp1 - sig.entry) / PIP : (sig.entry - sig.tp1) / PIP;
          results.push({ ...sig, outcome: "Win", pips: round2(pipsA), exit_label: "TP1", leg: "A", exit_idx: i });
          const tpFinalHit = isBuy ? k.high >= sig.tp_final : k.low <= sig.tp_final;
          if (tpFinalHit) {
            const pipsB = isBuy ? (sig.tp_final - sig.entry) / PIP : (sig.entry - sig.tp_final) / PIP;
            results.push({ ...sig, outcome: "Win", pips: round2(pipsB), exit_label: "TP_FINAL", leg: "B", exit_idx: i });
            exited = true; break;
          }
          const beHit = isBuy ? k.low <= slPlus : k.high >= slPlus;
          if (beHit) {
            const pipsB = isBuy ? (slPlus - sig.entry) / PIP : (sig.entry - slPlus) / PIP;
            results.push({ ...sig, outcome: "Win", pips: round2(pipsB), exit_label: "BE_PLUS", leg: "B", exit_idx: i });
            exited = true; break;
          }
          continue;
        }
      } else {
        // ---- After TP1 hit: check TP_final first, then BE+3 ----
        const tpFinalHit = isBuy ? k.high >= sig.tp_final : k.low <= sig.tp_final;
        if (tpFinalHit) {
          const pipsB = isBuy ? (sig.tp_final - sig.entry) / PIP : (sig.entry - sig.tp_final) / PIP;
          results.push({ ...sig, outcome: "Win", pips: round2(pipsB), exit_label: "TP_FINAL", leg: "B", exit_idx: i });
          exited = true; break;
        }
        const beHit = isBuy ? k.low <= slPlus : k.high >= slPlus;
        if (beHit) {
          const pipsB = isBuy ? (slPlus - sig.entry) / PIP : (sig.entry - slPlus) / PIP;
          results.push({ ...sig, outcome: "Win", pips: round2(pipsB), exit_label: "BE_PLUS", leg: "B", exit_idx: i });
          exited = true; break;
        }
      }

      // Max hold check
      if (k.ms >= maxExitMs) {
        const lastClose = k.close;
        if (!tp1Hit) {
          const pips = isBuy ? (lastClose - sig.entry) / PIP : (sig.entry - lastClose) / PIP;
          results.push({ ...sig, outcome: "Open", pips: round2(pips), exit_label: "EXPIRED_MAX_HOLD", leg: "A+B", exit_idx: i });
        } else {
          const pipsB = isBuy ? (lastClose - sig.entry) / PIP : (sig.entry - lastClose) / PIP;
          results.push({ ...sig, outcome: "Open", pips: round2(pipsB), exit_label: "EXPIRED_MAX_HOLD", leg: "B", exit_idx: i });
        }
        exited = true; break;
      }
    }
    if (!exited) {
      const lastClose = allCandles[allCandles.length - 1].close;
      if (!tp1Hit) {
        const pips = isBuy ? (lastClose - sig.entry) / PIP : (sig.entry - lastClose) / PIP;
        results.push({ ...sig, outcome: "Open", pips: round2(pips), exit_label: "EXPIRED_DATA_END", leg: "A+B", exit_idx: allCandles.length - 1 });
      } else {
        const pipsB = isBuy ? (lastClose - sig.entry) / PIP : (sig.entry - lastClose) / PIP;
        results.push({ ...sig, outcome: "Open", pips: round2(pipsB), exit_label: "EXPIRED_DATA_END", leg: "B", exit_idx: allCandles.length - 1 });
      }
    }
  }
  return results;
}

// Main analysis: scan hours, detect signals, find fills, simulate carry-forward.
function analyzeCase(caseDir, opts) {
  opts = opts || {};
  const quiet = opts.quiet;

  const metaPath = path.join(caseDir, "case-meta.json");
  if (!fs.existsSync(metaPath)) {
    if (!quiet) console.error("No case-meta.json in", caseDir);
    return null;
  }
  const meta = JSON.parse(fs.readFileSync(metaPath, "utf8"));

  const fwdPath = path.join(caseDir, "forward", "ohlc-5.json");
  const allCandles = loadCandles(fwdPath);
  if (allCandles.length === 0) {
    return { case_id: meta.case_id, signals: [], reason: "no_m5_data" };
  }

  // Build a mapping: candle's hour anchor → index range in allCandles
  const hoursMap = groupCandlesByHour(allCandles);
  const sortedHourAnchors = Array.from(hoursMap.keys()).sort((a, b) => a - b);

  // For each hour: detect signals, find fill within hour, add to carry-forward list
  // Then simulate all carry-forward signals starting from their fill
  const allSignals = [];  // entries that filled
  const noFillSignals = [];  // signals that didn't fill

  for (const hourAnchor of sortedHourAnchors) {
    const hourCandles = hoursMap.get(hourAnchor);
    if (!hourCandles || hourCandles.length < 2) continue;

    const zoneIdx = findZoneCandle(hourCandles);
    if (zoneIdx < 0) continue;
    const zone = hourCandles[zoneIdx];
    const zlo = zone.low, zhi = zone.high;
    const width = zhi - zlo;
    if (width <= 0) continue;

    const signals = detectSignals(hourCandles, zoneIdx, zlo, zhi);

    for (const sig of signals) {
      const lv = computeLevels(sig, zlo, zhi);
      // Find fill idx within this hour's candles
      const fillIdxLocal = findFillIdx(hourCandles, sig, lv.entry);
      if (fillIdxLocal === null) {
        noFillSignals.push({
          dir: sig.dir,
          hour_utc: new Date(hourAnchor).toISOString(),
          wick_time: sig.wick_candle.time,
          zone_lo: round2(zlo),
          zone_hi: round2(zhi),
          entry: round2(lv.entry),
          outcome: "NoFill",
          pips: 0,
          exit_label: "NO_FILL",
        });
        continue;
      }
      // Map local hour idx to global allCandles idx
      // hourCandles is a slice of allCandles. We need to find the global idx.
      // Since hourCandles preserves order and timestamps, the local idx 0 corresponds
      // to the first candle with ms == hourAnchor. Find via binary search.
      const fillMs = hourCandles[fillIdxLocal].ms;
      const globalFillIdx = findGlobalIdx(allCandles, fillMs);

      allSignals.push({
        dir: sig.dir,
        hour_utc: new Date(hourAnchor).toISOString(),
        wick_time: sig.wick_candle.time,
        fill_time: hourCandles[fillIdxLocal].time,
        zone_lo: round2(zlo),
        zone_hi: round2(zhi),
        entry: round2(lv.entry),
        sl: round2(lv.sl),
        tp1: round2(lv.tp1),
        tp_final: round2(lv.tp_final),
        fill_idx: globalFillIdx,
      });
    }
  }

  // Simulate all filled signals with carry-forward
  const results = simulateSignals(allSignals, allCandles, 0);

  return {
    case_id: meta.case_id,
    anchor: meta.anchor,
    total_signals: allSignals.length + noFillSignals.length,
    filled: allSignals.length,
    no_fill: noFillSignals.length,
    trades: results,
    no_fill_signals: noFillSignals,
  };
}

function findGlobalIdx(allCandles, ms) {
  // Binary search for exact ms match
  let lo = 0, hi = allCandles.length - 1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (allCandles[mid].ms < ms) lo = mid + 1;
    else if (allCandles[mid].ms > ms) hi = mid - 1;
    else return mid;
  }
  return -1;
}

// ---- Module exports ----

module.exports = {
  round2, candleMs, utcParts, hourAnchorMs, isWeekend,
  groupCandlesByHour, findZoneCandle, isSpike, detectSignals,
  computeLevels, findFillIdx, simulateSignals,
  analyzeCase, loadCandles, findGlobalIdx,
  PARAMS, PIP, FIB_ENTRY, FIB_TP, SL_PIPS, SL_DOLLAR, CONFIRM_WINDOW, LIFETIME_MS, MAX_HOLD_MS,
};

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
  // Summary only
  const summary = {
    case_id: result.case_id,
    total_signals: result.total_signals,
    filled: result.filled,
    no_fill: result.no_fill,
  };
  const buckets = { Win: 0, Loss: 0, Open: 0 };
  let totalPips = 0;
  for (const t of result.trades) {
    buckets[t.outcome] = (buckets[t.outcome] || 0) + 1;
    totalPips += t.pips;
  }
  summary.trades_by_outcome = buckets;
  summary.total_pips = round2(totalPips);
  console.log(JSON.stringify(summary, null, 2));
}