use std::env;
use std::fs;
use ghaith_engine::engines::{BSEngineH4, BSEngineH1, BSEngineM30, BSEngineM15, BSEngineM5, BSEngineM1, DrStone, H4Weekly, M5Box, M15Box, M1Box, NakamaEngine, OneForAll, Setup1Engine};
use ghaith_engine::types::BacktestSummary;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: ghaith-engine <engine> <command> [args]");
        eprintln!("Engines: bs-h4, bs-h1, bs-m30, bs-m15, bs-m5, bs-m1, drstone, h4-weekly, m5-box, m15-box, m1-box, setup1, nakama, oneforall");
        std::process::exit(1);
    }
    let engine = &args[1];
    let command = &args[2];
    match engine.as_str() {
        "bs-h4" => dispatch::<BSEngineH4>(command, &args[3..]),
        "bs-h1" => dispatch::<BSEngineH1>(command, &args[3..]),
        "bs-m30" => dispatch::<BSEngineM30>(command, &args[3..]),
        "bs-m15" => dispatch::<BSEngineM15>(command, &args[3..]),
        "bs-m5" => dispatch::<BSEngineM5>(command, &args[3..]),
        "bs-m1" => dispatch::<BSEngineM1>(command, &args[3..]),
        "drstone" => dispatch_drstone(command, &args[3..]),
        "h4-weekly" => dispatch_h4_weekly(command, &args[3..]),
        "m5-box" => dispatch_m5(command, &args[3..]),
        "m15-box" => dispatch_m15(command, &args[3..]),
        "m1-box" => dispatch_m1(command, &args[3..]),
        "setup1" => dispatch_setup1(command, &args[3..]),
        "nakama" => {
            if args.len() < 4 {
                eprintln!("Usage: ghaith-engine nakama <tf> <command> <dir>");
                eprintln!("TFs: h4, h1, m15, m5, m1");
                std::process::exit(1);
            }
            dispatch_nakama(&args[2], &args[3], &args[4..]);
        }
        "oneforall" => dispatch_oneforall(command, &args[3..]),
        _ => { eprintln!("Unknown engine: {}", engine); std::process::exit(1); }
    }
}

trait Engine { fn analyze(case_dir: &str) -> Option<BacktestSummary>; }
impl Engine for BSEngineH4 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineH4::analyze(d) } }
impl Engine for BSEngineH1 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineH1::analyze(d) } }
impl Engine for BSEngineM30 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineM30::analyze(d) } }
impl Engine for BSEngineM15 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineM15::analyze(d) } }
impl Engine for BSEngineM5 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineM5::analyze(d) } }
impl Engine for BSEngineM1 { fn analyze(d: &str) -> Option<BacktestSummary> { BSEngineM1::analyze(d) } }

fn dispatch<E: Engine>(cmd: &str, args: &[String]) {
    match cmd {
        "backtest" => { if args.is_empty() { eprintln!("Usage: ghaith-engine <engine> backtest <case-dir>"); std::process::exit(1); } match E::analyze(&args[0]) { Some(s) => println!("{}", serde_json::to_string_pretty(&s).unwrap()), None => { eprintln!("No data in {}", args[0]); std::process::exit(1); } } }
        "batch" => { if args.is_empty() { eprintln!("Usage: ghaith-engine <engine> batch <data-dir>"); std::process::exit(1); } run_batch::<E>(&args[0]); }
        _ => { eprintln!("Unknown command: {}. Available: backtest, batch", cmd); std::process::exit(1); }
    }
}

fn dispatch_drstone(cmd: &str, args: &[String]) {
    match cmd {
        "signal" => { if args.is_empty() { eprintln!("Usage: ghaith-engine drstone signal <case-dir>"); std::process::exit(1); } match DrStone::analyze_all(&args[0]) { Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()), None => { eprintln!("No data in {}", args[0]); std::process::exit(1); } } }
        "single" => {
            if args.len() < 2 {
                eprintln!("Usage: ghaith-engine drstone single <tf> <case-dir>");
                eprintln!("TFs: H4, H1, M30, M15, M5, M1");
                std::process::exit(1);
            }
            match DrStone::analyze_single(&args[1], &args[0]) {
                Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()),
                None => { eprintln!("No data for TF {} in {}", args[0], args[1]); std::process::exit(1); }
            }
        }
        "backtest" => { if args.is_empty() { eprintln!("Usage: ghaith-engine drstone backtest <case-dir>"); std::process::exit(1); } match DrStone::backtest_all(&args[0]) { Some(results) => println!("{}", serde_json::to_string_pretty(&results).unwrap()), None => { eprintln!("No data in {}", args[0]); std::process::exit(1); } } }
        "batch" => { if args.is_empty() { eprintln!("Usage: ghaith-engine drstone batch <data-dir>"); std::process::exit(1); } run_drstone_batch(&args[0]); }
        _ => { eprintln!("Unknown command: {}. Available: signal, single, backtest, batch", cmd); std::process::exit(1); }
    }
}

fn dispatch_h4_weekly(cmd: &str, args: &[String]) {
    match cmd {
        "backtest" => { if args.is_empty() { eprintln!("Usage: ghaith-engine h4-weekly backtest <case-dir>"); std::process::exit(1); } match H4Weekly::analyze(&args[0]) { Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()), None => { eprintln!("No data in {}", args[0]); std::process::exit(1); } } }
        "batch" => { if args.is_empty() { eprintln!("Usage: ghaith-engine h4-weekly batch <data-dir>"); std::process::exit(1); } run_h4_weekly_batch(&args[0]); }
        _ => { eprintln!("Unknown command: {}. Available: backtest, batch", cmd); std::process::exit(1); }
    }
}

fn dispatch_m5(cmd: &str, args: &[String]) {
    match cmd {
        "backtest" => { if args.is_empty() { eprintln!("Usage: ghaith-engine m5-box backtest <case-dir>"); std::process::exit(1); } match M5Box::analyze(&args[0]) { Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()), None => { eprintln!("No data in {}", args[0]); std::process::exit(1); } } }
        "batch" => { if args.is_empty() { eprintln!("Usage: ghaith-engine m5-box batch <data-dir>"); std::process::exit(1); } run_m5_batch(&args[0]); }
        _ => { eprintln!("Unknown command: {}. Available: backtest, batch", cmd); std::process::exit(1); }
    }
}

fn dispatch_m15(cmd: &str, args: &[String]) {
    match cmd {
        "backtest" => { if args.is_empty() { eprintln!("Usage: ghaith-engine m15-box backtest <case-dir>"); std::process::exit(1); } match M15Box::analyze(&args[0]) { Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()), None => { eprintln!("No data in {}", args[0]); std::process::exit(1); } } }
        "batch" => { if args.is_empty() { eprintln!("Usage: ghaith-engine m15-box batch <data-dir>"); std::process::exit(1); } run_m15_batch(&args[0]); }
        _ => { eprintln!("Unknown command: {}. Available: backtest, batch", cmd); std::process::exit(1); }
    }
}

fn run_batch<E: Engine>(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) { Ok(e) => e, Err(e) => { eprintln!("Cannot read directory: {}", e); std::process::exit(1); } };
    let mut tw=0usize; let mut tl=0usize; let mut to=0usize; let mut tlev=0usize; let mut tp=0.0f64; let mut cnt=0usize;
    for entry in entries.flatten() { if !entry.file_name().to_string_lossy().starts_with("case-mtf-") { continue; } if let Some(s) = E::analyze(&entry.path().to_string_lossy()) { tlev += s.total_levels; tw += s.win; tl += s.loss; to += s.open; tp += s.net_pips; cnt += 1; } if cnt % 1000 == 0 && cnt > 0 { eprintln!("  {}/...", cnt); } }
    let resolved = tw + tl; let wr = if resolved > 0 { tw as f64 / resolved as f64 * 100.0 } else { 0.0 };
    println!("{}", serde_json::to_string_pretty(&BacktestSummary { total_levels: tlev, filled: resolved, win: tw, loss: tl, open: to, win_rate: wr, net_pips: tp, avg_pips: if resolved > 0 { tp / resolved as f64 } else { 0.0 } }).unwrap());
}

fn run_drstone_batch(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) { Ok(e) => e, Err(e) => { eprintln!("Cannot read directory: {}", e); std::process::exit(1); } };
    let mut results: std::collections::HashMap<String, BacktestSummary> = std::collections::HashMap::new();
    let mut cnt = 0usize;
    for entry in entries.flatten() { if !entry.file_name().to_string_lossy().starts_with("case-mtf-") { continue; } if let Some(case_results) = DrStone::backtest_all(&entry.path().to_string_lossy()) { for (tf, summary) in case_results { let e = results.entry(tf).or_insert_with(|| BacktestSummary { total_levels: 0, filled: 0, win: 0, loss: 0, open: 0, win_rate: 0.0, net_pips: 0.0, avg_pips: 0.0 }); e.total_levels += summary.total_levels; e.filled += summary.filled; e.win += summary.win; e.loss += summary.loss; e.open += summary.open; e.net_pips += summary.net_pips; } cnt += 1; } if cnt % 1000 == 0 && cnt > 0 { eprintln!("  {}/...", cnt); } }
    for (_, s) in &mut results { let r = s.win + s.loss; s.win_rate = if r > 0 { s.win as f64 / r as f64 * 100.0 } else { 0.0 }; s.avg_pips = if r > 0 { s.net_pips / r as f64 } else { 0.0 }; }
    println!("{}", serde_json::to_string_pretty(&results).unwrap());
}

fn run_h4_weekly_batch(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) { Ok(e) => e, Err(e) => { eprintln!("Cannot read directory: {}", e); std::process::exit(1); } };
    let mut tw=0usize; let mut tl=0usize; let mut to=0usize; let mut tp=0.0f64; let mut cnt=0usize;
    for entry in entries.flatten() { if !entry.file_name().to_string_lossy().starts_with("case-mtf-") { continue; } if let Some(output) = H4Weekly::analyze(&entry.path().to_string_lossy()) { for s in &output.signals { match s.outcome.as_str() { "WinFull" | "WinPartial" => { tw += 1; tp += s.net_pips; } "Loss" => { tl += 1; tp += s.net_pips; } "NoFill" | "NoSwing" => {} _ => { to += 1; } } } cnt += 1; } if cnt % 1000 == 0 && cnt > 0 { eprintln!("  {}/...", cnt); } }
    let resolved = tw + tl; let wr = if resolved > 0 { tw as f64 / resolved as f64 * 100.0 } else { 0.0 };
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "win": tw, "loss": tl, "open": to, "filled": resolved, "wr": format!("{:.2}%", wr), "net_pips": tp as i64, "avg_pips": if resolved > 0 { tp / resolved as f64 } else { 0.0 } }).to_string().replace("\"", "\"")).unwrap());
}

fn run_m5_batch(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) { Ok(e) => e, Err(e) => { eprintln!("Cannot read directory: {}", e); std::process::exit(1); } };
    let mut tw=0usize; let mut tl=0usize; let mut to=0usize; let mut tp=0.0f64; let mut cnt=0usize;
    for entry in entries.flatten() { if !entry.file_name().to_string_lossy().starts_with("case-mtf-") { continue; } if let Some(output) = M5Box::analyze(&entry.path().to_string_lossy()) { for t in &output.trades { match t.outcome.as_str() { "Win" => { tw += 1; tp += t.pips; } "Loss" => { tl += 1; tp += t.pips; } _ => { to += 1; } } } cnt += 1; } if cnt % 1000 == 0 && cnt > 0 { eprintln!("  {}/...", cnt); } }
    let resolved = tw + tl; let wr = if resolved > 0 { tw as f64 / resolved as f64 * 100.0 } else { 0.0 };
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "win": tw, "loss": tl, "open": to, "filled": resolved, "wr": format!("{:.2}%", wr), "net_pips": tp as i64, "avg_pips": if resolved > 0 { tp / resolved as f64 } else { 0.0 } }).to_string().replace("\"", "\"")).unwrap());
}

fn dispatch_m1(cmd: &str, args: &[String]) {
    match cmd {
        "backtest" => {
            if args.is_empty() {
                eprintln!("Usage: ghaith-engine m1-box backtest <case-dir>");
                std::process::exit(1);
            }
            match M1Box::analyze(&args[0]) {
                Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()),
                None => {
                    eprintln!("No data in {}", args[0]);
                    std::process::exit(1);
                }
            }
        }
        "batch" => {
            if args.is_empty() {
                eprintln!("Usage: ghaith-engine m1-box batch <data-dir>");
                std::process::exit(1);
            }
            run_m1_batch(&args[0]);
        }
        _ => {
            eprintln!("Unknown command: {}. Available: backtest, batch", cmd);
            std::process::exit(1);
        }
    }
}

fn run_m1_batch(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Cannot read directory: {}", e);
            std::process::exit(1);
        }
    };
    let mut tw = 0usize;
    let mut tl = 0usize;
    let mut to = 0usize;
    let mut tp = 0.0f64;
    let mut cnt = 0usize;
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with("case-mtf-") {
            continue;
        }
        if let Some(output) = M1Box::analyze(&entry.path().to_string_lossy()) {
            for t in &output.trades {
                match t.outcome.as_str() {
                    "Win" => {
                        tw += 1;
                        tp += t.pips;
                    }
                    "Loss" => {
                        tl += 1;
                        tp += t.pips;
                    }
                    _ => {
                        to += 1;
                    }
                }
            }
            cnt += 1;
        }
        if cnt % 1000 == 0 && cnt > 0 {
            eprintln!("  {}/...", cnt);
        }
    }
    let resolved = tw + tl;
    let wr = if resolved > 0 {
        tw as f64 / resolved as f64 * 100.0
    } else {
        0.0
    };
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "win": tw, "loss": tl, "open": to, "filled": resolved, "wr": format!("{:.2}%", wr), "net_pips": tp as i64, "avg_pips": if resolved > 0 { tp / resolved as f64 } else { 0.0 } }).to_string().replace("\"", "\"")).unwrap());
}

fn run_m15_batch(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) { Ok(e) => e, Err(e) => { eprintln!("Cannot read directory: {}", e); std::process::exit(1); } };
    let mut tw=0usize; let mut tl=0usize; let mut to=0usize; let mut tp=0.0f64; let mut cnt=0usize;
    for entry in entries.flatten() { if !entry.file_name().to_string_lossy().starts_with("case-mtf-") { continue; } if let Some(output) = M15Box::analyze(&entry.path().to_string_lossy()) { for t in &output.trades { match t.outcome.as_str() { "Win" => { tw += 1; tp += t.pips; } "Loss" => { tl += 1; tp += t.pips; } _ => { to += 1; } } } cnt += 1; } if cnt % 1000 == 0 && cnt > 0 { eprintln!("  {}/...", cnt); } }
    let resolved = tw + tl; let wr = if resolved > 0 { tw as f64 / resolved as f64 * 100.0 } else { 0.0 };
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "win": tw, "loss": tl, "open": to, "filled": resolved, "wr": format!("{:.2}%", wr), "net_pips": tp as i64, "avg_pips": if resolved > 0 { tp / resolved as f64 } else { 0.0 } }).to_string().replace("\"", "\"")).unwrap());
}

fn dispatch_setup1(cmd: &str, args: &[String]) {
    match cmd {
        "signal" => {
            if args.is_empty() {
                eprintln!("Usage: ghaith-engine setup1 signal <case-dir>");
                std::process::exit(1);
            }
            match Setup1Engine::analyze(&args[0]) {
                Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()),
                None => {
                    eprintln!("No data in {}", args[0]);
                    std::process::exit(1);
                }
            }
        }
        "batch" => {
            if args.is_empty() {
                eprintln!("Usage: ghaith-engine setup1 batch <data-dir>");
                std::process::exit(1);
            }
            run_setup1_batch(&args[0]);
        }
        _ => {
            eprintln!("Unknown command: {}. Available: signal, batch", cmd);
            std::process::exit(1);
        }
    }
}

fn run_setup1_batch(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Cannot read directory: {}", e);
            std::process::exit(1);
        }
    };
    let mut trade_count = 0usize;
    let mut wait_count = 0usize;
    let mut total_plans = 0usize;
    let mut e1_count = 0usize;
    let mut e2_count = 0usize;
    let mut cnt = 0usize;
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with("case-mtf-") {
            continue;
        }
        if let Some(output) = Setup1Engine::analyze(&entry.path().to_string_lossy()) {
            if output.final_decision == "TRADE" {
                trade_count += 1;
                total_plans += output.entry_plans.len();
                for p in &output.entry_plans {
                    if p.entry_id == "e1" { e1_count += 1; }
                    else { e2_count += 1; }
                }
            } else {
                wait_count += 1;
            }
            cnt += 1;
        }
        if cnt % 1000 == 0 && cnt > 0 {
            eprintln!("  {}/...", cnt);
        }
    }
    let trade_rate = if cnt > 0 { trade_count as f64 / cnt as f64 * 100.0 } else { 0.0 };
    let avg_plans = if trade_count > 0 { total_plans as f64 / trade_count as f64 } else { 0.0 };
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "total_cases": cnt,
            "trade": trade_count,
            "wait": wait_count,
            "trade_rate": format!("{:.2}%", trade_rate),
            "total_entry_plans": total_plans,
            "e1_plans": e1_count,
            "e2_plans": e2_count,
            "avg_plans_per_trade": format!("{:.2}", avg_plans),
        }))
        .unwrap()
    );
}

fn dispatch_nakama(tf: &str, cmd: &str, args: &[String]) {
    match cmd {
        "backtest" | "signal" => {
            if args.is_empty() {
                eprintln!("Usage: ghaith-engine nakama {} {} <case-dir>", tf, cmd);
                std::process::exit(1);
            }
            match NakamaEngine::analyze(&args[0], tf) {
                Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()),
                None => {
                    eprintln!("No data in {}", args[0]);
                    std::process::exit(1);
                }
            }
        }
        "batch" => {
            if args.is_empty() {
                eprintln!("Usage: ghaith-engine nakama {} batch <data-dir>", tf);
                std::process::exit(1);
            }
            run_nakama_batch(&args[0], tf);
        }
        _ => {
            eprintln!("Unknown command: {}. Available: backtest/signal, batch", cmd);
            std::process::exit(1);
        }
    }
}

fn run_nakama_batch(data_dir: &str, tf: &str) {
    let entries = match fs::read_dir(data_dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Cannot read directory: {}", e);
            std::process::exit(1);
        }
    };
    let mut tw = 0usize;
    let mut tl = 0usize;
    let mut to = 0usize;
    let mut tlev = 0usize;
    let mut tp = 0.0f64;
    let mut cnt = 0usize;
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with("case-mtf-") {
            continue;
        }
        let case_path = entry.path().to_string_lossy().to_string();
        if let Some(output) = NakamaEngine::analyze(&case_path, tf) {
            match tf {
                "h4" => {
                    if let Some(signals) = output["signals"].as_array() {
                        for s in signals {
                            match s["outcome"].as_str().unwrap_or("") {
                                "WinFull" | "WinPartial" => {
                                    tw += 1;
                                    tp += s["net_pips"].as_f64().unwrap_or(0.0);
                                }
                                "Loss" => {
                                    tl += 1;
                                    tp += s["net_pips"].as_f64().unwrap_or(0.0);
                                }
                                "NoFill" | "NoSwing" => {}
                                _ => {
                                    to += 1;
                                }
                            }
                        }
                    }
                }
                "h1" => {
                    if output["final_decision"].as_str() == Some("TRADE") {
                        tw += 1;
                        if let Some(plans) = output["entry_plans"].as_array() {
                            tlev += plans.len();
                        }
                    } else {
                        tl += 1;
                    }
                }
                "m15" | "m5" | "m1" => {
                    if let Some(trades) = output["trades"].as_array() {
                        for t in trades {
                            match t["outcome"].as_str().unwrap_or("") {
                                "Win" => {
                                    tw += 1;
                                    tp += t["pips"].as_f64().unwrap_or(0.0);
                                }
                                "Loss" => {
                                    tl += 1;
                                    tp += t["pips"].as_f64().unwrap_or(0.0);
                                }
                                _ => {
                                    to += 1;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
            cnt += 1;
        }
        if cnt % 1000 == 0 && cnt > 0 {
            eprintln!("  {}/...", cnt);
        }
    }
    match tf {
        "h1" => {
            let trade_rate = if cnt > 0 {
                tw as f64 / cnt as f64 * 100.0
            } else {
                0.0
            };
            let avg_plans = if tw > 0 {
                tlev as f64 / tw as f64
            } else {
                0.0
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "total_cases": cnt,
                    "trade": tw,
                    "wait": tl,
                    "trade_rate": format!("{:.2}%", trade_rate),
                    "total_entry_plans": tlev,
                    "avg_plans_per_trade": format!("{:.2}", avg_plans),
                }))
                .unwrap()
            );
        }
        _ => {
            let resolved = tw + tl;
            let wr = if resolved > 0 {
                tw as f64 / resolved as f64 * 100.0
            } else {
                0.0
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "win": tw,
                    "loss": tl,
                    "open": to,
                    "filled": resolved,
                    "wr": format!("{:.2}%", wr),
                    "net_pips": tp as i64,
                    "avg_pips": if resolved > 0 { tp / resolved as f64 } else { 0.0 },
                }))
                .unwrap()
            );
        }
    }
}

fn dispatch_oneforall(cmd: &str, args: &[String]) {
    match cmd {
        "signal" => {
            if args.is_empty() {
                eprintln!("Usage: ghaith-engine oneforall signal <case-dir>");
                std::process::exit(1);
            }
            match OneForAll::analyze_all(&args[0]) {
                Some(output) => println!("{}", serde_json::to_string_pretty(&output).unwrap()),
                None => {
                    eprintln!("No data in {}", args[0]);
                    std::process::exit(1);
                }
            }
        }
        "batch" => {
            if args.is_empty() {
                eprintln!("Usage: ghaith-engine oneforall batch <data-dir>");
                std::process::exit(1);
            }
            run_oneforall_batch(&args[0]);
        }
        _ => {
            eprintln!("Unknown command: {}. Available: signal, batch", cmd);
            std::process::exit(1);
        }
    }
}

fn run_oneforall_batch(data_dir: &str) {
    let entries = match fs::read_dir(data_dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Cannot read directory: {}", e);
            std::process::exit(1);
        }
    };
    let mut drstone_total = 0usize;
    let mut nakama_total = 0usize;
    let mut cnt = 0usize;
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with("case-mtf-") {
            continue;
        }
        if let Some(output) = OneForAll::analyze_all(&entry.path().to_string_lossy()) {
            if let Some(ref ds) = output.drstone {
                drstone_total += ds.total_signals;
            }
            nakama_total += output.total_signals.saturating_sub(
                output.drstone.as_ref().map(|d| d.total_signals).unwrap_or(0),
            );
            cnt += 1;
        }
        if cnt % 1000 == 0 && cnt > 0 {
            eprintln!("  {}/...", cnt);
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "total_cases": cnt,
            "drstone_signals": drstone_total,
            "nakama_signals": nakama_total,
            "combined_signals": drstone_total + nakama_total,
        }))
        .unwrap()
    );
}
