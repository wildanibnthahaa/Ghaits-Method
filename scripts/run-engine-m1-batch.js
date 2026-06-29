#!/usr/bin/env node
"use strict";

const fs = require("fs");
const path = require("path");
const { analyzeCase, round2 } = require("./engine-m1.js");

const CHART_DATA = "/home/admin/Hermes-Ghaits/chart-data";
const LIMIT = parseInt(process.env.LIMIT || "0", 10);

function main() {
  const allDirs = fs.readdirSync(CHART_DATA)
    .filter(d => d.startsWith("case-mtf-"))
    .map(d => path.join(CHART_DATA, d))
    .sort();

  const dirs = LIMIT > 0 ? allDirs.slice(0, LIMIT) : allDirs;
  console.error(`[batch] Processing ${dirs.length} cases...`);

  const buckets = { Win: 0, Loss: 0, Open: 0, NoFill: 0 };
  let totalPips = 0;
  let totalSignals = 0;
  let totalFilled = 0;
  let totalNoFill = 0;
  let skipped = 0;

  const start = Date.now();
  for (let i = 0; i < dirs.length; i++) {
    try {
      const r = analyzeCase(dirs[i], { quiet: true });
      if (!r || r.reason) { skipped++; continue; }
      totalSignals += r.total_signals;
      totalFilled += r.filled;
      totalNoFill += r.no_fill;
      for (const t of r.trades) {
        buckets[t.outcome] = (buckets[t.outcome] || 0) + 1;
        totalPips += t.pips;
      }
      buckets.NoFill += r.no_fill;
    } catch (e) { skipped++; }
    if ((i + 1) % 100 === 0 || i === dirs.length - 1) {
      console.error(`[batch] ${i + 1}/${dirs.length} (${((Date.now() - start) / 1000).toFixed(1)}s, skip=${skipped})`);
    }
  }

  const elapsed = (Date.now() - start) / 1000;
  const resolved = buckets.Win + buckets.Loss;
  const wr = resolved > 0 ? (buckets.Win / resolved * 100).toFixed(2) : "0";

  console.log(JSON.stringify({
    cases: dirs.length, skipped,
    total_signals: totalSignals, filled: totalFilled, no_fill: buckets.NoFill,
    fill_rate: (totalFilled / totalSignals * 100).toFixed(2) + "%",
    trades: { Win: buckets.Win, Loss: buckets.Loss, Open: buckets.Open },
    wr: wr + "%",
    net_pips: round2(totalPips),
    avg_pips: totalFilled > 0 ? round2(totalPips / totalFilled) : 0,
    elapsed: round2(elapsed) + "s",
  }, null, 2));
}

main();