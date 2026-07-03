use crate::types::*;
use crate::utils::*;
use chrono::{Datelike, Timelike, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

const H4_PIP: f64 = 0.10;
const H4_FIB_ENTRY: f64 = 0.618;
const H4_FIB_TP1: f64 = -0.55;
const H4_SL_DOLLAR: f64 = 10.0;
const H4_SL_PLUS_DOLLAR: f64 = 0.30;
const H4_WICK_WINDOW: usize = 24;
const H4_PEAK_K: usize = 2;

const S1_PIP: f64 = 0.05;
const S1_FIB_ENTRY: f64 = 0.618;
const S1_FIB_TP1: f64 = -0.55;
const S1_SL_MIN_PIPS: f64 = 100.0;
const S1_SL_MAX_PIPS: f64 = 100.0;
const S1_SL_BUFFER_PIPS: f64 = 3.0;
const S1_SL_CAP_PRICE: f64 = 30.0 * 0.05;
const S1_PARTIAL_CLOSE_FRACTION: f64 = 0.5;
const S1_SL_PLUS_PIPS: f64 = 3.0;
const S1_LOT: f64 = 0.02;
const S1_WICK_WINDOW: usize = 24;
const S1_PEAK_K: usize = 2;
const S1_WICK_LOOKBACK: usize = 24;
const S1_ENABLE_ENTRY_2: bool = false;
const S1_REVERSAL_NO_RECLAIM: bool = false;
const S1_RECLAIM_WINDOW: usize = 6;
const S1_REVERSAL_ONE_SHOT_GUARD: bool = false;
const S1_MAJOR_K: usize = 5;
const S1_MAJOR_LOOKBACK: usize = 200;

struct BoxConfig {
    ohlc_code: &'static str,
    window_ms: i64,
    pip: f64,
    sl_dollar: f64,
    tp1_pips: f64,
    tp_final_pips: f64,
    sl_plus_pips: f64,
    confirm_window: usize,
    max_hold_ms: i64,
}

const M15_CFG: BoxConfig = BoxConfig {
    ohlc_code: "15",
    window_ms: 4 * 3600 * 1000,
    pip: 0.10,
    sl_dollar: 5.0,
    tp1_pips: 50.0,
    tp_final_pips: 100.0,
    sl_plus_pips: 3.0,
    confirm_window: 6,
    max_hold_ms: 24 * 60 * 60 * 1000,
};

const M5_CFG: BoxConfig = BoxConfig {
    ohlc_code: "5",
    window_ms: 3600 * 1000,
    pip: 0.10,
    sl_dollar: 3.0,
    tp1_pips: 30.0,
    tp_final_pips: 50.0,
    sl_plus_pips: 3.0,
    confirm_window: 6,
    max_hold_ms: 24 * 60 * 60 * 1000,
};

const M1_CFG: BoxConfig = BoxConfig {
    ohlc_code: "1",
    window_ms: 15 * 60 * 1000,
    pip: 0.10,
    sl_dollar: 3.0,
    tp1_pips: 30.0,
    tp_final_pips: 50.0,
    sl_plus_pips: 3.0,
    confirm_window: 5,
    max_hold_ms: 24 * 60 * 60 * 1000,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrStoneOutput {
    pub engines: HashMap<String, EngineResult>,
    pub total_signals: usize,
    pub generated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineResult {
    pub tf: String,
    pub signal_count: usize,
    pub signals: Vec<Signal>,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct H4WeeklyOutput {
    pub case_id: String,
    pub is_monday: bool,
    pub zone_proxy: bool,
    pub zone_lo: f64,
    pub zone_hi: f64,
    pub zone_width: f64,
    pub signals: Vec<H4SignalOut>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct H4SignalOut {
    pub dir: String,
    pub entry: f64,
    pub outcome: String,
    pub net_pips: f64,
    pub pips_a: f64,
    pub pips_b: f64,
    pub exit_label: String,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoxOutput {
    pub case_id: String,
    pub total_signals: usize,
    pub filled: usize,
    pub no_fill: usize,
    pub trades: Vec<BoxTrade>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoxTrade {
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

struct H4RawSignal {
    dir: String,
    wick_idx: usize,
    confirm_idx: usize,
}

struct BoxSignalInfo {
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

struct BoxRawSignal {
    dir: String,
    wick_idx: usize,
}

struct BoxLevels {
    entry: f64,
    sl: f64,
    tp1: f64,
    tp_final: f64,
}

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
struct PivotData {
    p: f64,
    r1: f64,
    r2: f64,
    s1: f64,
    s2: f64,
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

pub struct DrStone;

pub struct NakamaEngine;

pub struct OneForAll;

#[derive(Debug, Clone, Serialize)]
pub struct OneForAllOutput {
    pub case_id: String,
    pub drstone: Option<DrStoneOutput>,
    pub nakama: HashMap<String, serde_json::Value>,
    pub total_signals: usize,
    pub generated_at: String,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn is_weekend(ms: i64) -> bool {
    let dt = Utc.timestamp_millis_opt(ms).unwrap();
    let dow = dt.weekday();
    dow == chrono::Weekday::Sat || dow == chrono::Weekday::Sun
}

fn h4_is_monday(ms: i64) -> bool {
    let dt = Utc.timestamp_millis_opt(ms).unwrap();
    dt.weekday() == chrono::Weekday::Mon
}

fn h4_friday_close_ms(anchor_ms: i64) -> i64 {
    let dt = Utc.timestamp_millis_opt(anchor_ms).unwrap();
    let fri = dt + chrono::Duration::days(4);
    let fri_20 = fri.date_naive().and_hms_opt(20, 0, 0).unwrap();
    Utc.from_utc_datetime(&fri_20).timestamp_millis()
}

fn h4_pivot_indices(candles: &[Candle], k: usize, pivot_type: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for i in k..(candles.len() - k) {
        let mut ok = true;
        for j in (i - k)..=(i + k) {
            if j == i {
                continue;
            }
            if pivot_type == "high" {
                if candles[j].high >= candles[i].high {
                    ok = false;
                    break;
                }
            } else {
                if candles[j].low <= candles[i].low {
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

fn h4_find_zone_candle(candles: &[Candle], anchor_ms: i64) -> i64 {
    for i in 0..candles.len() {
        let t0 = candles[i].ms;
        let t1 = t0 + 4 * 3600 * 1000;
        if t0 <= anchor_ms && anchor_ms < t1 {
            return i as i64;
        }
    }
    -1
}

fn h4_find_proxy_zone(candles: &[Candle], anchor_ms: i64) -> i64 {
    let anchor_dt = Utc.timestamp_millis_opt(anchor_ms).unwrap();
    let anchor_day = anchor_dt.date_naive();
    for i in 0..candles.len() {
        let p = Utc.timestamp_millis_opt(candles[i].ms).unwrap();
        if p.date_naive() == anchor_day && p.hour() == 8 {
            return i as i64;
        }
    }
    if !candles.is_empty() {
        0
    } else {
        -1
    }
}

fn h4_detect_signals(
    candles: &[Candle],
    zone_idx: usize,
    end_idx: usize,
    zlo: f64,
    zhi: f64,
) -> Vec<H4RawSignal> {
    let mut signals = Vec::new();
    let mut pending: Vec<(usize, String)> = Vec::new();
    for i in (zone_idx + 1)..end_idx {
        for p in (0..pending.len()).rev() {
            let age = i - pending[p].0;
            if age >= H4_WICK_WINDOW {
                let ok = (pending[p].1 == "buy" && candles[i].close > zhi)
                    || (pending[p].1 == "sell" && candles[i].close < zlo);
                if ok {
                    signals.push(H4RawSignal {
                        dir: pending[p].1.clone(),
                        wick_idx: pending[p].0,
                        confirm_idx: i,
                    });
                }
                pending.remove(p);
            }
        }
        let wicks_up = candles[i].high > zhi;
        let wicks_down = candles[i].low < zlo;
        if wicks_up && wicks_down {
            continue;
        }
        if wicks_up {
            pending.push((i, "buy".to_string()));
        } else if wicks_down {
            pending.push((i, "sell".to_string()));
        }
    }
    signals
}

fn h4_load_candles(case_dir: &str) -> Option<Vec<Candle>> {
    let fwd_path = format!("{}/forward/ohlc-240.json", case_dir);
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

fn analyze_h4_weekly(case_dir: &str) -> Option<H4WeeklyOutput> {
    let meta_path = format!("{}/case-meta.json", case_dir);
    let meta_data = std::fs::read_to_string(&meta_path).ok()?;
    let meta: serde_json::Value = serde_json::from_str(&meta_data).ok()?;
    let anchor_str = meta["anchor"].as_str()?;
    let anchor_ms = chrono::DateTime::parse_from_rfc3339(anchor_str)
        .ok()?
        .timestamp_millis();

    if !h4_is_monday(anchor_ms) {
        return Some(H4WeeklyOutput {
            case_id: meta["case_id"].as_str().unwrap_or("").to_string(),
            is_monday: false,
            zone_proxy: false,
            zone_lo: 0.0,
            zone_hi: 0.0,
            zone_width: 0.0,
            signals: vec![],
        });
    }

    let candles = h4_load_candles(case_dir)?;
    if candles.is_empty() {
        return Some(H4WeeklyOutput {
            case_id: meta["case_id"].as_str().unwrap_or("").to_string(),
            is_monday: true,
            zone_proxy: false,
            zone_lo: 0.0,
            zone_hi: 0.0,
            zone_width: 0.0,
            signals: vec![],
        });
    }

    let mut zone_idx = h4_find_zone_candle(&candles, anchor_ms);
    let mut zone_proxy = false;
    if zone_idx < 0 {
        zone_idx = h4_find_proxy_zone(&candles, anchor_ms);
        zone_proxy = true;
    }
    if zone_idx < 0 || zone_idx as usize >= candles.len() {
        return Some(H4WeeklyOutput {
            case_id: meta["case_id"].as_str().unwrap_or("").to_string(),
            is_monday: true,
            zone_proxy,
            zone_lo: 0.0,
            zone_hi: 0.0,
            zone_width: 0.0,
            signals: vec![],
        });
    }

    let zlo = candles[zone_idx as usize].low;
    let zhi = candles[zone_idx as usize].high;
    let width = zhi - zlo;
    let fri_close = h4_friday_close_ms(anchor_ms);
    let mut end_idx = candles.len();
    for i in (zone_idx as usize + 1)..candles.len() {
        if candles[i].ms >= fri_close {
            end_idx = i;
            break;
        }
    }

    let signals_raw = h4_detect_signals(&candles, zone_idx as usize, end_idx, zlo, zhi);
    let highs_idx = h4_pivot_indices(&candles, H4_PEAK_K, "high");
    let lows_idx = h4_pivot_indices(&candles, H4_PEAK_K, "low");

    let mut results = Vec::new();
    for sig in &signals_raw {
        let probe_entry = if sig.dir == "buy" {
            zlo + H4_FIB_ENTRY * width
        } else {
            zhi - H4_FIB_ENTRY * width
        };
        let mut fill_idx = None;
        for i in (zone_idx as usize + 1)..end_idx {
            let k = &candles[i];
            if k.low <= probe_entry && probe_entry <= k.high {
                fill_idx = Some(i);
                break;
            }
        }
        if fill_idx.is_none() {
            results.push(H4SignalOut {
                dir: sig.dir.clone(),
                entry: round2(probe_entry),
                outcome: "NoFill".to_string(),
                net_pips: 0.0,
                pips_a: 0.0,
                pips_b: 0.0,
                exit_label: "NO_FILL".to_string(),
            });
            continue;
        }

        let fill_i = fill_idx.unwrap();
        let pivots_after = if sig.dir == "buy" {
            highs_idx
                .iter()
                .find(|&&i| i > fill_i && i < end_idx)
                .map(|&i| (i, candles[i].high))
        } else {
            lows_idx
                .iter()
                .find(|&&i| i > fill_i && i < end_idx)
                .map(|&i| (i, candles[i].low))
        };

        let entry = probe_entry;
        let mut sl = if sig.dir == "buy" {
            entry - H4_SL_DOLLAR
        } else {
            entry + H4_SL_DOLLAR
        };
        let (tp_final, tp1, use_partial) = if let Some((_, sw_price)) = pivots_after {
            let tp_f = sw_price;
            let tp_1 = if sig.dir == "buy" {
                sw_price - H4_FIB_TP1.abs() * (sw_price - entry)
            } else {
                sw_price + H4_FIB_TP1.abs() * (entry - sw_price)
            };
            let dist_final = (tp_f - entry).abs();
            let dist_tp1 = (tp_1 - entry).abs();
            (Some(tp_f), Some(tp_1), dist_tp1 < dist_final)
        } else {
            (None, None, false)
        };

        let mut partial_hit = false;
        let mut pips_a = 0.0;
        let mut pips_b = 0.0;
        let mut exit_label = "EXPIRED".to_string();

        for i in (fill_i + 1)..end_idx {
            let k = &candles[i];
            let (sl_hit, tp1_hit, tp_final_hit) = if sig.dir == "buy" {
                (
                    k.low <= sl,
                    use_partial && tp1.map_or(false, |t| k.high >= t),
                    tp_final.map_or(false, |t| k.high >= t),
                )
            } else {
                (
                    k.high >= sl,
                    use_partial && tp1.map_or(false, |t| k.low <= t),
                    tp_final.map_or(false, |t| k.low <= t),
                )
            };

            if !partial_hit {
                if sl_hit && (tp1_hit || tp_final_hit) {
                    exit_label = "LOSS_BOTH_SAME".to_string();
                    pips_a = if sig.dir == "buy" {
                        (sl - entry) / H4_PIP
                    } else {
                        (entry - sl) / H4_PIP
                    };
                    break;
                }
                if sl_hit {
                    exit_label = "LOSS".to_string();
                    pips_a = if sig.dir == "buy" {
                        (sl - entry) / H4_PIP
                    } else {
                        (entry - sl) / H4_PIP
                    };
                    break;
                }
                if use_partial && tp1_hit {
                    if tp_final_hit {
                        exit_label = "WIN_FULL".to_string();
                        pips_a = (tp1.unwrap() - entry).abs() / H4_PIP;
                        pips_b = (tp_final.unwrap() - entry).abs() / H4_PIP;
                        break;
                    }
                    partial_hit = true;
                    pips_a = if sig.dir == "buy" {
                        (tp1.unwrap() - entry) / H4_PIP
                    } else {
                        (entry - tp1.unwrap()) / H4_PIP
                    };
                    sl = if sig.dir == "buy" {
                        entry + H4_SL_PLUS_DOLLAR
                    } else {
                        entry - H4_SL_PLUS_DOLLAR
                    };
                    continue;
                }
                if tp_final_hit {
                    exit_label = "WIN_FULL".to_string();
                    pips_a = if sig.dir == "buy" {
                        (tp_final.unwrap() - entry) / H4_PIP
                    } else {
                        (entry - tp_final.unwrap()) / H4_PIP
                    };
                    break;
                }
            } else {
                if sl_hit && tp_final_hit {
                    exit_label = "WIN_PARTIAL_BOTH_SAME".to_string();
                    pips_b = if sig.dir == "buy" {
                        (sl - entry) / H4_PIP
                    } else {
                        (entry - sl) / H4_PIP
                    };
                    break;
                }
                if sl_hit {
                    exit_label = "WIN_PARTIAL".to_string();
                    pips_b = if sig.dir == "buy" {
                        (sl - entry) / H4_PIP
                    } else {
                        (entry - sl) / H4_PIP
                    };
                    break;
                }
                if tp_final_hit {
                    exit_label = "WIN_FULL".to_string();
                    pips_b = if sig.dir == "buy" {
                        (tp_final.unwrap() - entry) / H4_PIP
                    } else {
                        (entry - tp_final.unwrap()) / H4_PIP
                    };
                    break;
                }
            }
        }

        if exit_label == "EXPIRED" {
            let last_close = candles[end_idx - 1].close;
            if partial_hit {
                exit_label = "EXPIRED_POST_TP1".to_string();
            } else {
                exit_label = "EXPIRED_PRE_TP1".to_string();
            }
            pips_b = if sig.dir == "buy" {
                (last_close - entry) / H4_PIP
            } else {
                (entry - last_close) / H4_PIP
            };
        }

        let outcome = if exit_label.starts_with("WIN_FULL") {
            "WinFull"
        } else if exit_label.starts_with("WIN_PARTIAL") || exit_label == "EXPIRED_POST_TP1" {
            "WinPartial"
        } else if exit_label.starts_with("LOSS") {
            "Loss"
        } else {
            "Open"
        };

        results.push(H4SignalOut {
            dir: sig.dir.clone(),
            entry: round2(entry),
            outcome: outcome.to_string(),
            net_pips: round2(pips_a + pips_b),
            pips_a: round2(pips_a),
            pips_b: round2(pips_b),
            exit_label,
        });
    }

    Some(H4WeeklyOutput {
        case_id: meta["case_id"].as_str().unwrap_or("").to_string(),
        is_monday: true,
        zone_proxy,
        zone_lo: round2(zlo),
        zone_hi: round2(zhi),
        zone_width: round2(width),
        signals: results,
    })
}

fn s1_utc_parts(ms: i64) -> Option<UtcParts> {
    let dt = chrono::DateTime::from_timestamp_millis(ms)?;
    Some(UtcParts {
        y: dt.year(),
        mo: dt.month(),
        d: dt.day(),
        h: dt.hour(),
    })
}

fn s1_same_day(a: &UtcParts, b: &UtcParts) -> bool {
    a.y == b.y && a.mo == b.mo && a.d == b.d
}

fn s1_pivot_indices(arr: &[Setup1Candle], k: usize, pivot_type: &str) -> Vec<usize> {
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

fn s1_detect_bias(candles: &[Setup1Candle]) -> String {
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

fn s1_load_candles_from_file(path: &str) -> Vec<Setup1Candle> {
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

fn s1_load_candles(case_dir: &str, subdir: &str, code: &str) -> Vec<Setup1Candle> {
    let file = format!("{}/{}/ohlc-{}.json", case_dir, subdir, code);
    s1_load_candles_from_file(&file)
}

fn s1_load_params(case_dir: &str) -> Setup1Params {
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
    }
    .or_else(|| {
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
                    reversal_reclaim_window: v["reversal_reclaim_window"]
                        .as_u64()
                        .map(|u| u as usize),
                    reversal_one_shot_guard: v["reversal_one_shot_guard"].as_bool().map(|b| b),
                    major_k: v["major_k"].as_u64().map(|u| u as usize),
                    major_lookback: v["major_lookback"].as_u64().map(|u| u as usize),
                };
            }
        }
    }
    Setup1Params::default()
}

fn s1_load_learned_rules(case_dir: &str) -> Vec<Value> {
    let paths = [
        format!("{}/memory/learned-rules.json", case_dir),
        {
            let p = std::path::Path::new(case_dir)
                .parent()
                .and_then(|p| p.parent())
                .map(|p| p.join("memory").join("learned-rules.json"));
            p.map(|pp| pp.to_string_lossy().to_string())
                .unwrap_or_default()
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

fn s1_base_analysis() -> Setup1Output {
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

fn s1_signature_from_analysis(_probe: &Value, _opts: &Value) -> Value {
    serde_json::json!({
        "signature_key": "stub-no-match",
        "fields": {}
    })
}

fn s1_rule_matches(_rule: &Value, _fp: &Value) -> bool {
    false
}

fn s1_major_pivots_beyond(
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

fn s1_eval_gate(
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
            let closed_through = prior.iter().any(|c| c.ms > p.ms && c.close > p.high);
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
            let closed_through = prior.iter().any(|c| c.ms > p.ms && c.close < p.low);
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
        None => {
            return GateResult {
                confirmed: false,
                gate0,
                used: gate,
                offset: -1,
                clean_space,
                reject: None,
            }
        }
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
        let majors =
            s1_major_pivots_beyond(&prior, dir, zone_high, zone_low, major_k, major_lookback);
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

fn s1_pick_tp(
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
            let fwd_hi = s1_pivot_indices(&fwd_slice, S1_PEAK_K, "high");
            if !fwd_hi.is_empty() {
                cands.push((
                    "next_swing_fwd".to_string(),
                    fwd_slice[fwd_hi[0]].high,
                ));
            }
        } else {
            let fwd_lo = s1_pivot_indices(&fwd_slice, S1_PEAK_K, "low");
            if !fwd_lo.is_empty() {
                cands.push((
                    "next_swing_fwd".to_string(),
                    fwd_slice[fwd_lo[0]].low,
                ));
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
        let max_high = h1
            .iter()
            .map(|c| c.high)
            .fold(f64::NEG_INFINITY, f64::max);
        if max_high.is_finite() {
            cands.push(("previous_wick".to_string(), max_high));
        }
    } else {
        let min_low = h1
            .iter()
            .map(|c| c.low)
            .fold(f64::INFINITY, f64::min);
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
        S1_SL_CAP_PRICE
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

fn s1_pivots_from_prev_day(
    d1: &[Setup1Candle],
    anchor: &UtcParts,
    anchor_ms: i64,
) -> Option<PivotData> {
    if d1.is_empty() {
        return None;
    }
    let mut prev: Option<&Setup1Candle> = None;
    for c in d1 {
        if let Some(p) = s1_utc_parts(c.ms) {
            if !s1_same_day(&p, anchor) && c.ms < anchor_ms {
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

fn s1_build_plan_full(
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
    let entry = fp(S1_FIB_ENTRY);
    let entry_type = if dir == "up" {
        "buy_limit".to_string()
    } else {
        "sell_limit".to_string()
    };

    let swing_extreme = anchor1;
    let raw_sl_pips = (entry - swing_extreme).abs() / S1_PIP + S1_SL_BUFFER_PIPS;
    let sl_pips_eff = S1_SL_MAX_PIPS.max(S1_SL_MIN_PIPS.min(raw_sl_pips));
    let sl_dist = sl_pips_eff * S1_PIP;
    let sl_struct = if dir == "up" {
        entry - sl_dist
    } else {
        entry + sl_dist
    };

    let tp_pick = s1_pick_tp(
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
    let tp1 = round2(fp(S1_FIB_TP1));
    let d_tp1 = (tp1 - entry).abs();
    let d_final = (tp - entry).abs();
    let partial_applies = d_final > d_tp1 + 1e-9;
    let tp1_pips = (d_tp1 / S1_PIP).round() as i64;
    let sl_plus_price = round2(if dir == "up" {
        entry + S1_SL_PLUS_PIPS * S1_PIP
    } else {
        entry - S1_SL_PLUS_PIPS * S1_PIP
    });

    let partial_note = if partial_applies {
        format!(
            "TP1 at -0.55 ({}, {}p): close {}% then move SL to BE+{}p; run the rest to final TP {}.",
            format!("{:.2}", tp1),
            tp1_pips,
            (S1_PARTIAL_CLOSE_FRACTION * 100.0).round() as i64,
            S1_SL_PLUS_PIPS as i64,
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
        lot: S1_LOT,
        partial_plan: PartialPlan {
            applies: partial_applies,
            close_fraction: S1_PARTIAL_CLOSE_FRACTION,
            tp1_price: tp1,
            tp1_basis: "fibo_-0.55".to_string(),
            tp1_pips,
            sl_plus_pips: S1_SL_PLUS_PIPS,
            sl_plus_price,
            note: partial_note,
        },
        entry_basis: "fibo_0.618".to_string(),
        fibo: FiboInfo {
            direction: if dir == "up" {
                "bullish".to_string()
            } else {
                "bearish".to_string()
            },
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
                S1_SL_PLUS_PIPS as i64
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

fn analyze_setup1(case_dir: &str) -> Option<Setup1Output> {
    let params = s1_load_params(case_dir);
    let h1 = s1_load_candles(case_dir, "ohlc", "60");
    let d1 = s1_load_candles(case_dir, "ohlc", "D");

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
    let anchor = anchor_ms.and_then(|ms| s1_utc_parts(ms));
    let anchor_ms_val = anchor_ms.unwrap_or(0);

    let bias_source = if d1.len() >= 5 { &d1 } else { &h1 };
    let bias = s1_detect_bias(bias_source);

    let pivots = if !d1.is_empty() && anchor.is_some() {
        s1_pivots_from_prev_day(&d1, anchor.as_ref().unwrap(), anchor_ms_val)
    } else {
        None
    };

    let wick_window = params.wick_window;
    let wick_lookback = params.wick_lookback;
    let peak_k_val = params.peak_k;
    let major_k_val = params.major_k.unwrap_or(S1_MAJOR_K);
    let major_lookback_val = params.major_lookback.unwrap_or(S1_MAJOR_LOOKBACK);
    let enable_entry_2 = params.enable_entry_2;
    let pivot_enabled = params.pivot_enabled;
    let reversal_no_reclaim_val = params
        .reversal_no_reclaim
        .unwrap_or(S1_REVERSAL_NO_RECLAIM);
    let reclaim_window_val = params
        .reversal_reclaim_window
        .unwrap_or(S1_RECLAIM_WINDOW);
    let reversal_one_shot_guard_val = params
        .reversal_one_shot_guard
        .unwrap_or(S1_REVERSAL_ONE_SHOT_GUARD);

    let mut a = s1_base_analysis();
    a.bias = BiasInfo {
        higher_timeframe: bias.clone(),
        lower_timeframe: bias.clone(),
        r#final: bias.clone(),
    };
    a.market_context = MarketContext {
        summary: String::new(),
        trend: if bias == "sideways" {
            "ranging".to_string()
        } else {
            bias.clone()
        },
        condition: "unclear".to_string(),
    };

    if h1.is_empty() || anchor.is_none() {
        a.final_decision = "WAIT".to_string();
        a.setup_status.reason =
            "No H1 data / no anchor -- cannot define the opening zone.".to_string();
        a.journal_note =
            "Setup 1 needs the day-open 1H candle, but H1 data is missing for this case. WAIT."
                .to_string();
        a.lesson_hint = "Edge-of-dataset case with no usable H1 candles.".to_string();
        return Some(a);
    }

    let anchor_ref = anchor.as_ref().unwrap();

    let open_candle = h1.iter().find(|c| {
        if let Some(p) = s1_utc_parts(c.ms) {
            s1_same_day(&p, anchor_ref) && p.h == 1
        } else {
            false
        }
    });

    let open_candle = match open_candle {
        Some(c) => c,
        None => {
            a.final_decision = "WAIT".to_string();
            a.setup_status.reason =
                "No 01:00 day-open H1 candle on the anchor day -- opening zone undefined."
                    .to_string();
            a.journal_note =
                "Setup 1 opening zone requires the 01:00 day-open bar; not present in data. WAIT."
                    .to_string();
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

    let h1_forward = s1_load_candles(case_dir, "forward", "60");

    let mut seen_ms: HashMap<i64, bool> = HashMap::new();
    let mut setup_day_candles: Vec<Setup1Candle> = h1
        .iter()
        .chain(h1_forward.iter())
        .filter(|c| {
            c.ms > open_candle.ms
                && s1_utc_parts(c.ms)
                    .map(|p| s1_same_day(&p, anchor_ref))
                    .unwrap_or(false)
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
            let g = s1_eval_gate(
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
        a.lesson_hint =
            "No zone-break close anywhere on the setup day; wick-only pokes do not count."
                .to_string();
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
    let breaksolid_line = if break_dir_val == "up" {
        zone_high
    } else {
        zone_low
    };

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

    let e1_anchor0 = if break_dir_val == "up" {
        anchor_cand.high
    } else {
        anchor_cand.low
    };
    let e1_anchor1 = if break_dir_val == "up" {
        anchor_cand.low
    } else {
        anchor_cand.high
    };

    let market_dir_text = if break_dir_val == "up" {
        "Opening zone broke UP then a buy limit rests BELOW into the breaksolid pullback = break continuation (no trend filter).".to_string()
    } else {
        "Opening zone broke DOWN then a sell limit rests ABOVE into the breaksolid pullback = break continuation (no trend filter).".to_string()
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
                    "Anchor = candle GATE-2 confirm (break pertama searah langsung lolos gate)."
                        .to_string()
                },
            },
        }),
        extra_e2: None,
    };

    let mut plans: Vec<EntryPlan> = Vec::new();

    if let Some(e1) = s1_build_plan_full(
        &e1_plan,
        &h1,
        &h1_forward,
        Some(bs_ref.ms),
        &pivots,
        pivot_enabled,
    ) {
        a.important_areas
            .liquidity
            .push(round2(gate_used_val));
        a.important_areas
            .fresh_area
            .push(round2(breaksolid_line));
        plans.push(e1);
    }

    if enable_entry_2 && bs.is_some() {
        let fb_idx = setup_day_candles
            .iter()
            .position(|c| c.ms == bs_ref.ms)
            .unwrap_or(0);
        let mut pre_win: Vec<Setup1Candle> = Vec::new();
        pre_win.push(open_candle.clone());
        pre_win.extend_from_slice(&setup_day_candles[..fb_idx]);
        let post_win = &setup_day_candles[(fb_idx + 1)..];

        if break_dir_val == "up" {
            let lows = s1_pivot_indices(&pre_win, peak_k_val, "low");
            let (swing_low, swing_low_time) = if !lows.is_empty() {
                let last_low_idx = *lows.last().unwrap();
                (
                    pre_win[last_low_idx].low,
                    pre_win[last_low_idx].time.clone(),
                )
            } else {
                let min_low = pre_win
                    .iter()
                    .map(|c| c.low)
                    .fold(f64::INFINITY, f64::min);
                (min_low, open_candle.time.clone())
            };
            let highs = s1_pivot_indices(post_win, peak_k_val, "high");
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
                if let Some(e2) = s1_build_plan_full(
                    &e2_plan,
                    &h1,
                    &h1_forward,
                    Some(bs_ref.ms),
                    &pivots,
                    pivot_enabled,
                ) {
                    plans.push(e2);
                }
            }
        } else {
            let highs = s1_pivot_indices(&pre_win, peak_k_val, "high");
            let (swing_high, swing_high_time) = if !highs.is_empty() {
                let last_high_idx = *highs.last().unwrap();
                (
                    pre_win[last_high_idx].high,
                    pre_win[last_high_idx].time.clone(),
                )
            } else {
                let max_high = pre_win
                    .iter()
                    .map(|c| c.high)
                    .fold(f64::NEG_INFINITY, f64::max);
                (max_high, open_candle.time.clone())
            };
            let lows = s1_pivot_indices(post_win, peak_k_val, "low");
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
                if let Some(e2) = s1_build_plan_full(
                    &e2_plan,
                    &h1,
                    &h1_forward,
                    Some(bs_ref.ms),
                    &pivots,
                    pivot_enabled,
                ) {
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
            format!(
                " ratcheted to {}",
                format!("{:.2}", f_used.unwrap_or(0.0))
            )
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
            if !f_dir.is_empty() {
                f_dir.to_uppercase()
            } else {
                first_dir.to_uppercase()
            },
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
            a.important_areas
                .liquidity
                .push(round2(f_gate0.unwrap_or(0.0)));
        }
        a.setup_status.opening_zone = a.opening_zone.clone();
        return Some(a);
    }

    let learned_rules = s1_load_learned_rules(case_dir);
    if !learned_rules.is_empty() {
        let probe = serde_json::json!({
            "final_decision": "TRADE",
            "bias": a.bias,
            "entry_plans": plans,
            "opening_zone": a.opening_zone,
        });
        let fp = s1_signature_from_analysis(
            &probe,
            &serde_json::json!({ "anchor": open_candle.time }),
        );

        let mut hit: Option<Value> = None;
        for r in &learned_rules {
            if s1_rule_matches(r, &fp) {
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
                risk_reason: format!(
                    "Skipped by learned-rule {}; fibo/SL unchanged.",
                    hit_id
                ),
            };
            let rationale = hit_rule["rationale"].as_str().unwrap_or("");
            a.journal_note = format!(
                "Recognize->Apply: the formed plan's fingerprint matched active learned-rule {} (action=skip). This condition was taught as a recurring loss, so the engine stands aside. Fibo levels and the fixed 100p SL are NOT changed -- only trade selection is affected.{}",
                hit_id,
                if !rationale.is_empty() {
                    format!(" Ghaith: {}", rationale)
                } else {
                    String::new()
                },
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
            let sl_pips = ((p.entry_price - p.stop_loss).abs() / S1_PIP).round() as i64;
            let rr = (p.take_profit - p.entry_price).abs()
                / ((p.entry_price - p.stop_loss).abs()).max(1e-9);
            format!(
                "{} {} @0.618 SL {}p TP {} (RR 1:{}) [GATE-2 {}]",
                if p.entry_id == "e1" {
                    "E1 breaksolid-candle"
                } else {
                    "E2 structure-swing"
                },
                p.entry_type,
                sl_pips,
                format!("{:.2}", p.take_profit),
                format!("{:.2}", rr),
                if p.entry_id == "e1" {
                    "breaksolid"
                } else {
                    "structure"
                },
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
            S1_SL_MAX_PIPS as i64,
            S1_SL_PLUS_PIPS as i64,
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
        S1_SL_MAX_PIPS as i64,
        S1_SL_PLUS_PIPS as i64,
    );
    a.lesson_hint = "E1 = gated breaksolid-candle fibo; E2 = gated structure-swing fibo (GATE-2 added). SL fixed 100p. Watch a fake break back into the zone.".to_string();

    Some(a)
}

fn box_anchor_ms(ms: i64, window_ms: i64) -> i64 {
    let dt = Utc.timestamp_millis_opt(ms).unwrap();
    if window_ms >= 4 * 3600 * 1000 {
        let hour = (dt.hour() / 4) * 4;
        Utc.with_ymd_and_hms(dt.year(), dt.month(), dt.day(), hour, 0, 0)
            .unwrap()
            .timestamp_millis()
    } else if window_ms >= 3600 * 1000 {
        Utc.with_ymd_and_hms(dt.year(), dt.month(), dt.day(), dt.hour(), 0, 0)
            .unwrap()
            .timestamp_millis()
    } else {
        let anchor_min = (dt.minute() / 15) * 15;
        Utc.with_ymd_and_hms(dt.year(), dt.month(), dt.day(), dt.hour(), anchor_min, 0)
            .unwrap()
            .timestamp_millis()
    }
}

fn box_group_by_window(candles: &[Candle], window_ms: i64) -> HashMap<i64, Vec<Candle>> {
    let mut groups: HashMap<i64, Vec<Candle>> = HashMap::new();
    for c in candles {
        if is_weekend(c.ms) {
            continue;
        }
        let anchor = box_anchor_ms(c.ms, window_ms);
        groups.entry(anchor).or_default().push(c.clone());
    }
    groups
}

fn box_find_zone(hour_candles: &[Candle]) -> i64 {
    if hour_candles.is_empty() {
        return -1;
    }
    let first = &hour_candles[0];
    if first.high <= first.low {
        return -1;
    }
    0
}

fn box_is_spike(candle: &Candle, zlo: f64, zhi: f64) -> bool {
    candle.high > zhi && candle.low < zlo
}

fn box_detect_signals(
    hour_candles: &[Candle],
    zone_idx: usize,
    zlo: f64,
    zhi: f64,
    confirm_window: usize,
) -> Vec<BoxRawSignal> {
    let mut signals = Vec::new();
    let mut pending: Vec<(usize, String)> = Vec::new();
    for i in (zone_idx + 1)..hour_candles.len() {
        let k = &hour_candles[i];
        for p in (0..pending.len()).rev() {
            let age = i - pending[p].0;
            if age >= confirm_window {
                let ok = (pending[p].1 == "buy" && k.close > zhi)
                    || (pending[p].1 == "sell" && k.close < zlo);
                if ok {
                    signals.push(BoxRawSignal {
                        dir: pending[p].1.clone(),
                        wick_idx: pending[p].0,
                    });
                }
                pending.remove(p);
            }
        }
        if box_is_spike(k, zlo, zhi) {
            continue;
        }
        let wicks_up = k.high > zhi;
        let wicks_down = k.low < zlo;
        if wicks_up {
            pending.push((i, "buy".to_string()));
        } else if wicks_down {
            pending.push((i, "sell".to_string()));
        }
    }
    signals
}

fn box_compute_levels(sig: &BoxRawSignal, zlo: f64, zhi: f64, wick_high: f64, wick_low: f64, cfg: &BoxConfig) -> BoxLevels {
    if sig.dir == "buy" {
        let entry = wick_high + 0.618 * (zhi - wick_high);
        BoxLevels {
            entry,
            sl: entry - cfg.sl_dollar,
            tp1: entry + cfg.tp1_pips * cfg.pip,
            tp_final: entry + cfg.tp_final_pips * cfg.pip,
        }
    } else {
        let entry = wick_low + 0.618 * (zlo - wick_low);
        BoxLevels {
            entry,
            sl: entry + cfg.sl_dollar,
            tp1: entry - cfg.tp1_pips * cfg.pip,
            tp_final: entry - cfg.tp_final_pips * cfg.pip,
        }
    }
}

fn box_find_fill_idx(hour_candles: &[Candle], sig: &BoxRawSignal, entry: f64) -> Option<usize> {
    for i in (sig.wick_idx + 1)..hour_candles.len() {
        let k = &hour_candles[i];
        if k.low <= entry && entry <= k.high {
            return Some(i);
        }
    }
    None
}

fn box_find_global_idx(all_candles: &[Candle], ms: i64) -> i64 {
    let mut lo = 0i64;
    let mut hi = all_candles.len() as i64 - 1;
    while lo <= hi {
        let mid = (lo + hi) / 2;
        if all_candles[mid as usize].ms < ms {
            lo = mid + 1;
        } else if all_candles[mid as usize].ms > ms {
            hi = mid - 1;
        } else {
            return mid;
        }
    }
    -1
}

fn box_simulate(signals: &[BoxSignalInfo], all_candles: &[Candle], cfg: &BoxConfig) -> Vec<BoxTrade> {
    let mut results = Vec::new();
    for sig in signals {
        let fill_ms = all_candles[sig.fill_idx].ms;
        let max_exit_ms = fill_ms + cfg.max_hold_ms;
        let is_buy = sig.dir == "buy";
        let sl_plus = if is_buy {
            sig.entry + cfg.sl_plus_pips * cfg.pip
        } else {
            sig.entry - cfg.sl_plus_pips * cfg.pip
        };
        let mut tp1_hit = false;
        let mut exited = false;

        for i in (sig.fill_idx + 1)..all_candles.len() {
            let k = &all_candles[i];

            if !tp1_hit {
                let sl_hit = if is_buy {
                    k.low <= sig.sl
                } else {
                    k.high >= sig.sl
                };
                let tp1_hit_now = if is_buy {
                    k.high >= sig.tp1
                } else {
                    k.low <= sig.tp1
                };

                if sl_hit {
                    let pips = if is_buy {
                        (sig.sl - sig.entry) / cfg.pip
                    } else {
                        (sig.entry - sig.sl) / cfg.pip
                    };
                    results.push(BoxTrade {
                        dir: sig.dir.clone(),
                        hour_utc: sig.hour_utc.clone(),
                        wick_time: sig.wick_time.clone(),
                        fill_time: sig.fill_time.clone(),
                        zone_lo: sig.zone_lo,
                        zone_hi: sig.zone_hi,
                        entry: sig.entry,
                        sl: sig.sl,
                        tp1: sig.tp1,
                        tp_final: sig.tp_final,
                        outcome: "Loss".to_string(),
                        pips: round2(pips),
                        exit_label: "LOSS".to_string(),
                        leg: "A+B".to_string(),
                    });
                    exited = true;
                    break;
                }
                if tp1_hit_now {
                    tp1_hit = true;
                    let pips_a = if is_buy {
                        (sig.tp1 - sig.entry) / cfg.pip
                    } else {
                        (sig.entry - sig.tp1) / cfg.pip
                    };
                    results.push(BoxTrade {
                        dir: sig.dir.clone(),
                        hour_utc: sig.hour_utc.clone(),
                        wick_time: sig.wick_time.clone(),
                        fill_time: sig.fill_time.clone(),
                        zone_lo: sig.zone_lo,
                        zone_hi: sig.zone_hi,
                        entry: sig.entry,
                        sl: sig.sl,
                        tp1: sig.tp1,
                        tp_final: sig.tp_final,
                        outcome: "Win".to_string(),
                        pips: round2(pips_a),
                        exit_label: "TP1".to_string(),
                        leg: "A".to_string(),
                    });
                    let tp_final_hit = if is_buy {
                        k.high >= sig.tp_final
                    } else {
                        k.low <= sig.tp_final
                    };
                    if tp_final_hit {
                        let pips_b = if is_buy {
                            (sig.tp_final - sig.entry) / cfg.pip
                        } else {
                            (sig.entry - sig.tp_final) / cfg.pip
                        };
                        results.push(BoxTrade {
                            dir: sig.dir.clone(),
                            hour_utc: sig.hour_utc.clone(),
                            wick_time: sig.wick_time.clone(),
                            fill_time: sig.fill_time.clone(),
                            zone_lo: sig.zone_lo,
                            zone_hi: sig.zone_hi,
                            entry: sig.entry,
                            sl: sig.sl,
                            tp1: sig.tp1,
                            tp_final: sig.tp_final,
                            outcome: "Win".to_string(),
                            pips: round2(pips_b),
                            exit_label: "TP_FINAL".to_string(),
                            leg: "B".to_string(),
                        });
                        exited = true;
                        break;
                    }
                    let be_hit = if is_buy {
                        k.low <= sl_plus
                    } else {
                        k.high >= sl_plus
                    };
                    if be_hit {
                        let pips_b = if is_buy {
                            (sl_plus - sig.entry) / cfg.pip
                        } else {
                            (sig.entry - sl_plus) / cfg.pip
                        };
                        results.push(BoxTrade {
                            dir: sig.dir.clone(),
                            hour_utc: sig.hour_utc.clone(),
                            wick_time: sig.wick_time.clone(),
                            fill_time: sig.fill_time.clone(),
                            zone_lo: sig.zone_lo,
                            zone_hi: sig.zone_hi,
                            entry: sig.entry,
                            sl: sig.sl,
                            tp1: sig.tp1,
                            tp_final: sig.tp_final,
                            outcome: "Win".to_string(),
                            pips: round2(pips_b),
                            exit_label: "BE_PLUS".to_string(),
                            leg: "B".to_string(),
                        });
                        exited = true;
                        break;
                    }
                    continue;
                }
            } else {
                let tp_final_hit = if is_buy {
                    k.high >= sig.tp_final
                } else {
                    k.low <= sig.tp_final
                };
                if tp_final_hit {
                    let pips_b = if is_buy {
                        (sig.tp_final - sig.entry) / cfg.pip
                    } else {
                        (sig.entry - sig.tp_final) / cfg.pip
                    };
                    results.push(BoxTrade {
                        dir: sig.dir.clone(),
                        hour_utc: sig.hour_utc.clone(),
                        wick_time: sig.wick_time.clone(),
                        fill_time: sig.fill_time.clone(),
                        zone_lo: sig.zone_lo,
                        zone_hi: sig.zone_hi,
                        entry: sig.entry,
                        sl: sig.sl,
                        tp1: sig.tp1,
                        tp_final: sig.tp_final,
                        outcome: "Win".to_string(),
                        pips: round2(pips_b),
                        exit_label: "TP_FINAL".to_string(),
                        leg: "B".to_string(),
                    });
                    exited = true;
                    break;
                }
                let be_hit = if is_buy {
                    k.low <= sl_plus
                } else {
                    k.high >= sl_plus
                };
                if be_hit {
                    let pips_b = if is_buy {
                        (sl_plus - sig.entry) / cfg.pip
                    } else {
                        (sig.entry - sl_plus) / cfg.pip
                    };
                    results.push(BoxTrade {
                        dir: sig.dir.clone(),
                        hour_utc: sig.hour_utc.clone(),
                        wick_time: sig.wick_time.clone(),
                        fill_time: sig.fill_time.clone(),
                        zone_lo: sig.zone_lo,
                        zone_hi: sig.zone_hi,
                        entry: sig.entry,
                        sl: sig.sl,
                        tp1: sig.tp1,
                        tp_final: sig.tp_final,
                        outcome: "Win".to_string(),
                        pips: round2(pips_b),
                        exit_label: "BE_PLUS".to_string(),
                        leg: "B".to_string(),
                    });
                    exited = true;
                    break;
                }
            }

            if k.ms >= max_exit_ms {
                let last_close = k.close;
                let pips = if is_buy {
                    (last_close - sig.entry) / cfg.pip
                } else {
                    (sig.entry - last_close) / cfg.pip
                };
                let leg = if tp1_hit { "B" } else { "A+B" };
                results.push(BoxTrade {
                    dir: sig.dir.clone(),
                    hour_utc: sig.hour_utc.clone(),
                    wick_time: sig.wick_time.clone(),
                    fill_time: sig.fill_time.clone(),
                    zone_lo: sig.zone_lo,
                    zone_hi: sig.zone_hi,
                    entry: sig.entry,
                    sl: sig.sl,
                    tp1: sig.tp1,
                    tp_final: sig.tp_final,
                    outcome: "Open".to_string(),
                    pips: round2(pips),
                    exit_label: "EXPIRED_MAX_HOLD".to_string(),
                    leg: leg.to_string(),
                });
                exited = true;
                break;
            }
        }
        if !exited {
            let last_close = all_candles[all_candles.len() - 1].close;
            let pips = if is_buy {
                (last_close - sig.entry) / cfg.pip
            } else {
                (sig.entry - last_close) / cfg.pip
            };
            let leg = if tp1_hit { "B" } else { "A+B" };
            results.push(BoxTrade {
                dir: sig.dir.clone(),
                hour_utc: sig.hour_utc.clone(),
                wick_time: sig.wick_time.clone(),
                fill_time: sig.fill_time.clone(),
                zone_lo: sig.zone_lo,
                zone_hi: sig.zone_hi,
                entry: sig.entry,
                sl: sig.sl,
                tp1: sig.tp1,
                tp_final: sig.tp_final,
                outcome: "Open".to_string(),
                pips: round2(pips),
                exit_label: "EXPIRED_DATA_END".to_string(),
                leg: leg.to_string(),
            });
        }
    }
    results
}

fn box_load_candles(case_dir: &str, ohlc_code: &str) -> Option<Vec<Candle>> {
    let fwd_path = format!("{}/forward/ohlc-{}.json", case_dir, ohlc_code);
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

fn analyze_box(case_dir: &str, cfg: &BoxConfig) -> Option<BoxOutput> {
    let meta_path = format!("{}/case-meta.json", case_dir);
    let meta_data = std::fs::read_to_string(&meta_path).ok()?;
    let meta: serde_json::Value = serde_json::from_str(&meta_data).ok()?;
    let case_id = meta["case_id"].as_str().unwrap_or("").to_string();

    let all_candles = box_load_candles(case_dir, cfg.ohlc_code)?;
    if all_candles.is_empty() {
        return Some(BoxOutput {
            case_id,
            total_signals: 0,
            filled: 0,
            no_fill: 0,
            trades: vec![],
        });
    }

    let hours_map = box_group_by_window(&all_candles, cfg.window_ms);
    let mut sorted_hours: Vec<i64> = hours_map.keys().cloned().collect();
    sorted_hours.sort();

    let mut all_signals: Vec<BoxSignalInfo> = Vec::new();
    let mut no_fill_count = 0;

    for hour_anchor in &sorted_hours {
        let hour_candles = match hours_map.get(hour_anchor) {
            Some(c) => c,
            None => continue,
        };
        if hour_candles.len() < 2 {
            continue;
        }

        let zone_idx = box_find_zone(hour_candles);
        if zone_idx < 0 {
            continue;
        }
        let zlo = hour_candles[zone_idx as usize].low;
        let zhi = hour_candles[zone_idx as usize].high;
        let width = zhi - zlo;
        if width <= 0.0 {
            continue;
        }

        let signals =
            box_detect_signals(hour_candles, zone_idx as usize, zlo, zhi, cfg.confirm_window);

        for sig in &signals {
            let lv = box_compute_levels(
                sig,
                zlo,
                zhi,
                hour_candles[sig.wick_idx].high,
                hour_candles[sig.wick_idx].low,
                cfg,
            );
            let fill_idx_local = box_find_fill_idx(hour_candles, sig, lv.entry);
            if fill_idx_local.is_none() {
                no_fill_count += 1;
                continue;
            }

            let fill_ms = hour_candles[fill_idx_local.unwrap()].ms;
            let global_fill_idx = box_find_global_idx(&all_candles, fill_ms);
            if global_fill_idx < 0 {
                continue;
            }

            all_signals.push(BoxSignalInfo {
                dir: sig.dir.clone(),
                hour_utc: chrono::DateTime::from_timestamp_millis(*hour_anchor)
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_default(),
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

    let trades = box_simulate(&all_signals, &all_candles, cfg);
    let filled = all_signals.len();

    Some(BoxOutput {
        case_id,
        total_signals: filled + no_fill_count,
        filled,
        no_fill: no_fill_count,
        trades,
    })
}

fn drstone_load_candles(case_dir: &str, tf_code: &str) -> Option<Vec<Candle>> {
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

fn drstone_generate_signals(candles: &[Candle], fixed_sl: Option<f64>) -> Vec<Signal> {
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

fn drstone_backtest_engine(case_dir: &str, tf_code: &str, fixed_sl: Option<f64>) -> Option<BacktestSummary> {
    let candles = drstone_load_candles(case_dir, tf_code)?;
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

        Some(DrStoneOutput {
            engines,
            total_signals,
            generated_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    pub fn analyze_h4(case_dir: &str) -> Option<EngineResult> {
        let candles = drstone_load_candles(case_dir, "240")?;
        let signals = drstone_generate_signals(&candles, Some(100.0));
        Some(EngineResult {
            tf: "H4".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn analyze_h1(case_dir: &str) -> Option<EngineResult> {
        let candles = drstone_load_candles(case_dir, "60")?;
        let signals = drstone_generate_signals(&candles, None);
        Some(EngineResult {
            tf: "H1".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn analyze_m30(case_dir: &str) -> Option<EngineResult> {
        let candles = drstone_load_candles(case_dir, "30")?;
        let signals = drstone_generate_signals(&candles, None);
        Some(EngineResult {
            tf: "M30".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn analyze_m15(case_dir: &str) -> Option<EngineResult> {
        let candles = drstone_load_candles(case_dir, "15")?;
        let signals = drstone_generate_signals(&candles, None);
        Some(EngineResult {
            tf: "M15".to_string(),
            signal_count: signals.len(),
            signals,
        })
    }

    pub fn backtest_all(case_dir: &str) -> Option<HashMap<String, BacktestSummary>> {
        let mut results = HashMap::new();

        if let Some(s) = drstone_backtest_engine(case_dir, "240", Some(100.0)) {
            results.insert("H4".to_string(), s);
        }
        if let Some(s) = drstone_backtest_engine(case_dir, "60", None) {
            results.insert("H1".to_string(), s);
        }
        if let Some(s) = drstone_backtest_engine(case_dir, "30", None) {
            results.insert("M30".to_string(), s);
        }
        if let Some(s) = drstone_backtest_engine(case_dir, "15", None) {
            results.insert("M15".to_string(), s);
        }

        Some(results)
    }
}

impl NakamaEngine {
    pub fn analyze(case_dir: &str, tf: &str) -> Option<Value> {
        match tf {
            "h4" => analyze_h4_weekly(case_dir).map(|o| serde_json::to_value(o).unwrap()),
            "h1" => analyze_setup1(case_dir).map(|o| serde_json::to_value(o).unwrap()),
            "m15" => analyze_box(case_dir, &M15_CFG).map(|o| serde_json::to_value(o).unwrap()),
            "m5" => analyze_box(case_dir, &M5_CFG).map(|o| serde_json::to_value(o).unwrap()),
            "m1" => analyze_box(case_dir, &M1_CFG).map(|o| serde_json::to_value(o).unwrap()),
            _ => None,
        }
    }
}

impl OneForAll {
    pub fn analyze_all(case_dir: &str) -> Option<OneForAllOutput> {
        let case_id = std::path::Path::new(case_dir)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default();

        let drstone = DrStone::analyze_all(case_dir);

        let mut nakama = HashMap::new();
        for tf in &["h4", "h1", "m15", "m5", "m1"] {
            if let Some(val) = NakamaEngine::analyze(case_dir, tf) {
                nakama.insert(tf.to_string(), val);
            }
        }

        let drstone_signals = drstone.as_ref().map(|d| d.total_signals).unwrap_or(0);
        let nakama_signals: usize = nakama
            .values()
            .map(|v| {
                v.get("total_signals")
                    .or_else(|| v.get("trades"))
                    .and_then(|t| t.as_array())
                    .map(|a| a.len())
                    .or_else(|| v.get("signals").and_then(|s| s.as_array()).map(|a| a.len()))
                    .unwrap_or(0)
            })
            .sum();

        Some(OneForAllOutput {
            case_id,
            drstone,
            nakama,
            total_signals: drstone_signals + nakama_signals,
            generated_at: chrono::Utc::now().to_rfc3339(),
        })
    }
}
