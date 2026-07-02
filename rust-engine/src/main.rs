use std::env;
use std::fs;

use ghaith_engine::engines::{BSEngineH4, BSEngineH1, BSEngineM30, BSEngineM15, DrStone};
use ghaith_engine::types::BacktestSummary;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: ghaith-engine <engine> <command> [args]");
        eprintln!("Engines: bs-h4, bs-h1, bs-m30, bs-m15, drstone");
        eprintln!("Commands: backtest <case-dir>, batch <data-dir>, signal <case-dir>");
        std::process::exit(1);
    }
    let engine = &args[1];
    let command = &args[2];
    match engine.as_str() {
        "bs-h4" => dispatch::<BSEngineH4>(command, &args[3..]),
        "bs-h1" => dispatch::<BSEngineH1>(command, &args[3..]),
        "bs-m30" => dispatch::<BSEngineM30>(command, &args[3..]),
        "bs-m15" => dispatch::<BSEngineM15>(command, &args[3..]),
        "drstone" => dispatch_drstone(command, &args[3..]),
        _ => { eprintln!("Unknown engine: {}. Available: bs-h4, bs-h1, bs-m30, bs-m15, drstone", engine); std::process::exit(1); }
    }
}

trait Engine { fn analyze(case_dir: &str) -> Option<BacktestSummary>; }
impl Engine for BSEngineH4 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineH4::analyze(d) } }
impl Engine for BSEngineH1 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineH1::analyze(d) } }
impl Engine for BSEngineM30 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineM30::analyze(d) } }
impl Engine for BSEngineM15 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineM15::analyze(d) } }

fn dispatch<E: Engine>(cmd: &str, args: &[String]) {
    match cmd {
        "backtest" => {
            if args.is_empty() { eprintln!("Usage: ghaith-engine <engine> backtest <case-dir>"); std::process::exit(1); }
            match E::analyze(&args[0]) {
                Some(s) => println!("{}", serde_json::to_string_pretty(&s).unwrap()),
                None => { eprintln!("No data or too few candles in {}", args[0]); std::process::exit(1); }
            }
        }
        "batch" => {
            if args.is_empty() { eprintln!("Usage: ghaith-engine <engine> batch <data-dir>"); std::process::exit(1); }
            run_batch::<E>(&args[0]);
        }
        _ => { eprintln!("Unknown command: {}. Available: backtest, batch", cmd); std::process::exit(1); }
    }
}

fn dispatch_drstone(cmd: &str, args: &[String]) {
    match cmd {
        "signal" => {
            if args.is_empty() { eprintln!("Usage: ghaith-engine drstone signal <case-dir>"); std::process::exit(1); }
            match DrStone::analyze_all(&args[0]) {
                Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()),
                None => { eprintln!("No data in {}", args[0]); std::process::exit(1); }
            }
        }
        "backtest" => {
            if args.is_empty() { eprintln!("Usage: ghaith-engine drstone backtest <case-dir>"); std::process::exit(1); }
            match DrStone::backtest_all(&args[0]) {
                Some(results) => println!("{}", serde_json::to_string_pretty(&results).unwrap()),
                None => { eprintln!("No data in {}", args[0]); std::process::exit(1); }
            }
        }
        "batch" => {
            if args.is_empty() { eprintln!("Usage: ghaith-engine drstone batch <data-dir>"); std::process::exit(1); }
            run_drstone_batch(&args[0]);
        }
        _ => { eprintln!("Unknown command: {}. Available: signal, backtest, batch", cmd); std::process::exit(1); }
    }
}

fn run_batch<E: Engine>(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) {
        Ok(e) => e,
        Err(e) => { eprintln!("Cannot read directory: {}", e); std::process::exit(1); }
    };
    let mut tw=0usize; let mut tl=0usize; let mut to=0usize; let mut tlev=0usize; let mut tp=0.0f64; let mut cnt=0usize;
    for entry in entries.flatten() {
        let name_str = entry.file_name().to_string_lossy().to_string();
        if !name_str.starts_with("case-mtf-") { continue; }
        let case_path = entry.path().to_string_lossy().to_string();
        if let Some(s) = E::analyze(&case_path) {
            tlev += s.total_levels; tw += s.win; tl += s.loss; to += s.open; tp += s.net_pips; cnt += 1;
        }
        if cnt % 1000 == 0 && cnt > 0 { eprintln!("  {}/...", cnt); }
    }
    let resolved = tw + tl;
    let wr = if resolved > 0 { tw as f64 / resolved as f64 * 100.0 } else { 0.0 };
    println!("{}", serde_json::to_string_pretty(&BacktestSummary {
        total_levels: tlev, filled: resolved, win: tw, loss: tl, open: to,
        win_rate: wr, net_pips: tp, avg_pips: if resolved > 0 { tp / resolved as f64 } else { 0.0 },
    }).unwrap());
}

fn run_drstone_batch(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) {
        Ok(e) => e,
        Err(e) => { eprintln!("Cannot read directory: {}", e); std::process::exit(1); }
    };
    let mut results: std::collections::HashMap<String, BacktestSummary> = std::collections::HashMap::new();
    let mut cnt = 0usize;
    for entry in entries.flatten() {
        let name_str = entry.file_name().to_string_lossy().to_string();
        if !name_str.starts_with("case-mtf-") { continue; }
        let case_path = entry.path().to_string_lossy().to_string();
        if let Some(case_results) = DrStone::backtest_all(&case_path) {
            for (tf, summary) in case_results {
                let entry = results.entry(tf).or_insert_with(|| BacktestSummary {
                    total_levels: 0, filled: 0, win: 0, loss: 0, open: 0,
                    win_rate: 0.0, net_pips: 0.0, avg_pips: 0.0,
                });
                entry.total_levels += summary.total_levels;
                entry.filled += summary.filled;
                entry.win += summary.win;
                entry.loss += summary.loss;
                entry.open += summary.open;
                entry.net_pips += summary.net_pips;
            }
            cnt += 1;
        }
        if cnt % 1000 == 0 && cnt > 0 { eprintln!("  {}/...", cnt); }
    }
    for (_, s) in &mut results {
        let resolved = s.win + s.loss;
        s.win_rate = if resolved > 0 { s.win as f64 / resolved as f64 * 100.0 } else { 0.0 };
        s.avg_pips = if resolved > 0 { s.net_pips / resolved as f64 } else { 0.0 };
    }
    println!("{}", serde_json::to_string_pretty(&results).unwrap());
}
