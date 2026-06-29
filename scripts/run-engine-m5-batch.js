#!/usr/bin/env node
// Aggregate Engine M5 across many cases.

const fs = require("fs");
const path = require("path");
const { analyzeCase } = require("../src/engine-m5.js");

const ROOT = "/home/admin/Hermes-Ghaits";
const maxCases = parseInt(process.argv[2] || "50");
const startIdx = parseInt(process.argv[3] || "0");

const allDirs = fs.readdirSync(path.join(ROOT, "chart-data"))
  .filter(n => n.startsWith("case-mtf-") && /-XAUUSD-\d+$/.test(n))
  .sort();
const dirs = allDirs.slice(startIdx, startIdx + maxCases)
  .map(n => path.join(ROOT, "chart-data", n));
console.log(`Engine M5 batch: ${dirs.length} cases (idx ${startIdx}..${startIdx + dirs.length})`);

const summary = {
  cases: 0,
  total_hours: 0,
  active_hours: 0,
  total_signals: 0,
  win: 0, loss: 0, no_fill: 0, open: 0,
  net_pips: 0,
};

const t0 = Date.now();
for (const d of dirs) {
  try {
    const r = analyzeCase(d, { quiet: true });
    if (!r) continue;
    summary.cases++;
    summary.total_hours += r.hours.length;
    for (const h of r.hours) {
      if (h.signals.length > 0) summary.active_hours++;
      for (const s of h.signals) {
        summary.total_signals++;
        if (s.outcome === "Win") summary.win++;
        else if (s.outcome === "Loss") summary.loss++;
        else if (s.outcome === "NoFill") summary.no_fill++;
        else if (s.outcome === "Open") summary.open++;
        summary.net_pips += s.pips || 0;
      }
    }
  } catch (e) {
    console.error(`  ! ${path.basename(d)}: ${e.message}`);
  }
}

const secs = Math.round((Date.now() - t0) / 1000);
const resolved = summary.win + summary.loss;
const wr = resolved ? (100 * summary.win / resolved).toFixed(2) : "0.00";

console.log(`\nDone. ${summary.cases} cases in ${secs}s`);
console.log("=== ENGINE M5 AGGREGATE ===");
console.log(`Total hours       : ${summary.total_hours}`);
console.log(`Active hours      : ${summary.active_hours}`);
console.log(`Total signals     : ${summary.total_signals}`);
console.log(`  WIN             : ${summary.win}`);
console.log(`  LOSS            : ${summary.loss}`);
console.log(`  NO_FILL         : ${summary.no_fill}`);
console.log(`  OPEN (expired)  : ${summary.open}`);
console.log(`WR (resolved only): ${wr}% (${summary.win}W / ${summary.loss}L)`);
console.log(`NET pips (incl. MTM)        : ${summary.net_pips.toFixed(1)}`);
