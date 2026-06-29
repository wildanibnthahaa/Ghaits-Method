#!/usr/bin/env node
// Batch aggregate Engine H1 results across many cases.
// Reads existing test-result.json from each case folder (computed by Hermes-Ghaits
// backtest infrastructure). No re-run needed.
//
// Usage: node scripts/run-engine-h1-batch.js [max_cases] [start_idx]

const fs = require("fs");
const path = require("path");

const ROOT = "/home/admin/Hermes-Ghaits";
const maxCases = parseInt(process.argv[2] || "999999");
const startIdx = parseInt(process.argv[3] || "0");

const allDirs = fs.readdirSync(path.join(ROOT, "chart-data"))
  .filter(n => n.startsWith("case-mtf-") && /-XAUUSD-\d+$/.test(n))
  .sort();
const dirs = allDirs.slice(startIdx, startIdx + maxCases)
  .map(n => path.join(ROOT, "chart-data", n));
console.log(`Engine H1 batch (READ test-result.json): ${dirs.length} cases (idx ${startIdx}..${startIdx + dirs.length - 1})`);

const summary = {
  cases: 0,
  with_result: 0,
  win: 0, loss: 0, no_trade: 0, entry_not_triggered: 0,
  open_or_expired: 0, mixed: 0, other: 0,
  net_pips: 0, win_pips: 0, loss_pips: 0,
};

const t0 = Date.now();
for (let i = 0; i < dirs.length; i++) {
  const d = dirs[i];
  try {
    const rPath = path.join(d, "test-result.json");
    if (!fs.existsSync(rPath)) continue;
    const r = JSON.parse(fs.readFileSync(rPath, "utf8"));
    summary.cases++;
    summary.with_result++;
    const result = r.result || "other";
    const net = r.net_pips || 0;
    summary.net_pips += net;
    switch (result) {
      case "WIN":
        summary.win++;
        summary.win_pips += net;
        break;
      case "LOSS":
        summary.loss++;
        summary.loss_pips += net;
        break;
      case "NO_TRADE":
        summary.no_trade++;
        break;
      case "ENTRY_NOT_TRIGGERED":
        summary.entry_not_triggered++;
        break;
      case "OPEN_OR_EXPIRED":
      case "EXPIRED":
        summary.open_or_expired++;
        break;
      case "MIXED":
        summary.mixed++;
        break;
      default:
        summary.other++;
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
console.log("=== ENGINE H1 AGGREGATE ===");
console.log(`Cases with result  : ${summary.with_result}`);
console.log(`  WIN              : ${summary.win}`);
console.log(`  LOSS             : ${summary.loss}`);
console.log(`  NO_TRADE         : ${summary.no_trade}`);
console.log(`  ENTRY_NOT_TRIG   : ${summary.entry_not_triggered}`);
console.log(`  OPEN_OR_EXPIRED  : ${summary.open_or_expired}`);
console.log(`  MIXED            : ${summary.mixed}`);
console.log(`  other            : ${summary.other}`);
console.log(`WR (resolved)      : ${wr}% (${summary.win}W / ${summary.loss}L)`);
console.log(`NET pips           : ${summary.net_pips.toFixed(1)}`);
console.log(`  WIN pips         : ${summary.win_pips.toFixed(1)}`);
console.log(`  LOSS pips        : ${summary.loss_pips.toFixed(1)}`);