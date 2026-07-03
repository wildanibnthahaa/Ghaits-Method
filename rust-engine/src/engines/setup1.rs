use chrono::{Datelike, Timelike};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const PIP: f64 = 0.05;
const FIB_ENTRY: f64 = 0.618;
const SL_MIN_PIPS: f64 = 100.0;
const SL_MAX_PIPS: f64 = 100.0;
const SL_BUFFER_PIPS: f64 = 3.0;
const SL_CAP_PRICE: f64 = 30.0 * 0.05;
const FIB_TP1: f64 = -0.55;
const PARTIAL_CLOSE_FRACTION: f64 = 0.5;
const SL_PLUS_PIPS: f64 = 3.0;
const LOT: f64 = 0.02;
const WICK_WINDOW: usize = 24;
const PEAK_K: usize = 2;
const WICK_LOOKBACK: usize = 24;
const ENABLE_ENTRY_2: bool = false;
const REVERSAL_NO_RECLAIM: bool = false;
const RECLAIM_WINDOW: usize = 6;
const REVERSAL_ONE_SHOT_GUARD: bool = false;
const MAJOR_K: usize = 5;
const MAJOR_LOOKBACK: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setup1Candle {
    pub time: String,
    pub ms: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UtcParts {
    y: i32,
    mo: u32,
    d: u32,
    h: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct MarketContext {
    summary: String,
    trend: String,
    condition: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BiasInfo {
    higher_timeframe: String,
    lower_timeframe: String,
    #[serde(rename = "final")]
    r#final: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportantAreas {
    resistance: Vec<f64>,
    support: Vec<f64>,
    liquidity: Vec<f64>,
    fresh_area: Vec<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpeningZone {
    low: f64,
    high: f64,
    start: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SetupStatus {
    setup_type: String,
    valid_setup: bool,
    reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_zone: Option<OpeningZone>,
}

#[derive(Debug, Clone, Serialize)]
struct PartialPlan {
    applies: bool,
    close_fraction: f64,
    tp1_price: f64,
    tp1_basis: String,
    tp1_pips: i64,
    sl_plus_pips: f64,
    sl_plus_price: f64,
    note: String,
}

#[derive(Debug, Clone, Serialize)]
struct FiboInfo {
    direction: String,
    anchor_0_price: f64,
    anchor_1_price: f64,
    anchor_0_time: String,
    anchor_1_time: String,
}

#[derive(Debug, Clone, Serialize)]
struct SlPlusInfo {
    applies: bool,
    trigger: String,
}

#[derive(Debug, Clone, Serialize)]
struct BreaksolidWick {
    gate_price: f64,
    confirmed_gate_price: f64,
    confirm_candle_offset: i64,
    confirm_candle_number: usize,
    window: usize,
    clean_space: bool,
    note: String,
}

#[derive(Debug, Clone, Serialize)]
struct BreaksolidAnchor {
    anchor_candle_time: String,
    gate_confirm_time: String,
    relocated: bool,
    note: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
enum EntryPlanExtra {
    E1(EntryPlanExtraE1),
    E2(EntryPlanExtraE2),
}

#[derive(Debug, Clone, Serialize)]
struct EntryPlanExtraE1 {
    breaksolid_wick: BreaksolidWick,
    breaksolid_line: f64,
    breaksolid_anchor: BreaksolidAnchor,
}

#[derive(Debug, Clone, Serialize)]
struct StructureSwing {
    swing_low: f64,
    swing_low_time: String,
    swing_high: f64,
    swing_high_time: String,
    confirm_time: String,
    peak_k: usize,
    gated: bool,
}

#[derive(Debug, Clone, Serialize)]
struct EntryPlanExtraE2 {
    structure_swing: StructureSwing,
    breaksolid_line: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntryPlan {
    pub entry_id: String,
    entry_context: String,
    entry_allowed: bool,
    order_class: String,
    entry_type: String,
    entry_method: String,
    market_direction: String,
    pub entry_price: f64,
    pub stop_loss: f64,
    stop_loss_basis: String,
    pub take_profit: f64,
    tp_basis: String,
    tp1_price: f64,
    tp1_basis: String,
    tp_final_price: f64,
    lot: f64,
    partial_plan: PartialPlan,
    entry_basis: String,
    fibo: FiboInfo,
    fill_after_time: String,
    tap: i64,
    sl_plus: SlPlusInfo,
    invalidation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    breaksolid_wick: Option<BreaksolidWick>,
    #[serde(skip_serializing_if = "Option::is_none")]
    breaksolid_line: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    breaksolid_anchor: Option<BreaksolidAnchor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    structure_swing: Option<StructureSwing>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RiskPlan {
    risk_status: String,
    risk_reason: String,
}

#[derive(Debug, Clone, Serialize)]
struct LearnedRuleApplied {
    id: String,
    signature_key: String,
    action: String,
    source_cases: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Setup1Output {
    pub symbol: String,
    pub timeframe: String,
    pub mode: String,
    pub engine: String,
    pub market_context: MarketContext,
    pub bias: BiasInfo,
    pub important_areas: ImportantAreas,
    pub opening_zone: Option<OpeningZone>,
    pub setup_status: SetupStatus,
    pub entry_plans: Vec<EntryPlan>,
    pub risk_plan: RiskPlan,
    pub final_decision: String,
    pub journal_note: String,
    pub lesson_hint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    learned_rule_applied: Option<Value>,
}

#[derive(Debug, Clone, Serialize)]
struct Setup1Params {
    fib_entry: f64,
    fib_tp1: f64,
    sl_pips_fixed: f64,
    sl_locked: bool,
    sl_plus_pips: f64,
    lot: f64,
    wick_window: usize,
    peak_k: usize,
    wick_lookback: usize,
    enable_entry_2: bool,
    pivot_enabled: bool,
    reversal_no_reclaim: Option<bool>,
    reversal_reclaim_window: Option<usize>,
    reversal_one_shot_guard: Option<bool>,
    major_k: Option<usize>,
    major_lookback: Option<usize>,
}

impl Default for Setup1Params {
    fn default() -> Self {
        Self {
            fib_entry: 0.618,
            fib_tp1: -0.55,
            sl_pips_fixed: 100.0,
            sl_locked: true,
            sl_plus_pips: 3.0,
            lot: 0.02,
            wick_window: 24,
            peak_k: 2,
            wick_lookback: 24,
            enable_entry_2: false,
            pivot_enabled: false,
            reversal_no_reclaim: Some(false),
            reversal_reclaim_window: Some(6),
            reversal_one_shot_guard: Some(false),
            major_k: Some(5),
            major_lookback: Some(200),
        }
    }
}

#[derive(Debug, Clone)]
struct GateResult {
    confirmed: bool,
    gate0: f64,
    used: f64,
    offset: i64,
    clean_space: bool,
    reject: Option<String>,
}

#[derive(Debug, Clone)]
struct TpPick {
    tp: f64,
    basis: String,
}

pub struct Setup1Engine;

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn utc_parts(ms: i64) -> Option<UtcParts> {
    let dt = chrono::DateTime::from_timestamp_millis(ms)?;
    Some(UtcParts {
        y: dt.year(),
        mo: dt.month(),
        d: dt.day(),
        h: dt.hour(),
    })
}

fn same_day(a: &UtcParts, b: &UtcParts) -> bool {
    a.y == b.y && a.mo == b.mo && a.d == b.d
}

fn pivot_indices(arr: &[Setup1Candle], k: usize, pivot_type: &str) -> Vec<usize> {
    let mut out = Vec::new();
    if arr.len() <= 2 * k {
        return out;
    }
    for i in k..(arr.len() - k) {
        let mut ok = true;
        for j in (i - k)..=(i + k) {
            if j == i {
                continue;
            }
            if pivot_type == "high" {
                if arr[j].high >= arr[i].high {
                    ok = false;
                    break;
                }
            } else {
                if arr[j].low <= arr[i].low {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            out.push(i);
        }
    }
    out
}

fn detect_bias(candles: &[Setup1Candle]) -> String {
    if candles.is_empty() {
        return "sideways".to_string();
    }
    if candles.len() >= 9 {
        let k = 2usize;
        let mut sh: Vec<f64> = Vec::new();
        let mut sl: Vec<f64> = Vec::new();
        for i in k..(candles.len() - k) {
            let mut is_h = true;
            let mut is_l = true;
            for j in (i - k)..=(i + k) {
                if j == i {
                    continue;
                }
                if candles[j].high >= candles[i].high {
                    is_h = false;
                }
                if candles[j].low <= candles[i].low {
                    is_l = false;
                }
            }
            if is_h {
                sh.push(candles[i].high);
            }
            if is_l {
                sl.push(candles[i].low);
            }
        }
        if sh.len() >= 2 && sl.len() >= 2 {
            let h_up = sh[sh.len() - 1] > sh[sh.len() - 2];
            let l_up = sl[sl.len() - 1] > sl[sl.len() - 2];
            let h_dn = sh[sh.len() - 1] < sh[sh.len() - 2];
            let l_dn = sl[sl.len() - 1] < sl[sl.len() - 2];
            if h_up && l_up {
                return "bullish".to_string();
            }
            if h_dn && l_dn {
                return "bearish".to_string();
            }
        }
    }
    let n = candles.len().min(20);
    let seg = &candles[(candles.len() - n)..];
    let first = seg[0].close;
    let last = seg[seg.len() - 1].close;
    if first > 0.0 {
        let diff = (last - first) / first;
        if diff > 0.01 {
            return "bullish".to_string();
        }
        if diff < -0.01 {
            return "bearish".to_string();
        }
    }
    "sideways".to_string()
}

fn load_candles_from_file(path: &str) -> Vec<Setup1Candle> {
    let data = match std::fs::read_to_string(path) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    let json: Value = match serde_json::from_str(&data) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let candles = match json["candles"].as_array() {
        Some(a) => a,
        None => return Vec::new(),
    };
    let mut result: Vec<Setup1Candle> = candles
        .iter()
        .filter_map(|c| {
            let time = c["time"].as_str()?;
            let ms = chrono::DateTime::parse_from_rfc3339(time)
                .ok()?
                .timestamp_millis();
            let high_val = c["high"].as_f64().or_else(|| c["max"].as_f64())?;
            let low_val = c["low"].as_f64().or_else(|| c["min"].as_f64())?;
            let open = c["open"].as_f64()?;
            let close = c["close"].as_f64()?;
            Some(Setup1Candle {
                time: time.to_string(),
                ms,
                open,
                high: high_val,
                low: low_val,
                close,
            })
        })
        .filter(|c| {
            c.open.is_finite() && c.high.is_finite() && c.low.is_finite() && c.close.is_finite()
        })
        .collect();
    result.sort_by_key(|c| c.ms);
    result
}

fn load_candles(case_dir: &str, subdir: &str, code: &str) -> Vec<Setup1Candle> {
    let file = format!("{}/{}/ohlc-{}.json", case_dir, subdir, code);
    load_candles_from_file(&file)
}

fn load_params(case_dir: &str) -> Setup1Params {
    let meta_path = format!("{}/case-meta.json", case_dir);
    let case_meta: Value = std::fs::read_to_string(&meta_path)
        .ok()
        .and_then(|d| serde_json::from_str(&d).ok())
        .unwrap_or(Value::Null);

    let params_path = if let Some(anchor_str) = case_meta["anchor"].as_str() {
        if let Ok(_) = chrono::DateTime::parse_from_rfc3339(anchor_str) {
            std::path::Path::new(case_dir)
                .parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.parent())
                .map(|p| p.join("config").join("params.json"))
                .filter(|p| p.exists())
                .map(|p| p.to_string_lossy().to_string())
        } else {
            None
        }
    } else {
        None
    }.or_else(|| {
        std::path::Path::new(case_dir)
            .parent()
            .and_then(|p| p.parent())
            .map(|p| p.join("config").join("params.json"))
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().to_string())
    });

    if let Some(path) = params_path {
        if let Ok(data) = std::fs::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str::<Value>(&data) {
                return Setup1Params {
                    fib_entry: v["fib_entry"].as_f64().unwrap_or(0.618),
                    fib_tp1: v["fib_tp1"].as_f64().unwrap_or(-0.55),
                    sl_pips_fixed: v["sl_pips_fixed"].as_f64().unwrap_or(100.0),
                    sl_locked: v["sl_locked"].as_bool().unwrap_or(true),
                    sl_plus_pips: v["sl_plus_pips"].as_f64().unwrap_or(3.0),
                    lot: v["lot"].as_f64().unwrap_or(0.02),
                    wick_window: v["wick_window"].as_u64().unwrap_or(24) as usize,
                    peak_k: v["peak_k"].as_u64().unwrap_or(2) as usize,
                    wick_lookback: v["wick_lookback"].as_u64().unwrap_or(24) as usize,
                    enable_entry_2: v["enable_entry_2"].as_bool().unwrap_or(false),
                    pivot_enabled: v["pivot_enabled"].as_bool().unwrap_or(false),
                    reversal_no_reclaim: v["reversal_no_reclaim"].as_bool().map(|b| b),
                    reversal_reclaim_window: v["reversal_reclaim_window"].as_u64().map(|u| u as usize),
                    reversal_one_shot_guard: v["reversal_one_shot_guard"].as_bool().map(|b| b),
                    major_k: v["major_k"].as_u64().map(|u| u as usize),
                    major_lookback: v["major_lookback"].as_u64().map(|u| u as usize),
                };
            }
        }
    }
    Setup1Params::default()
}

fn load_learned_rules(case_dir: &str) -> Vec<Value> {
    let paths = [
        format!("{}/memory/learned-rules.json", case_dir),
        {
            let p = std::path::Path::new(case_dir)
                .parent()
                .and_then(|p| p.parent())
                .map(|p| p.join("memory").join("learned-rules.json"));
            p.map(|pp| pp.to_string_lossy().to_string()).unwrap_or_default()
        },
    ];
    for p in &paths {
        if p.is_empty() {
            continue;
        }
        if let Ok(data) = std::fs::read_to_string(p) {
            if let Ok(obj) = serde_json::from_str::<Value>(&data) {
                if let Some(rules) = obj["rules"].as_array() {
                    return rules
                        .iter()
                        .filter(|r| {
                            r["status"].as_str() == Some("active")
                                && r["action"].as_str() == Some("skip")
                        })
                        .cloned()
                        .collect();
                }
            }
        }
    }
    Vec::new()
}

fn base_analysis() -> Setup1Output {
    Setup1Output {
        symbol: "XAUUSD".to_string(),
        timeframe: "H1".to_string(),
        mode: "research".to_string(),
        engine: "setup1-deterministic-v1".to_string(),
        market_context: MarketContext {
            summary: String::new(),
            trend: "ranging".to_string(),
            condition: "unclear".to_string(),
        },
        bias: BiasInfo {
            higher_timeframe: "sideways".to_string(),
            lower_timeframe: "sideways".to_string(),
            r#final: "sideways".to_string(),
        },
        important_areas: ImportantAreas {
            resistance: Vec::new(),
            support: Vec::new(),
            liquidity: Vec::new(),
            fresh_area: Vec::new(),
        },
        opening_zone: None,
        setup_status: SetupStatus {
            setup_type: "setup-1-intraday".to_string(),
            valid_setup: false,
            reason: String::new(),
            opening_zone: None,
        },
        entry_plans: Vec::new(),
        risk_plan: RiskPlan {
            risk_status: "unclear".to_string(),
            risk_reason: String::new(),
        },
        final_decision: "WAIT".to_string(),
        journal_note: String::new(),
        lesson_hint: String::new(),
        learned_rule_applied: None,
    }
}

fn signature_from_analysis(_probe: &Value, _opts: &Value) -> Value {
    serde_json::json!({
        "signature_key": "stub-no-match",
        "fields": {}
    })
}

fn rule_matches(_rule: &Value, _fp: &Value) -> bool {
    false
}

fn major_pivots_beyond(
    prior: &[Setup1Candle],
    dir: &str,
    zone_high: f64,
    zone_low: f64,
    major_k: usize,
    major_lookback: usize,
) -> Vec<f64> {
    let start = prior.len().saturating_sub(major_lookback);
    let wide = &prior[start..];
    let mut out = Vec::new();
    if wide.len() <= 2 * major_k {
        return out;
    }
    for i in major_k..(wide.len() - major_k) {
        let mut is_pk = true;
        for j in (i - major_k)..=(i + major_k) {
            if j == i {
                continue;
            }
            if dir == "up" {
                if wide[j].high >= wide[i].high {
                    is_pk = false;
                    break;
                }
            } else {
                if wide[j].low <= wide[i].low {
                    is_pk = false;
                    break;
                }
            }
        }
        if !is_pk {
            continue;
        }
        if dir == "up" {
            if wide[i].high > zone_high {
                out.push(wide[i].high);
            }
        } else {
            if wide[i].low < zone_low {
                out.push(wide[i].low);
            }
        }
    }
    out
}

fn eval_gate(
    bs_cand: &Setup1Candle,
    dir: &str,
    h1: &[Setup1Candle],
    h1_forward: &[Setup1Candle],
    setup_day_candles: &[Setup1Candle],
    zone_high: f64,
    zone_low: f64,
    wick_lookback: usize,
    wick_window: usize,
    peak_k: usize,
    major_k: usize,
    major_lookback: usize,
    reversal_no_reclaim: bool,
    reclaim_window: usize,
    reversal_one_shot_guard: bool,
) -> GateResult {
    let mut seen_prior: HashMap<i64, bool> = HashMap::new();
    let mut prior: Vec<Setup1Candle> = h1
        .iter()
        .chain(h1_forward.iter())
        .filter(|c| c.ms < bs_cand.ms)
        .filter(|c| {
            if seen_prior.contains_key(&c.ms) {
                false
            } else {
                seen_prior.insert(c.ms, true);
                true
            }
        })
        .cloned()
        .collect();
    prior.sort_by_key(|c| c.ms);

    let scan_start = prior.len().saturating_sub(wick_lookback);
    let scan = &prior[scan_start..];

    let mut pk: Vec<&Setup1Candle> = Vec::new();
    if scan.len() > 2 * peak_k {
        for i in peak_k..(scan.len() - peak_k) {
            let mut is_peak = true;
            for j in (i - peak_k)..=(i + peak_k) {
                if j == i {
                    continue;
                }
                if dir == "up" {
                    if scan[j].high >= scan[i].high {
                        is_peak = false;
                        break;
                    }
                } else {
                    if scan[j].low <= scan[i].low {
                        is_peak = false;
                        break;
                    }
                }
            }
            if is_peak {
                pk.push(&scan[i]);
            }
        }
    }

    let gate;
    if dir == "up" {
        let mut best: Option<f64> = None;
        for p in &pk {
            if p.high <= zone_high {
                continue;
            }
            let closed_through = prior
                .iter()
                .any(|c| c.ms > p.ms && c.close > p.high);
            if closed_through {
                continue;
            }
            match best {
                None => best = Some(p.high),
                Some(b) => {
                    if p.high > b {
                        best = Some(p.high);
                    }
                }
            }
        }
        gate = best.unwrap_or(zone_high);
    } else {
        let mut best: Option<f64> = None;
        for p in &pk {
            if p.low >= zone_low {
                continue;
            }
            let closed_through = prior
                .iter()
                .any(|c| c.ms > p.ms && c.close < p.low);
            if closed_through {
                continue;
            }
            match best {
                None => best = Some(p.low),
                Some(b) => {
                    if p.low < b {
                        best = Some(p.low);
                    }
                }
            }
        }
        gate = best.unwrap_or(zone_low);
    }

    let gate0 = gate;
    let clean_space = gate0 == if dir == "up" { zone_high } else { zone_low };

    let idx_opt = setup_day_candles.iter().position(|c| c.ms == bs_cand.ms);
    let idx = match idx_opt {
        Some(i) => i,
        None => return GateResult {
            confirmed: false,
            gate0,
            used: gate,
            offset: -1,
            clean_space,
            reject: None,
        },
    };

    let end = (idx + wick_window).min(setup_day_candles.len());
    let window_candles = &setup_day_candles[idx..end];

    let mut confirmed = false;
    let mut offset: i64 = -1;
    let mut used = gate;

    for (i, c) in window_candles.iter().enumerate() {
        if dir == "up" {
            if c.close > used {
                confirmed = true;
                offset = i as i64;
                break;
            }
            if c.high > used {
                used = c.high;
            }
        } else {
            if c.close < used {
                confirmed = true;
                offset = i as i64;
                break;
            }
            if c.low < used {
                used = c.low;
            }
        }
    }

    let mut reject: Option<String> = None;

    if confirmed && reversal_one_shot_guard && offset == 0 && !clean_space {
        let bs_close = window_candles[0].close;
        let majors = major_pivots_beyond(&prior, dir, zone_high, zone_low, major_k, major_lookback);
        let mut swept_major = false;
        for m in &majors {
            if (dir == "up" && bs_close > *m) || (dir == "down" && bs_close < *m) {
                swept_major = true;
                break;
            }
        }
        if !swept_major {
            confirmed = false;
            reject = Some("one_shot_sweep_no_major".to_string());
        }
    }

    if confirmed && reversal_no_reclaim {
        let c_idx = idx + offset as usize;
        let after_start = c_idx + 1;
        let after_end = (after_start + reclaim_window).min(setup_day_candles.len());
        let after = &setup_day_candles[after_start..after_end];
        let mut reclaimed = false;
        for c in after {
            if (dir == "up" && c.close < zone_high) || (dir == "down" && c.close > zone_low) {
                reclaimed = true;
                break;
            }
        }
        if reclaimed {
            confirmed = false;
            reject = Some("reclaim_into_zone".to_string());
        }
    }

    GateResult {
        confirmed,
        gate0,
        used,
        offset,
        clean_space,
        reject,
    }
}

fn pick_tp(
    entry_price: f64,
    dir: &str,
    sl_dist: f64,
    h1: &[Setup1Candle],
    h1_forward: &[Setup1Candle],
    bs_ms: Option<i64>,
    pivots: &Option<PivotData>,
    pivot_enabled: bool,
) -> Option<TpPick> {
    let mut cands: Vec<(String, f64)> = Vec::new();

    let fwd_post_break: Vec<&Setup1Candle> = if let Some(ms) = bs_ms {
        h1_forward.iter().filter(|c| c.ms > ms).collect()
    } else {
        h1_forward.iter().collect()
    };

    if !fwd_post_break.is_empty() {
        let fwd_slice: Vec<Setup1Candle> = fwd_post_break.into_iter().cloned().collect();
        if dir == "up" {
            let fwd_hi = pivot_indices(&fwd_slice, PEAK_K, "high");
            if !fwd_hi.is_empty() {
                cands.push(("next_swing_fwd".to_string(), fwd_slice[fwd_hi[0]].high));
            }
        } else {
            let fwd_lo = pivot_indices(&fwd_slice, PEAK_K, "low");
            if !fwd_lo.is_empty() {
                cands.push(("next_swing_fwd".to_string(), fwd_slice[fwd_lo[0]].low));
            }
        }
    }

    if let Some(ref pv) = pivots {
        if pivot_enabled {
            if dir == "up" {
                cands.push(("pivot".to_string(), pv.r1));
                cands.push(("pivot".to_string(), pv.r2));
            } else {
                cands.push(("pivot".to_string(), pv.s1));
                cands.push(("pivot".to_string(), pv.s2));
            }
        }
    }

    if dir == "up" {
        let max_high = h1.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
        if max_high.is_finite() {
            cands.push(("previous_wick".to_string(), max_high));
        }
    } else {
        let min_low = h1.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
        if min_low.is_finite() {
            cands.push(("previous_wick".to_string(), min_low));
        }
    }

    for (basis, v) in &cands {
        if !v.is_finite() {
            continue;
        }
        if dir == "up" && *v > entry_price {
            return Some(TpPick {
                tp: *v,
                basis: basis.clone(),
            });
        }
        if dir == "down" && *v < entry_price {
            return Some(TpPick {
                tp: *v,
                basis: basis.clone(),
            });
        }
    }

    let risk = if sl_dist.is_finite() && sl_dist > 0.0 {
        sl_dist
    } else {
        SL_CAP_PRICE
    };
    if risk > 0.0 {
        let tp = if dir == "up" {
            entry_price + 2.0 * risk
        } else {
            entry_price - 2.0 * risk
        };
        return Some(TpPick {
            tp,
            basis: "rr_2_fallback".to_string(),
        });
    }
    None
}

#[derive(Debug, Clone)]
struct PivotData {
    p: f64,
    r1: f64,
    r2: f64,
    s1: f64,
    s2: f64,
}

fn pivots_from_prev_day(d1: &[Setup1Candle], anchor: &UtcParts, anchor_ms: i64) -> Option<PivotData> {
    if d1.is_empty() {
        return None;
    }
    let mut prev: Option<&Setup1Candle> = None;
    for c in d1 {
        if let Some(p) = utc_parts(c.ms) {
            if !same_day(&p, anchor) && c.ms < anchor_ms {
                prev = Some(c);
            }
        }
    }
    let prev = prev?;
    let pp = (prev.high + prev.low + prev.close) / 3.0;
    Some(PivotData {
        p: pp,
        r1: 2.0 * pp - prev.low,
        s1: 2.0 * pp - prev.high,
        r2: pp + (prev.high - prev.low),
        s2: pp - (prev.high - prev.low),
    })
}

struct BuildPlanInput {
    entry_id: String,
    dir: String,
    anchor0: f64,
    anchor1: f64,
    anchor0_time: String,
    anchor1_time: String,
    fill_after_time: String,
    entry_method: String,
    market_direction: String,
    extra_e1: Option<EntryPlanExtraE1>,
    extra_e2: Option<EntryPlanExtraE2>,
}

fn build_plan_full(
    o: &BuildPlanInput,
    h1: &[Setup1Candle],
    h1_forward: &[Setup1Candle],
    bs_ms: Option<i64>,
    pivots: &Option<PivotData>,
    pivot_enabled: bool,
) -> Option<EntryPlan> {
    let dir = &o.dir;
    let anchor0 = o.anchor0;
    let anchor1 = o.anchor1;

    let fp = |l: f64| anchor0 + (anchor1 - anchor0) * l;
    let entry = fp(FIB_ENTRY);
    let entry_type = if dir == "up" {
        "buy_limit".to_string()
    } else {
        "sell_limit".to_string()
    };

    let swing_extreme = anchor1;
    let raw_sl_pips = (entry - swing_extreme).abs() / PIP + SL_BUFFER_PIPS;
    let sl_pips_eff = SL_MAX_PIPS.max(SL_MIN_PIPS.min(raw_sl_pips));
    let sl_dist = sl_pips_eff * PIP;
    let sl_struct = if dir == "up" {
        entry - sl_dist
    } else {
        entry + sl_dist
    };

    let tp_pick = pick_tp(
        entry,
        dir,
        sl_dist,
        h1,
        h1_forward,
        bs_ms,
        pivots,
        pivot_enabled,
    )?;
    let tp = tp_pick.tp;
    let sl_pips = sl_pips_eff.round() as i64;
    let rr = (tp - entry).abs() / sl_dist.max(1e-9);
    let tp1 = round2(fp(FIB_TP1));
    let d_tp1 = (tp1 - entry).abs();
    let d_final = (tp - entry).abs();
    let partial_applies = d_final > d_tp1 + 1e-9;
    let tp1_pips = (d_tp1 / PIP).round() as i64;
    let sl_plus_price = round2(if dir == "up" {
        entry + SL_PLUS_PIPS * PIP
    } else {
        entry - SL_PLUS_PIPS * PIP
    });

    let partial_note = if partial_applies {
        format!(
            "TP1 at -0.55 ({}, {}p): close {}% then move SL to BE+{}p; run the rest to final TP {}.",
            format!("{:.2}", tp1),
            tp1_pips,
            (PARTIAL_CLOSE_FRACTION * 100.0).round() as i64,
            SL_PLUS_PIPS as i64,
            format!("{:.2}", round2(tp)),
        )
    } else {
        format!(
            "Final TP {} is nearer than -0.55 ({}); single full close at final TP (no partial).",
            format!("{:.2}", round2(tp)),
            format!("{:.2}", tp1),
        )
    };

    let mut plan = EntryPlan {
        entry_id: o.entry_id.clone(),
        entry_context: "intraday".to_string(),
        entry_allowed: true,
        order_class: "limit".to_string(),
        entry_type,
        entry_method: o.entry_method.clone(),
        market_direction: o.market_direction.clone(),
        entry_price: round2(entry),
        stop_loss: round2(sl_struct),
        stop_loss_basis: "fixed_100p".to_string(),
        take_profit: round2(tp),
        tp_basis: tp_pick.basis,
        tp1_price: tp1,
        tp1_basis: "fibo_-0.55".to_string(),
        tp_final_price: round2(tp),
        lot: LOT,
        partial_plan: PartialPlan {
            applies: partial_applies,
            close_fraction: PARTIAL_CLOSE_FRACTION,
            tp1_price: tp1,
            tp1_basis: "fibo_-0.55".to_string(),
            tp1_pips,
            sl_plus_pips: SL_PLUS_PIPS,
            sl_plus_price,
            note: partial_note,
        },
        entry_basis: "fibo_0.618".to_string(),
        fibo: FiboInfo {
            direction: if dir == "up" { "bullish".to_string() } else { "bearish".to_string() },
            anchor_0_price: round2(anchor0),
            anchor_1_price: round2(anchor1),
            anchor_0_time: o.anchor0_time.clone(),
            anchor_1_time: o.anchor1_time.clone(),
        },
        fill_after_time: o.fill_after_time.clone(),
        tap: 1,
        sl_plus: SlPlusInfo {
            applies: partial_applies,
            trigger: format!(
                "after TP1 (-0.55) closes half, SL -> BE+{}p on the runner",
                SL_PLUS_PIPS as i64
            ),
        },
        invalidation: "Opposite close back through the opening zone before fill.".to_string(),
        breaksolid_wick: None,
        breaksolid_line: None,
        breaksolid_anchor: None,
        structure_swing: None,
    };

    if let Some(ref e1) = o.extra_e1 {
        plan.breaksolid_wick = Some(e1.breaksolid_wick.clone());
        plan.breaksolid_line = Some(e1.breaksolid_line);
        plan.breaksolid_anchor = Some(e1.breaksolid_anchor.clone());
    }
    if let Some(ref e2) = o.extra_e2 {
        plan.structure_swing = Some(e2.structure_swing.clone());
        plan.breaksolid_line = Some(e2.breaksolid_line);
    }

    Some(plan)
}

impl Setup1Engine {
    pub fn analyze(case_dir: &str) -> Option<Setup1Output> {
        let params = load_params(case_dir);
        let h1 = load_candles(case_dir, "ohlc", "60");
        let d1 = load_candles(case_dir, "ohlc", "D");

        let mut anchor_ms: Option<i64> = None;
        let meta_path = format!("{}/case-meta.json", case_dir);
        if let Ok(data) = std::fs::read_to_string(&meta_path) {
            if let Ok(meta) = serde_json::from_str::<Value>(&data) {
                if let Some(s) = meta["anchor"].as_str() {
                    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
                        anchor_ms = Some(dt.timestamp_millis());
                    }
                }
            }
        }
        if anchor_ms.is_none() && !h1.is_empty() {
            anchor_ms = Some(h1.last().unwrap().ms);
        }
        let anchor = anchor_ms.and_then(|ms| utc_parts(ms));
        let anchor_ms_val = anchor_ms.unwrap_or(0);

        let bias_source = if d1.len() >= 5 { &d1 } else { &h1 };
        let bias = detect_bias(bias_source);

        let pivots = if !d1.is_empty() && anchor.is_some() {
            pivots_from_prev_day(&d1, anchor.as_ref().unwrap(), anchor_ms_val)
        } else {
            None
        };

        let wick_window = params.wick_window;
        let wick_lookback = params.wick_lookback;
        let peak_k_val = params.peak_k;
        let major_k_val = params.major_k.unwrap_or(MAJOR_K);
        let major_lookback_val = params.major_lookback.unwrap_or(MAJOR_LOOKBACK);
        let enable_entry_2 = params.enable_entry_2;
        let pivot_enabled = params.pivot_enabled;
        let reversal_no_reclaim_val = params.reversal_no_reclaim.unwrap_or(REVERSAL_NO_RECLAIM);
        let reclaim_window_val = params.reversal_reclaim_window.unwrap_or(RECLAIM_WINDOW);
        let reversal_one_shot_guard_val = params.reversal_one_shot_guard.unwrap_or(REVERSAL_ONE_SHOT_GUARD);

        let mut a = base_analysis();
        a.bias = BiasInfo {
            higher_timeframe: bias.clone(),
            lower_timeframe: bias.clone(),
            r#final: bias.clone(),
        };
        a.market_context = MarketContext {
            summary: String::new(),
            trend: if bias == "sideways" { "ranging".to_string() } else { bias.clone() },
            condition: "unclear".to_string(),
        };

        if h1.is_empty() || anchor.is_none() {
            a.final_decision = "WAIT".to_string();
            a.setup_status.reason = "No H1 data / no anchor -- cannot define the opening zone.".to_string();
            a.journal_note = "Setup 1 needs the day-open 1H candle, but H1 data is missing for this case. WAIT.".to_string();
            a.lesson_hint = "Edge-of-dataset case with no usable H1 candles.".to_string();
            return Some(a);
        }

        let anchor_ref = anchor.as_ref().unwrap();

        let open_candle = h1.iter().find(|c| {
            if let Some(p) = utc_parts(c.ms) {
                same_day(&p, anchor_ref) && p.h == 1
            } else {
                false
            }
        });

        let open_candle = match open_candle {
            Some(c) => c,
            None => {
                a.final_decision = "WAIT".to_string();
                a.setup_status.reason = "No 01:00 day-open H1 candle on the anchor day -- opening zone undefined.".to_string();
                a.journal_note = "Setup 1 opening zone requires the 01:00 day-open bar; not present in data. WAIT.".to_string();
                a.lesson_hint = "Missing day-open candle (data gap).".to_string();
                return Some(a);
            }
        };

        let zone_low = open_candle.low.min(open_candle.high);
        let zone_high = open_candle.low.max(open_candle.high);

        a.opening_zone = Some(OpeningZone {
            low: round2(zone_low),
            high: round2(zone_high),
            start: open_candle.time.clone(),
        });
        a.important_areas.resistance.push(round2(zone_high));
        a.important_areas.support.push(round2(zone_low));

        let h1_forward = load_candles(case_dir, "forward", "60");

        let mut seen_ms: HashMap<i64, bool> = HashMap::new();
        let mut setup_day_candles: Vec<Setup1Candle> = h1
            .iter()
            .chain(h1_forward.iter())
            .filter(|c| {
                c.ms > open_candle.ms && utc_parts(c.ms).map(|p| same_day(&p, anchor_ref)).unwrap_or(false)
            })
            .filter(|c| {
                if seen_ms.contains_key(&c.ms) {
                    false
                } else {
                    seen_ms.insert(c.ms, true);
                    true
                }
            })
            .cloned()
            .collect();
        setup_day_candles.sort_by_key(|c| c.ms);

        let mut bs: Option<Setup1Candle> = None;
        let mut break_dir: Option<String> = None;
        let mut wick_gate0: Option<f64> = None;
        let mut gate_used: Option<f64> = None;
        let mut gate_is_clean_space = false;
        let mut wick_confirm_offset: i64 = -1;
        let mut first_break: Option<Setup1Candle> = None;
        let mut first_break_dir: Option<String> = None;
        let mut first_break_by_dir: HashMap<String, Setup1Candle> = HashMap::new();
        let mut any_break = false;
        let mut last_fail: Option<serde_json::Value> = None;
        let mut prev_state = "inside".to_string();

        for c in &setup_day_candles {
            let cur_state = if c.close > zone_high {
                "above"
            } else if c.close < zone_low {
                "below"
            } else {
                "inside"
            };

            let mut dir: Option<String> = None;
            if cur_state == "above" && prev_state != "above" {
                dir = Some("up".to_string());
            } else if cur_state == "below" && prev_state != "below" {
                dir = Some("down".to_string());
            }
            prev_state = cur_state.to_string();

            let dir = match dir {
                Some(d) => d,
                None => continue,
            };

            any_break = true;

            if first_break.is_none() {
                first_break = Some(c.clone());
                first_break_dir = Some(dir.clone());
            }

            if !first_break_by_dir.contains_key(&dir) {
                first_break_by_dir.insert(dir.clone(), c.clone());
            }

            if bs.is_none() {
                let g = eval_gate(
                    c,
                    &dir,
                    &h1,
                    &h1_forward,
                    &setup_day_candles,
                    zone_high,
                    zone_low,
                    wick_lookback,
                    wick_window,
                    peak_k_val,
                    major_k_val,
                    major_lookback_val,
                    reversal_no_reclaim_val,
                    reclaim_window_val,
                    reversal_one_shot_guard_val,
                );
                if g.confirmed {
                    bs = Some(c.clone());
                    break_dir = Some(dir.clone());
                    wick_gate0 = Some(g.gate0);
                    gate_used = Some(g.used);
                    gate_is_clean_space = g.clean_space;
                    wick_confirm_offset = g.offset;
                } else {
                    last_fail = Some(serde_json::json!({
                        "dir": dir,
                        "gate0": g.gate0,
                        "used": g.used,
                        "time": c.time,
                        "close": c.close,
                        "reject": g.reject,
                    }));
                }
            }
        }

        if !any_break {
            a.final_decision = "WAIT".to_string();
            a.setup_status.reason = format!(
                "Opening zone {}-{} never closed-through the whole setup day -- genuine no-break.",
                format!("{:.2}", zone_low),
                format!("{:.2}", zone_high),
            );
            a.journal_note = "Setup 1: across the ENTIRE setup day no candle CLOSED outside the opening zone (only wicks, or price stayed inside). Genuine NO TRADE.".to_string();
            a.lesson_hint = "No zone-break close anywhere on the setup day; wick-only pokes do not count.".to_string();
            a.setup_status.opening_zone = a.opening_zone.clone();
            return Some(a);
        }

        let bs_ref = match &bs {
            Some(b) => b,
            None => {
                a.final_decision = "WAIT".to_string();
                a.setup_status.reason = "Break detected but GATE-2 failed.".to_string();
                a.journal_note = "Break detected but GATE-2 failed.".to_string();
                a.lesson_hint = "GATE-2 failed on every break.".to_string();
                a.setup_status.opening_zone = a.opening_zone.clone();
                return Some(a);
            }
        };

        let break_dir_val = break_dir.as_ref().unwrap();
        let breaksolid_line = if break_dir_val == "up" { zone_high } else { zone_low };

        let anchor_cand = first_break_by_dir
            .get(break_dir_val)
            .unwrap_or(bs_ref);

        let gate_used_val = gate_used.unwrap_or(zone_high);
        let wick_gate0_val = wick_gate0.unwrap_or(zone_high);

        let bw_note = if gate_is_clean_space {
            "No standing previous wick beyond the zona -- break is into fresh space; zone-break candle satisfies the gate.".to_string()
        } else if wick_confirm_offset == 0 {
            format!(
                "Zone break AND highest-unclosed previous-wick breaksolid in ONE candle (gate {}) = strongest continuation.",
                format!("{:.2}", gate_used_val),
            )
        } else {
            format!(
                "Zone broke first; highest-unclosed previous-wick breaksolid (gate {}) confirmed on candle #{} of {}.",
                format!("{:.2}", gate_used_val),
                wick_confirm_offset + 1,
                wick_window,
            )
        };

        let e1_anchor0 = if break_dir_val == "up" { anchor_cand.high } else { anchor_cand.low };
        let e1_anchor1 = if break_dir_val == "up" { anchor_cand.low } else { anchor_cand.high };

        let market_dir_text = if break_dir_val == "up" {
            format!(
                "Opening zone broke UP then a buy limit rests BELOW into the breaksolid pullback = break continuation (no trend filter)."
            )
        } else {
            format!(
                "Opening zone broke DOWN then a sell limit rests ABOVE into the breaksolid pullback = break continuation (no trend filter)."
            )
        };

        let anchor_relocated = anchor_cand.time != bs_ref.time;

        let e1_plan = BuildPlanInput {
            entry_id: "e1".to_string(),
            dir: break_dir_val.clone(),
            anchor0: e1_anchor0,
            anchor1: e1_anchor1,
            anchor0_time: anchor_cand.time.clone(),
            anchor1_time: anchor_cand.time.clone(),
            fill_after_time: anchor_cand.time.clone(),
            entry_method: "breaksolid_candle".to_string(),
            market_direction: market_dir_text,
            extra_e1: Some(EntryPlanExtraE1 {
                breaksolid_wick: BreaksolidWick {
                    gate_price: round2(wick_gate0_val),
                    confirmed_gate_price: round2(gate_used_val),
                    confirm_candle_offset: wick_confirm_offset,
                    confirm_candle_number: wick_confirm_offset as usize + 1,
                    window: wick_window,
                    clean_space: gate_is_clean_space,
                    note: bw_note,
                },
                breaksolid_line: round2(breaksolid_line),
                breaksolid_anchor: BreaksolidAnchor {
                    anchor_candle_time: anchor_cand.time.clone(),
                    gate_confirm_time: bs_ref.time.clone(),
                    relocated: anchor_relocated,
                    note: if anchor_relocated {
                        format!(
                            "Anchor fibo di-LOCK ke break PERTAMA searah ({}); GATE-2 confirm di candle lain ({}). Cegah re-anchor di re-break setelah harga balik ke zona.",
                            anchor_cand.time, bs_ref.time,
                        )
                    } else {
                        "Anchor = candle GATE-2 confirm (break pertama searah langsung lolos gate).".to_string()
                    },
                },
            }),
            extra_e2: None,
        };

        let mut plans: Vec<EntryPlan> = Vec::new();

        if let Some(e1) = build_plan_full(&e1_plan, &h1, &h1_forward, Some(bs_ref.ms), &pivots, pivot_enabled) {
            a.important_areas.liquidity.push(round2(gate_used_val));
            a.important_areas.fresh_area.push(round2(breaksolid_line));
            plans.push(e1);
        }

        if enable_entry_2 && bs.is_some() {
            let fb_idx = setup_day_candles.iter().position(|c| c.ms == bs_ref.ms).unwrap_or(0);
            let mut pre_win: Vec<Setup1Candle> = Vec::new();
            pre_win.push(open_candle.clone());
            pre_win.extend_from_slice(&setup_day_candles[..fb_idx]);
            let post_win = &setup_day_candles[(fb_idx + 1)..];

            if break_dir_val == "up" {
                let lows = pivot_indices(&pre_win, peak_k_val, "low");
                let (swing_low, swing_low_time) = if !lows.is_empty() {
                    let last_low_idx = *lows.last().unwrap();
                    (pre_win[last_low_idx].low, pre_win[last_low_idx].time.clone())
                } else {
                    let min_low = pre_win.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
                    (min_low, open_candle.time.clone())
                };
                let highs = pivot_indices(post_win, peak_k_val, "high");
                if !highs.is_empty() {
                    let hi = highs[0];
                    let swing_high = post_win[hi].high;
                    let swing_high_time = post_win[hi].time.clone();
                    let confirm_time = if hi + peak_k_val < post_win.len() {
                        post_win[hi + peak_k_val].time.clone()
                    } else {
                        post_win.last().unwrap().time.clone()
                    };

                    let e2_plan = BuildPlanInput {
                        entry_id: "e2".to_string(),
                        dir: "up".to_string(),
                        anchor0: swing_high,
                        anchor1: swing_low,
                        anchor0_time: swing_high_time.clone(),
                        anchor1_time: swing_low_time.clone(),
                        fill_after_time: confirm_time.clone(),
                        entry_method: "structure_swing".to_string(),
                        market_direction: "Opening zone broke UP (GATE-2 confirmed); fibo from session swing low to the post-break swing high = structure pullback buy at 0.618.".to_string(),
                        extra_e1: None,
                        extra_e2: Some(EntryPlanExtraE2 {
                            structure_swing: StructureSwing {
                                swing_low: round2(swing_low),
                                swing_low_time,
                                swing_high: round2(swing_high),
                                swing_high_time,
                                confirm_time,
                                peak_k: peak_k_val,
                                gated: true,
                            },
                            breaksolid_line: round2(zone_high),
                        }),
                    };
                    if let Some(e2) = build_plan_full(&e2_plan, &h1, &h1_forward, Some(bs_ref.ms), &pivots, pivot_enabled) {
                        plans.push(e2);
                    }
                }
            } else {
                let highs = pivot_indices(&pre_win, peak_k_val, "high");
                let (swing_high, swing_high_time) = if !highs.is_empty() {
                    let last_high_idx = *highs.last().unwrap();
                    (pre_win[last_high_idx].high, pre_win[last_high_idx].time.clone())
                } else {
                    let max_high = pre_win.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
                    (max_high, open_candle.time.clone())
                };
                let lows = pivot_indices(post_win, peak_k_val, "low");
                if !lows.is_empty() {
                    let lo = lows[0];
                    let swing_low = post_win[lo].low;
                    let swing_low_time = post_win[lo].time.clone();
                    let confirm_time = if lo + peak_k_val < post_win.len() {
                        post_win[lo + peak_k_val].time.clone()
                    } else {
                        post_win.last().unwrap().time.clone()
                    };

                    let e2_plan = BuildPlanInput {
                        entry_id: "e2".to_string(),
                        dir: "down".to_string(),
                        anchor0: swing_low,
                        anchor1: swing_high,
                        anchor0_time: swing_low_time.clone(),
                        anchor1_time: swing_high_time.clone(),
                        fill_after_time: confirm_time.clone(),
                        entry_method: "structure_swing".to_string(),
                        market_direction: "Opening zone broke DOWN (GATE-2 confirmed); fibo from session swing high to the post-break swing low = structure pullback sell at 0.618.".to_string(),
                        extra_e1: None,
                        extra_e2: Some(EntryPlanExtraE2 {
                            structure_swing: StructureSwing {
                                swing_high: round2(swing_high),
                                swing_high_time,
                                swing_low: round2(swing_low),
                                swing_low_time,
                                confirm_time,
                                peak_k: peak_k_val,
                                gated: true,
                            },
                            breaksolid_line: round2(zone_low),
                        }),
                    };
                    if let Some(e2) = build_plan_full(&e2_plan, &h1, &h1_forward, Some(bs_ref.ms), &pivots, pivot_enabled) {
                        plans.push(e2);
                    }
                }
            }
        }

        if plans.is_empty() {
            let f = last_fail.clone().unwrap_or(serde_json::json!({}));
            let f_dir = f["dir"].as_str().unwrap_or("");
            let f_gate0 = f["gate0"].as_f64();
            let f_used = f["used"].as_f64();
            let f_reject = f["reject"].as_str();
            let first_dir = first_break_dir.as_deref().unwrap_or("");

            let ratchet_str = if f_used.map(|u| u.is_finite()).unwrap_or(false) && f_used != f_gate0 {
                format!(" ratcheted to {}", format!("{:.2}", f_used.unwrap_or(0.0)))
            } else {
                String::new()
            };

            let rej_note = match f_reject {
                Some("reclaim_into_zone") => format!(
                    " [LL-002: break CLOSED back INTO the zone within {} candle(s) = reclaim/fakeout, no hold]",
                    reclaim_window_val,
                ),
                Some("one_shot_sweep_no_major") => " [LL-002: a SINGLE candle swept all minor wicks into fresh space WITHOUT sweeping a major = reversal]".to_string(),
                _ => String::new(),
            };

            let gate0_str = if f_gate0.map(|g| g.is_finite()).unwrap_or(false) {
                format!("{:.2}", f_gate0.unwrap_or(0.0))
            } else {
                "n/a".to_string()
            };

            a.final_decision = "WAIT".to_string();
            a.setup_status.reason = format!(
                "Opening zone broke {} but no fresh break passed GATE-2 (gate {}{}){} so neither E1 nor the gated E2 could form -- liquidity sweep/spike. NO TRADE.",
                if !f_dir.is_empty() { f_dir.to_uppercase() } else { first_dir.to_uppercase() },
                gate0_str,
                ratchet_str,
                rej_note,
            );
            a.journal_note = format!(
                "Setup 1: zona broke but GATE-2 failed on every break, so neither E1 nor the gated E2 fired. NO TRADE.{}",
                if let Some(r) = f_reject {
                    format!(" Reject reason: {} (LL-002 reversal guard).", r)
                } else {
                    String::new()
                },
            );
            a.lesson_hint = match f_reject {
                Some("reclaim_into_zone") => "LL-002 reclaim guard: break closed back into the zone = fakeout, no hold.".to_string(),
                Some("one_shot_sweep_no_major") => "LL-002 one-shot-sweep guard: single candle swept minors into fresh space without a major = reversal.".to_string(),
                _ => "Every zone break was a sweep that failed GATE-2 = no trade (E2 is gated too now).".to_string(),
            };

            if f_gate0.map(|g| g.is_finite()).unwrap_or(false) {
                a.important_areas.liquidity.push(round2(f_gate0.unwrap_or(0.0)));
            }
            a.setup_status.opening_zone = a.opening_zone.clone();
            return Some(a);
        }

        let learned_rules = load_learned_rules(case_dir);
        if !learned_rules.is_empty() {
            let probe = serde_json::json!({
                "final_decision": "TRADE",
                "bias": a.bias,
                "entry_plans": plans,
                "opening_zone": a.opening_zone,
            });
            let fp = signature_from_analysis(&probe, &serde_json::json!({ "anchor": open_candle.time }));

            let mut hit: Option<Value> = None;
            for r in &learned_rules {
                if rule_matches(r, &fp) {
                    hit = Some(r.clone());
                    break;
                }
            }

            if let Some(hit_rule) = hit {
                a.final_decision = "WAIT".to_string();
                a.setup_status.valid_setup = false;
                let hit_id = hit_rule["id"].as_str().unwrap_or("");
                let fp_key = fp["signature_key"].as_str().unwrap_or("");
                a.setup_status.reason = format!(
                    "Opening zone broke {} and a valid plan formed, but the case fingerprint [{}] matches learned skip-rule {} -- a pattern Ghaith already taught as a recurring pure-loss. SKIP (NO TRADE).",
                    break_dir_val.to_uppercase(),
                    fp_key,
                    hit_id,
                );
                a.setup_status.opening_zone = a.opening_zone.clone();
                a.risk_plan = RiskPlan {
                    risk_status: "skip".to_string(),
                    risk_reason: format!("Skipped by learned-rule {}; fibo/SL unchanged.", hit_id),
                };
                let rationale = hit_rule["rationale"].as_str().unwrap_or("");
                a.journal_note = format!(
                    "Recognize->Apply: the formed plan's fingerprint matched active learned-rule {} (action=skip). This condition was taught as a recurring loss, so the engine stands aside. Fibo levels and the fixed 100p SL are NOT changed -- only trade selection is affected.{}",
                    hit_id,
                    if !rationale.is_empty() { format!(" Ghaith: {}", rationale) } else { String::new() },
                );
                a.lesson_hint = format!("Skipped by learned-rule {} [{}].", hit_id, fp_key);
                a.learned_rule_applied = Some(serde_json::json!({
                    "id": hit_id,
                    "signature_key": hit_rule["signature_key"].as_str().unwrap_or(""),
                    "action": "skip",
                    "source_cases": hit_rule["source_cases"].as_array().cloned().unwrap_or_default(),
                }));
                return Some(a);
            }
        }

        let desc_parts: Vec<String> = plans
            .iter()
            .map(|p| {
                let sl_pips = ((p.entry_price - p.stop_loss).abs() / PIP).round() as i64;
                let rr = (p.take_profit - p.entry_price).abs() / ((p.entry_price - p.stop_loss).abs()).max(1e-9);
                format!(
                    "{} {} @0.618 SL {}p TP {} (RR 1:{}) [GATE-2 {}]",
                    if p.entry_id == "e1" { "E1 breaksolid-candle" } else { "E2 structure-swing" },
                    p.entry_type,
                    sl_pips,
                    format!("{:.2}", p.take_profit),
                    format!("{:.2}", rr),
                    if p.entry_id == "e1" { "breaksolid" } else { "structure" },
                )
            })
            .collect();

        a.market_context.condition = "clean".to_string();
        a.setup_status.valid_setup = true;
        a.setup_status.reason = format!(
            "Opening zone {}-{} broke; {}. [no trend filter, double-entry]",
            format!("{:.2}", zone_low),
            format!("{:.2}", zone_high),
            desc_parts.join(" + "),
        );
        a.setup_status.opening_zone = a.opening_zone.clone();
        a.risk_plan = RiskPlan {
            risk_status: "safe".to_string(),
            risk_reason: format!(
                "Fixed {}p SL; TP1 -0.55 close 50% then BE+{}p. {} resting limit(s).",
                SL_MAX_PIPS as i64,
                SL_PLUS_PIPS as i64,
                plans.len(),
            ),
        };
        a.final_decision = "TRADE".to_string();
        a.entry_plans = plans.clone();
        a.journal_note = format!(
            "Setup 1 Intraday Opening Zone (no trend filter, double-entry, both GATE-2). Opening zone (01:00) {}-{}. {}. Both limits rest at fib 0.618; SL = fixed {}p; TP1 -0.55 close 50% -> BE+{}p, runner to final TP.",
            format!("{:.2}", zone_low),
            format!("{:.2}", zone_high),
            desc_parts.join(" + "),
            SL_MAX_PIPS as i64,
            SL_PLUS_PIPS as i64,
        );
        a.lesson_hint = "E1 = gated breaksolid-candle fibo; E2 = gated structure-swing fibo (GATE-2 added). SL fixed 100p. Watch a fake break back into the zone.".to_string();

        Some(a)
    }
}
