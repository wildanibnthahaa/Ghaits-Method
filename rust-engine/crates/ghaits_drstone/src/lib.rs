//! PyO3 wrapper for the DrStone strategy engine.
//!
//! BUG-019 FIX D2 + revision R1/R5 + v0.2.0 + v0.3.0:
//! - R1: writes case-meta.json (required by all engines)
//! - R5: no default tf="all" — fail-loud when indicators["tf"] missing
//! - W1: no internal buffer, uses features["window"] directly
//! - W2: reads indicators["tf"]/["mode"]/["chain"], writes to correct TF file
//! - W3: confidence from engine (0.0 if not produced)
//! - W4: returns signal for requested TF only
//! - W5: errors go to meta["error"] + stderr
//! - v0.2.0: entry/fresh/time passthrough, signals list, contract_version=2
//! - v0.3.0: BUFFER_PIPS 2→10 (SL wick offset only; formula unchanged; owner final)

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::fs;
use std::io::Write;
use std::path::Path;

const ABI_VERSION: &str = "1";

fn bar_time(bar: &serde_json::Value) -> Option<String> {
    if let Some(s) = bar.get("time").and_then(|v| v.as_str()) {
        return Some(s.to_string());
    }
    if let Some(s) = bar.get("ts").and_then(|v| v.as_str()) {
        return Some(s.to_string());
    }
    let n = bar
        .get("ts")
        .and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)))?;
    let secs = if n > 100_000_000_000 { n / 1000 } else { n };
    let dt = chrono::DateTime::from_timestamp(secs, 0)?;
    Some(dt.format("%Y-%m-%dT%H:%M:%SZ").to_string())
}

fn normalize_candle(bar: &serde_json::Value) -> Option<serde_json::Value> {
    let time = bar_time(bar)?;
    let open = bar.get("open")?.as_f64()?;
    let high = bar.get("high")?.as_f64()?;
    let low = bar.get("low")?.as_f64()?;
    let close = bar.get("close")?.as_f64()?;
    Some(serde_json::json!({
        "time": time, "open": open, "high": high, "low": low, "close": close,
    }))
}

fn write_case_meta(case_dir: &Path, symbol: &str, anchor: &str) {
    let meta = serde_json::json!({ "symbol": symbol, "anchor": anchor });
    let _ = fs::write(
        case_dir.join("case-meta.json"),
        serde_json::to_string(&meta).unwrap_or_default(),
    );
}

fn write_case_ohlc_for_tf(case_dir: &Path, candles: &[serde_json::Value], tf_code: &str) {
    let ohlc_dir = case_dir.join("ohlc");
    let forward_dir = case_dir.join("forward");
    let _ = fs::create_dir_all(&ohlc_dir);
    let _ = fs::create_dir_all(&forward_dir);
    let data = serde_json::json!({ "candles": candles });
    let payload = serde_json::to_string(&data).unwrap_or_default();
    let _ = fs::write(ohlc_dir.join(format!("ohlc-{tf_code}.json")), &payload);
    let _ = fs::write(forward_dir.join(format!("ohlc-{tf_code}.json")), &payload);
}

fn map_dir(dir: &str) -> &'static str {
    match dir.to_ascii_lowercase().as_str() {
        "buy" | "long" => "long",
        "sell" | "short" => "short",
        _ => "flat",
    }
}

fn get_signals_array(val: &serde_json::Value) -> Option<&Vec<serde_json::Value>> {
    val.get("signals")
        .or_else(|| val.get("trades"))
        .and_then(|s| s.as_array())
}

fn signal_to_py(py: Python<'_>, sig: &serde_json::Value, tf: &str) -> PyResult<PyObject> {
    let d = PyDict::new(py);
    let dir = sig
        .get("dir")
        .or_else(|| sig.get("direction"))
        .and_then(|v| v.as_str())
        .unwrap_or("flat");
    d.set_item("side", map_dir(dir))?;
    d.set_item("confidence", 0.0f64)?;
    if let Some(sl) = sig.get("sl").and_then(|v| v.as_f64()) {
        d.set_item("sl", sl)?;
    }
    if let Some(tp) = sig.get("tp").and_then(|v| v.as_f64()) {
        d.set_item("tp", tp)?;
    }
    // v0.2.0: passthrough core Signal fields
    if let Some(entry) = sig.get("entry").and_then(|v| v.as_f64()) {
        d.set_item("entry", entry)?;
    }
    d.set_item("fresh", sig.get("fresh").and_then(|v| v.as_bool()).unwrap_or(false))?;
    d.set_item("time", sig.get("time").and_then(|v| v.as_str()).unwrap_or(""))?;
    let meta = PyDict::new(py);
    meta.set_item("engine", "drstone_rust")?;
    meta.set_item("tf", tf)?;
    meta.set_item("confidence_source", "engine_does_not_produce")?;
    d.set_item("meta", meta)?;
    Ok(d.into_any().unbind())
}

fn error_signal(py: Python<'_>, msg: &str) -> PyResult<PyObject> {
    let _ = writeln!(std::io::stderr(), "[ghaits_drstone] ERROR: {msg}");
    let d = PyDict::new(py);
    d.set_item("side", "flat")?;
    d.set_item("confidence", 0.0f64)?;
    let meta = PyDict::new(py);
    meta.set_item("engine", "drstone_rust")?;
    meta.set_item("error", msg)?;
    d.set_item("meta", meta)?;
    Ok(d.into_any().unbind())
}

fn tf_to_code(tf: &str) -> &'static str {
    match tf.to_ascii_lowercase().as_str() {
        "h4" | "240" => "240",
        "h1" | "60" => "60",
        "m30" | "30" => "30",
        "m15" | "15" => "15",
        "m5" | "5" => "5",
        "m1" | "1" => "1",
        _ => "60",
    }
}

#[pyclass]
struct Strategy;

#[pymethods]
impl Strategy {
    #[new]
    fn new() -> Self {
        Strategy
    }

    fn on_init(&self, _config: &Bound<'_, PyDict>) -> PyResult<()> {
        Ok(())
    }

    fn on_bar(&self, features: &Bound<'_, PyDict>, py: Python<'_>) -> PyResult<PyObject> {
        let fjson: serde_json::Value = pythonize::depythonize(features)?;

        let window = match fjson.get("window").and_then(|w| w.as_array()) {
            Some(w) if !w.is_empty() => w,
            _ => return error_signal(py, "features['window'] is empty or missing"),
        };

        let symbol = fjson.get("symbol").and_then(|v| v.as_str()).unwrap_or("XAUUSD");
        let indicators = fjson.get("indicators").and_then(|i| i.as_object());

        let tf = match indicators.and_then(|i| i.get("tf")).and_then(|v| v.as_str()) {
            Some(t) => t,
            None => return error_signal(py, "indicators['tf'] missing — cannot determine TF"),
        };

        let candles: Vec<serde_json::Value> = window.iter().filter_map(normalize_candle).collect();
        if candles.is_empty() {
            return error_signal(py, "no valid candles in window");
        }

        let td = match tempfile::tempdir() {
            Ok(d) => d,
            Err(e) => return error_signal(py, &format!("tempdir failed: {e}")),
        };

        let anchor = candles.last().and_then(|c| c["time"].as_str()).unwrap_or("");
        write_case_meta(td.path(), symbol, anchor);

        let code = tf_to_code(tf);
        write_case_ohlc_for_tf(td.path(), &candles, code);

        let case_dir = td.path().to_string_lossy().to_string();
        let output = ghaith_engine::engines::DrStone::analyze_single(&case_dir, tf.to_uppercase().as_str());

        match output {
            Some(drstone_output) => {
                let val = serde_json::to_value(&drstone_output).unwrap_or(serde_json::Value::Null);
                let engines = val.get("engines").and_then(|e| e.as_object());
                let target_tf = tf.to_uppercase();
                let signals = engines.and_then(|e| e.get(&target_tf)).and_then(|v| get_signals_array(v));

                let d = PyDict::new(py);
                match signals.and_then(|s| s.first()) {
                    Some(sig) => {
                        let first = signal_to_py(py, sig, tf)?;
                        let first_dict = first.downcast_bound::<PyDict>(py)?;
                        for (k, v) in first_dict.iter() {
                            d.set_item(k, v)?;
                        }
                    }
                    None => {
                        d.set_item("side", "flat")?;
                        d.set_item("confidence", 0.0f64)?;
                        let meta = PyDict::new(py);
                        meta.set_item("engine", "drstone_rust")?;
                        meta.set_item("tf", tf)?;
                        meta.set_item("confidence_source", "engine_does_not_produce")?;
                        d.set_item("meta", meta)?;
                    }
                }

                let signals_list = PyList::empty(py);
                if let Some(sigs) = signals {
                    for sig in sigs.iter() {
                        let py_sig = signal_to_py(py, sig, tf)?;
                        signals_list.append(py_sig)?;
                    }
                }
                d.set_item("signals", signals_list)?;
                d.set_item("contract_version", 2u32)?;

                Ok(d.into_any().unbind())
            }
            None => error_signal(py, &format!("DrStone engine returned None for tf={tf}")),
        }
    }
}

#[pymodule]
fn ghaits_drstone(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("ABI_VERSION", ABI_VERSION)?;
    m.add_class::<Strategy>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_dir_casing() {
        assert_eq!(map_dir("Buy"), "long");
        assert_eq!(map_dir("sell"), "short");
    }

    #[test]
    fn tf_to_code_all_variants() {
        assert_eq!(tf_to_code("h4"), "240");
        assert_eq!(tf_to_code("H1"), "60");
        assert_eq!(tf_to_code("m30"), "30");
    }

    // --- v0.2.0 regression: breaksolid orientation ---
    // 15-candle fixtures. SWING_PERIOD=3 needs len >= 7 for swings.
    // close = (open + high + low) / 3.0

    fn buy_fixture() -> Vec<ghaith_engine::types::Candle> {
        // Index 7: high=110 (prev candle)
        // Index 8: close=115 > prev.high=110 -> Buy breaksolid at level=110
        // Index 9: swing low (low=102, neighbors have higher lows)
        // Index 10: swing high (high=125, neighbors have lower highs)
        let data: &[(f64, f64, f64)] = &[
            (100.0, 105.0, 95.0),  // 0
            (104.0, 108.0, 100.0), // 1
            (106.0, 110.0, 102.0), // 2
            (108.0, 107.0, 103.0), // 3
            (104.0, 106.0, 100.0), // 4
            (102.0, 108.0, 98.0),  // 5
            (106.0, 110.0, 104.0), // 6
            (108.0, 110.0, 106.0), // 7: high=110
            (111.0, 118.0, 109.0), // 8: BUY at level=110, low=109 -> SL=109-BUFFER*PIP
            (116.0, 120.0, 102.0), // 9: swing low (low=102)
            (120.0, 125.0, 118.0), // 10: swing high (high=125) -> TP
            (122.0, 123.0, 116.0), // 11
            (118.0, 121.0, 114.0), // 12
            (120.0, 122.0, 118.0), // 13
            (124.0, 126.0, 122.0), // 14
        ];
        data.iter()
            .enumerate()
            .map(|(i, &(open, high, low))| ghaith_engine::types::Candle {
                time: format!("2026-01-01T{:02}:00:00Z", i),
                ms: 1735689600000 + (i as i64) * 3600000,
                open,
                high,
                low,
                close: (open + high + low) / 3.0,
            })
            .collect()
    }

    fn sell_fixture() -> Vec<ghaith_engine::types::Candle> {
        // Index 7: low=198 (prev candle)
        // Index 8: close=193 < prev.low=198 -> Sell breaksolid at level=198
        // Index 9: swing high (high=206)
        // Index 10: swing low (low=178) -> TP
        let data: &[(f64, f64, f64)] = &[
            (200.0, 210.0, 190.0), // 0
            (205.0, 208.0, 195.0), // 1
            (202.0, 206.0, 192.0), // 2
            (200.0, 204.0, 196.0), // 3
            (202.0, 210.0, 198.0), // 4
            (208.0, 212.0, 204.0), // 5
            (206.0, 210.0, 200.0), // 6
            (204.0, 208.0, 198.0), // 7: low=198
            (196.0, 200.0, 185.0), // 8: SELL at level=198, high=200 -> SL=200+BUFFER*PIP
            (190.0, 206.0, 182.0), // 9: swing high (high=206)
            (186.0, 190.0, 178.0), // 10: swing low (low=178) -> TP
            (184.0, 188.0, 180.0), // 11
            (186.0, 192.0, 182.0), // 12
            (188.0, 194.0, 184.0), // 13
            (190.0, 196.0, 186.0), // 14
        ];
        data.iter()
            .enumerate()
            .map(|(i, &(open, high, low))| ghaith_engine::types::Candle {
                time: format!("2026-01-01T{:02}:00:00Z", i),
                ms: 1735689600000 + (i as i64) * 3600000,
                open,
                high,
                low,
                close: (open + high + low) / 3.0,
            })
            .collect()
    }

    #[test]
    fn breaksolid_buy_orientation() {
        let candles = buy_fixture();
        let breaks = ghaith_engine::utils::detect_breaksolid(&candles);
        let buy_breaks: Vec<_> = breaks.iter().filter(|b| b.dir == ghaith_engine::types::Direction::Buy).collect();
        assert!(!buy_breaks.is_empty(), "should detect Buy breaksolid");
        assert_eq!(buy_breaks[0].level, 110.0, "Buy level should be prev.high=110");

        let signals = ghaith_engine::engines::drstone::generate_signals(&candles, None);
        let buy_sig = signals.iter().find(|s| s.dir == ghaith_engine::types::Direction::Buy);
        assert!(buy_sig.is_some(), "should have a Buy signal, got {:?}", signals.iter().map(|s| (format!("{:?}", s.dir), s.entry)).collect::<Vec<_>>());
        let sig = buy_sig.unwrap();
        assert_eq!(sig.entry, 110.0, "entry should be the broken level (prev.high)");
        assert!(sig.sl < sig.entry, "Buy SL ({}) must be below entry ({})", sig.sl, sig.entry);
        assert!(sig.tp > sig.entry, "Buy TP ({}) must be above entry ({})", sig.tp, sig.entry);
    }

    #[test]
    fn breaksolid_sell_orientation() {
        let candles = sell_fixture();
        let breaks = ghaith_engine::utils::detect_breaksolid(&candles);
        let sell_breaks: Vec<_> = breaks.iter().filter(|b| b.dir == ghaith_engine::types::Direction::Sell).collect();
        assert!(!sell_breaks.is_empty(), "should detect Sell breaksolid");
        assert_eq!(sell_breaks[0].level, 198.0, "Sell level should be prev.low=198");

        let signals = ghaith_engine::engines::drstone::generate_signals(&candles, None);
        let sell_sig = signals.iter().find(|s| s.dir == ghaith_engine::types::Direction::Sell);
        assert!(sell_sig.is_some(), "should have a Sell signal");
        let sig = sell_sig.unwrap();
        assert_eq!(sig.entry, 198.0, "entry should be the broken level (prev.low)");
        assert!(sig.tp < sig.entry, "Sell TP ({}) must be below entry ({})", sig.tp, sig.entry);
        assert!(sig.sl > sig.entry, "Sell SL ({}) must be above entry ({})", sig.sl, sig.entry);
    }

    /// v0.3.0: Buy SL = trigger-candle wick low − 10 pips (BUFFER_PIPS * PIP).
    #[test]
    fn buy_sl_is_wick_low_minus_ten_pips() {
        use ghaith_engine::utils::{BUFFER_PIPS, PIP};
        assert!((BUFFER_PIPS - 10.0).abs() < 1e-12, "BUFFER_PIPS must be 10.0");
        assert!((PIP - 0.10).abs() < 1e-12, "PIP must be 0.10 for XAUUSD");

        let candles = buy_fixture();
        // Break candle idx=8 has low=109.0
        let wick_low = candles[8].low;
        let expected_sl = wick_low - BUFFER_PIPS * PIP; // 109.0 - 1.00 = 108.0

        let signals = ghaith_engine::engines::drstone::generate_signals(&candles, None);
        let buy_sig = signals
            .iter()
            .find(|s| s.dir == ghaith_engine::types::Direction::Buy && (s.entry - 110.0).abs() < 1e-9)
            .expect("Buy signal at 110");
        assert!(
            (buy_sig.sl - expected_sl).abs() < 1e-9,
            "Buy SL {} != wick_low - 10pip {} (wick_low={})",
            buy_sig.sl,
            expected_sl,
            wick_low
        );
    }

    /// v0.3.0: Sell SL = trigger-candle wick high + 10 pips (BUFFER_PIPS * PIP).
    #[test]
    fn sell_sl_is_wick_high_plus_ten_pips() {
        use ghaith_engine::utils::{BUFFER_PIPS, PIP};
        assert!((BUFFER_PIPS - 10.0).abs() < 1e-12);

        let candles = sell_fixture();
        // Break candle idx=8 has high=200.0
        let wick_high = candles[8].high;
        let expected_sl = wick_high + BUFFER_PIPS * PIP; // 200.0 + 1.00 = 201.0

        let signals = ghaith_engine::engines::drstone::generate_signals(&candles, None);
        let sell_sig = signals
            .iter()
            .find(|s| s.dir == ghaith_engine::types::Direction::Sell && (s.entry - 198.0).abs() < 1e-9)
            .expect("Sell signal at 198");
        assert!(
            (sell_sig.sl - expected_sl).abs() < 1e-9,
            "Sell SL {} != wick_high + 10pip {} (wick_high={})",
            sell_sig.sl,
            expected_sl,
            wick_high
        );
    }

    #[test]
    fn fresh_level_detection() {
        // Test count_touches directly — the core fresh detection primitive.
        // Level 110 formed at t=01:00. Candles at t=02:00 and t=03:00 do NOT touch.
        // Candle at t=04:00 touches (low=108 <= 110 <= high=115).
        let candles = vec![
            ghaith_engine::types::Candle {
                time: "2026-01-01T00:00:00Z".into(),
                ms: 1735689600000,
                open: 100.0, high: 105.0, low: 95.0, close: 102.0,
            },
            ghaith_engine::types::Candle {
                time: "2026-01-01T01:00:00Z".into(),
                ms: 1735693200000,
                open: 106.0, high: 115.0, low: 104.0, close: 112.0,
            },
            ghaith_engine::types::Candle {
                time: "2026-01-01T02:00:00Z".into(),
                ms: 1735696800000,
                open: 112.0, high: 118.0, low: 111.0, close: 115.0, // low=111 > 110: no touch
            },
            ghaith_engine::types::Candle {
                time: "2026-01-01T03:00:00Z".into(),
                ms: 1735700400000,
                open: 115.0, high: 120.0, low: 112.0, close: 118.0, // low=112 > 110: no touch
            },
            ghaith_engine::types::Candle {
                time: "2026-01-01T04:00:00Z".into(),
                ms: 1735704000000,
                open: 113.0, high: 115.0, low: 108.0, close: 112.0, // low=108 <= 110: TOUCH
            },
        ];

        let level = 110.0f64;
        let after_ms = 1735693200000; // after candle at t=01:00

        // No touch yet (candles 2,3 only — both have low > 110).
        let touches_no_touch = ghaith_engine::utils::count_touches(&candles[..4], level, after_ms);
        assert_eq!(touches_no_touch, 0, "should be 0 touches before candle 4");

        // With candle 4 (low=108 <= 110): 1 touch.
        let touches_with_touch = ghaith_engine::utils::count_touches(&candles, level, after_ms);
        assert_eq!(touches_with_touch, 1, "should be 1 touch after candle 4");

        // Full integration: fresh flag in Signal.
        // Use a fixture where breaksolid at index 8 has no subsequent touch.
        let base = buy_fixture();
        let signals = ghaith_engine::engines::drstone::generate_signals(&base, None);
        let buy_sig = signals.iter().find(|s| s.dir == ghaith_engine::types::Direction::Buy);
        if let Some(sig) = buy_sig {
            // If a signal exists, check fresh based on count_touches.
            let touches = ghaith_engine::utils::count_touches(
                &base, sig.entry,
                base[8].ms, // after breaksolid candle
            );
            assert_eq!(sig.fresh, touches == 0, "fresh flag must match count_touches==0");
        }
    }

    #[test]
    fn signals_list_has_required_fields() {
        let candles = buy_fixture();
        let signals = ghaith_engine::engines::drstone::generate_signals(&candles, None);
        assert!(signals.len() >= 1, "should produce at least 1 signal");
        for sig in &signals {
            assert!(sig.entry > 0.0, "entry must be positive");
            assert!(sig.sl > 0.0, "sl must be positive");
            assert!(sig.tp > 0.0, "tp must be positive");
            assert!(!sig.time.is_empty(), "time must not be empty");
        }
    }
}
