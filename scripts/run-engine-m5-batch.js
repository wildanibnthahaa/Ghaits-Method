#!/usr/bin/env node
// Aggregate Engine M5 across MANY cases (full backtest).
// Usage: node scripts/run-engine-m5-batch.js [max_cases] [start_idx]

const fs = require("fs");
const path = require("path");
const { analyzeCase } = require("../src/engine-m5.js");

const ROOT = "/home/admin/Hermes-Ghaits";
const maxCases = parseInt(process.argv[2] || "999999");
const startIdx = parseInt(process.argv[3] || "0");

const allDirs = fs.readdirSync(path.join(ROOT, "chart-data"))
  .filter(n => n.startsWith("case-mtf-") && /-XAUUSD-\d+$/.test(n))
  .sort();
const dirs = allDirs.slice(startIdx, startIdx + maxCases)
  .map(n => path.join(ROOT, "chart-data", n));
console.log(`Engine M5 full backtest: ${dirs.length} cases (idx ${startIdx}..${startIdx + dirs.length - 1})`);

const summary = {
  cases: 0,
  total_signals: 0,
  filled: 0,
  no_fill: 0,
  win: 0, loss: 0, open: 0,
  net_pips: 0,
  win_pips: 0, loss_pips: 0, open_pips: 0,
};

const t0 = Date.now();
for (let i = 0; i < dirs.length; i++) {
  const d = dirs[i];
  try {
    const r = analyzeCase(d, { quiet: true });
    if (!r) continue;
    summary.cases++;
    summary.total_signals += r.total_signals;
    summary.filled += r.filled;
    summary.no_fill += r.no_fill;
    for (const t of r.trades) {
      if (t.outcome === "Win") { summary.win++; summary.win_pips += t.pips; }
      else if (t.outcome === "Loss") { summary.loss++; summary.loss_pips += t.pips; }
      else if (t.outcome === "Open") { summary.open++; summary.open_pips += t.pips; }
      summary.net_pips += t.pips;
    }
  } catch (e) {
    console.error(`  ! ${path.basename(d)}: ${e.message}`);
  }
  if ((i + 1) % 500 === 0) {
    console.log(`  ...${i + 1} cases (${Math.round((Date.now() - t0) / 1000)}s)`);
  }
}

const secs = Math.round((Date.now() - t0) / 1000);
const resolved = summary.win + summary.loss;
const wr = resolved ? (100 * summary.win / resolved).toFixed(2) : "0.00";

console.log(`\nDone. ${summary.cases} cases in ${secs}s`);
console.log("=== ENGINE M5 FULL BACKTEST ===");
console.log(`Total signals     : ${summary.total_signals}`);
console.log(`Filled            : ${summary.filled}`);
console.log(`  WIN             : ${summary.win}`);
console.log(`  LOSS            : ${summary.loss}`);
console.log(`  OPEN (max-hold) : ${summary.open}`);
console.log(`  NO_FILL         : ${summary.no_fill}`);
console.log(`WR (resolved)     : ${wr}% (${summary.win}W / ${summary.loss}L)`);
console.log(`NET pips          : ${summary.net_pips.toFixed(1)}`);
console.log(`  WIN pips        : ${summary.win_pips.toFixed(1)} (avg ${summary.win ? (summary.win_pips/summary.win).toFixed(1) : 0})`);
console.log(`  LOSS pips       : ${summary.loss_pips.toFixed(1)} (avg ${summary.loss ? (summary.loss_pips/summary.loss).toFixed(1) : 0})`);
console.log(`  OPEN pips       : ${summary.open_pips.toFixed(1)} (mark-to-market at 24h)`);
