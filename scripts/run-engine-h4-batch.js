#!/usr/bin/env node
// Batch aggregate Engine H4 (weekly) across Senin cases.
// Runs engine-h4.js on each case folder.
//
// Usage: node scripts/run-engine-h4-batch.js [max_cases] [start_idx]

const fs = require("fs");
const path = require("path");
const { analyzeCase } = require("../src/engine-h4.js");

const ROOT = "/home/admin/Hermes-Ghaits";
const maxCases = parseInt(process.argv[2] || "999999");
const startIdx = parseInt(process.argv[3] || "0");

const allDirs = fs.readdirSync(path.join(ROOT, "chart-data"))
  .filter(n => n.startsWith("case-mtf-") && /-XAUUSD-\d+$/.test(n))
  .sort();
const dirs = allDirs.slice(startIdx, startIdx + maxCases)
  .map(n => path.join(ROOT, "chart-data", n));
console.log(`Engine H4 batch: ${dirs.length} cases (idx ${startIdx}..${startIdx + dirs.length - 1})`);

const summary = {
  cases: 0,
  senin_cases: 0,
  non_senin_cases: 0,
  cases_with_signals: 0,
  total_signals: 0,
  win_full: 0, win_partial: 0, loss: 0, no_fill: 0, no_swing: 0,
  net_pips: 0, win_pips: 0, loss_pips: 0,
};

const t0 = Date.now();
for (let i = 0; i < dirs.length; i++) {
  const d = dirs[i];
  try {
    const r = analyzeCase(d, { quiet: true });
    if (!r) continue;
    summary.cases++;
    if (r.is_monday === false) {
      summary.non_senin_cases++;
      continue;
    }
    summary.senin_cases++;
    if (!r.signals || r.signals.length === 0) continue;
    summary.cases_with_signals++;
    summary.total_signals += r.signals.length;
    for (const s of r.signals) {
      const oc = s.outcome;
      const net = s.net_pips || 0;
      summary.net_pips += net;
      if (oc === "WinFull") { summary.win_full++; summary.win_pips += net; }
      else if (oc === "WinPartial") { summary.win_partial++; summary.win_pips += net; }
      else if (oc === "Loss") { summary.loss++; summary.loss_pips += net; }
      else if (oc === "NoFill") { summary.no_fill++; }
      else if (oc === "NoSwing") { summary.no_swing++; summary.net_pips -= net; }
    }
  } catch (e) {
    console.error(`  ! ${path.basename(d)}: ${e.message}`);
  }
  if ((i + 1) % 500 === 0) {
    console.log(`  ...${i + 1} cases (${Math.round((Date.now() - t0) / 1000)}s)`);
  }
}

const secs = Math.round((Date.now() - t0) / 1000);
const wins = summary.win_full + summary.win_partial;
const resolved = wins + summary.loss;
const wr = resolved ? (100 * wins / resolved).toFixed(2) : "0.00";

console.log(`\nDone. ${summary.cases} cases in ${secs}s`);
console.log("=== ENGINE H4 AGGREGATE ===");
console.log(`Cases total          : ${summary.cases}`);
console.log(`  Senin              : ${summary.senin_cases}`);
console.log(`  non-Senin          : ${summary.non_senin_cases}`);
console.log(`  with ≥1 signal     : ${summary.cases_with_signals}`);
console.log(`Total signals        : ${summary.total_signals}`);
console.log(`  WIN_FULL           : ${summary.win_full}`);
console.log(`  WIN_PARTIAL        : ${summary.win_partial}`);
console.log(`  LOSS               : ${summary.loss}`);
console.log(`  NO_FILL            : ${summary.no_fill}`);
console.log(`  NO_SWING           : ${summary.no_swing}`);
console.log(`WR (resolved)        : ${wr}% (${wins}W / ${summary.loss}L)`);
console.log(`NET pips             : ${summary.net_pips.toFixed(1)}`);
console.log(`  WIN pips           : ${summary.win_pips.toFixed(1)}`);
console.log(`  LOSS pips          : ${summary.loss_pips.toFixed(1)}`);