#!/usr/bin/env node
"use strict";

// =============================================================================
// Breaksolid M15 DETERMINISTIC engine — Ghaith XAUUSD (Engine BS-M15)
// =============================================================================
//
// Breaksolid-only M15 engine. No zone, no fib entry — pure breaksolid detection.
//
// Strategy summary:
//   TF = M15 (15-minute). Single TF, no multi-TF.
//   Breaksolid = close > prev candle HIGH (buy) or close < prev candle LOW (sell).
//   Fresh = 0 touch on the broken level (MAX_TOUCH = 1, deleted after 1 touch).
//   Pending limit at the broken level (entry = breaksolid level).
//   SL = breaksolid candle wick + buffer (2 pips buffer above/below wick).
//   TP = nearest swing M15 (structural level from opposite side, period = 3).
//   Multi-position: multiple signals can be active simultaneously.
//   No expiry: signal holds until SL/TP hit (full forward data walk).
//
// Final state (BS-M15 v1, Ghaith ACC 1 Jul 2026):
//   - Breaksolid M15 engine promoted from research sim to production.
//   - Wick SL + swing TP config (best performer among tested variants).
//
// Backtest (5,622 cases, 2004-2026):
//   Levels: 2,210,468 / Filled: 2,205,218 / Unfilled: 5,250
//   Win: 1,927,899 / Loss: 277,303 / WR: 87.43%
//   Net pips: +30,551,395 / Avg pips/trade: +13.85
//
// =============================================================================
// RUST PORT NOTES (see RUST_PORT.md for full conversion guide)
// =============================================================================
// Pure functions (no I/O, no Date.now):
//   loadM15Candles, detectSwings, findNearestSwingAbove, findNearestSwingBelow,
//   analyzeCase (core logic).
// Side-effecting (need I/O wrapper in Rust):
//   - Main CLI block (reads chart-data/, writes to stdout)
//
// Type mapping (JS -> Rust):
//   number (price)     -> f64
//   number (pips)      -> f64  (XAUUSD PIP = 0.10)
//   string             -> &str / String
//   { time, o/h/l/c }  -> struct Candle { time: String, ms: i64, open/high/low/close: f64 }
//
// Usage (CLI): node src/engine-bs-m15.js chart-data/<case-folder>
// Usage (module): const { analyzeCase } = require("./src/engine-bs-m15.js");
// =============================================================================

const fs = require("fs");
const path = require("path");

const PIP = 0.10;
const BUFFER_PIPS = 2;
const SWING_PERIOD = 3;
const MAX_TOUCH = 1;

function loadM15Candles(caseDir) {
  const fwdPath = path.join(caseDir, "forward", "ohlc-15.json");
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

function analyzeCase(caseDir) {
  const candles = loadM15Candles(caseDir);
  if (candles.length < 5) return null;

  const swings = detectSwings(candles, SWING_PERIOD);
  const levels = [];
  const trades = [];

  for (let i = 1; i < candles.length; i++) {
    const c = candles[i];
    const prev = candles[i - 1];

    const isBuyBreak = c.close > prev.high;
    const isSellBreak = c.close < prev.low;

    if (isBuyBreak || isSellBreak) {
      const dir = isBuyBreak ? "buy" : "sell";
      const level = isBuyBreak ? prev.high : prev.low;
      const sl = isBuyBreak ? c.low - BUFFER_PIPS * PIP : c.high + BUFFER_PIPS * PIP;

      let tp = null;
      if (isBuyBreak) {
        const sw = findNearestSwingAbove(swings, level, i);
        if (sw) tp = sw.price;
      } else {
        const sw = findNearestSwingBelow(swings, level, i);
        if (sw) tp = sw.price;
      }

      if (tp !== null) {
        levels.push({ level, dir, sl, tp, tapCount: 0, bornIdx: i,
          bornTime: c.time, filled: false, result: null, exitIdx: null, exitPips: 0 });
      }
    }

    for (let j = levels.length - 1; j >= 0; j--) {
      const lv = levels[j];
      if (lv.filled) continue;
      const touched = (lv.dir === "buy" && c.low <= lv.level && c.high >= lv.level) ||
                      (lv.dir === "sell" && c.high >= lv.level && c.low <= lv.level);
      if (touched) {
        lv.tapCount++;
        if (lv.tapCount >= MAX_TOUCH) {
          let slHit = false, tpHit = false;
          if (lv.dir === "buy") { slHit = c.low <= lv.sl; tpHit = c.high >= lv.tp; }
          else { slHit = c.high >= lv.sl; tpHit = c.low <= lv.tp; }

          if (slHit && tpHit) {
            lv.filled = true; lv.result = "Loss";
            lv.exitPips = (lv.dir === "buy") ? (lv.sl - lv.level) / PIP : (lv.level - lv.sl) / PIP;
            lv.exitIdx = i;
            trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp, outcome: "Loss",
              pips: Math.round(lv.exitPips * 100) / 100, bornTime: lv.bornTime, fillTime: c.time, exitTime: c.time });
          } else if (slHit) {
            lv.filled = true; lv.result = "Loss";
            lv.exitPips = (lv.dir === "buy") ? (lv.sl - lv.level) / PIP : (lv.level - lv.sl) / PIP;
            lv.exitIdx = i;
            trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp, outcome: "Loss",
              pips: Math.round(lv.exitPips * 100) / 100, bornTime: lv.bornTime, fillTime: c.time, exitTime: c.time });
          } else if (tpHit) {
            lv.filled = true; lv.result = "Win";
            lv.exitPips = (lv.dir === "buy") ? (lv.tp - lv.level) / PIP : (lv.level - lv.tp) / PIP;
            lv.exitIdx = i;
            trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp, outcome: "Win",
              pips: Math.round(lv.exitPips * 100) / 100, bornTime: lv.bornTime, fillTime: c.time, exitTime: c.time });
          } else {
            lv.filled = true; lv.fillIdx = i;
          }
        }
      }
    }

    for (const lv of levels) {
      if (!lv.filled || lv.result) continue;
      if (i <= (lv.fillIdx || 0)) continue;
      let slHit = false, tpHit = false;
      if (lv.dir === "buy") { slHit = c.low <= lv.sl; tpHit = c.high >= lv.tp; }
      else { slHit = c.high >= lv.sl; tpHit = c.low <= lv.tp; }

      if (slHit && tpHit) {
        lv.result = "Loss";
        lv.exitPips = (lv.dir === "buy") ? (lv.sl - lv.level) / PIP : (lv.level - lv.sl) / PIP;
        lv.exitIdx = i;
        trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp, outcome: "Loss",
          pips: Math.round(lv.exitPips * 100) / 100, bornTime: lv.bornTime,
          fillTime: candles[lv.fillIdx].time, exitTime: c.time });
      } else if (slHit) {
        lv.result = "Loss";
        lv.exitPips = (lv.dir === "buy") ? (lv.sl - lv.level) / PIP : (lv.level - lv.sl) / PIP;
        lv.exitIdx = i;
        trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp, outcome: "Loss",
          pips: Math.round(lv.exitPips * 100) / 100, bornTime: lv.bornTime,
          fillTime: candles[lv.fillIdx].time, exitTime: c.time });
      } else if (tpHit) {
        lv.result = "Win";
        lv.exitPips = (lv.dir === "buy") ? (lv.tp - lv.level) / PIP : (lv.level - lv.tp) / PIP;
        lv.exitIdx = i;
        trades.push({ dir: lv.dir, entry: lv.level, sl: lv.sl, tp: lv.tp, outcome: "Win",
          pips: Math.round(lv.exitPips * 100) / 100, bornTime: lv.bornTime,
          fillTime: candles[lv.fillIdx].time, exitTime: c.time });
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

module.exports = { analyzeCase, loadM15Candles, detectSwings, PIP, BUFFER_PIPS, SWING_PERIOD, MAX_TOUCH };

if (require.main === module) {
  const caseDir = process.argv[2];
  if (!caseDir) { console.error("Usage: node src/engine-bs-m15.js chart-data/<case-folder>"); process.exit(1); }
  const result = analyzeCase(caseDir);
  if (result) { console.log(JSON.stringify(result, null, 2)); }
  else { console.error("No data or too few candles."); process.exit(1); }
}
