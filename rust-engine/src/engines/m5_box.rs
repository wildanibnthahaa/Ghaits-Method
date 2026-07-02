use chrono::{Datelike, Timelike, TimeZone, Utc};
use crate::types::*;
use crate::utils::*;
use std::collections::HashMap;

const PIP: f64 = 0.10;
const FIB_ENTRY: f64 = 0.618;
const SL_DOLLAR: f64 = 3.0;
const TP1_PIPS: f64 = 30.0;
const TP_FINAL_PIPS: f64 = 50.0;
const SL_PLUS_PIPS: f64 = 3.0;
const CONFIRM_WINDOW: usize = 6;
const MAX_HOLD_MS: i64 = 24 * 60 * 60 * 1000;

pub struct M5Box;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct M5Output {
    pub case_id: String,
    pub total_signals: usize,
    pub filled: usize,
    pub no_fill: usize,
    pub trades: Vec<M5Trade>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct M5Trade {
    pub dir: String,
    pub hour_utc: String,
    pub wick_time: String,
    pub fill_time: String,
    pub zone_lo: f64,
    pub zone_hi: f64,
    pub entry: f64,
    pub sl: f64,
    pub tp1: f64,
    pub tp_final: f64,
    pub outcome: String,
    pub pips: f64,
    pub exit_label: String,
    pub leg: String,
}

impl M5Box {
    pub fn analyze(case_dir: &str) -> Option<M5Output> {
        let meta_path = format!("{}/case-meta.json", case_dir);
        let meta_data = std::fs::read_to_string(&meta_path).ok()?;
        let meta: serde_json::Value = serde_json::from_str(&meta_data).ok()?;
        let case_id = meta["case_id"].as_str().unwrap_or("").to_string();

        let all_candles = load_m5_candles(case_dir)?;
        if all_candles.is_empty() {
            return Some(M5Output { case_id, total_signals: 0, filled: 0, no_fill: 0, trades: vec![] });
        }

        let hours_map = group_by_hour(&all_candles);
        let mut sorted_hours: Vec<i64> = hours_map.keys().cloned().collect();
        sorted_hours.sort();

        let mut all_signals: Vec<SignalInfo> = Vec::new();
        let mut no_fill_count = 0;

        for hour_anchor in &sorted_hours {
            let hour_candles = match hours_map.get(hour_anchor) {
                Some(c) => c,
                None => continue,
            };
            if hour_candles.len() < 2 { continue; }

            let zone_idx = find_zone_candle(hour_candles);
            if zone_idx < 0 { continue; }
            let zlo = hour_candles[zone_idx as usize].low;
            let zhi = hour_candles[zone_idx as usize].high;
            let width = zhi - zlo;
            if width <= 0.0 { continue; }

            let signals = detect_signals(hour_candles, zone_idx as usize, zlo, zhi);

            for sig in &signals {
                let lv = compute_levels(sig, zlo, zhi, hour_candles[sig.wick_idx].high, hour_candles[sig.wick_idx].low);
                let fill_idx_local = find_fill_idx(hour_candles, sig, lv.entry);
                if fill_idx_local.is_none() {
                    no_fill_count += 1;
                    continue;
                }

                let fill_ms = hour_candles[fill_idx_local.unwrap()].ms;
                let global_fill_idx = find_global_idx(&all_candles, fill_ms);
                if global_fill_idx < 0 { continue; }

                all_signals.push(SignalInfo {
                    dir: sig.dir.clone(),
                    hour_utc: chrono::DateTime::from_timestamp_millis(*hour_anchor)
                        .map(|dt| dt.to_rfc3339()).unwrap_or_default(),
                    wick_time: hour_candles[sig.wick_idx].time.clone(),
                    fill_time: hour_candles[fill_idx_local.unwrap()].time.clone(),
                    zone_lo: round2(zlo),
                    zone_hi: round2(zhi),
                    entry: round2(lv.entry),
                    sl: round2(lv.sl),
                    tp1: round2(lv.tp1),
                    tp_final: round2(lv.tp_final),
                    fill_idx: global_fill_idx as usize,
                });
            }
        }

        let trades = simulate_signals(&all_signals, &all_candles);
        let filled = all_signals.len();

        Some(M5Output {
            case_id,
            total_signals: filled + no_fill_count,
            filled,
            no_fill: no_fill_count,
            trades,
        })
    }
}

struct SignalInfo {
    dir: String,
    hour_utc: String,
    wick_time: String,
    fill_time: String,
    zone_lo: f64,
    zone_hi: f64,
    entry: f64,
    sl: f64,
    tp1: f64,
    tp_final: f64,
    fill_idx: usize,
}

struct RawSignal {
    dir: String,
    wick_idx: usize,
}

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

fn is_weekend(ms: i64) -> bool {
    let dt = Utc.timestamp_millis_opt(ms).unwrap();
    let dow = dt.weekday();
    dow == chrono::Weekday::Sat || dow == chrono::Weekday::Sun
}

fn hour_anchor_ms(ms: i64) -> i64 {
    let dt = Utc.timestamp_millis_opt(ms).unwrap();
    Utc.with_ymd_and_hms(dt.year(), dt.month(), dt.day(), dt.hour(), 0, 0).unwrap().timestamp_millis()
}

fn group_by_hour(candles: &[Candle]) -> HashMap<i64, Vec<Candle>> {
    let mut hours: HashMap<i64, Vec<Candle>> = HashMap::new();
    for c in candles {
        if is_weekend(c.ms) { continue; }
        let anchor = hour_anchor_ms(c.ms);
        hours.entry(anchor).or_default().push(c.clone());
    }
    hours
}

fn find_zone_candle(hour_candles: &[Candle]) -> i64 {
    if hour_candles.is_empty() { return -1; }
    let first = &hour_candles[0];
    if first.high <= first.low { return -1; }
    0
}

fn is_spike(candle: &Candle, zlo: f64, zhi: f64) -> bool {
    candle.high > zhi && candle.low < zlo
}

fn detect_signals(hour_candles: &[Candle], zone_idx: usize, zlo: f64, zhi: f64) -> Vec<RawSignal> {
    let mut signals = Vec::new();
    let mut pending: Vec<(usize, String)> = Vec::new();

    for i in (zone_idx + 1)..hour_candles.len() {
        let k = &hour_candles[i];
        for p in (0..pending.len()).rev() {
            let age = i - pending[p].0;
            if age >= CONFIRM_WINDOW {
                let ok = (pending[p].1 == "buy" && k.close > zhi) || (pending[p].1 == "sell" && k.close < zlo);
                if ok { signals.push(RawSignal { dir: pending[p].1.clone(), wick_idx: pending[p].0 }); }
                pending.remove(p);
            }
        }
        if is_spike(k, zlo, zhi) { continue; }
        let wicks_up = k.high > zhi;
        let wicks_down = k.low < zlo;
        if wicks_up { pending.push((i, "buy".to_string())); }
        else if wicks_down { pending.push((i, "sell".to_string())); }
    }
    signals
}

struct Levels { entry: f64, sl: f64, tp1: f64, tp_final: f64 }

fn compute_levels(sig: &RawSignal, zlo: f64, zhi: f64, wick_high: f64, wick_low: f64) -> Levels {
    if sig.dir == "buy" {
        let breakout_extreme = wick_high;
        let entry = breakout_extreme + FIB_ENTRY * (zhi - breakout_extreme);
        Levels { entry, sl: entry - SL_DOLLAR, tp1: entry + TP1_PIPS * PIP, tp_final: entry + TP_FINAL_PIPS * PIP }
    } else {
        let breakout_extreme = wick_low;
        let entry = breakout_extreme + FIB_ENTRY * (zlo - breakout_extreme);
        Levels { entry, sl: entry + SL_DOLLAR, tp1: entry - TP1_PIPS * PIP, tp_final: entry - TP_FINAL_PIPS * PIP }
    }
}

fn find_fill_idx(hour_candles: &[Candle], sig: &RawSignal, entry: f64) -> Option<usize> {
    for i in (sig.wick_idx + 1)..hour_candles.len() {
        let k = &hour_candles[i];
        if k.low <= entry && entry <= k.high { return Some(i); }
    }
    None
}

fn find_global_idx(all_candles: &[Candle], ms: i64) -> i64 {
    let mut lo = 0i64;
    let mut hi = all_candles.len() as i64 - 1;
    while lo <= hi {
        let mid = (lo + hi) / 2;
        if all_candles[mid as usize].ms < ms { lo = mid + 1; }
        else if all_candles[mid as usize].ms > ms { hi = mid - 1; }
        else { return mid; }
    }
    -1
}

fn simulate_signals(signals: &[SignalInfo], all_candles: &[Candle]) -> Vec<M5Trade> {
    let mut results = Vec::new();
    for sig in signals {
        let fill_ms = all_candles[sig.fill_idx].ms;
        let max_exit_ms = fill_ms + MAX_HOLD_MS;
        let is_buy = sig.dir == "buy";
        let sl_plus = if is_buy { sig.entry + SL_PLUS_PIPS * PIP } else { sig.entry - SL_PLUS_PIPS * PIP };
        let mut tp1_hit = false;
        let mut exited = false;

        for i in (sig.fill_idx + 1)..all_candles.len() {
            let k = &all_candles[i];

            if !tp1_hit {
                let sl_hit = if is_buy { k.low <= sig.sl } else { k.high >= sig.sl };
                let tp1_hit_now = if is_buy { k.high >= sig.tp1 } else { k.low <= sig.tp1 };

                if sl_hit {
                    let pips = if is_buy { (sig.sl - sig.entry) / PIP } else { (sig.entry - sig.sl) / PIP };
                    results.push(M5Trade { dir: sig.dir.clone(), hour_utc: sig.hour_utc.clone(), wick_time: sig.wick_time.clone(), fill_time: sig.fill_time.clone(), zone_lo: sig.zone_lo, zone_hi: sig.zone_hi, entry: sig.entry, sl: sig.sl, tp1: sig.tp1, tp_final: sig.tp_final, outcome: "Loss".to_string(), pips: round2(pips), exit_label: "LOSS".to_string(), leg: "A+B".to_string() });
                    exited = true; break;
                }
                if tp1_hit_now {
                    tp1_hit = true;
                    let pips_a = if is_buy { (sig.tp1 - sig.entry) / PIP } else { (sig.entry - sig.tp1) / PIP };
                    results.push(M5Trade { dir: sig.dir.clone(), hour_utc: sig.hour_utc.clone(), wick_time: sig.wick_time.clone(), fill_time: sig.fill_time.clone(), zone_lo: sig.zone_lo, zone_hi: sig.zone_hi, entry: sig.entry, sl: sig.sl, tp1: sig.tp1, tp_final: sig.tp_final, outcome: "Win".to_string(), pips: round2(pips_a), exit_label: "TP1".to_string(), leg: "A".to_string() });
                    let tp_final_hit = if is_buy { k.high >= sig.tp_final } else { k.low <= sig.tp_final };
                    if tp_final_hit {
                        let pips_b = if is_buy { (sig.tp_final - sig.entry) / PIP } else { (sig.entry - sig.tp_final) / PIP };
                        results.push(M5Trade { dir: sig.dir.clone(), hour_utc: sig.hour_utc.clone(), wick_time: sig.wick_time.clone(), fill_time: sig.fill_time.clone(), zone_lo: sig.zone_lo, zone_hi: sig.zone_hi, entry: sig.entry, sl: sig.sl, tp1: sig.tp1, tp_final: sig.tp_final, outcome: "Win".to_string(), pips: round2(pips_b), exit_label: "TP_FINAL".to_string(), leg: "B".to_string() });
                        exited = true; break;
                    }
                    let be_hit = if is_buy { k.low <= sl_plus } else { k.high >= sl_plus };
                    if be_hit {
                        let pips_b = if is_buy { (sl_plus - sig.entry) / PIP } else { (sig.entry - sl_plus) / PIP };
                        results.push(M5Trade { dir: sig.dir.clone(), hour_utc: sig.hour_utc.clone(), wick_time: sig.wick_time.clone(), fill_time: sig.fill_time.clone(), zone_lo: sig.zone_lo, zone_hi: sig.zone_hi, entry: sig.entry, sl: sig.sl, tp1: sig.tp1, tp_final: sig.tp_final, outcome: "Win".to_string(), pips: round2(pips_b), exit_label: "BE_PLUS".to_string(), leg: "B".to_string() });
                        exited = true; break;
                    }
                    continue;
                }
            } else {
                let tp_final_hit = if is_buy { k.high >= sig.tp_final } else { k.low <= sig.tp_final };
                if tp_final_hit {
                    let pips_b = if is_buy { (sig.tp_final - sig.entry) / PIP } else { (sig.entry - sig.tp_final) / PIP };
                    results.push(M5Trade { dir: sig.dir.clone(), hour_utc: sig.hour_utc.clone(), wick_time: sig.wick_time.clone(), fill_time: sig.fill_time.clone(), zone_lo: sig.zone_lo, zone_hi: sig.zone_hi, entry: sig.entry, sl: sig.sl, tp1: sig.tp1, tp_final: sig.tp_final, outcome: "Win".to_string(), pips: round2(pips_b), exit_label: "TP_FINAL".to_string(), leg: "B".to_string() });
                    exited = true; break;
                }
                let be_hit = if is_buy { k.low <= sl_plus } else { k.high >= sl_plus };
                if be_hit {
                    let pips_b = if is_buy { (sl_plus - sig.entry) / PIP } else { (sig.entry - sl_plus) / PIP };
                    results.push(M5Trade { dir: sig.dir.clone(), hour_utc: sig.hour_utc.clone(), wick_time: sig.wick_time.clone(), fill_time: sig.fill_time.clone(), zone_lo: sig.zone_lo, zone_hi: sig.zone_hi, entry: sig.entry, sl: sig.sl, tp1: sig.tp1, tp_final: sig.tp_final, outcome: "Win".to_string(), pips: round2(pips_b), exit_label: "BE_PLUS".to_string(), leg: "B".to_string() });
                    exited = true; break;
                }
            }

            if k.ms >= max_exit_ms {
                let last_close = k.close;
                let pips = if is_buy { (last_close - sig.entry) / PIP } else { (sig.entry - last_close) / PIP };
                let leg = if tp1_hit { "B" } else { "A+B" };
                results.push(M5Trade { dir: sig.dir.clone(), hour_utc: sig.hour_utc.clone(), wick_time: sig.wick_time.clone(), fill_time: sig.fill_time.clone(), zone_lo: sig.zone_lo, zone_hi: sig.zone_hi, entry: sig.entry, sl: sig.sl, tp1: sig.tp1, tp_final: sig.tp_final, outcome: "Open".to_string(), pips: round2(pips), exit_label: "EXPIRED_MAX_HOLD".to_string(), leg: leg.to_string() });
                exited = true; break;
            }
        }
        if !exited {
            let last_close = all_candles[all_candles.len() - 1].close;
            let pips = if is_buy { (last_close - sig.entry) / PIP } else { (sig.entry - last_close) / PIP };
            let leg = if tp1_hit { "B" } else { "A+B" };
            results.push(M5Trade { dir: sig.dir.clone(), hour_utc: sig.hour_utc.clone(), wick_time: sig.wick_time.clone(), fill_time: sig.fill_time.clone(), zone_lo: sig.zone_lo, zone_hi: sig.zone_hi, entry: sig.entry, sl: sig.sl, tp1: sig.tp1, tp_final: sig.tp_final, outcome: "Open".to_string(), pips: round2(pips), exit_label: "EXPIRED_DATA_END".to_string(), leg: leg.to_string() });
        }
    }
    results
}

fn load_m5_candles(case_dir: &str) -> Option<Vec<Candle>> {
    let fwd_path = format!("{}/forward/ohlc-5.json", case_dir);
    let data = std::fs::read_to_string(&fwd_path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&data).ok()?;
    let candles = json["candles"].as_array()?;
    let mut result: Vec<Candle> = candles.iter().filter_map(|c| {
        let time = c["time"].as_str()?;
        let ms = chrono::DateTime::parse_from_rfc3339(time).ok()?.timestamp_millis();
        Some(Candle { time: time.to_string(), ms, open: c["open"].as_f64()?, high: c["high"].as_f64()?, low: c["low"].as_f64()?, close: c["close"].as_f64()? })
    }).collect();
    result.sort_by_key(|c| c.ms);
    Some(result)
}
