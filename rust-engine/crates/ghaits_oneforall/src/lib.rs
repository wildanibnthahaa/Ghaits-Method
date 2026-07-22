//! PyO3 wrapper for the OneForAll strategy engine.
//!
//! BUG-019 FIX D2 + revision R1/R3/R4/R5:
//! - R1: writes case-meta.json (required by all engines)
//! - R3: case-insensitive key matching for drstone (UPPERCASE) vs nakama (lowercase)
//! - R4: reads signals OR trades (box engines use "trades")
//! - R5: no default tf — fail-loud when missing
//! - W1: no internal buffer, uses features["window"] directly
//! - W3: confidence from engine (0.0 if not produced)
//! - W5: errors go to meta["error"] + stderr

use pyo3::prelude::*;
use pyo3::types::PyDict;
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

/// R1: Write case-meta.json — required by all engines.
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

/// R4: Read signals OR trades from engine output.
fn get_signals_array(val: &serde_json::Value) -> Option<&Vec<serde_json::Value>> {
    val.get("signals")
        .or_else(|| val.get("trades"))
        .and_then(|s| s.as_array())
}

fn signal_to_py(py: Python<'_>, sig: &serde_json::Value, tf: &str, engine_label: &str) -> PyResult<PyObject> {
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
    let meta = PyDict::new(py);
    meta.set_item("engine", engine_label)?;
    meta.set_item("tf", tf)?;
    meta.set_item("confidence_source", "engine_does_not_produce")?;
    d.set_item("meta", meta)?;
    Ok(d.into_any().unbind())
}

fn error_signal(py: Python<'_>, msg: &str) -> PyResult<PyObject> {
    let _ = writeln!(std::io::stderr(), "[ghaits_oneforall] ERROR: {msg}");
    let d = PyDict::new(py);
    d.set_item("side", "flat")?;
    d.set_item("confidence", 0.0f64)?;
    let meta = PyDict::new(py);
    meta.set_item("engine", "oneforall_rust")?;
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

/// R3: Find signal for a specific TF in an engines map.
/// Case-insensitive key matching — drstone keys are UPPERCASE ("H4"),
/// nakama keys are lowercase ("h4").
fn first_signal_for_tf(
    engines: &serde_json::Map<String, serde_json::Value>,
    target_tf: &str,
) -> Option<(serde_json::Value, String)> {
    let target_lower = target_tf.to_ascii_lowercase();
    for (key, result) in engines {
        // R3: case-insensitive key comparison.
        if key.to_ascii_lowercase() != target_lower {
            continue;
        }
        // R4: read signals OR trades.
        if let Some(sigs) = get_signals_array(result) {
            if let Some(sig) = sigs.first() {
                return Some((sig.clone(), key.clone()));
            }
        }
    }
    None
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

        // R5: no default tf — fail-loud when missing.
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

        // R1: write case-meta.json.
        let anchor = candles.last().and_then(|c| c["time"].as_str()).unwrap_or("");
        write_case_meta(td.path(), symbol, anchor);

        // OFA wraps DrStone + Nakama — both need candle data.
        // Write to ALL TF files (OFA's internal engines each read their own TF).
        let all_codes = [("h4", "240"), ("h1", "60"), ("m30", "30"), ("m15", "15"), ("m5", "5"), ("m1", "1")];
        for (_label, code) in &all_codes {
            write_case_ohlc_for_tf(td.path(), &candles, code);
        }

        let case_dir = td.path().to_string_lossy().to_string();

        let output = ghaith_engine::engines::OneForAll::analyze_all(&case_dir);

        match output {
            Some(ofa_output) => {
                let val = serde_json::to_value(&ofa_output)
                    .unwrap_or(serde_json::Value::Null);

                // Try DrStone engines first (keys are UPPERCASE: "H4", "H1", ...).
                if let Some(drstone) = val.get("drstone") {
                    if let Some(engines) = drstone.get("engines").and_then(|e| e.as_object()) {
                        if let Some((sig, found_tf)) = first_signal_for_tf(engines, tf) {
                            return signal_to_py(py, &sig, &found_tf, "oneforall_rust:drstone");
                        }
                    }
                }

                // Then Nakama (keys are lowercase: "h4", "h1", ...).
                if let Some(nakama) = val.get("nakama") {
                    if let Some(nakama_obj) = nakama.as_object() {
                        if let Some((sig, found_tf)) = first_signal_for_tf(nakama_obj, tf) {
                            return signal_to_py(py, &sig, &found_tf, "oneforall_rust:nakama");
                        }
                    }
                }

                // No signal found for requested TF.
                let d = PyDict::new(py);
                d.set_item("side", "flat")?;
                d.set_item("confidence", 0.0f64)?;
                let meta = PyDict::new(py);
                meta.set_item("engine", "oneforall_rust")?;
                meta.set_item("tf", tf)?;
                meta.set_item("confidence_source", "engine_does_not_produce")?;
                d.set_item("meta", meta)?;
                Ok(d.into_any().unbind())
            }
            None => error_signal(py, &format!("OneForAll engine returned None for tf={tf}")),
        }
    }
}

#[pymodule]
fn ghaits_oneforall(m: &Bound<'_, PyModule>) -> PyResult<()> {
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
    fn first_signal_case_insensitive_drstone_uppercase() {
        let mut engines = serde_json::Map::new();
        engines.insert(
            "H4".to_string(),
            serde_json::json!({"signals": [{"dir": "Buy", "sl": 1.0, "tp": 2.0}]}),
        );
        let (sig, tf) = first_signal_for_tf(&engines, "h4").unwrap();
        assert_eq!(tf, "H4");
        assert_eq!(sig["dir"], "Buy");
    }

    #[test]
    fn first_signal_case_insensitive_nakama_lowercase() {
        let mut engines = serde_json::Map::new();
        engines.insert(
            "h4".to_string(),
            serde_json::json!({"signals": [{"dir": "Sell", "sl": 1.0, "tp": 2.0}]}),
        );
        let (sig, tf) = first_signal_for_tf(&engines, "H4").unwrap();
        assert_eq!(tf, "h4");
        assert_eq!(sig["dir"], "Sell");
    }

    #[test]
    fn first_signal_reads_trades_field() {
        let mut engines = serde_json::Map::new();
        engines.insert(
            "m15".to_string(),
            serde_json::json!({"trades": [{"direction": "buy", "sl": 1.0, "tp": 2.0}]}),
        );
        let (sig, _tf) = first_signal_for_tf(&engines, "m15").unwrap();
        assert_eq!(sig["direction"], "buy");
    }

    #[test]
    fn first_signal_miss_returns_none() {
        let mut engines = serde_json::Map::new();
        engines.insert(
            "H4".to_string(),
            serde_json::json!({"signals": [{"dir": "Buy"}]}),
        );
        assert!(first_signal_for_tf(&engines, "m15").is_none());
    }
}
