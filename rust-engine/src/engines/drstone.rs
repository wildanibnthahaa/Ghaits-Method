use crate::types::*;
use crate::utils::*;
use std::collections::HashMap;

pub struct DrStone;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DrStoneOutput {
    pub engines: HashMap<String, EngineResult>,
    pub total_signals: usize,
    pub generated_at: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EngineResult {
    pub tf: String,
    pub signal_count: usize,
    pub signals: Vec<Signal>,
}

impl DrStone {
    pub fn analyze_all(case_dir: &str) -> Option<DrStoneOutput> {
        let mut engines = HashMap::new();
        let mut total_signals = 0;

        if let Some(result) = Self::analyze_h4(case_dir) {
            total_signals += result.signal_count;
            engines.insert("H4".to_string(), result);
        }
        if let Some(result) = Self::analyze_h1(case_dir) {
            total_signals += result.signal_count;
            engines.insert("H1".to_string(), result);
        }
        if let Some(result) = Self::analyze_m30(case_dir) {
            total_signals += result.signal_count;
            engines.insert("M30".to_string(), result);
        }
        if let Some(result) = Self::analyze_m15(case_dir) {
            total_signals += result.signal_count;
            engines.insert("M15".to_string(), result);
        }
        if let Some(result) = Self::analyze_m5(case_dir) {
            total_signals += result.signal_count;
            engines.insert("M5".to_string(), result);
        }
        if let Some(result) = Self::analyze_m1(case_dir) {
            total_signals += result.signal_count;
            engines.insert("M1".to_string(), result);
        }

        Some(DrStoneOutput {
            engines,
            total_signals,
            generated_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    pub fn analyze_h4(case_dir: &str) -> Option<EngineResult> {
        let candles = load_candles(case_dir, "240")?;
        let signals = generate_signals(&candles, Some(100.0));
        Some(EngineResult {
            tf: "H4".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn analyze_h1(case_dir: &str) -> Option<EngineResult> {
        let candles = load_candles(case_dir, "60")?;
        let signals = generate_signals(&candles, None);
        Some(EngineResult {
            tf: "H1".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn analyze_m30(case_dir: &str) -> Option<EngineResult> {
        let candles = load_candles(case_dir, "30")?;
        let signals = generate_signals(&candles, None);
        Some(EngineResult {
            tf: "M30".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn analyze_m15(case_dir: &str) -> Option<EngineResult> {
        let candles = load_candles(case_dir, "15")?;
        let signals = generate_signals(&candles, None);
        Some(EngineResult {
            tf: "M15".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn analyze_m5(case_dir: &str) -> Option<EngineResult> {
        let candles = load_candles(case_dir, "5")?;
        let signals = generate_signals(&candles, None);
        Some(EngineResult {
            tf: "M5".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn analyze_m1(case_dir: &str) -> Option<EngineResult> {
        let candles = load_candles(case_dir, "1")?;
        let signals = generate_signals(&candles, None);
        Some(EngineResult {
            tf: "M1".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    /// Run only one TF (Task 017: single_tf mode).
    pub fn analyze_single(case_dir: &str, tf: &str) -> Option<DrStoneOutput> {
        let mut engines = HashMap::new();
        let result = match tf {
            "H4" => Self::analyze_h4(case_dir),
            "H1" => Self::analyze_h1(case_dir),
            "M30" => Self::analyze_m30(case_dir),
            "M15" => Self::analyze_m15(case_dir),
            "M5" => Self::analyze_m5(case_dir),
            "M1" => Self::analyze_m1(case_dir),
            _ => return None,
        };
        if let Some(r) = result {
            let signal_count = r.signal_count;
            engines.insert(tf.to_string(), r);
            Some(DrStoneOutput {
                engines,
                total_signals: signal_count,
                generated_at: chrono::Utc::now().to_rfc3339(),
            })
        } else {
            None
        }
    }

    pub fn backtest_all(case_dir: &str) -> Option<HashMap<String, BacktestSummary>> {
        let mut results = HashMap::new();

        if let Some(s) = backtest_engine(case_dir, "240", Some(100.0)) {
            results.insert("H4".to_string(), s);
        }
        if let Some(s) = backtest_engine(case_dir, "60", None) {
            results.insert("H1".to_string(), s);
        }
        if let Some(s) = backtest_engine(case_dir, "30", None) {
            results.insert("M30".to_string(), s);
        }
        if let Some(s) = backtest_engine(case_dir, "15", None) {
            results.insert("M15".to_string(), s);
        }
        if let Some(s) = backtest_engine(case_dir, "5", None) {
            results.insert("M5".to_string(), s);
        }
        if let Some(s) = backtest_engine(case_dir, "1", None) {
            results.insert("M1".to_string(), s);
        }

        Some(results)
    }
}

fn load_candles(case_dir: &str, tf_code: &str) -> Option<Vec<Candle>> {
    let fwd_path = format!("{}/forward/ohlc-{}.json", case_dir, tf_code);
    let data = std::fs::read_to_string(&fwd_path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&data).ok()?;
    let candles = json["candles"].as_array()?;
    let mut result: Vec<Candle> = candles
        .iter()
        .filter_map(|c| {
            let time = c["time"].as_str()?;
            let ms = chrono::DateTime::parse_from_rfc3339(time)
                .ok()?
                .timestamp_millis();
            Some(Candle {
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
    Some(result)
}

pub fn generate_signals(candles: &[Candle], fixed_sl: Option<f64>) -> Vec<Signal> {
    if candles.len() < 5 {
        return vec![];
    }
    let swings = detect_swings(candles, SWING_PERIOD);
    let breaks = detect_breaksolid(candles);
    let mut signals = Vec::new();

    for b in &breaks {
        let tp = match b.dir {
            Direction::Buy => match find_swing_above(&swings, b.level, b.idx) {
                Some(s) => s.price,
                None => continue,
            },
            Direction::Sell => match find_swing_below(&swings, b.level, b.idx) {
                Some(s) => s.price,
                None => continue,
            },
        };

        let sl = match fixed_sl {
            Some(pips) => match b.dir {
                Direction::Buy => b.level - pips * PIP,
                Direction::Sell => b.level + pips * PIP,
            },
            None => match b.dir {
                Direction::Buy => candles[b.idx].low - BUFFER_PIPS * PIP,
                Direction::Sell => candles[b.idx].high + BUFFER_PIPS * PIP,
            },
        };

        let touches = count_touches(candles, b.level, b.ms);

        signals.push(Signal {
            dir: b.dir.clone(),
            entry: b.level,
            sl,
            tp,
            fresh: touches == 0,
            time: b.time.clone(),
        });
    }

    signals
}

fn backtest_engine(case_dir: &str, tf_code: &str, fixed_sl: Option<f64>) -> Option<BacktestSummary> {
    let candles = load_candles(case_dir, tf_code)?;
    if candles.len() < 5 {
        return None;
    }

    let swings = detect_swings(&candles, SWING_PERIOD);
    let mut levels: Vec<LevelState> = Vec::new();

    for i in 1..candles.len() {
        let c = &candles[i];
        let prev = &candles[i - 1];

        let is_buy = c.close > prev.high;
        let is_sell = c.close < prev.low;

        if is_buy || is_sell {
            let dir = if is_buy { Direction::Buy } else { Direction::Sell };
            let level = if is_buy { prev.high } else { prev.low };

            let sl = match fixed_sl {
                Some(pips) => match dir {
                    Direction::Buy => level - pips * PIP,
                    Direction::Sell => level + pips * PIP,
                },
                None => match dir {
                    Direction::Buy => c.low - BUFFER_PIPS * PIP,
                    Direction::Sell => c.high + BUFFER_PIPS * PIP,
                },
            };

            let tp = if is_buy {
                match find_swing_above(&swings, level, i) {
                    Some(s) => s.price,
                    None => continue,
                }
            } else {
                match find_swing_below(&swings, level, i) {
                    Some(s) => s.price,
                    None => continue,
                }
            };

            levels.push(LevelState {
                level, dir, sl, tp, tap_count: 0, born_idx: i,
                filled: false, result: None, exit_pips: 0.0, fill_idx: None,
            });
        }

        for j in (0..levels.len()).rev() {
            let lv = &mut levels[j];
            if lv.filled { continue; }

            let touched = match lv.dir {
                Direction::Buy => c.low <= lv.level && c.high >= lv.level,
                Direction::Sell => c.high >= lv.level && c.low <= lv.level,
            };

            if touched {
                lv.tap_count += 1;
                if lv.tap_count >= MAX_TOUCH {
                    let sl_hit = match lv.dir {
                        Direction::Buy => c.low <= lv.sl,
                        Direction::Sell => c.high >= lv.sl,
                    };
                    let tp_hit = match lv.dir {
                        Direction::Buy => c.high >= lv.tp,
                        Direction::Sell => c.low <= lv.tp,
                    };

                    if sl_hit && tp_hit {
                        lv.filled = true;
                        lv.result = Some("Loss".to_string());
                        lv.exit_pips = match lv.dir {
                            Direction::Buy => (lv.sl - lv.level) / PIP,
                            Direction::Sell => (lv.level - lv.sl) / PIP,
                        };
                    } else if sl_hit {
                        lv.filled = true;
                        lv.result = Some("Loss".to_string());
                        lv.exit_pips = match lv.dir {
                            Direction::Buy => (lv.sl - lv.level) / PIP,
                            Direction::Sell => (lv.level - lv.sl) / PIP,
                        };
                    } else if tp_hit {
                        lv.filled = true;
                        lv.result = Some("Win".to_string());
                        lv.exit_pips = match lv.dir {
                            Direction::Buy => (lv.tp - lv.level) / PIP,
                            Direction::Sell => (lv.level - lv.tp) / PIP,
                        };
                    } else {
                        lv.filled = true;
                        lv.fill_idx = Some(i);
                    }
                }
            }
        }

        for lv in &mut levels {
            if !lv.filled || lv.result.is_some() { continue; }
            let fill_i = lv.fill_idx.unwrap_or(0);
            if i <= fill_i { continue; }

            let sl_hit = match lv.dir {
                Direction::Buy => c.low <= lv.sl,
                Direction::Sell => c.high >= lv.sl,
            };
            let tp_hit = match lv.dir {
                Direction::Buy => c.high >= lv.tp,
                Direction::Sell => c.low <= lv.tp,
            };

            if sl_hit && tp_hit {
                lv.result = Some("Loss".to_string());
                lv.exit_pips = match lv.dir { Direction::Buy => (lv.sl - lv.level) / PIP, Direction::Sell => (lv.level - lv.sl) / PIP };
            } else if sl_hit {
                lv.result = Some("Loss".to_string());
                lv.exit_pips = match lv.dir { Direction::Buy => (lv.sl - lv.level) / PIP, Direction::Sell => (lv.level - lv.sl) / PIP };
            } else if tp_hit {
                lv.result = Some("Win".to_string());
                lv.exit_pips = match lv.dir { Direction::Buy => (lv.tp - lv.level) / PIP, Direction::Sell => (lv.level - lv.tp) / PIP };
            }
        }
    }

    let mut win = 0; let mut loss = 0; let mut open = 0; let mut total_pips = 0.0;
    for lv in &levels {
        if lv.filled {
            match lv.result.as_deref() {
                Some("Win") => { win += 1; total_pips += lv.exit_pips; }
                Some("Loss") => { loss += 1; total_pips += lv.exit_pips; }
                None => { open += 1; }
                _ => {}
            }
        }
    }

    let resolved = win + loss;
    let win_rate = if resolved > 0 { win as f64 / resolved as f64 * 100.0 } else { 0.0 };
    let avg_pips = if resolved > 0 { total_pips / resolved as f64 } else { 0.0 };

    Some(BacktestSummary {
        total_levels: levels.len(),
        filled: resolved,
        win, loss, open,
        win_rate, net_pips: total_pips, avg_pips,
    })
}

struct LevelState {
    level: f64,
    dir: Direction,
    sl: f64,
    tp: f64,
    tap_count: usize,
    born_idx: usize,
    filled: bool,
    result: Option<String>,
    exit_pips: f64,
    fill_idx: Option<usize>,
}
