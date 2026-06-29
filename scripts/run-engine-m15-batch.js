#!/usr/bin/env node
"use strict";

const fs = require("fs");
const path = require("path");
const { analyzeCase, round2 } = require("./engine-m15.js");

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
  let earliest = null, latest = null;

  const start = Date.now();
  for (let i = 0; i < dirs.length; i++) {
    const d = dirs[i];
    try {
      const r = analyzeCase(d, { quiet: true });
      if (!r || r.reason) {
        skipped++;
        continue;
      }
      totalSignals += r.total_signals;
      totalFilled += r.filled;
      totalNoFill += r.no_fill;
      for (const t of r.trades) {
        buckets[t.outcome] = (buckets[t.outcome] || 0) + 1;
        totalPips += t.pips;
      }
      buckets.NoFill += r.no_fill;
      if (i === 0) earliest = r.case_id;
      latest = r.case_id;
    } catch (e) {
      skipped++;
    }
    if ((i + 1) % 100 === 0 || i === dirs.length - 1) {
      const elapsed = (Date.now() - start) / 1000;
      console.error(`[batch] ${i + 1}/${dirs.length} processed (${elapsed.toFixed(1)}s, skipped=${skipped})`);
    }
  }

  const elapsed = (Date.now() - start) / 1000;
  const winRate = totalFilled > 0 ? (buckets.Win / totalFilled * 100).toFixed(2) : "0";
  const lossRate = totalFilled > 0 ? (buckets.Loss / totalFilled * 100).toFixed(2) : "0";
  const openRate = totalFilled > 0 ? (buckets.Open / totalFilled * 100).toFixed(2) : "0";
  const fillRate = totalSignals > 0 ? (totalFilled / totalSignals * 100).toFixed(2) : "0";

  console.log(JSON.stringify({
    cases_processed: dirs.length,
    cases_skipped: skipped,
    earliest_case: earliest,
    latest_case: latest,
    elapsed_sec: round2(elapsed),
    total_signals: totalSignals,
    filled: totalFilled,
    no_fill: buckets.NoFill,
    fill_rate_pct: fillRate,
    trades: {
      Win: buckets.Win,
      Loss: buckets.Loss,
      Open: buckets.Open,
    },
    win_rate_pct: winRate,
    loss_rate_pct: lossRate,
    open_rate_pct: openRate,
    total_pips: round2(totalPips),
    avg_pips_per_trade: totalFilled > 0 ? round2(totalPips / totalFilled) : 0,
  }, null, 2));
}

main();