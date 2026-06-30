#!/usr/bin/env node
"use strict";

// =============================================================================
// M1 M15-Box — Engine M1 DETERMINISTIC engine — Ghaith XAUUSD (v1, WORKING)
// =============================================================================
//
// Per-15min box breakout strategy on M1 (1-minute) timeframe with CARRY-FORWARD:
//   - 96 windows/day at UTC MM:00 where MM ∈ {00, 15, 30, 45}
//   - Each window's zone = high/low of FIRST M1 candle of that 15min window
//   - Zone is FRESH per 15min window (no zone carry-forward)
//   - SIGNALS carry-forward across windows: a filled signal continues holding
//     until SL/TP hit OR max 24h from fill (default)
//   - Multi-position allowed (multiple signals fill in same window, all hold)
//
// Strategy (mirror M5/M15):
//   TF = M1 (1-min). Zone = first M1 candle of each 15min window.
//   Wick crosses zone (high > zhi OR low < zlo). Both-sides wick = skip (spike).
//   Confirm = 5 M1 candles (5 min) outside zone.
//   After confirm, draw fibo of breaksolid move:
//     fib 0 = breakout candle extreme (high for buy, low for sell)
//     fib 1 = zone edge (zhi for buy, zlo for sell)
//     fib 0.618 = retrace 61.8% from breakout toward zone → ENTRY
//     fib -0.272 = extension 27.2% beyond breakout → TP
//   SL = FIXED 30 pips ($3.00, 1 pip = $0.10). Hard-locked.
//   Carry-forward: OPEN signal holds cross-window until SL/TP or 24h max.
//
// =============================================================================

const fs = require("fs");
const path = require("path");

const PARAMS = {
  fib_entry: 0.618,
  fib_tp: -0.272,
  sl_pips_fixed: 30,
  sl_locked: true,
  confirm_window: 5,           // 5 M1 candles = 5 min
  wick_window: 5,              // 5 M1 candles = 5 min
  pip: 0.10,
  window_minutes: 15,          // 15min window
  max_hold_hours: 24,          // max carry-forward lifetime from fill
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
const WICK_WINDOW = P.wick_window;
const WINDOW_MINUTES = P.window_minutes;
const WINDOW_MS = WINDOW_MINUTES * 60 * 1000;
const MAX_HOLD_MS = P.max_hold_hours * 60 * 60 * 1000;

// ---- Pure helpers ----

function round2(v) { return Math.round(v * 100) / 100; }

function isWeekend(ms) {
  const dow = new Date(ms).getUTCDay();
  return dow === 0 || dow === 6;
}

// Find the 15min window anchor for a given timestamp
function windowAnchorMs(ms) {
  const d = new Date(ms);
  const m = d.getUTCMinutes();
  const anchorMin = Math.floor(m / WINDOW_MINUTES) * WINDOW_MINUTES;
  return Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate(), d.getUTCHours(), anchorMin, 0, 0);
}

function groupCandlesByWindow(candles) {
  const windows = new Map();
  for (const k of candles) {
    const ms = k.ms;
    if (isWeekend(ms)) continue;
    const anchorMs = windowAnchorMs(ms);
    if (!windows.has(anchorMs)) windows.set(anchorMs, []);
    windows.get(anchorMs).push(k);
  }
  return windows;
}

function findZoneCandle(windowCandles) {
  if (windowCandles.length === 0) return -1;
  const first = windowCandles[0];
  if (first.high <= first.low) return -1;
  return 0;
}

function isSpike(candle, zlo, zhi) {
  return candle.high > zhi && candle.low < zlo;
}

function detectSignals(windowCandles, zoneIdx, zlo, zhi) {
  const signals = [];
  const pending = [];
  for (let i = zoneIdx + 1; i < windowCandles.length; i++) {
    const k = windowCandles[i];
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

function findFillIdx(windowCandles, signal, entry) {
  for (let i = signal.wick_idx + 1; i < windowCandles.length; i++) {
    const k = windowCandles[i];
    if (k.low <= entry && entry <= k.high) return i;
  }
  return null;
}

function findGlobalIdx(allCandles, ms) {
  let lo = 0, hi = allCandles.length - 1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (allCandles[mid].ms < ms) lo = mid + 1;
    else if (allCandles[mid].ms > ms) hi = mid - 1;
    else return mid;
  }
  return -1;
}

// Simulate all filled signals with carry-forward + partial TP + SL+.
// Each signal has 2 legs:
//   Leg A: 50% at TP1 (+30 pips), SL moves to BE+3 after TP1 hit
//   Leg B: 50% at TP_final (+50 pips) OR stopped at BE+3 after TP1 hit
function simulateSignalsCarryForward(openSignals, allCandles) {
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

function analyzeCase(caseDir, opts) {
  opts = opts || {};
  const quiet = opts.quiet;

  const metaPath = path.join(caseDir, "case-meta.json");
  if (!fs.existsSync(metaPath)) {
    if (!quiet) console.error("No case-meta.json in", caseDir);
    return null;
  }
  const meta = JSON.parse(fs.readFileSync(metaPath, "utf8"));

  const fwdPath = path.join(caseDir, "forward", "ohlc-1.json");
  const allCandles = loadCandles(fwdPath);
  if (allCandles.length === 0) {
    return { case_id: meta.case_id, signals: [], reason: "no_m1_data" };
  }

  const windowsMap = groupCandlesByWindow(allCandles);
  const sortedWindowAnchors = Array.from(windowsMap.keys()).sort((a, b) => a - b);

  const openSignals = [];
  const noFillSignals = [];

  for (const windowAnchor of sortedWindowAnchors) {
    const windowCandles = windowsMap.get(windowAnchor);
    if (!windowCandles || windowCandles.length < 2) continue;

    const zoneIdx = findZoneCandle(windowCandles);
    if (zoneIdx < 0) continue;
    const zone = windowCandles[zoneIdx];
    const zlo = zone.low, zhi = zone.high;
    const width = zhi - zlo;
    if (width <= 0) continue;

    const signals = detectSignals(windowCandles, zoneIdx, zlo, zhi);

    for (const sig of signals) {
      const lv = computeLevels(sig, zlo, zhi);
      const fillIdxLocal = findFillIdx(windowCandles, sig, lv.entry);
      if (fillIdxLocal === null) {
        noFillSignals.push({
          dir: sig.dir,
          window_utc: new Date(windowAnchor).toISOString(),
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

      const fillMs = windowCandles[fillIdxLocal].ms;
      const globalFillIdx = findGlobalIdx(allCandles, fillMs);

      openSignals.push({
        dir: sig.dir,
        window_utc: new Date(windowAnchor).toISOString(),
        wick_time: sig.wick_candle.time,
        fill_time: windowCandles[fillIdxLocal].time,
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

  const allTrades = simulateSignalsCarryForward(openSignals, allCandles);

  return {
    case_id: meta.case_id,
    anchor: meta.anchor,
    total_signals: openSignals.length + noFillSignals.length,
    filled: openSignals.length,
    no_fill: noFillSignals.length,
    trades: allTrades,
    no_fill_signals: noFillSignals,
  };
}

module.exports = {
  round2, isWeekend, windowAnchorMs,
  groupCandlesByWindow, findZoneCandle, isSpike, detectSignals,
  computeLevels, findFillIdx, findGlobalIdx, simulateSignalsCarryForward,
  analyzeCase, loadCandles,
  PARAMS, PIP, FIB_ENTRY, FIB_TP, SL_PIPS, SL_DOLLAR,
  CONFIRM_WINDOW, WICK_WINDOW, WINDOW_MINUTES, WINDOW_MS, MAX_HOLD_MS,
};

if (require.main === module) {
  const caseDir = process.argv[2];
  if (!caseDir) {
    console.error("Usage: node engine-m1.js <case-folder>");
    process.exit(1);
  }
  const result = analyzeCase(caseDir, { quiet: false });
  if (!result) {
    console.error("Analysis failed for", caseDir);
    process.exit(2);
  }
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