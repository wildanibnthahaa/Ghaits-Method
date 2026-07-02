use crate::types::*;
use crate::utils::*;
use chrono::{Datelike, Timelike, TimeZone, Utc};

const FIB_ENTRY: f64 = 0.618;
const FIB_TP1: f64 = -0.55;
const SL_DOLLAR: f64 = 10.0;
const SL_PLUS_DOLLAR: f64 = 0.30;
const WICK_WINDOW: usize = 24;
const PEAK_K: usize = 2;
const PIP: f64 = 0.10;

pub struct H4Weekly;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct H4WeeklyOutput {
    pub case_id: String,
    pub is_monday: bool,
    pub zone_proxy: bool,
    pub zone_lo: f64,
    pub zone_hi: f64,
    pub zone_width: f64,
    pub signals: Vec<H4Signal>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct H4Signal {
    pub dir: String,
    pub entry: f64,
    pub outcome: String,
    pub net_pips: f64,
    pub pips_a: f64,
    pub pips_b: f64,
    pub exit_label: String,
}

impl H4Weekly {
    pub fn analyze(case_dir: &str) -> Option<H4WeeklyOutput> {
        let meta_path = format!("{}/case-meta.json", case_dir);
        let meta_data = std::fs::read_to_string(&meta_path).ok()?;
        let meta: serde_json::Value = serde_json::from_str(&meta_data).ok()?;
        let anchor_str = meta["anchor"].as_str()?;
        let anchor_ms = chrono::DateTime::parse_from_rfc3339(anchor_str)
            .ok()?
            .timestamp_millis();

        if !is_monday(anchor_ms) {
            return Some(H4WeeklyOutput {
                case_id: meta["case_id"].as_str().unwrap_or("").to_string(),
                is_monday: false, zone_proxy: false,
                zone_lo: 0.0, zone_hi: 0.0, zone_width: 0.0, signals: vec![],
            });
        }

        let candles = load_h4_candles(case_dir)?;
        if candles.is_empty() {
            return Some(H4WeeklyOutput {
                case_id: meta["case_id"].as_str().unwrap_or("").to_string(),
                is_monday: true, zone_proxy: false,
                zone_lo: 0.0, zone_hi: 0.0, zone_width: 0.0, signals: vec![],
            });
        }

        let mut zone_idx = find_zone_candle(&candles, anchor_ms);
        let mut zone_proxy = false;
        if zone_idx < 0 { zone_idx = find_proxy_zone(&candles, anchor_ms); zone_proxy = true; }
        if zone_idx < 0 || zone_idx as usize >= candles.len() {
            return Some(H4WeeklyOutput {
                case_id: meta["case_id"].as_str().unwrap_or("").to_string(),
                is_monday: true, zone_proxy,
                zone_lo: 0.0, zone_hi: 0.0, zone_width: 0.0, signals: vec![],
            });
        }

        let zlo = candles[zone_idx as usize].low;
        let zhi = candles[zone_idx as usize].high;
        let width = zhi - zlo;
        let fri_close = friday_close_ms(anchor_ms);
        let mut end_idx = candles.len();
        for i in (zone_idx as usize + 1)..candles.len() {
            if candles[i].ms >= fri_close { end_idx = i; break; }
        }

        let signals_raw = detect_signals(&candles, zone_idx as usize, end_idx, zlo, zhi);
        let highs_idx = pivot_indices(&candles, PEAK_K, "high");
        let lows_idx = pivot_indices(&candles, PEAK_K, "low");

        let mut results = Vec::new();
        for sig in &signals_raw {
            let probe_entry = if sig.dir == "buy" { zlo + FIB_ENTRY * width } else { zhi - FIB_ENTRY * width };
            let mut fill_idx = None;
            for i in (zone_idx as usize + 1)..end_idx {
                let k = &candles[i];
                if k.low <= probe_entry && probe_entry <= k.high { fill_idx = Some(i); break; }
            }
            if fill_idx.is_none() {
                results.push(H4Signal { dir: sig.dir.clone(), entry: round2(probe_entry), outcome: "NoFill".to_string(), net_pips: 0.0, pips_a: 0.0, pips_b: 0.0, exit_label: "NO_FILL".to_string() });
                continue;
            }

            let fill_i = fill_idx.unwrap();
            let pivots_after = if sig.dir == "buy" {
                highs_idx.iter().find(|&&i| i > fill_i && i < end_idx).map(|&i| (i, candles[i].high))
            } else {
                lows_idx.iter().find(|&&i| i > fill_i && i < end_idx).map(|&i| (i, candles[i].low))
            };

            let entry = probe_entry;
            let mut sl = if sig.dir == "buy" { entry - SL_DOLLAR } else { entry + SL_DOLLAR };
            let (tp_final, tp1, use_partial) = if let Some((_, sw_price)) = pivots_after {
                let tp_f = sw_price;
                let tp_1 = if sig.dir == "buy" { sw_price - FIB_TP1.abs() * (sw_price - entry) } else { sw_price + FIB_TP1.abs() * (entry - sw_price) };
                let dist_final = (tp_f - entry).abs();
                let dist_tp1 = (tp_1 - entry).abs();
                (Some(tp_f), Some(tp_1), dist_tp1 < dist_final)
            } else { (None, None, false) };

            let mut partial_hit = false;
            let mut pips_a = 0.0;
            let mut pips_b = 0.0;
            let mut exit_label = "EXPIRED".to_string();

            for i in (fill_i + 1)..end_idx {
                let k = &candles[i];
                let (sl_hit, tp1_hit, tp_final_hit) = if sig.dir == "buy" {
                    (k.low <= sl, use_partial && tp1.map_or(false, |t| k.high >= t), tp_final.map_or(false, |t| k.high >= t))
                } else {
                    (k.high >= sl, use_partial && tp1.map_or(false, |t| k.low <= t), tp_final.map_or(false, |t| k.low <= t))
                };

                if !partial_hit {
                    if sl_hit && (tp1_hit || tp_final_hit) { exit_label = "LOSS_BOTH_SAME".to_string(); pips_a = if sig.dir == "buy" { (sl - entry) / PIP } else { (entry - sl) / PIP }; break; }
                    if sl_hit { exit_label = "LOSS".to_string(); pips_a = if sig.dir == "buy" { (sl - entry) / PIP } else { (entry - sl) / PIP }; break; }
                    if use_partial && tp1_hit {
                        if tp_final_hit { exit_label = "WIN_FULL".to_string(); pips_a = (tp1.unwrap() - entry).abs() / PIP; pips_b = (tp_final.unwrap() - entry).abs() / PIP; break; }
                        partial_hit = true; pips_a = if sig.dir == "buy" { (tp1.unwrap() - entry) / PIP } else { (entry - tp1.unwrap()) / PIP };
                        sl = if sig.dir == "buy" { entry + SL_PLUS_DOLLAR } else { entry - SL_PLUS_DOLLAR }; continue;
                    }
                    if tp_final_hit { exit_label = "WIN_FULL".to_string(); pips_a = if sig.dir == "buy" { (tp_final.unwrap() - entry) / PIP } else { (entry - tp_final.unwrap()) / PIP }; break; }
                } else {
                    if sl_hit && tp_final_hit { exit_label = "WIN_PARTIAL_BOTH_SAME".to_string(); pips_b = if sig.dir == "buy" { (sl - entry) / PIP } else { (entry - sl) / PIP }; break; }
                    if sl_hit { exit_label = "WIN_PARTIAL".to_string(); pips_b = if sig.dir == "buy" { (sl - entry) / PIP } else { (entry - sl) / PIP }; break; }
                    if tp_final_hit { exit_label = "WIN_FULL".to_string(); pips_b = if sig.dir == "buy" { (tp_final.unwrap() - entry) / PIP } else { (entry - tp_final.unwrap()) / PIP }; break; }
                }
            }

            if exit_label == "EXPIRED" {
                let last_close = candles[end_idx - 1].close;
                if partial_hit { exit_label = "EXPIRED_POST_TP1".to_string(); } else { exit_label = "EXPIRED_PRE_TP1".to_string(); }
                pips_b = if sig.dir == "buy" { (last_close - entry) / PIP } else { (entry - last_close) / PIP };
            }

            let outcome = if exit_label.starts_with("WIN_FULL") { "WinFull" }
                else if exit_label.starts_with("WIN_PARTIAL") || exit_label == "EXPIRED_POST_TP1" { "WinPartial" }
                else if exit_label.starts_with("LOSS") { "Loss" }
                else { "Open" };

            results.push(H4Signal { dir: sig.dir.clone(), entry: round2(entry), outcome: outcome.to_string(), net_pips: round2(pips_a + pips_b), pips_a: round2(pips_a), pips_b: round2(pips_b), exit_label });
        }

        Some(H4WeeklyOutput { case_id: meta["case_id"].as_str().unwrap_or("").to_string(), is_monday: true, zone_proxy, zone_lo: round2(zlo), zone_hi: round2(zhi), zone_width: round2(width), signals: results })
    }
}

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

fn is_monday(ms: i64) -> bool {
    let dt = Utc.timestamp_millis_opt(ms).unwrap();
    dt.weekday() == chrono::Weekday::Mon
}

fn friday_close_ms(anchor_ms: i64) -> i64 {
    let dt = Utc.timestamp_millis_opt(anchor_ms).unwrap();
    let fri = dt + chrono::Duration::days(4);
    let fri_20 = fri.date_naive().and_hms_opt(20, 0, 0).unwrap();
    Utc.from_utc_datetime(&fri_20).timestamp_millis()
}

fn pivot_indices(candles: &[Candle], k: usize, pivot_type: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for i in k..(candles.len() - k) {
        let mut ok = true;
        for j in (i - k)..=(i + k) {
            if j == i { continue; }
            if pivot_type == "high" { if candles[j].high >= candles[i].high { ok = false; break; } }
            else { if candles[j].low <= candles[i].low { ok = false; break; } }
        }
        if ok { out.push(i); }
    }
    out
}

fn find_zone_candle(candles: &[Candle], anchor_ms: i64) -> i64 {
    for i in 0..candles.len() {
        let t0 = candles[i].ms;
        let t1 = t0 + 4 * 3600 * 1000;
        if t0 <= anchor_ms && anchor_ms < t1 { return i as i64; }
    }
    -1
}

fn find_proxy_zone(candles: &[Candle], anchor_ms: i64) -> i64 {
    let anchor_dt = Utc.timestamp_millis_opt(anchor_ms).unwrap();
    let anchor_day = anchor_dt.date_naive();
    for i in 0..candles.len() {
        let p = Utc.timestamp_millis_opt(candles[i].ms).unwrap();
        if p.date_naive() == anchor_day && p.hour() == 8 { return i as i64; }
    }
    if !candles.is_empty() { 0 } else { -1 }
}

struct RawSignal { dir: String, wick_idx: usize, confirm_idx: usize }

fn detect_signals(candles: &[Candle], zone_idx: usize, end_idx: usize, zlo: f64, zhi: f64) -> Vec<RawSignal> {
    let mut signals = Vec::new();
    let mut pending: Vec<(usize, String)> = Vec::new();
    for i in (zone_idx + 1)..end_idx {
        for p in (0..pending.len()).rev() {
            let age = i - pending[p].0;
            if age >= WICK_WINDOW {
                let ok = (pending[p].1 == "buy" && candles[i].close > zhi) || (pending[p].1 == "sell" && candles[i].close < zlo);
                if ok { signals.push(RawSignal { dir: pending[p].1.clone(), wick_idx: pending[p].0, confirm_idx: i }); }
                pending.remove(p);
            }
        }
        let wicks_up = candles[i].high > zhi;
        let wicks_down = candles[i].low < zlo;
        if wicks_up && wicks_down { continue; }
        if wicks_up { pending.push((i, "buy".to_string())); }
        else if wicks_down { pending.push((i, "sell".to_string())); }
    }
    signals
}

fn load_h4_candles(case_dir: &str) -> Option<Vec<Candle>> {
    let fwd_path = format!("{}/forward/ohlc-240.json", case_dir);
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
