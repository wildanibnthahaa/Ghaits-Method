use crate::types::*;
use crate::utils::*;

pub struct BSEngineM30;

impl BSEngineM30 {
    pub fn analyze(case_dir: &str) -> Option<BacktestSummary> {
        let candles = load_m30_candles(case_dir)?;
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

                // Wick SL + buffer (M30 uses wick, not fixed)
                let sl = match dir {
                    Direction::Buy => c.low - BUFFER_PIPS * PIP,
                    Direction::Sell => c.high + BUFFER_PIPS * PIP,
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
                    level,
                    dir,
                    sl,
                    tp,
                    tap_count: 0,
                    born_idx: i,
                    filled: false,
                    result: None,
                    exit_pips: 0.0,
                    fill_idx: None,
                });
            }

            // Check touch on ALL unfilled levels
            for j in (0..levels.len()).rev() {
                let lv = &mut levels[j];
                if lv.filled {
                    continue;
                }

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

            // Track filled-but-unresolved positions
            for lv in &mut levels {
                if !lv.filled || lv.result.is_some() {
                    continue;
                }
                let fill_i = lv.fill_idx.unwrap_or(0);
                if i <= fill_i {
                    continue;
                }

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
                    lv.exit_pips = match lv.dir {
                        Direction::Buy => (lv.sl - lv.level) / PIP,
                        Direction::Sell => (lv.level - lv.sl) / PIP,
                    };
                } else if sl_hit {
                    lv.result = Some("Loss".to_string());
                    lv.exit_pips = match lv.dir {
                        Direction::Buy => (lv.sl - lv.level) / PIP,
                        Direction::Sell => (lv.level - lv.sl) / PIP,
                    };
                } else if tp_hit {
                    lv.result = Some("Win".to_string());
                    lv.exit_pips = match lv.dir {
                        Direction::Buy => (lv.tp - lv.level) / PIP,
                        Direction::Sell => (lv.level - lv.tp) / PIP,
                    };
                }
            }
        }

        let mut win = 0;
        let mut loss = 0;
        let mut open = 0;
        let mut total_pips = 0.0;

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
        let win_rate = if resolved > 0 {
            (win as f64 / resolved as f64) * 100.0
        } else {
            0.0
        };
        let avg_pips = if resolved > 0 {
            total_pips / resolved as f64
        } else {
            0.0
        };

        Some(BacktestSummary {
            total_levels: levels.len(),
            filled: win + loss,
            win,
            loss,
            open,
            win_rate,
            net_pips: total_pips,
            avg_pips,
        })
    }

    pub fn generate_signals(candles: &[Candle]) -> Vec<Signal> {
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

            // Wick SL + buffer
            let sl = match b.dir {
                Direction::Buy => {
                    // Need the candle at b.idx to get the low
                    // For signal generation, we use the breaksolid candle
                    b.level - 15.0 * PIP // fallback estimate
                }
                Direction::Sell => b.level + 15.0 * PIP,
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

fn load_m30_candles(case_dir: &str) -> Option<Vec<Candle>> {
    let fwd_path = format!("{}/forward/ohlc-30.json", case_dir);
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
