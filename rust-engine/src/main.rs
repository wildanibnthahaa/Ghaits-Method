use std::env;
use std::fs;
use std::path::Path;

use ghaith_engine::engines::{BSEngineH4, BSEngineH1};
use ghaith_engine::types::MethodOutput;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: ghaith-engine <engine> <command> [args]");
        eprintln!("Engines: bs-h4, bs-h1");
        eprintln!("Commands:");
        eprintln!("  backtest <case-dir>     Run backtest on a case folder");
        eprintln!("  batch <data-dir>        Run backtest on all cases in directory");
        std::process::exit(1);
    }

    let engine = &args[1];
    let command = &args[2];

    match engine.as_str() {
        "bs-h4" => match command.as_str() {
            "backtest" => run_backtest::<BSEngineH4>(&args[3..]),
            "batch" => run_batch::<BSEngineH4>(&args[3..]),
            _ => unknown_command(command),
        },
        "bs-h1" => match command.as_str() {
            "backtest" => run_backtest::<BSEngineH1>(&args[3..]),
            "batch" => run_batch::<BSEngineH1>(&args[3..]),
            _ => unknown_command(command),
        },
        _ => {
            eprintln!("Unknown engine: {}", engine);
            eprintln!("Available: bs-h4, bs-h1");
            std::process::exit(1);
        }
    }
}

trait Engine {
    fn analyze(case_dir: &str) -> Option<ghaith_engine::types::BacktestSummary>;
}

impl Engine for BSEngineH4 {
    fn analyze(case_dir: &str) -> Option<ghaith_engine::types::BacktestSummary> {
        BSEngineH4::analyze(case_dir)
    }
}

impl Engine for BSEngineH1 {
    fn analyze(case_dir: &str) -> Option<ghaith_engine::types::BacktestSummary> {
        BSEngineH1::analyze(case_dir)
    }
}

fn run_backtest<E: Engine>(args: &[String]) {
    if args.is_empty() {
        eprintln!("Usage: ghaith-engine <engine> backtest <case-dir>");
        std::process::exit(1);
    }
    let case_dir = &args[0];
    match E::analyze(case_dir) {
        Some(summary) => {
            println!("{}", serde_json::to_string_pretty(&summary).unwrap());
        }
        None => {
            eprintln!("No data or too few candles in {}", case_dir);
            std::process::exit(1);
        }
    }
}

fn run_batch<E: Engine>(args: &[String]) {
    if args.is_empty() {
        eprintln!("Usage: ghaith-engine <engine> batch <data-dir>");
        std::process::exit(1);
    }
    let data_dir = &args[0];
    let entries = match fs::read_dir(data_dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Cannot read directory: {}", e);
            std::process::exit(1);
        }
    };

    let mut total_win = 0;
    let mut total_loss = 0;
    let mut total_open = 0;
    let mut total_levels = 0;
    let mut total_pips = 0.0;
    let mut count = 0;

    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if !name_str.starts_with("case-mtf-") {
            continue;
        }

        let case_dir = entry.path();
        let case_path = case_dir.to_string_lossy();

        if let Some(summary) = E::analyze(&case_path) {
            total_levels += summary.total_levels;
            total_win += summary.win;
            total_loss += summary.loss;
            total_open += summary.open;
            total_pips += summary.net_pips;
            count += 1;
        }

        if count % 1000 == 0 && count > 0 {
            eprintln!("  {}/...", count);
        }
    }

    let resolved = total_win + total_loss;
    let win_rate = if resolved > 0 {
        (total_win as f64 / resolved as f64) * 100.0
    } else {
        0.0
    };

    println!(
        "{}",
        serde_json::to_string_pretty(&ghaith_engine::types::BacktestSummary {
            total_levels,
            filled: resolved,
            win: total_win,
            loss: total_loss,
            open: total_open,
            win_rate,
            net_pips: total_pips,
            avg_pips: if resolved > 0 {
                total_pips / resolved as f64
            } else {
                0.0
            },
        })
        .unwrap()
    );
}

fn unknown_command(cmd: &str) {
    eprintln!("Unknown command: {}", cmd);
    eprintln!("Available: backtest, batch");
    std::process::exit(1);
}
