//! PyO3 wrapper for the DrStone strategy engine.
//!
//! BUG-019 FIX D2 + revision R1/R5:
//! - R1: writes case-meta.json (required by all engines)
//! - R5: no default tf="all" — fail-loud when indicators["tf"] missing
//! - W1: no internal buffer, uses features["window"] directly
//! - W2: reads indicators["tf"]/["mode"]/["chain"], writes to correct TF file
//! - W3: confidence from engine (0.0 if not produced)
//! - W4: returns signal for requested TF only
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

/// R1: Write case-meta.json — required by all engines (fail-fast without it).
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

/// R4: Read signals OR trades from engine output (box engines use "trades").
fn get_signals_array(val: &serde_json::Value) -> Option<&Vec<serde_json::Value>> {
    val.get("signals")
        .or_else(|| val.get("trades"))
        .and_then(|s| s.as_array())
}

fn signal_to_py(py: Python<'_>, sig: &serde_json::Value, tf: &str) -> PyResult<PyObject> {
    let d = PyDict::new(py);
    // R4: handle both "dir" (DrStone signals) and "direction" (box engine trades).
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

        // R5: no default tf="all" — fail-loud when missing.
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

        // R1: write case-meta.json (required by all engines).
        let anchor = candles
            .last()
            .and_then(|c| c["time"].as_str())
            .unwrap_or("");
        write_case_meta(td.path(), symbol, anchor);

        let code = tf_to_code(tf);
        write_case_ohlc_for_tf(td.path(), &candles, code);

        let case_dir = td.path().to_string_lossy().to_string();

        // W2+W4: call analyze_single for requested TF only.
        let output = ghaith_engine::engines::DrStone::analyze_single(&case_dir, tf.to_uppercase().as_str());

        match output {
            Some(drstone_output) => {
                let val = serde_json::to_value(&drstone_output)
                    .unwrap_or(serde_json::Value::Null);
                let engines = val.get("engines").and_then(|e| e.as_object());
                let target_tf = tf.to_uppercase();

                // Get signals for requested TF only (W4: no cross-TF selection).
                let signals = engines
                    .and_then(|e| e.get(&target_tf))
                    .and_then(|v| get_signals_array(v));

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
    }

    #[test]
    fn tf_to_code_all_variants() {
        assert_eq!(tf_to_code("h4"), "240");
        assert_eq!(tf_to_code("H1"), "60");
        assert_eq!(tf_to_code("m30"), "30");
    }
}
