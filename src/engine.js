#!/usr/bin/env node
"use strict";

// =============================================================================
// Setup-1 (Intraday Opening Zone) DETERMINISTIC engine — Ghaith XAUUSD H1
// =============================================================================
//
// Computes analysis.json directly from OHLC (no LLM) for a single case.
//
// Strategy summary:
//   TF = 1H. Opening zone = day-open 01:00 H1 candle (Low->High), valid intraday.
//   Entry on confirmed breaksolid (CLOSE beyond zone, not wick touch).
//   Resting limit at fib 0.618 of breaksolid move.
//   SL = FIXED 100 pips (hard-locked; never widened).
//   TP LADDER: lot 0.02, TP1 = fib -0.55 (close 50%, SL→BE+3p), runner to max TP.
//
// Final state (LL-005, Ghaith ACC 23 Jun 2026):
//   - wick_window 2→24 (GATE-2 relaxes)
//   - LL-002 reversal guards DROPPED (reversal_no_reclaim, reversal_one_shot_guard = false)
//   - 7-day pending-order rollover
//   - next_swing_fwd TP picker (post-break)
//
// Backtest (5,637 cases, 2004-2026):
//   WIN: 3,814 / LOSS: 509 / NT: 1,313 / WR: 88.23% / NET: +273,292.6 pips
//   (post-ENT-re-eval: 386 ENT → 368W + 12L, 96.84% WR if window extended)
//
// =============================================================================
// RUST PORT NOTES (see RUST_PORT.md for full conversion guide)
// =============================================================================
// Pure functions (no I/O, no Date.now): detectBias, pivotIndices, round2, utcParts,
//   sameDay, simulateTrade.
// Side-effecting (need I/O wrapper in Rust):
//   - loadParams()    → load config/params.json
//   - loadActiveSkipRules() → load rules file
//   - analyzeCase()   → reads ohlc/*.json, writes analysis.json
//
// Type mapping (JS → Rust):
//   number (price)     → f64
//   number (pips)      → f64  (note: XAUUSD PIP = 0.05, not 0.0001)
//   string             → &str / String
//   { high, low, ... } → struct Candle { time: i64 (ms), open/high/low/close: f64 }
//   result enum        → enum Decision { Trade, Wait, NoTrade }
//                         enum TradeResult { Win, Loss, EntryNotTriggered, OpenOrExpired, NoTrade }
//
// Avoid in Rust port:
//   - dynamic require() — use static imports / modules
//   - optional chaining abuse (?.) — use match or .map(|x| x.method()).transpose()
//   - prototype tricks — use proper structs + impl
//   - async/await — most ops are sync; only file I/O needs async
//
// Usage (CLI): node src/engine.js chart-data/<case-folder>
// Usage (module): const analyzeCase = require("./engine.js");
//                 analyzeCase(caseDir, { quiet: true })
// =============================================================================

const fs = require("fs");
const path = require("path");
// TODO(rust): loadParams from JSON → use serde_json + fs::read_to_string
const { loadParams } = require("./setup1-params.js");
// TODO(rust): ruleMatches (skip-pattern matcher) → pure function, easy port
const { ruleMatches } = require("./learned-rules-lib.js");
// TODO(rust): signatureFromAnalysis (fingerprint) → derive Eq + Hash struct
const { signatureFromAnalysis } = require("./case-fingerprint.js");

// Tunable parameters (config/setup1-params.json). SL is hard-locked to a flat 100p inside
// loadParams(); the loop can never widen it. fib_entry is constrained to official levels.
const P = loadParams();

const PIP = 0.05;
const FIB_ENTRY = P.fib_entry; // resting limit fib level (only official 0.618/0.788/0.886/1.0)
const SL_MIN_PIPS = P.sl_pips_fixed; // FIXED SL floor = 100p (locked)
const SL_MAX_PIPS = P.sl_pips_fixed; // FIXED SL ceiling = 100p (locked)
const SL_BUFFER_PIPS = 3; // legacy buffer (no longer affects SL: the 100/100 clamp forces a flat 100p)
const SL_CAP_PRICE = 30 * PIP; // legacy fallback distance, used only for the 2R-fallback TP
const FIB_TP1 = P.fib_tp1; // partial TP1 = fib extension (profit side)
const PARTIAL_CLOSE_FRACTION = 0.5; // close half (0.01 of 0.02) at TP1
const SL_PLUS_PIPS = P.sl_plus_pips; // after TP1, move SL to BE+ this many pips
const LOT = P.lot; // 2 x 0.01 so half can be closed at TP1
const WICK_WINDOW = P.wick_window; // GATE-2: breaksolid-wick must confirm within this many candles.
const PEAK_K = P.peak_k; // a local swing peak/pivot must beat this many candles on EACH side.
const WICK_LOOKBACK = P.wick_lookback; // GATE-2: scan this many H1 candles before the break for the prominent previous wick.
const ENABLE_ENTRY_2 = P.enable_entry_2; // ARCHIVED by default (config). Flip in config/setup1-params.json to revive E2.

// ---- LL-002 reversal guards (Ghaith 16 Jun 2026, case 1730). Param-gated with safe
// defaults so config/setup1-params.json can tune/disable them later without a code change. ----
const REVERSAL_NO_RECLAIM = P.reversal_no_reclaim != null ? P.reversal_no_reclaim : true; // break must HOLD (no close back into zone)
const RECLAIM_WINDOW = P.reversal_reclaim_window != null ? P.reversal_reclaim_window : 2; // candles after confirm to watch for a reclaim
const REVERSAL_ONE_SHOT_GUARD = P.reversal_one_shot_guard != null ? P.reversal_one_shot_guard : true; // single-candle minor sweep w/o major = reversal
const MAJOR_K = P.major_k != null ? P.major_k : 5; // a MAJOR pivot must beat this many candles on EACH side.
const MAJOR_LOOKBACK = P.major_lookback != null ? P.major_lookback : 200; // H1 candles scanned before the break for MAJOR pivots.

// ---- Learned-rules (Recognize->Apply, Ghaith B-loop) -------------------------
// Active skip-rules promoted via learn-approve.js. Loaded ONCE at module init
// (rules do not change mid-backtest). These ONLY skip trades whose fingerprint
// matches an already-taught pure-loss pattern. They NEVER touch fibo levels or
// SL (both stay hard-locked above) -- only whether the formed plan is taken.
function loadActiveSkipRules() {
  try {
    const p = path.join(__dirname, "..", "memory", "learned-rules.json");
    const obj = JSON.parse(fs.readFileSync(p, "utf8"));
    const rules = Array.isArray(obj.rules) ? obj.rules : [];
    return rules.filter(function (r) {
      return r && r.status === "active" && r.action === "skip";
    });
  } catch (e) {
    return [];
  }
}
const LEARNED_SKIP_RULES = loadActiveSkipRules();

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

// Local swing pivots (k candles strictly more extreme on EACH side). Returns the indices
// of pivot highs/lows within `arr`. Used for E2 structure swings + bias.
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

// ---- bias from Daily structure (HH/HL vs LH/LL), fallback to close slope ----
// NOTE: bias is computed for CONTEXT only -- it no longer gates the trade.
function detectBias(candles) {
  if (!candles.length) return "sideways";
  if (candles.length >= 9) {
    const k = 2;
    const sh = [];
    const sl = [];
    for (let i = k; i < candles.length - k; i++) {
      let isH = true;
      let isL = true;
      for (let j = i - k; j <= i + k; j++) {
        if (j === i) continue;
        if (candles[j].high >= candles[i].high) isH = false;
        if (candles[j].low <= candles[i].low) isL = false;
      }
      if (isH) sh.push(candles[i].high);
      if (isL) sl.push(candles[i].low);
    }
    if (sh.length >= 2 && sl.length >= 2) {
      const hUp = sh[sh.length - 1] > sh[sh.length - 2];
      const lUp = sl[sl.length - 1] > sl[sl.length - 2];
      const hDn = sh[sh.length - 1] < sh[sh.length - 2];
      const lDn = sl[sl.length - 1] < sl[sl.length - 2];
      if (hUp && lUp) return "bullish";
      if (hDn && lDn) return "bearish";
    }
  }
  const n = Math.min(20, candles.length);
  const seg = candles.slice(-n);
  const first = seg[0].close;
  const last = seg[seg.length - 1].close;
  if (first > 0) {
    const diff = (last - first) / first;
    if (diff > 0.01) return "bullish";
    if (diff < -0.01) return "bearish";
  }
  return "sideways";
}

function analyzeCase(caseDir, opts) {
  const quiet = opts && opts.quiet;

  function loadCandles(subdir, code) {
    const file = path.join(caseDir, subdir, "ohlc-" + code + ".json");
    if (!fs.existsSync(file)) return [];
    let parsed;
    try {
      parsed = JSON.parse(fs.readFileSync(file, "utf8"));
    } catch (e) {
      return [];
    }
    return (parsed.candles || [])
      .map(function (c) {
        return {
          time: c.time,
          ms: Date.parse(c.time),
          open: Number(c.open),
          high: Number(c.high != null ? c.high : c.max),
          low: Number(c.low != null ? c.low : c.min),
          close: Number(c.close),
        };
      })
      .filter(function (c) {
        return (
          Number.isFinite(c.ms) &&
          Number.isFinite(c.open) &&
          Number.isFinite(c.high) &&
          Number.isFinite(c.low) &&
          Number.isFinite(c.close)
        );
      })
      .sort(function (a, b) {
        return a.ms - b.ms;
      });
  }

  const h1 = loadCandles("ohlc", "60");
  const d1 = loadCandles("ohlc", "D");

  // ---- anchor day (UTC) ----
  let anchorMs = null;
  const metaPath = path.join(caseDir, "case-meta.json");
  if (fs.existsSync(metaPath)) {
    try {
      anchorMs = Date.parse(JSON.parse(fs.readFileSync(metaPath, "utf8")).anchor);
    } catch (e) {}
  }
  if (!Number.isFinite(anchorMs) && h1.length) anchorMs = h1[h1.length - 1].ms;
  const anchor = Number.isFinite(anchorMs) ? utcParts(anchorMs) : null;

  const biasSource = d1.length >= 5 ? d1 : h1;
  const bias = detectBias(biasSource);

  // ---- classic daily pivots from the last COMPLETED day before the anchor day ----
  function pivotsFromPrevDay() {
    if (!d1.length || !anchor) return null;
    let prev = null;
    for (const c of d1) {
      const p = utcParts(c.ms);
      if (!sameDay(p, anchor) && c.ms < anchorMs) prev = c;
    }
    if (!prev) return null;
    const P = (prev.high + prev.low + prev.close) / 3;
    return {
      P: P,
      R1: 2 * P - prev.low,
      S1: 2 * P - prev.high,
      R2: P + (prev.high - prev.low),
      S2: P - (prev.high - prev.low),
    };
  }
  const pivots = pivotsFromPrevDay();

  function baseAnalysis() {
    return {
      symbol: "XAUUSD",
      timeframe: "H1",
      mode: "research",
      engine: "setup1-deterministic-v1",
      market_context: {
        summary: "",
        trend: bias === "sideways" ? "ranging" : bias,
        condition: "unclear",
      },
      bias: { higher_timeframe: bias, lower_timeframe: bias, final: bias },
      important_areas: { resistance: [], support: [], liquidity: [], fresh_area: [] },
      opening_zone: null,
      setup_status: { setup_type: "setup-1-intraday", valid_setup: false, reason: "" },
      entry_plans: [],
      risk_plan: { risk_status: "unclear", risk_reason: "" },
      final_decision: "WAIT",
      journal_note: "",
      lesson_hint: "",
    };
  }

  function write(a) {
    fs.writeFileSync(path.join(caseDir, "analysis.json"), JSON.stringify(a, null, 2) + "\n");
    if (!quiet) {
      console.log("[setup1] " + path.basename(caseDir) + " -> " + a.final_decision + " (" + a.setup_status.reason + ")");
    }
    return a;
  }

  const A = baseAnalysis();

  // ---- guard: need H1 data + anchor ----
  if (!h1.length || !anchor) {
    A.final_decision = "WAIT";
    A.setup_status.reason = "No H1 data / no anchor -- cannot define the opening zone.";
    A.journal_note = "Setup 1 needs the day-open 1H candle, but H1 data is missing for this case. WAIT.";
    A.lesson_hint = "Edge-of-dataset case with no usable H1 candles.";
    return write(A);
  }

  // ---- opening zone = the day-open 01:00 H1 candle on the anchor day ----
  const openCandle = h1.find(function (c) {
    const p = utcParts(c.ms);
    return sameDay(p, anchor) && p.h === 1;
  });
  if (!openCandle) {
    A.final_decision = "WAIT";
    A.setup_status.reason = "No 01:00 day-open H1 candle on the anchor day -- opening zone undefined.";
    A.journal_note = "Setup 1 opening zone requires the 01:00 day-open bar; not present in data. WAIT.";
    A.lesson_hint = "Missing day-open candle (data gap).";
    return write(A);
  }
  const zoneLow = Math.min(openCandle.low, openCandle.high);
  const zoneHigh = Math.max(openCandle.low, openCandle.high);
  A.opening_zone = { low: round2(zoneLow), high: round2(zoneHigh), start: openCandle.time };
  A.important_areas.resistance.push(round2(zoneHigh));
  A.important_areas.support.push(round2(zoneLow));

  // ---- setup-day candles (after the open candle, same day), de-duped + sorted ----
  const h1Forward = loadCandles("forward", "60");
  const seenMs = {};
  const setupDayCandles = h1
    .concat(h1Forward)
    .filter(function (c) {
      return c.ms > openCandle.ms && sameDay(utcParts(c.ms), anchor);
    })
    .filter(function (c) {
      if (seenMs[c.ms]) return false;
      seenMs[c.ms] = true;
      return true;
    })
    .sort(function (a, b) {
      return a.ms - b.ms;
    });

  // ---- GATE-2 v3 + LL-002 reversal guards: evaluate the wick gate for a single break. ----
  function evalGate(bsCand, dir) {
    const seenPrior = {};
    const prior = h1
      .concat(h1Forward)
      .filter(function (c) {
        return c.ms < bsCand.ms;
      })
      .filter(function (c) {
        if (seenPrior[c.ms]) return false;
        seenPrior[c.ms] = true;
        return true;
      })
      .sort(function (a, b) {
        return a.ms - b.ms;
      });
    const scan = prior.slice(-WICK_LOOKBACK);
    const pk = [];
    for (let i = PEAK_K; i < scan.length - PEAK_K; i++) {
      let isPeak = true;
      for (let j = i - PEAK_K; j <= i + PEAK_K; j++) {
        if (j === i) continue;
        if (dir === "up") {
          if (scan[j].high >= scan[i].high) {
            isPeak = false;
            break;
          }
        } else {
          if (scan[j].low <= scan[i].low) {
            isPeak = false;
            break;
          }
        }
      }
      if (isPeak) pk.push(scan[i]);
    }
    let gate;
    if (dir === "up") {
      let best = null;
      for (const p of pk) {
        if (p.high <= zoneHigh) continue;
        const closedThrough = prior.some(function (c) {
          return c.ms > p.ms && c.close > p.high;
        });
        if (closedThrough) continue;
        if (best === null || p.high > best) best = p.high;
      }
      gate = best === null ? zoneHigh : best;
    } else {
      let best = null;
      for (const p of pk) {
        if (p.low >= zoneLow) continue;
        const closedThrough = prior.some(function (c) {
          return c.ms > p.ms && c.close < p.low;
        });
        if (closedThrough) continue;
        if (best === null || p.low < best) best = p.low;
      }
      gate = best === null ? zoneLow : best;
    }
    const gate0 = gate;
    const cleanSpace = gate0 === (dir === "up" ? zoneHigh : zoneLow);
    const idx = setupDayCandles.indexOf(bsCand);
    const windowCandles = setupDayCandles.slice(idx, idx + WICK_WINDOW);
    // ---- (1) CLOSE-BEYOND (LL-002): only a CLOSE beyond the contested wick confirms; a
    // mere wick poke ratchets `used` but never confirms. This is the breaksolid/breakout
    // half of Ghaith's rule. ----
    let confirmed = false;
    let offset = -1;
    let used = gate;
    for (let i = 0; i < windowCandles.length; i++) {
      const c = windowCandles[i];
      if (dir === "up") {
        if (c.close > used) {
          confirmed = true;
          offset = i;
          break;
        }
        if (c.high > used) used = c.high;
      } else {
        if (c.close < used) {
          confirmed = true;
          offset = i;
          break;
        }
        if (c.low < used) used = c.low;
      }
    }

    // MAJOR pivots beyond the zone over a WIDE lookback (k = MAJOR_K). Used by the one-shot
    // sweep guard: a single-candle minor sweep is only a valid breakout if it ALSO closes
    // beyond a major; otherwise (no major beyond the zone, or major not closed-through) the
    // break swept into fresh space = reversal.
    function majorPivotsBeyond(d) {
      const wide = prior.slice(-MAJOR_LOOKBACK);
      const out = [];
      for (let i = MAJOR_K; i < wide.length - MAJOR_K; i++) {
        let isPk = true;
        for (let j = i - MAJOR_K; j <= i + MAJOR_K; j++) {
          if (j === i) continue;
          if (d === "up") {
            if (wide[j].high >= wide[i].high) { isPk = false; break; }
          } else {
            if (wide[j].low <= wide[i].low) { isPk = false; break; }
          }
        }
        if (!isPk) continue;
        if (d === "up") {
          if (wide[i].high > zoneHigh) out.push(wide[i].high);
        } else {
          if (wide[i].low < zoneLow) out.push(wide[i].low);
        }
      }
      return out;
    }

    let reject = null;

    // ---- (3) ONE-SHOT-SWEEP guard (LL-002): a SINGLE break candle (offset 0) closed beyond
    // ALL standing MINOR wicks (gate0 was a real minor wick, i.e. NOT cleanSpace) in one go.
    // Valid only if that same candle ALSO closed beyond a MAJOR pivot beyond the zone; if no
    // major is beyond the zone (fresh space) or the major was not swept -> reversal. Sweeping
    // the minors gradually (offset >= 1) never trips this guard. ----
    if (confirmed && REVERSAL_ONE_SHOT_GUARD && offset === 0 && !cleanSpace) {
      const bsClose = windowCandles[0].close;
      const majors = majorPivotsBeyond(dir);
      let sweptMajor = false;
      for (const m of majors) {
        if (dir === "up" ? bsClose > m : bsClose < m) {
          sweptMajor = true;
          break;
        }
      }
      if (!sweptMajor) {
        confirmed = false;
        reject = "one_shot_sweep_no_major";
      }
    }

    // ---- (2) ANTI-RECLAIM (LL-002): the break must HOLD. Within RECLAIM_WINDOW candles
    // after the confirm candle, if a candle CLOSES back INTO the opening zone, the break is a
    // reclaim/fakeout (no hold) -> gate FAILS. Mirrors the documented invalidation "opposite
    // close back through the opening zone before fill". Case 1730: 02:00 closed below the
    // zone, 03:00 closed straight back inside = reclaim. ----
    if (confirmed && REVERSAL_NO_RECLAIM) {
      const cIdx = idx + offset;
      const after = setupDayCandles.slice(cIdx + 1, cIdx + 1 + RECLAIM_WINDOW);
      let reclaimed = false;
      for (const c of after) {
        if (dir === "up" ? c.close < zoneHigh : c.close > zoneLow) {
          reclaimed = true;
          break;
        }
      }
      if (reclaimed) {
        confirmed = false;
        reject = "reclaim_into_zone";
      }
    }

    return { confirmed: confirmed, gate0: gate0, used: used, offset: offset, cleanSpace: cleanSpace, reject: reject };
  }

  // Walk the setup day. Capture the FIRST break that PASSES GATE-2 (trade filter).
  // Separately, remember the FIRST break candle PER direction so the fibo anchor can be
  // locked to the first directional break (patch B), not a later re-break.
  let bs = null;
  let breakDir = null;
  let wickGate0 = null;
  let gateUsed = null;
  let gateIsCleanSpace = false;
  let wickConfirmOffset = -1;
  let firstBreak = null; // first plain breaksolid candle (for WAIT messaging only)
  let firstBreakDir = null;
  const firstBreakByDir = { up: null, down: null }; // anchor-lock: first break candle PER direction (Ghaith 16 Jun 2026 patch B)
  let anyBreak = false;
  let lastFail = null;
  let prevState = "inside";
  for (const c of setupDayCandles) {
    const curState = c.close > zoneHigh ? "above" : c.close < zoneLow ? "below" : "inside";
    let dir = null;
    if (curState === "above" && prevState !== "above") dir = "up";
    else if (curState === "below" && prevState !== "below") dir = "down";
    prevState = curState;
    if (!dir) continue;
    anyBreak = true;
    if (!firstBreak) {
      firstBreak = c;
      firstBreakDir = dir;
    }
    if (!firstBreakByDir[dir]) firstBreakByDir[dir] = c;
    if (!bs) {
      const g = evalGate(c, dir);
      if (g.confirmed) {
        bs = c;
        breakDir = dir;
        wickGate0 = g.gate0;
        gateUsed = g.used;
        gateIsCleanSpace = g.cleanSpace;
        wickConfirmOffset = g.offset;
      } else {
        lastFail = { dir: dir, gate0: g.gate0, used: g.used, time: c.time, close: c.close, reject: g.reject };
      }
    }
  }

  if (!anyBreak) {
    A.final_decision = "WAIT";
    A.setup_status.reason =
      "Opening zone " + zoneLow.toFixed(2) + "-" + zoneHigh.toFixed(2) + " never closed-through the whole setup day -- genuine no-break.";
    A.journal_note =
      "Setup 1: across the ENTIRE setup day no candle CLOSED outside the opening zone (only wicks, or price stayed inside). Genuine NO TRADE.";
    A.lesson_hint = "No zone-break close anywhere on the setup day; wick-only pokes do not count.";
    A.setup_status.opening_zone = A.opening_zone;
    return write(A);
  }

  // ---- shared TP picker: next_swing_fwd (post-break) -> pivot (R1->R2 / S1->S2) -> previous wick -> 2R fallback ----
  // ADITIF (Ghaith 21 Jun 2026, ACC opsi 1 case-mtf-20250304-XAUUSD-5407):
  //   Primary TP = first swing HIGH (up) / LOW (down) in forward walk AFTER the breaksolid gate
  //   (bs.ms cutoff). Same pivotIndices(k=PEAK_K, side) used by E2 structure_swing.
  //   Replaces backward Math.max/min over h1 as primary (verified 2026-06-17: prev-swing loses
  //   -658p/6y, next-swing wins +38k/6y for H1).
  //   Fallback chain preserved unchanged: pivots (currently disabled) -> previous_wick -> 2R.
  function pickTp(entryPrice, dir, slDist) {
    const cands = [];
    const fwdPostBreak = bs
      ? h1Forward.filter(function (c) { return c.ms > bs.ms; })
      : h1Forward;
    if (fwdPostBreak.length) {
      if (dir === "up") {
        const fwdHi = pivotIndices(fwdPostBreak, PEAK_K, "high");
        if (fwdHi.length) cands.push(["next_swing_fwd", fwdPostBreak[fwdHi[0]].high]);
      } else {
        const fwdLo = pivotIndices(fwdPostBreak, PEAK_K, "low");
        if (fwdLo.length) cands.push(["next_swing_fwd", fwdPostBreak[fwdLo[0]].low]);
      }
    }
    if (pivots && P.pivot_enabled) {
      if (dir === "up") {
        cands.push(["pivot", pivots.R1]);
        cands.push(["pivot", pivots.R2]);
      } else {
        cands.push(["pivot", pivots.S1]);
        cands.push(["pivot", pivots.S2]);
      }
    }
    if (dir === "up") {
      cands.push(["previous_wick", Math.max.apply(null, h1.map(function (c) { return c.high; }))]);
    } else {
      cands.push(["previous_wick", Math.min.apply(null, h1.map(function (c) { return c.low; }))]);
    }
    for (const pair of cands) {
      const basis = pair[0];
      const v = pair[1];
      if (!Number.isFinite(v)) continue;
      if (dir === "up" && v > entryPrice) return { tp: v, basis: basis };
      if (dir === "down" && v < entryPrice) return { tp: v, basis: basis };
    }
    const risk = (Number.isFinite(slDist) && slDist > 0) ? slDist : SL_CAP_PRICE;
    if (risk > 0) {
      const tp = dir === "up" ? entryPrice + 2 * risk : entryPrice - 2 * risk;
      return { tp: tp, basis: "rr_2_fallback" };
    }
    return null;
  }

  // ---- shared plan builder (fib 0.618 entry, FIXED 100p SL, TP1 -0.55 ladder) ----
  function buildPlan(o) {
    const dir = o.dir;
    const anchor0 = o.anchor0;
    const anchor1 = o.anchor1;
    const fp = function (L) { return anchor0 + (anchor1 - anchor0) * L; };
    const entry = fp(FIB_ENTRY);
    const entryType = dir === "up" ? "buy_limit" : "sell_limit";
    // ---- FIXED 100p SL (Ghaith 15 Jun 2026). The 100/100 clamp forces a flat 100p. ----
    const swingExtreme = anchor1; // fp(1.0): swing low (up) / swing high (down)
    const rawSlPips = Math.abs(entry - swingExtreme) / PIP + SL_BUFFER_PIPS;
    const slPipsEff = Math.min(SL_MAX_PIPS, Math.max(SL_MIN_PIPS, rawSlPips));
    const slDist = slPipsEff * PIP;
    const slStruct = dir === "up" ? entry - slDist : entry + slDist;
    const tpPick = pickTp(entry, dir, slDist);
    if (!tpPick) return null;
    const tp = tpPick.tp;
    const slPips = Math.round(slPipsEff);
    const rr = Math.abs(tp - entry) / Math.max(slDist, 1e-9);
    const tp1 = round2(fp(FIB_TP1));
    const dTp1 = Math.abs(tp1 - entry);
    const dFinal = Math.abs(tp - entry);
    const partialApplies = dFinal > dTp1 + 1e-9;
    const tp1Pips = Math.round(dTp1 / PIP);
    const slPlusPrice = round2(dir === "up" ? entry + SL_PLUS_PIPS * PIP : entry - SL_PLUS_PIPS * PIP);
    const plan = {
      entry_id: o.entry_id,
      entry_context: "intraday",
      entry_allowed: true,
      order_class: "limit",
      entry_type: entryType,
      entry_method: o.entry_method,
      market_direction: o.market_direction,
      entry_price: round2(entry),
      stop_loss: round2(slStruct),
      stop_loss_basis: "fixed_100p",
      take_profit: round2(tp),
      tp_basis: tpPick.basis,
      tp1_price: tp1,
      tp1_basis: "fibo_-0.55",
      tp_final_price: round2(tp),
      lot: LOT,
      partial_plan: {
        applies: partialApplies,
        close_fraction: PARTIAL_CLOSE_FRACTION,
        tp1_price: tp1,
        tp1_basis: "fibo_-0.55",
        tp1_pips: tp1Pips,
        sl_plus_pips: SL_PLUS_PIPS,
        sl_plus_price: slPlusPrice,
        note: partialApplies
          ? ("TP1 at -0.55 (" + tp1.toFixed(2) + ", " + tp1Pips + "p): close " + Math.round(PARTIAL_CLOSE_FRACTION * 100) + "% then move SL to BE+" + SL_PLUS_PIPS + "p; run the rest to final TP " + round2(tp).toFixed(2) + ".")
          : ("Final TP " + round2(tp).toFixed(2) + " is nearer than -0.55 (" + tp1.toFixed(2) + "); single full close at final TP (no partial)."),
      },
      entry_basis: "fibo_0.618",
      fibo: {
        direction: dir === "up" ? "bullish" : "bearish",
        anchor_0_price: round2(anchor0),
        anchor_1_price: round2(anchor1),
        anchor_0_time: o.anchor0_time,
        anchor_1_time: o.anchor1_time,
      },
      fill_after_time: o.fill_after_time,
      tap: o.tap || 1,
      sl_plus: { applies: partialApplies, trigger: "after TP1 (-0.55) closes half, SL -> BE+" + SL_PLUS_PIPS + "p on the runner" },
      invalidation: "Opposite close back through the opening zone before fill.",
      _slPips: slPips,
      _rr: rr,
    };
    if (o.extra) Object.assign(plan, o.extra);
    return plan;
  }

  const plans = [];

  // ---- E1: breaksolid-candle fibo + GATE-2. Fibo anchor LOCKED to first directional break (patch B). ----
  if (bs) {
    const breaksolidLine = breakDir === "up" ? zoneHigh : zoneLow;
    // ANCHOR LOCK (Ghaith 16 Jun 2026, patch B): GATE-2 stays the trade FILTER (bs = first
    // gate-passing break -> sets breakDir + gate metadata), but the fibo is anchored on the
    // FIRST break candle in the SAME direction, not a later re-break that only passed the
    // gate after price dipped back into the zona. Fibo levels (0.618) + FIXED 100p SL are
    // untouched.
    //
    // FILL-AFTER FIX (Ghaith 20 Jun 2026, case 5413 push-back): fill_after uses the FIRST
    // directional break time (anchorCand.time), NOT bs.time (gate confirm). The old rule made
    // the limit wait until gate confirm, but in case 5413 that blocked 6 valid fill candles
    // (idx 0/3/5/6/9/10, all touching 2917.16) between 10:00 break and 16:00 gate confirm.
    // SL still protects against sweeps -- the limit should fill the moment price legitimately
    // pulls back to 0.618, regardless of when GATE-2 retroactively confirms the break.
    const anchorCand = firstBreakByDir[breakDir] || bs;
    const bwNote = gateIsCleanSpace
      ? "No standing previous wick beyond the zona -- break is into fresh space; zone-break candle satisfies the gate."
      : (wickConfirmOffset === 0
        ? ("Zone break AND highest-unclosed previous-wick breaksolid in ONE candle (gate " + round2(gateUsed).toFixed(2) + ") = strongest continuation.")
        : ("Zone broke first; highest-unclosed previous-wick breaksolid (gate " + round2(gateUsed).toFixed(2) + ") confirmed on candle #" + (wickConfirmOffset + 1) + " of " + WICK_WINDOW + "."));
    const e1 = buildPlan({
      entry_id: "e1",
      dir: breakDir,
      anchor0: breakDir === "up" ? anchorCand.high : anchorCand.low,
      anchor1: breakDir === "up" ? anchorCand.low : anchorCand.high,
      anchor0_time: anchorCand.time,
      anchor1_time: anchorCand.time,
      fill_after_time: anchorCand.time,
      entry_method: "breaksolid_candle",
      market_direction:
        "Opening zone broke " + breakDir.toUpperCase() + " then a " +
        (breakDir === "up" ? "buy limit rests BELOW into the breaksolid pullback" : "sell limit rests ABOVE into the breaksolid pullback") +
        " = break continuation (no trend filter).",
      extra: {
        breaksolid_wick: {
          gate_price: round2(wickGate0),
          confirmed_gate_price: round2(gateUsed),
          confirm_candle_offset: wickConfirmOffset,
          confirm_candle_number: wickConfirmOffset + 1,
          window: WICK_WINDOW,
          clean_space: gateIsCleanSpace,
          note: bwNote,
        },
        breaksolid_line: round2(breaksolidLine),
        breaksolid_anchor: {
          anchor_candle_time: anchorCand.time,
          gate_confirm_time: bs.time,
          relocated: anchorCand.time !== bs.time,
          note: anchorCand.time !== bs.time
            ? ("Anchor fibo di-LOCK ke break PERTAMA searah (" + anchorCand.time + "); GATE-2 confirm di candle lain (" + bs.time + "). Cegah re-anchor di re-break setelah harga balik ke zona.")
            : "Anchor = candle GATE-2 confirm (break pertama searah langsung lolos gate).",
        },
      },
    });
    if (e1) {
      plans.push(e1);
      A.important_areas.liquidity.push(round2(gateUsed));
      A.important_areas.fresh_area.push(round2(breaksolidLine));
    }
  }

  // ---- E2: structure-swing fibo, GATE-2 gated. ARCHIVED behind ENABLE_ENTRY_2 (config). ----
  if (ENABLE_ENTRY_2 && bs) {
    const fbIdx = setupDayCandles.indexOf(bs);
    const preWin = [openCandle].concat(setupDayCandles.slice(0, fbIdx));
    const postWin = setupDayCandles.slice(fbIdx + 1);
    let e2 = null;
    if (breakDir === "up") {
      const lows = pivotIndices(preWin, PEAK_K, "low");
      const swingLow = lows.length ? preWin[lows[lows.length - 1]].low : Math.min.apply(null, preWin.map(function (c) { return c.low; }));
      const swingLowTime = lows.length ? preWin[lows[lows.length - 1]].time : openCandle.time;
      const highs = pivotIndices(postWin, PEAK_K, "high");
      if (highs.length) {
        const hi = highs[0];
        const swingHigh = postWin[hi].high;
        const swingHighTime = postWin[hi].time;
        const confirmTime = postWin[hi + PEAK_K] ? postWin[hi + PEAK_K].time : postWin[postWin.length - 1].time;
        e2 = buildPlan({
          entry_id: "e2",
          dir: "up",
          anchor0: swingHigh,
          anchor1: swingLow,
          anchor0_time: swingHighTime,
          anchor1_time: swingLowTime,
          fill_after_time: confirmTime,
          entry_method: "structure_swing",
          market_direction: "Opening zone broke UP (GATE-2 confirmed); fibo from session swing low to the post-break swing high = structure pullback buy at 0.618.",
          extra: {
            structure_swing: {
              swing_low: round2(swingLow),
              swing_low_time: swingLowTime,
              swing_high: round2(swingHigh),
              swing_high_time: swingHighTime,
              confirm_time: confirmTime,
              peak_k: PEAK_K,
              gated: true,
            },
            breaksolid_line: round2(zoneHigh),
          },
        });
      }
    } else {
      const highs = pivotIndices(preWin, PEAK_K, "high");
      const swingHigh = highs.length ? preWin[highs[highs.length - 1]].high : Math.max.apply(null, preWin.map(function (c) { return c.high; }));
      const swingHighTime = highs.length ? preWin[highs[highs.length - 1]].time : openCandle.time;
      const lows = pivotIndices(postWin, PEAK_K, "low");
      if (lows.length) {
        const lo = lows[0];
        const swingLow = postWin[lo].low;
        const swingLowTime = postWin[lo].time;
        const confirmTime = postWin[lo + PEAK_K] ? postWin[lo + PEAK_K].time : postWin[postWin.length - 1].time;
        e2 = buildPlan({
          entry_id: "e2",
          dir: "down",
          anchor0: swingLow,
          anchor1: swingHigh,
          anchor0_time: swingLowTime,
          anchor1_time: swingHighTime,
          fill_after_time: confirmTime,
          entry_method: "structure_swing",
          market_direction: "Opening zone broke DOWN (GATE-2 confirmed); fibo from session swing high to the post-break swing low = structure pullback sell at 0.618.",
          extra: {
            structure_swing: {
              swing_high: round2(swingHigh),
              swing_high_time: swingHighTime,
              swing_low: round2(swingLow),
              swing_low_time: swingLowTime,
              confirm_time: confirmTime,
              peak_k: PEAK_K,
              gated: true,
            },
            breaksolid_line: round2(zoneLow),
          },
        });
      }
    }
    if (e2) {
      plans.push(e2);
    }
  }

  if (!plans.length) {
    const f = lastFail || {};
    const ratchet = Number.isFinite(f.used) && f.used !== f.gate0 ? " ratcheted to " + f.used.toFixed(2) : "";
    const rejNote =
      f.reject === "reclaim_into_zone"
        ? " [LL-002: break CLOSED back INTO the zone within " + RECLAIM_WINDOW + " candle(s) = reclaim/fakeout, no hold]"
        : f.reject === "one_shot_sweep_no_major"
        ? " [LL-002: a SINGLE candle swept all minor wicks into fresh space WITHOUT sweeping a major = reversal]"
        : "";
    A.final_decision = "WAIT";
    A.setup_status.reason =
      "Opening zone broke " + String(f.dir || firstBreakDir || "").toUpperCase() +
      " but no fresh break passed GATE-2 (gate " + (Number.isFinite(f.gate0) ? f.gate0.toFixed(2) : "n/a") + ratchet +
      ")" + rejNote + " so neither E1 nor the gated E2 could form -- liquidity sweep/spike. NO TRADE.";
    A.journal_note =
      "Setup 1: zona broke but GATE-2 failed on every break, so neither E1 nor the gated E2 fired. NO TRADE." +
      (f.reject ? (" Reject reason: " + f.reject + " (LL-002 reversal guard).") : "");
    A.lesson_hint =
      f.reject === "reclaim_into_zone"
        ? "LL-002 reclaim guard: break closed back into the zone = fakeout, no hold."
        : f.reject === "one_shot_sweep_no_major"
        ? "LL-002 one-shot-sweep guard: single candle swept minors into fresh space without a major = reversal."
        : "Every zone break was a sweep that failed GATE-2 = no trade (E2 is gated too now).";
    if (Number.isFinite(f.gate0)) A.important_areas.liquidity.push(round2(f.gate0));
    A.setup_status.opening_zone = A.opening_zone;
    return write(A);
  }

  // ---- Recognize -> Apply: learned-rule SKIP hook (Ghaith B-loop, 16 Jun 2026) ----
  // A valid plan formed. BEFORE committing to TRADE, fingerprint the plan and
  // compare it to active learned skip-rules. A match = a condition Ghaith already
  // taught as a recurring pure-loss; the engine stands aside (WAIT / NO TRADE).
  // This ONLY gates trade selection -- fibo levels and the FIXED 100p SL are
  // untouched; the plan is built normally above and simply not taken.
  if (LEARNED_SKIP_RULES.length) {
    const probe = {
      final_decision: "TRADE",
      bias: A.bias,
      entry_plans: plans,
      opening_zone: A.opening_zone,
    };
    const fp = signatureFromAnalysis(probe, { anchor: openCandle.time });
    let hit = null;
    for (const r of LEARNED_SKIP_RULES) {
      if (ruleMatches(r, fp)) {
        hit = r;
        break;
      }
    }
    if (hit) {
      A.final_decision = "WAIT";
      A.setup_status.valid_setup = false;
      A.setup_status.reason =
        "Opening zone broke " + String(breakDir || "").toUpperCase() +
        " and a valid plan formed, but the case fingerprint [" + fp.signature_key +
        "] matches learned skip-rule " + hit.id +
        " -- a pattern Ghaith already taught as a recurring pure-loss. SKIP (NO TRADE).";
      A.setup_status.opening_zone = A.opening_zone;
      A.risk_plan = { risk_status: "skip", risk_reason: "Skipped by learned-rule " + hit.id + "; fibo/SL unchanged." };
      A.journal_note =
        "Recognize->Apply: the formed plan's fingerprint matched active learned-rule " + hit.id +
        " (action=skip). This condition was taught as a recurring loss, so the engine stands aside. " +
        "Fibo levels and the fixed 100p SL are NOT changed -- only trade selection is affected." +
        (hit.rationale ? (" Ghaith: " + hit.rationale) : "");
      A.lesson_hint = "Skipped by learned-rule " + hit.id + " [" + fp.signature_key + "].";
      A.learned_rule_applied = {
        id: hit.id,
        signature_key: hit.signature_key,
        action: "skip",
        source_cases: hit.source_cases || [],
      };
      return write(A);
    }
  }

  // ---- assemble TRADE output ----
  const descParts = [];
  for (const p of plans) {
    descParts.push(
      (p.entry_id === "e1" ? "E1 breaksolid-candle " : "E2 structure-swing ") + p.entry_type +
      " @0.618 SL " + p._slPips + "p TP " + p.take_profit.toFixed(2) + " (RR 1:" + p._rr.toFixed(2) + ")" +
      (p.entry_id === "e1" ? " [GATE-2 breaksolid]" : " [GATE-2 structure]"),
    );
  }
  for (const p of plans) {
    delete p._slPips;
    delete p._rr;
  }

  A.market_context.condition = "clean";
  A.setup_status.valid_setup = true;
  A.setup_status.reason =
    "Opening zone " + zoneLow.toFixed(2) + "-" + zoneHigh.toFixed(2) + " broke; " + descParts.join(" + ") + ". [no trend filter, double-entry]";
  A.setup_status.opening_zone = A.opening_zone;
  A.risk_plan = { risk_status: "safe", risk_reason: "Fixed " + SL_MAX_PIPS + "p SL; TP1 -0.55 close 50% then BE+" + SL_PLUS_PIPS + "p. " + plans.length + " resting limit(s)." };
  A.final_decision = "TRADE";
  A.entry_plans = plans;
  A.journal_note =
    "Setup 1 Intraday Opening Zone (no trend filter, double-entry, both GATE-2). Opening zone (01:00) " + zoneLow.toFixed(2) + "-" + zoneHigh.toFixed(2) + ". " +
    descParts.join(" + ") + ". Both limits rest at fib 0.618; SL = fixed " + SL_MAX_PIPS + "p; TP1 -0.55 close 50% -> BE+" + SL_PLUS_PIPS + "p, runner to final TP.";
  A.lesson_hint = "E1 = gated breaksolid-candle fibo; E2 = gated structure-swing fibo (GATE-2 added). SL fixed 100p. Watch a fake break back into the zone.";

  return write(A);
}

if (require.main === module) {
  const caseDir = process.argv[2];
  if (!caseDir) {
    console.error("Usage: node scripts/setup1-engine.js chart-data/<case-folder>");
    process.exit(1);
  }
  if (!fs.existsSync(caseDir) || !fs.statSync(caseDir).isDirectory()) {
    console.error("Case dir not found: " + caseDir);
    process.exit(1);
  }
  analyzeCase(caseDir);
}

module.exports = analyzeCase;
