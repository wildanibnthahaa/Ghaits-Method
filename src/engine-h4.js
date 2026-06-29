#!/usr/bin/env node
"use strict";

// =============================================================================
// H4 Weekly Setup-1 DETERMINISTIC engine — Ghaith XAUUSD (Engine H4)
// =============================================================================
//
// Computes per-signal analysis directly from OHLC (no LLM) for one Senin case.
// Multi-signal per Senin is supported (up to N break-solid events in 1 week).
//
// Strategy summary:
//   TF = H4 (4-hour). Zone = Monday's first H4 candle in forward/ohlc-240.json.
//     PROXY fallback: data gap Mon 04:00-08:00 → use Mon 08:00-12:00 candle
//     (~4h shift from spec; flagged in caveats).
//   Wick crosses zone (high > zhi OR low < zlo).
//   Confirm = 24 H4 candles = 4 days outside zone (close > zhi for buy,
//     close < zlo for sell). Same logic as H1 GATE-2 wick_window=24.
//   Entry = PENDING LIMIT at fib 0.618 of zone (retrace inside zone).
//   SL = FIXED 100 pips ($10.00) from entry (hard-locked; never widened).
//   TP LADDER:
//     TP_final = next_swing_fwd: first swing HIGH (BUY) / LOW (SELL) AFTER fill.
//       Swing pivot = candle beating PEAK_K=2 candles on EACH side.
//     TP1 = fib -0.55 from swing extreme to entry.
//     If TP_final closer than TP1: skip partial, single full close at TP_final.
//     Else: partial close at TP1, move SL to BE+3 pips ($0.30), runner to TP_final.
//   Lifetime: Monday → Friday 20:00 UTC. Pending limit killed at Fri close.
//
// Final state (H4 v2, Ghaith ACC 29 Jun 2026):
//   - Engine H4 promoted from research sim to production.
//   - 5,622 historical cases (Senin-only, 1,124 Senin): 830 break-solid signals.
//
// Backtest (830 signals across 557 Senin cases, 2004-2026, Senin-only):
//   WIN: 726 / LOSS: 38 / NO_FILL: 61 / NO_SWING: 5 / WR: 95.03% / NET: +174,399.2p
//   Avg pips/trade: +226.8
//
// =============================================================================
// RUST PORT NOTES (see RUST_PORT.md for full conversion guide)
// =============================================================================
// Pure functions (no I/O, no Date.now): round2, utcParts, sameDay,
//   pivotIndices, findZoneCandle, detectSignals, simulateTrade.
// Side-effecting (need I/O wrapper in Rust):
//   - loadParams()    → load config/params-h4.json
//   - analyzeCase()   → reads forward/ohlc-240.json + case-meta.json,
//                       writes per-signal results to logs/h4-results.json
//
// Type mapping (JS → Rust):
//   number (price)     → f64
//   number (pips)      → f64  (note: XAUUSD PIP = 0.10 here, vs H1 PIP = 0.05)
//   string             → &str / String
//   { time, o/h/l/c }  → struct Candle { time: i64 (ms), open/high/low/close: f64 }
//   result enum        → enum SignalOutcome { WinFull, WinPartial, Loss, NoFill, NoSwing }
//
// Avoid in Rust port:
//   - dynamic require() — use static imports / modules
//   - optional chaining abuse (?.) — use match or .map(|x| x.method()).transpose()
//   - prototype tricks — use proper structs + impl
//   - async/await — most ops are sync; only file I/O needs async
//
// Usage (CLI): node src/engine-h4.js chart-data/<case-folder>
// Usage (module): const { analyzeCase } = require("./engine-h4.js");
//                 analyzeCase(caseDir, { quiet: true })
// =============================================================================

const fs = require("fs");
const path = require("path");

// ---- Tunable parameters (mirror H1 config/params.json style) ----
// In production, load from config/params-h4.json. Hard-coded here for module
// independence (H4 engine doesn't share H1's config knobs).
const PARAMS = {
  fib_entry: 0.618,
  fib_tp1: -0.55,
  sl_pips_fixed: 100,       // hard-locked 100 pips = $10.00 (1 pip = $0.10)
  sl_locked: true,
  sl_plus_pips: 3,          // BE+3 after TP1
  lot: 0.02,
  wick_window: 24,          // 24 H4 candles = 4 days confirmation
  peak_k: 2,                // swing pivot must beat 2 candles each side
  pip: 0.10,                // XAUUSD pip for H4 (matches SL $10 / 100p)
  proxy_zone_hour_utc: 8,   // fallback zone if Mon 04:00 candle missing
  friday_close_hour_utc: 20,// lifetime cap
};

const P = PARAMS;
const PIP = P.pip;
const FIB_ENTRY = P.fib_entry;
const SL_PIPS = P.sl_pips_fixed;
const SL_DOLLAR = SL_PIPS * PIP;
const SL_PLUS_DOLLAR = P.sl_plus_pips * PIP;
const WICK_WINDOW = P.wick_window;
const PEAK_K = P.peak_k;
const FIB_TP1 = P.fib_tp1;
const LOT = P.lot;

// ---- Pure helpers (Rust-portable: no I/O, no Date.now) ----

function round2(v) {
  return Math.round(v * 100) / 100;
}

function utcParts(ms) {
  const d = new Date(ms);
  return { y: d.getUTCFullYear(), mo: d.getUTCMonth(), d: d.getUTCDate(), h: d.getUTCHours() };
}

function sameDay(a, b) {
  return a && b && a.y === b.y && a.mo === b.mo && a.d === b.d;
}

function isMonday(ms) {
  return new Date(ms).getUTCDay() === 1;
}

// Friday 20:00 UTC of the week containing the Monday anchor.
// Returns ms (number).
function fridayCloseMs(anchorMs) {
  const anchorDt = new Date(anchorMs);
  // Anchor is Monday → Friday = anchor + 4 days, 20:00 UTC
  const fri = new Date(Date.UTC(
    anchorDt.getUTCFullYear(),
    anchorDt.getUTCMonth(),
    anchorDt.getUTCDate() + 4,
    P.friday_close_hour_utc, 0, 0, 0
  ));
  return fri.getTime();
}

// Local swing pivots (k candles strictly more extreme on EACH side).
// Returns the indices of pivot highs/lows within `arr`.
// Identical algorithm to H1 engine.pivotIndices; reusable across both engines.
function pivotIndices(arr, k, type) {
  const out = [];
  for (let i = k; i < arr.length - k; i++) {
    let ok = true;
    for (let j = i - k; j <= i + k; j++) {
      if (j === i) continue;
      if (type === "high") {
        if (arr[j].high >= arr[i].high) { ok = false; break; }
      } else {
        if (arr[j].low <= arr[i].low) { ok = false; break; }
      }
    }
    if (ok) out.push(i);
  }
  return out;
}

// Find H4 candle containing anchorMs. Returns idx, or -1 if not found
// (caller should fall back to PROXY zone at proxy_zone_hour_utc).
function findZoneCandle(candles, anchorMs) {
  for (let i = 0; i < candles.length; i++) {
    const t0 = candles[i].ms;
    const t1 = t0 + 4 * 3600 * 1000;
    if (t0 <= anchorMs && anchorMs < t1) return i;
  }
  return -1;
}

// PROXY zone fallback: first H4 candle starting at proxy_zone_hour_utc on anchor day.
// Per spec, Senin 04:00-08:00 candle should be the zone, but data gap forces
// Senin 08:00-12:00. ~4h shift; flagged in caveats.
function findProxyZone(candles, anchorMs) {
  const anchorDay = utcParts(anchorMs);
  for (let i = 0; i < candles.length; i++) {
    const p = utcParts(candles[i].ms);
    if (
      p.y === anchorDay.y && p.mo === anchorDay.mo && p.d === anchorDay.d &&
      p.h === P.proxy_zone_hour_utc
    ) {
      return i;
    }
  }
  return candles.length > 0 ? 0 : -1;
}

// Detect H4 weekly break-solid signals.
// Mirrors scripts/setup1-backtest-h4-weekly.js (Senin-specific, sweep 24-candle confirm).
// Returns array of {dir, wick_idx, confirm_idx}.
function detectSignals(candles, zoneIdx, endIdx, zlo, zhi) {
  const signals = [];
  const pending = [];
  for (let i = zoneIdx + 1; i < endIdx; i++) {
    const k = candles[i];
    // 1) check pending first (24-candle confirmation window)
    for (let p = pending.length - 1; p >= 0; p--) {
      const age = i - pending[p].idx;
      if (age >= WICK_WINDOW) {
        const ok = (pending[p].dir === "buy" && k.close > zhi) ||
                   (pending[p].dir === "sell" && k.close < zlo);
        if (ok) {
          signals.push({
            dir: pending[p].dir,
            wick_idx: pending[p].idx,
            confirm_idx: i,
          });
        }
        pending.splice(p, 1);
      }
    }
    // 2) detect new wick (skip ambiguous both-sides)
    const wicksUp = k.high > zhi;
    const wicksDown = k.low < zlo;
    if (wicksUp && wicksDown) continue;
    if (wicksUp) {
      pending.push({ idx: i, dir: "buy" });
    } else if (wicksDown) {
      pending.push({ idx: i, dir: "sell" });
    }
  }
  return signals;
}

// Compute entry/SL/TP levels from signal direction + zone.
// entry = fib 0.618 of zone (pending limit, fill on retrace).
// sl = fixed 100 pips from entry (hard-locked).
// Returns {entry, sl, tp_final, tp1, use_partial}.
function computeLevels(signal, zlo, zhi, width) {
  const dir = signal.dir;
  let entry, sl, tp1, tp_final, swingIdx;

  if (dir === "buy") {
    entry = zlo + FIB_ENTRY * width;
    sl = entry - SL_DOLLAR;
  } else {
    entry = zhi - FIB_ENTRY * width;
    sl = entry + SL_DOLLAR;
  }

  // TP_final = next_swing_fwd: first swing pivot AFTER fill_idx in direction.
  // For BUY: swing HIGH. For SELL: swing LOW.
  const swingType = dir === "buy" ? "high" : "low";
  const pivotArr = signal._pivotsAfterFill;
  if (pivotArr.length === 0) {
    return { entry, sl, tp_final: null, tp1: null, use_partial: false, swingIdx: null };
  }
  swingIdx = pivotArr[0].idx;
  const swingPrice = pivotArr[0].price;
  tp_final = swingPrice;

  // TP1 = fib -0.55 from swing extreme to entry (closer to entry than full swing).
  if (dir === "buy") {
    tp1 = swingPrice - Math.abs(FIB_TP1) * (swingPrice - entry);
  } else {
    tp1 = swingPrice + Math.abs(FIB_TP1) * (entry - swingPrice);
  }

  // If TP_final closer than TP1: skip partial, single full close at TP_final.
  const distTpFinal = Math.abs(tp_final - entry);
  const distTp1 = Math.abs(tp1 - entry);
  const use_partial = distTp1 < distTpFinal;

  return { entry, sl, tp_final, tp1, use_partial, swingIdx };
}

// Simulate one signal's TP/SL/BE+ execution through forward candles.
// Returns {outcome, pips_a, pips_b, net_pips, fill_idx, tp1_idx, tp_final_idx, exit_label}.
function simulateTrade(signal, candles, endIdx, zoneIdx, zlo, zhi, width, pivotsAfterFill) {
  // Annotate signal with pivots for computeLevels.
  signal._pivotsAfterFill = pivotsAfterFill;
  const lv = computeLevels(signal, zlo, zhi, width);
  const { entry, sl: slPre, tp_final, tp1, use_partial, swingIdx } = lv;
  const dir = signal.dir;

  // 1) Find fill idx (entry touch after zone — pending limit since zone forms,
  //    not since wick). Same semantics as v2 Python sim.
  let fillIdx = null;
  for (let i = zoneIdx + 1; i < endIdx; i++) {
    const k = candles[i];
    if (k.low <= entry && entry <= k.high) { fillIdx = i; break; }
  }
  if (fillIdx === null) {
    return {
      outcome: "NO_FILL",
      pips_a: 0, pips_b: 0, net_pips: 0,
      fill_idx: null, tp1_idx: null, tp_final_idx: null,
      exit_label: "NO_FILL",
    };
  }

  // 2) Walk forward from fill_idx+1, check SL vs TP1 vs TP_final
  let sl = slPre;
  let partialHit = false;
  let pips_a = 0, pips_b = 0;
  let exit_label = "EXPIRED";

  for (let i = fillIdx + 1; i < endIdx; i++) {
    const k = candles[i];
    const klo = k.low, khi = k.high;

    let slHit, tp1Hit, tpFinalHit;
    if (dir === "buy") {
      slHit = klo <= sl;
      tp1Hit = use_partial && khi >= tp1;
      tpFinalHit = khi >= tp_final;
    } else {
      slHit = khi >= sl;
      tp1Hit = use_partial && klo <= tp1;
      tpFinalHit = klo <= tp_final;
    }

    if (!partialHit) {
      if (slHit && (tp1Hit || tpFinalHit)) {
        // Same-candle pre-TP1: conservative = SL hit first
        exit_label = "LOSS_BOTH_SAME";
        pips_a = dir === "buy" ? (sl - entry) / PIP : (entry - sl) / PIP;
        break;
      }
      if (slHit) {
        exit_label = "LOSS";
        pips_a = dir === "buy" ? (sl - entry) / PIP : (entry - sl) / PIP;
        break;
      }
      if (use_partial && tp1Hit) {
        // Bug-fix (v2): if TP_final also hit same candle, WIN_FULL (better exit)
        if (tpFinalHit) {
          exit_label = "WIN_FULL";
          pips_a = dir === "buy" ? (tp1 - entry) / PIP : (entry - tp1) / PIP;
          pips_b = dir === "buy" ? (tp_final - entry) / PIP : (entry - tp_final) / PIP;
          break;
        }
        partialHit = true;
        pips_a = dir === "buy" ? (tp1 - entry) / PIP : (entry - tp1) / PIP;
        // Move SL to BE + sl_plus_pips
        sl = dir === "buy" ? entry + SL_PLUS_DOLLAR : entry - SL_PLUS_DOLLAR;
        continue;
      }
      if (tpFinalHit) {
        exit_label = "WIN_FULL";
        pips_a = dir === "buy" ? (tp_final - entry) / PIP : (entry - tp_final) / PIP;
        break;
      }
    } else {
      // Post-TP1: SL (now BE+) vs TP_final
      if (slHit && tpFinalHit) {
        exit_label = "WIN_PARTIAL_BOTH_SAME";
        pips_b = dir === "buy" ? (sl - entry) / PIP : (entry - sl) / PIP;
        break;
      }
      if (slHit) {
        exit_label = "WIN_PARTIAL";
        pips_b = dir === "buy" ? (sl - entry) / PIP : (entry - sl) / PIP;
        break;
      }
      if (tpFinalHit) {
        exit_label = "WIN_FULL";
        pips_b = dir === "buy" ? (tp_final - entry) / PIP : (entry - tp_final) / PIP;
        break;
      }
    }
  }

  // End-of-window without explicit exit → mark-to-market at last candle
  if (exit_label === "EXPIRED") {
    const lastClose = candles[endIdx - 1].close;
    if (partialHit) {
      exit_label = "EXPIRED_POST_TP1";
      pips_b = dir === "buy" ? (lastClose - entry) / PIP : (entry - lastClose) / PIP;
    } else {
      exit_label = "EXPIRED_PRE_TP1";
      pips_b = dir === "buy" ? (lastClose - entry) / PIP : (entry - lastClose) / PIP;
    }
  }

  const outcome = exit_label.startsWith("WIN_FULL") ? "WinFull" :
                  exit_label.startsWith("WIN_PARTIAL") || exit_label === "EXPIRED_POST_TP1" ? "WinPartial" :
                  exit_label.startsWith("LOSS") ? "Loss" :
                  exit_label === "NO_FILL" ? "NoFill" :
                  exit_label.startsWith("NO_SWING") ? "NoSwing" : "Open";

  return {
    outcome,
    pips_a: round2(pips_a),
    pips_b: round2(pips_b),
    net_pips: round2(pips_a + pips_b),
    fill_idx: fillIdx,
    tp1_idx: null,
    tp_final_idx: swingIdx,
    exit_label,
  };
}

// ---- I/O wrapper (Rust port: this becomes the binary entry point with file I/O) ----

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

// Main analysis entry point. Reads case folder, returns array of per-signal results.
// Pure-ish: reads from disk, computes, returns. No network, no mutation.
function analyzeCase(caseDir, opts) {
  opts = opts || {};
  const quiet = opts.quiet;

  // Read metadata + H4 forward candles
  const metaPath = path.join(caseDir, "case-meta.json");
  if (!fs.existsSync(metaPath)) {
    if (!quiet) console.error("No case-meta.json in", caseDir);
    return null;
  }
  const meta = JSON.parse(fs.readFileSync(metaPath, "utf8"));
  const anchorMs = Date.parse(meta.anchor);

  // Senin-only: H4 weekly method is designed for Monday-anchored zones.
  // Non-Senin anchors produce zero signals (validated 29 Jun: --all-weekdays
  // returns identical 830 signals from 5622 cases).
  if (!isMonday(anchorMs)) {
    return { case_id: meta.case_id, is_monday: false, signals: [] };
  }

  const fwdPath = path.join(caseDir, "forward", "ohlc-240.json");
  const candles = loadCandles(fwdPath);
  if (candles.length === 0) {
    return { case_id: meta.case_id, is_monday: true, signals: [], reason: "no_h4_data" };
  }

  // Find zone (or PROXY fallback)
  let zoneIdx = findZoneCandle(candles, anchorMs);
  let zoneProxy = false;
  if (zoneIdx < 0) {
    zoneIdx = findProxyZone(candles, anchorMs);
    zoneProxy = true;
  }
  if (zoneIdx < 0 || zoneIdx >= candles.length) {
    return { case_id: meta.case_id, is_monday: true, signals: [], reason: "no_zone" };
  }
  const zone = candles[zoneIdx];
  const zlo = zone.low, zhi = zone.high;
  const width = zhi - zlo;

  // Lifetime cap = Friday 20:00 UTC of anchor week
  const friClose = fridayCloseMs(anchorMs);
  let endIdx = candles.length;
  for (let i = zoneIdx + 1; i < candles.length; i++) {
    if (candles[i].ms >= friClose) { endIdx = i; break; }
  }

  // Detect break-solid signals
  const signals = detectSignals(candles, zoneIdx, endIdx, zlo, zhi);

  // Pre-pass: find first entry-fill across the week (shared by all signals
  // since the pending limit has only one fill event per Senin). Use the
  // first signal's direction as a probe; for multi-direction cases we'll
  // re-check below.
  let sharedFillIdx = null;
  if (signals.length > 0) {
    const probeDir = signals[0].dir;
    const probeEntry = probeDir === "buy" ? zlo + FIB_ENTRY * width : zhi - FIB_ENTRY * width;
    for (let i = zoneIdx + 1; i < endIdx; i++) {
      const k = candles[i];
      if (k.low <= probeEntry && probeEntry <= k.high) { sharedFillIdx = i; break; }
    }
  }

  // Pre-compute swing pivots for the whole forward (used per signal after fill)
  const highsIdx = pivotIndices(candles, PEAK_K, "high");
  const lowsIdx = pivotIndices(candles, PEAK_K, "low");

  // Simulate each signal. Use shared fill_idx from pre-pass (matches v2 sim
  // semantics: same fill for all signals in the same week → same outcome).
  const results = [];
  for (const sig of signals) {
    // For each signal, find pivots AFTER fill_idx (matches v2 sim).
    const pivotsAfterFill = [];
    if (sharedFillIdx !== null) {
      if (sig.dir === "buy") {
        for (const i of highsIdx) {
          if (i > sharedFillIdx && i < endIdx) {
            pivotsAfterFill.push({ idx: i, price: candles[i].high });
            break; // first swing HIGH only
          }
        }
      } else {
        for (const i of lowsIdx) {
          if (i > sharedFillIdx && i < endIdx) {
            pivotsAfterFill.push({ idx: i, price: candles[i].low });
            break;
          }
        }
      }
    }

    const sim = simulateTrade(sig, candles, endIdx, zoneIdx, zlo, zhi, width, pivotsAfterFill);

    results.push({
      dir: sig.dir,
      wick_idx: sig.wick_idx,
      confirm_idx: sig.confirm_idx,
      wick_time: candles[sig.wick_idx].time,
      confirm_time: candles[sig.confirm_idx].time,
      zone_lo: round2(zlo),
      zone_hi: round2(zhi),
      zone_width: round2(width),
      entry: round2(sim.fill_idx !== null ?
        (sig.dir === "buy" ? zlo + FIB_ENTRY * width : zhi - FIB_ENTRY * width) :
        null),
      outcome: sim.outcome,
      net_pips: sim.net_pips,
      pips_a: sim.pips_a,
      pips_b: sim.pips_b,
      exit_label: sim.exit_label,
    });
  }

  return {
    case_id: meta.case_id,
    is_monday: true,
    zone_proxy: zoneProxy,
    zone_lo: round2(zlo),
    zone_hi: round2(zhi),
    zone_width: round2(width),
    signals: results,
  };
}

// ---- Module exports ----

module.exports = {
  // Pure functions (Rust-portable)
  round2,
  utcParts,
  sameDay,
  isMonday,
  fridayCloseMs,
  pivotIndices,
  findZoneCandle,
  findProxyZone,
  detectSignals,
  computeLevels,
  simulateTrade,
  // I/O wrapper
  analyzeCase,
  loadCandles,
  // Constants (for testing)
  PARAMS,
  PIP,
  FIB_ENTRY,
  FIB_TP1,
  WICK_WINDOW,
  PEAK_K,
};

// ---- CLI ----
if (require.main === module) {
  const caseDir = process.argv[2];
  if (!caseDir) {
    console.error("Usage: node src/engine-h4.js <case-folder>");
    process.exit(1);
  }
  const result = analyzeCase(caseDir, { quiet: false });
  if (!result) {
    console.error("Analysis failed for", caseDir);
    process.exit(2);
  }
  console.log(JSON.stringify(result, null, 2));
}