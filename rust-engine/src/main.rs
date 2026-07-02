use std::env;
use std::fs;
use std::path::Path;

use ghaith_engine::engines::BSEngineH4;
use ghaith_engine::types::MethodOutput;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: ghaith-engine <command> [args]");
        eprintln!("Commands:");
        eprintln!("  backtest <case-dir>     Run backtest on a case folder");
        eprintln!("  signal <case-dir>       Generate signals from candle data");
        eprintln!("  batch <data-dir>        Run backtest on all cases in directory");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "backtest" => {
            if args.len() < 3 {
                eprintln!("Usage: ghaith-engine backtest <case-dir>");
                std::process::exit(1);
            }
            let case_dir = &args[2];
            match BSEngineH4::analyze(case_dir) {
                Some(summary) => {
                    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
                }
                None => {
                    eprintln!("No data or too few candles in {}", case_dir);
                    std::process::exit(1);
                }
            }
        }
        "signal" => {
            if args.len() < 3 {
                eprintln!("Usage: ghaith-engine signal <case-dir>");
                std::process::exit(1);
            }
            let case_dir = &args[2];
            let candles = load_candles_from_dir(case_dir);
            let signals = BSEngineH4::generate_signals(&candles);
            let output = MethodOutput {
                engine: "BS-H4".to_string(),
                symbol: "XAUUSD".to_string(),
                signals,
                generated_at: chrono::Utc::now().to_rfc3339(),
            };
            println!("{}", serde_json::to_string_pretty(&output).unwrap());
        }
        "batch" => {
            if args.len() < 3 {
                eprintln!("Usage: ghaith-engine batch <data-dir>");
                std::process::exit(1);
            }
            let data_dir = &args[2];
            run_batch(data_dir);
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            std::process::exit(1);
        }
    }
}

fn load_candles_from_dir(case_dir: &str) -> Vec<ghaith_engine::types::Candle> {
    let fwd_path = Path::new(case_dir).join("forward").join("ohlc-240.json");
    let data = match fs::read_to_string(&fwd_path) {
        Ok(d) => d,
        Err(_) => return vec![],
    };
    let json: serde_json::Value = match serde_json::from_str(&data) {
        Ok(v) => v,
        Err(_) => return vec![],
    };
    let candles = match json["candles"].as_array() {
        Some(a) => a,
        None => return vec![],
    };
    let mut result: Vec<ghaith_engine::types::Candle> = candles.iter()
        .filter_map(|c| {
            let time = c["time"].as_str()?;
            let ms = chrono::DateTime::parse_from_rfc3339(time).ok()?.timestamp_millis();
            Some(ghaith_engine::types::Candle {
                time: time.to_string(),
                ms,
                open: c["open"].as_f64()?,
                high: c["high"].as_f64()?,
                low: c["low"].as_f64()?,
                close: c["close"].as_f64()?,
            })
        })
        .collect();
    result.sort_by_key(|c| c.ms);
    result
}

fn run_batch(data_dir: &str) {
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

        if let Some(summary) = BSEngineH4::analyze(&case_path) {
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

    println!("{}", serde_json::to_string_pretty(&ghaith_engine::types::BacktestSummary {
        total_levels: 0,
        filled: resolved,
        win: total_win,
        loss: total_loss,
        open: total_open,
        win_rate,
        net_pips: total_pips,
        avg_pips: if resolved > 0 { total_pips / resolved as f64 } else { 0.0 },
    }).unwrap());
}
