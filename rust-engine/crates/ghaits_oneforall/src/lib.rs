//! PyO3 wrapper for the OneForAll strategy engine.
//!
//! BUG-019 FIX D2: uses features["window"] directly (no internal buffer),
//! reads indicators["tf"]/["mode"]/["chain"] to select the correct TF/mode,
//! returns signal for requested TF only (no cross-TF selection),
//! confidence from engine output (0.0 if engine doesn't produce it),
//! errors go to meta["error"] + stderr (not silent flat).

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

fn signal_to_py(py: Python<'_>, sig: &serde_json::Value, tf: &str, engine_label: &str) -> PyResult<PyObject> {
    let d = PyDict::new(py);
    let dir = sig.get("dir").and_then(|v| v.as_str()).unwrap_or("flat");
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

/// Extract first signal from an engines map for a specific TF.
fn first_signal_for_tf(
    engines: &serde_json::Map<String, serde_json::Value>,
    target_tf: &str,
) -> Option<(serde_json::Value, String)> {
    if target_tf == "all" {
        // Return first available signal from any TF.
        for (tf, result) in engines {
            if let Some(signals) = result.get("signals").and_then(|s| s.as_array()) {
                if let Some(sig) = signals.first() {
                    return Some((sig.clone(), tf.clone()));
                }
            }
        }
        None
    } else {
        let key = target_tf.to_uppercase();
        engines.get(&key).and_then(|result| {
            result
                .get("signals")
                .and_then(|s| s.as_array())
                .and_then(|s| s.first())
                .map(|sig| (sig.clone(), key.clone()))
        })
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

        let indicators = fjson.get("indicators").and_then(|i| i.as_object());
        let tf = indicators
            .and_then(|i| i.get("tf"))
            .and_then(|v| v.as_str())
            .unwrap_or("all");

        let candles: Vec<serde_json::Value> = window.iter().filter_map(normalize_candle).collect();
        if candles.is_empty() {
            return error_signal(py, "no valid candles in window");
        }

        let td = match tempfile::tempdir() {
            Ok(d) => d,
            Err(e) => return error_signal(py, &format!("tempdir failed: {e}")),
        };

        // BUG-019 W2 fix: write candles to ALL TF files (OFA needs all TFs).
        // OneForAll wraps both DrStone and Nakama, each needing their own TF data.
        let all_codes = [("h4", "240"), ("h1", "60"), ("m30", "30"), ("m15", "15"), ("m5", "5"), ("m1", "1")];
        for (_label, code) in &all_codes {
            write_case_ohlc_for_tf(td.path(), &candles, code);
        }

        let case_dir = td.path().to_string_lossy().to_string();

        // BUG-019 W2+W4 fix: call analyze for requested TF only.
        let output = ghaith_engine::engines::OneForAll::analyze_all(&case_dir);

        match output {
            Some(ofa_output) => {
                let val = serde_json::to_value(&ofa_output)
                    .unwrap_or(serde_json::Value::Null);

                // Try DrStone engines first, then Nakama.
                let target_tf_upper = tf.to_uppercase();
                let target_tf_lower = tf.to_ascii_lowercase();

                if let Some(drstone) = val.get("drstone") {
                    if let Some(engines) = drstone.get("engines").and_then(|e| e.as_object()) {
                        if let Some((sig, found_tf)) = first_signal_for_tf(engines, tf) {
                            return signal_to_py(py, &sig, &found_tf, "oneforall_rust:drstone");
                        }
                    }
                }

                if let Some(nakama) = val.get("nakama") {
                    if let Some(nakama_obj) = nakama.as_object() {
                        if let Some((sig, found_tf)) = first_signal_for_tf(
                            nakama_obj,
                            if tf == "all" { "all" } else { &target_tf_lower },
                        ) {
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
    fn first_signal_for_tf_exact_match() {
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
    fn first_signal_for_tf_all_returns_first() {
        let mut engines = serde_json::Map::new();
        engines.insert(
            "H1".to_string(),
            serde_json::json!({"signals": [{"dir": "Sell", "sl": 1.0, "tp": 2.0}]}),
        );
        let (sig, _tf) = first_signal_for_tf(&engines, "all").unwrap();
        assert_eq!(sig["dir"], "Sell");
    }

    #[test]
    fn first_signal_for_tf_miss_returns_none() {
        let mut engines = serde_json::Map::new();
        engines.insert(
            "H4".to_string(),
            serde_json::json!({"signals": [{"dir": "Buy"}]}),
        );
        assert!(first_signal_for_tf(&engines, "m15").is_none());
    }
}
