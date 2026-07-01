#!/usr/bin/env node
"use strict";

// =============================================================================
// Breaksolid M30 DETERMINISTIC engine — Ghaith XAUUSD (Engine BS-M30)
// =============================================================================
//
// Breaksolid-only M30 engine. No zone, no fib entry — pure breaksolid detection.
//
// Strategy summary:
//   TF = M30 (30-minute). Single TF, no multi-TF.
//   Breaksolid = close > prev candle HIGH (buy) or close < prev candle LOW (sell).
//   Fresh = 0 touch on the broken level (MAX_TOUCH = 1, deleted after 1 touch).
//   Pending limit at the broken level (entry = breaksolid level).
//   SL = breaksolid candle wick + buffer (2 pips buffer above/below wick).
//   TP = nearest swing M30 (structural level from opposite side, period = 3).
//   Multi-position: multiple signals can be active simultaneously.
//   No expiry: signal holds until SL/TP hit (full forward data walk).
//
// Final state (BS-M30 v1, Ghaith ACC 1 Jul 2026):
//   - Breaksolid M30 engine promoted from research sim to production.
//   - Wick SL + swing TP config (best performer among tested variants).
//
// Backtest (5,622 cases, 2004-2026):
//   Levels: 1,086,051 / Filled: 1,083,377 / Unfilled: 2,674
//   Win: 925,434 / Loss: 157,939 / WR: 85.42%
//   Net pips: +24,960,494 / Avg pips/trade: +23.04
//
// =============================================================================
// RUST PORT NOTES (see RUST_PORT.md for full conversion guide)
// =============================================================================
// Pure functions (no I/O, no Date.now):
//   loadM30Candles, detectSwings, findNearestSwingAbove, findNearestSwingBelow,
//   analyzeCase (core logic).
// Side-effecting (need I/O wrapper in Rust):
//   - Main CLI block (reads chart-data/, writes to stdout)
//
// Type mapping (JS → Rust):
//   number (price)     → f64
//   number (pips)      → f64  (XAUUSD PIP = 0.10)
//   string             → &str / String
//   { time, o/h/l/c }  → struct Candle { time: String, ms: i64, open/high/low/close: f64 }
//
// Usage (CLI): node src/engine-bs-m30.js chart-data/<case-folder>
// Usage (module): const { analyzeCase } = require("./src/engine-bs-m30.js");
// =============================================================================

const fs = require("fs");
const path = require("path");

// ---- Constants ----
const PIP = 0.10;           // XAUUSD: 1 pip = $0.10
const BUFFER_PIPS = 2;      // small buffer above/below wick for SL
const SWING_PERIOD = 3;     // candles left/right for swing detection
const MAX_TOUCH = 1;        // delete after 1 touch (fresh = 0 touch)

// ---- Load M30 candles from forward data ----
function loadM30Candles(caseDir) {
  const fwdPath = path.join(caseDir, "forward", "ohlc-30.json");
  if (!fs.existsSync(fwdPath)) return [];
  let parsed;
  try { parsed = JSON.parse(fs.readFileSync(fwdPath, "utf8")); }
  catch (e) { return []; }
  return (parsed.candles || [])
    .map(c => ({
      time: c.time,
      ms: Date.parse(c.time),
      open: Number(c.open),
      high: Number(c.high),
      low: Number(c.low),
      close: Number(c.close),
    }))
    .filter(c => Number.isFinite(c.ms) && Number.isFinite(c.open) &&
                  Number.isFinite(c.high) && Number.isFinite(c.low) &&
                  Number.isFinite(c.close))
    .sort((a, b) => a.ms - b.ms);
}

// ---- Swing detection (period candles each side) ----
function detectSwings(candles, period) {
  const swings = [];
  for (let i = period; i < candles.length - period; i++) {
    const h = candles[i].high;
    const l = candles[i].low;
    let isHigh = true, isLow = true;
    for (let j = 1; j <= period; j++) {
      if (candles[i - j].high >= h || candles[i + j].high >= h) isHigh = false;
      if (candles[i - j].low <= l || candles[i + j].low <= l) isLow = false;
    }
    if (isHigh) swings.push({ type: "high", price: h, idx: i, time: candles[i].time });
    if (isLow) swings.push({ type: "low", price: l, idx: i, time: candles[i].time });
  }
  return swings;
}

function findNearestSwingAbove(swings, price, afterIdx) {
  let best = null;
  for (const s of swings) {
    if (s.type === "high" && s.price > price && s.idx >= afterIdx) {
      if (!best || s.price < best.price) best = s;
    }
  }
  return best;
}

function findNearestSwingBelow(swings, price, afterIdx) {
  let best = null;
  for (const s of swings) {
    if (s.type === "low" && s.price < price && s.idx >= afterIdx) {
      if (!best || s.price > best.price) best = s;
    }
  }
  return best;
}

// ---- Core analysis: detect breaksolid levels, fill, simulate SL/TP ----
function analyzeCase(caseDir) {
  const candles = loadM30Candles(caseDir);
  if (candles.length < 5) return null;

  const swings = detectSwings(candles, SWING_PERIOD);

  // Track breaksolid levels: { level, dir, sl, tp, tapCount, bornIdx, filled, result }
  const levels = [];
  const trades = [];

  for (let i = 1; i < candles.length; i++) {
    const c = candles[i];
    const prev = candles[i - 1];

    // Check if current candle breaks prev high/low
    const isBuyBreak = c.close > prev.high;
    const isSellBreak = c.close < prev.low;

    if (isBuyBreak || isSellBreak) {
      const dir = isBuyBreak ? "buy" : "sell";
      const level = isBuyBreak ? prev.high : prev.low;

      // SL from breaksolid candle wick + buffer
      const sl = isBuyBreak
        ? c.low - BUFFER_PIPS * PIP
        : c.high + BUFFER_PIPS * PIP;

      // TP from nearest swing (after breaksolid candle)
      let tp = null;
      if (isBuyBreak) {
        const sw = findNearestSwingAbove(swings, level, i);
        if (sw) tp = sw.price;
      } else {
        const sw = findNearestSwingBelow(swings, level, i);
        if (sw) tp = sw.price;
      }

      if (tp !== null) {
        levels.push({
          level, dir, sl, tp, tapCount: 0, bornIdx: i,
          bornTime: c.time, filled: false, result: null, exitIdx: null, exitPips: 0
        });
      }
    }

    // Check touch on existing fresh levels
    for (let j = levels.length - 1; j >= 0; j--) {
      const lv = levels[j];
      if (lv.filled) continue;

      const touched = (lv.dir === "buy" && c.low <= lv.level && c.high >= lv.level) ||
                      (lv.dir === "sell" && c.high >= lv.level && c.low <= lv.level);

      if (touched) {
        lv.tapCount++;

        if (lv.tapCount >= MAX_TOUCH) {
          // Fill the pending limit, then check SL/TP from this candle
          let slHit = false, tpHit = false;
          if (lv.dir === "buy") {
            slHit = c.low <= lv.sl;
            tpHit = c.high >= lv.tp;
          } else {
            slHit = c.high >= lv.sl;
            tpHit = c.low <= lv.tp;
          }

          // Same candle: conservative SL first
          if (slHit && tpHit) {
            lv.filled = true;
            lv.result = "Loss";
            lv.exitPips = (lv.dir === "buy")
              ? (lv.sl - lv.level) / PIP
              : (lv.level - lv.sl) / PIP;
            lv.exitIdx = i;
            trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp,
                         outcome: "Loss", pips: Math.round(lv.exitPips * 100) / 100,
                         bornTime: lv.bornTime, fillTime: c.time, exitTime: c.time });
          } else if (slHit) {
            lv.filled = true;
            lv.result = "Loss";
            lv.exitPips = (lv.dir === "buy")
              ? (lv.sl - lv.level) / PIP
              : (lv.level - lv.sl) / PIP;
            lv.exitIdx = i;
            trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp,
                         outcome: "Loss", pips: Math.round(lv.exitPips * 100) / 100,
                         bornTime: lv.bornTime, fillTime: c.time, exitTime: c.time });
          } else if (tpHit) {
            lv.filled = true;
            lv.result = "Win";
            lv.exitPips = (lv.dir === "buy")
              ? (lv.tp - lv.level) / PIP
              : (lv.level - lv.tp) / PIP;
            lv.exitIdx = i;
            trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp,
                         outcome: "Win", pips: Math.round(lv.exitPips * 100) / 100,
                         bornTime: lv.bornTime, fillTime: c.time, exitTime: c.time });
          } else {
            // Filled but no SL/TP yet on this candle — track below
            lv.filled = true;
            lv.fillIdx = i;
          }
        }
      }
    }

    // Track filled positions for SL/TP on subsequent candles
    for (const lv of levels) {
      if (!lv.filled || lv.result) continue;
      if (i <= (lv.fillIdx || 0)) continue;

      let slHit = false, tpHit = false;
      if (lv.dir === "buy") {
        slHit = c.low <= lv.sl;
        tpHit = c.high >= lv.tp;
      } else {
        slHit = c.high >= lv.sl;
        tpHit = c.low <= lv.tp;
      }

      if (slHit && tpHit) {
        lv.result = "Loss";
        lv.exitPips = (lv.dir === "buy") ? (lv.sl - lv.level) / PIP : (lv.level - lv.sl) / PIP;
        lv.exitIdx = i;
        trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp,
                     outcome: "Loss", pips: Math.round(lv.exitPips * 100) / 100,
                     bornTime: lv.bornTime, fillTime: candles[lv.fillIdx].time, exitTime: c.time });
      } else if (slHit) {
        lv.result = "Loss";
        lv.exitPips = (lv.dir === "buy") ? (lv.sl - lv.level) / PIP : (lv.level - lv.sl) / PIP;
        lv.exitIdx = i;
        trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp,
                     outcome: "Loss", pips: Math.round(lv.exitPips * 100) / 100,
                     bornTime: lv.bornTime, fillTime: candles[lv.fillIdx].time, exitTime: c.time });
      } else if (tpHit) {
        lv.result = "Win";
        lv.exitPips = (lv.dir === "buy") ? (lv.tp - lv.level) / PIP : (lv.level - lv.tp) / PIP;
        lv.exitIdx = i;
        trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp,
                     outcome: "Win", pips: Math.round(lv.exitPips * 100) / 100,
                     bornTime: lv.bornTime, fillTime: candles[lv.fillIdx].time, exitTime: c.time });
      }
    }
  }

  return {
    case_id: path.basename(caseDir),
    total_levels: levels.length,
    filled: levels.filter(l => l.filled).length,
    trades,
  };
}

module.exports = { analyzeCase, loadM30Candles, detectSwings, PIP, BUFFER_PIPS, SWING_PERIOD, MAX_TOUCH };

// ---- CLI entry point ----
if (require.main === module) {
  const caseDir = process.argv[2];
  if (!caseDir) {
    console.error("Usage: node src/engine-bs-m30.js chart-data/<case-folder>");
    process.exit(1);
  }
  const result = analyzeCase(caseDir);
  if (result) {
    console.log(JSON.stringify(result, null, 2));
  } else {
    console.error("No data or too few candles.");
    process.exit(1);
  }
}
