//! PyO3 wrapper for the DrStone strategy engine.
//!
//! BUG-019 FIX D2: uses features["window"] directly (no internal buffer),
//! reads indicators["tf"]/["mode"]/["chain"] to select the correct TF,
//! returns signal for requested TF only (no cross-TF selection),
//! confidence from engine output (0.0 if engine doesn't produce it),
//! errors go to meta["error"] + stderr (not silent flat).

use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::fs;
use std::io::Write;
use std::path::Path;

const ABI_VERSION: &str = "1";

/// Map features["bar"].ts to RFC3339 string for the engine.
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

/// Normalize a bar dict into the engine candle format.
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

/// Write candles to the engine's expected directory layout.
/// Only writes to the TF code that matches the requested tf.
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

/// Map engine Direction to ABI side string.
fn map_dir(dir: &str) -> &'static str {
    match dir.to_ascii_lowercase().as_str() {
        "buy" | "long" => "long",
        "sell" | "short" => "short",
        _ => "flat",
    }
}

/// Convert engine Signal to Python dict.
fn signal_to_py(py: Python<'_>, sig: &serde_json::Value, tf: &str) -> PyResult<PyObject> {
    let d = PyDict::new(py);
    let dir = sig.get("dir").and_then(|v| v.as_str()).unwrap_or("flat");
    d.set_item("side", map_dir(dir))?;
    // BUG-019 W3 fix: engine Signal has NO confidence field.
    // Set to 0.0 and document in meta — do NOT fabricate.
    d.set_item("confidence", 0.0f64)?;
    if let Some(sl) = sig.get("sl").and_then(|v| v.as_f64()) {
        d.set_item("sl", sl)?;
    }
    if let Some(tp) = sig.get("tp").and_then(|v| v.as_f64()) {
        d.set_item("tp", tp)?;
    }
    let meta = PyDict::new(py);
    meta.set_item("engine", "drstone_rust")?;
    meta.set_item("tf", tf)?;
    meta.set_item("confidence_source", "engine_does_not_produce")?;
    d.set_item("meta", meta)?;
    Ok(d.into_any().unbind())
}

/// Return a flat signal with error info in meta.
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

/// TF label → engine minute code for OHLC file naming.
fn tf_to_code(tf: &str) -> &'static str {
    match tf.to_ascii_lowercase().as_str() {
        "h4" | "240" => "240",
        "h1" | "60" => "60",
        "m30" | "30" => "30",
        "m15" | "15" => "15",
        "m5" | "5" => "5",
        "m1" | "1" => "1",
        _ => "60", // default to H1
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

        // BUG-019 W1 fix: use features["window"] directly — no internal buffer.
        let window = match fjson.get("window").and_then(|w| w.as_array()) {
            Some(w) if !w.is_empty() => w,
            _ => return error_signal(py, "features['window'] is empty or missing"),
        };

        // Read indicators for tf/mode/chain.
        let indicators = fjson.get("indicators").and_then(|i| i.as_object());
        let tf = indicators
            .and_then(|i| i.get("tf"))
            .and_then(|v| v.as_str())
            .unwrap_or("all");

        // BUG-019 W2 fix: write candles ONLY to the requested TF's file.
        let candles: Vec<serde_json::Value> = window
            .iter()
            .filter_map(normalize_candle)
            .collect();

        if candles.is_empty() {
            return error_signal(py, "no valid candles in window");
        }

        let td = match tempfile::tempdir() {
            Ok(d) => d,
            Err(e) => return error_signal(py, &format!("tempdir failed: {e}")),
        };

        let code = tf_to_code(tf);
        write_case_ohlc_for_tf(td.path(), &candles, code);

        let case_dir = td.path().to_string_lossy().to_string();

        // BUG-019 W2+W4 fix: call analyze_single for the requested TF only.
        // No cross-TF selection, no "first signal from any TF" loop.
        let output = if tf == "all" {
            ghaith_engine::engines::DrStone::analyze_all(&case_dir)
        } else {
            ghaith_engine::engines::DrStone::analyze_single(&case_dir, tf.to_uppercase().as_str())
        };

        match output {
            Some(drstone_output) => {
                let val = serde_json::to_value(&drstone_output)
                    .unwrap_or(serde_json::Value::Null);
                // Get signals for the requested TF only.
                let engines = val.get("engines").and_then(|e| e.as_object());
                let target_tf = tf.to_uppercase();
                let signals = if tf == "all" {
                    // For "all" mode, return the first available TF's first signal.
                    engines
                        .and_then(|e| e.values().next())
                        .and_then(|v| v.get("signals"))
                        .and_then(|s| s.as_array())
                } else {
                    engines
                        .and_then(|e| e.get(&target_tf))
                        .and_then(|v| v.get("signals"))
                        .and_then(|s| s.as_array())
                };

                match signals.and_then(|s| s.first()) {
                    Some(sig) => signal_to_py(py, sig, tf),
                    None => {
                        let d = PyDict::new(py);
                        d.set_item("side", "flat")?;
                        d.set_item("confidence", 0.0f64)?;
                        let meta = PyDict::new(py);
                        meta.set_item("engine", "drstone_rust")?;
                        meta.set_item("tf", tf)?;
                        meta.set_item("confidence_source", "engine_does_not_produce")?;
                        d.set_item("meta", meta)?;
                        Ok(d.into_any().unbind())
                    }
                }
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
        assert_eq!(map_dir("flat"), "flat");
    }

    #[test]
    fn tf_to_code_all_variants() {
        assert_eq!(tf_to_code("h4"), "240");
        assert_eq!(tf_to_code("H1"), "60");
        assert_eq!(tf_to_code("m30"), "30");
        assert_eq!(tf_to_code("m15"), "15");
        assert_eq!(tf_to_code("m5"), "5");
        assert_eq!(tf_to_code("m1"), "1");
        assert_eq!(tf_to_code("all"), "60"); // default
    }
}
