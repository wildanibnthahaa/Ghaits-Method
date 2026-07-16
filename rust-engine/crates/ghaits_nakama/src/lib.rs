//! PyO3 wrapper for the Nakama strategy engine.
//!
//! Exposes `ghaits_nakama` as a Python module with:
//!   ABI_VERSION: str = "1"
//!   class Strategy:
//!       def on_init(self, config: dict) -> None
//!       def on_bar(self, features: dict) -> dict

use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::fs;
use std::path::Path;

const ABI_VERSION: &str = "1";

/// Timeframe label → engine OHLC minute code.
const TF_CODES: &[(&str, &str)] = &[
    ("h4", "240"),
    ("h1", "60"),
    ("m15", "15"),
    ("m5", "5"),
    ("m1", "1"),
];

#[pyclass]
struct Strategy {
    config: serde_json::Value,
    bars: Vec<serde_json::Value>,
    symbol: String,
    window_size: usize,
}

#[pymethods]
impl Strategy {
    #[new]
    fn new() -> Self {
        Strategy {
            config: serde_json::Value::Null,
            bars: Vec::new(),
            symbol: String::new(),
            window_size: 50,
        }
    }

    fn on_init(&mut self, config: &Bound<'_, PyDict>) -> PyResult<()> {
        let json: serde_json::Value = pythonize::depythonize(config)?;
        self.config = json;
        Ok(())
    }

    fn on_bar(&mut self, features: &Bound<'_, PyDict>, py: Python<'_>) -> PyResult<PyObject> {
        let fjson: serde_json::Value = pythonize::depythonize(features)?;
        self.symbol = fjson["symbol"].as_str().unwrap_or("XAUUSD").to_string();

        if let Some(bar) = fjson.get("bar") {
            self.bars.push(bar.clone());
        }

        if self.bars.len() < self.window_size {
            return Ok(flat_signal(py));
        }

        // Write accumulated bars to a temp dir in the format the engine expects
        let td = match tempfile::tempdir() {
            Ok(d) => d,
            Err(_) => return Ok(flat_signal(py)),
        };

        let candles = normalize_candles(&self.bars);
        let anchor = candles
            .last()
            .and_then(|c| c["time"].as_str())
            .unwrap_or("")
            .to_string();
        let meta = serde_json::json!({
            "symbol": self.symbol,
            "anchor": anchor,
        });
        let _ = fs::write(
            td.path().join("case-meta.json"),
            serde_json::to_string(&meta).unwrap_or_default(),
        );

        write_case_ohlc(td.path(), &candles, TF_CODES);

        let case_dir = td.path().to_string_lossy().to_string();
        match ghaith_engine::engines::NakamaEngine::analyze(&case_dir, "h4") {
            Some(output) => {
                let sig = extract_signal(&output);
                to_pydict(py, &sig)
            }
            None => Ok(flat_signal(py)),
        }
    }
}

/// Convert streaming bars (`ts` epoch seconds/ms) into engine candles (`time` RFC3339).
fn normalize_candles(bars: &[serde_json::Value]) -> Vec<serde_json::Value> {
    bars.iter()
        .filter_map(|b| {
            let time = bar_time(b)?;
            let open = b.get("open")?.as_f64()?;
            let high = b.get("high")?.as_f64()?;
            let low = b.get("low")?.as_f64()?;
            let close = b.get("close")?.as_f64()?;
            Some(serde_json::json!({
                "time": time,
                "open": open,
                "high": high,
                "low": low,
                "close": close,
            }))
        })
        .collect()
}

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
    // Match Python epoch_seconds: treat values > 1e11 as milliseconds.
    let secs = if n > 100_000_000_000 { n / 1000 } else { n };
    let dt = chrono::DateTime::from_timestamp(secs, 0)?;
    Some(dt.format("%Y-%m-%dT%H:%M:%SZ").to_string())
}

/// Engines load `{case}/ohlc/ohlc-{code}.json` and `{case}/forward/ohlc-{code}.json`.
fn write_case_ohlc(case_dir: &Path, candles: &[serde_json::Value], tf_codes: &[(&str, &str)]) {
    let ohlc_dir = case_dir.join("ohlc");
    let forward_dir = case_dir.join("forward");
    let _ = fs::create_dir_all(&ohlc_dir);
    let _ = fs::create_dir_all(&forward_dir);
    let data = serde_json::json!({ "candles": candles });
    let payload = serde_json::to_string(&data).unwrap_or_default();
    for (_tf, code) in tf_codes {
        let _ = fs::write(ohlc_dir.join(format!("ohlc-{code}.json")), &payload);
        let _ = fs::write(forward_dir.join(format!("ohlc-{code}.json")), &payload);
    }
}

fn flat_signal(py: Python<'_>) -> PyObject {
    let d = PyDict::new(py);
    let _ = d.set_item("side", "flat");
    let _ = d.set_item("confidence", 0.0f64);
    let meta = PyDict::new(py);
    let _ = meta.set_item("engine", "nakama_rust");
    let _ = d.set_item("meta", meta);
    d.into_any().unbind()
}

fn to_pydict(py: Python<'_>, sig: &serde_json::Value) -> PyResult<PyObject> {
    let d = PyDict::new(py);
    d.set_item("side", sig["side"].as_str().unwrap_or("flat"))?;
    d.set_item("confidence", sig["confidence"].as_f64().unwrap_or(0.0))?;
    if let Some(sl) = sig.get("sl").and_then(|v| v.as_f64()) {
        d.set_item("sl", sl)?;
    }
    if let Some(tp) = sig.get("tp").and_then(|v| v.as_f64()) {
        d.set_item("tp", tp)?;
    }
    let meta = PyDict::new(py);
    meta.set_item("engine", "nakama_rust")?;
    d.set_item("meta", meta)?;
    Ok(d.into_any().unbind())
}

fn extract_signal(output: &serde_json::Value) -> serde_json::Value {
    if let Some(signals) = output["signals"].as_array() {
        if let Some(first) = signals.first() {
            let dir = first["dir"].as_str().unwrap_or("flat");
            let side = map_dir_to_side(dir);
            return serde_json::json!({
                "side": side,
                "confidence": 0.8,
                "sl": first["sl"],
                "tp": first["tp"],
            });
        }
    }
    serde_json::json!({"side": "flat", "confidence": 0.0})
}

/// Map engine direction strings to the streaming ABI side values.
/// Nakama H4 uses lowercase "buy"/"sell"; DrStone serde uses "Buy"/"Sell".
fn map_dir_to_side(dir: &str) -> &'static str {
    match dir.to_ascii_lowercase().as_str() {
        "buy" | "long" => "long",
        "sell" | "short" => "short",
        _ => "flat",
    }
}

#[pymodule]
fn ghaits_nakama(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("ABI_VERSION", ABI_VERSION)?;
    m.add_class::<Strategy>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_dir_accepts_buy_sell_casing() {
        assert_eq!(map_dir_to_side("buy"), "long");
        assert_eq!(map_dir_to_side("Buy"), "long");
        assert_eq!(map_dir_to_side("BUY"), "long");
        assert_eq!(map_dir_to_side("sell"), "short");
        assert_eq!(map_dir_to_side("Sell"), "short");
        assert_eq!(map_dir_to_side("long"), "long");
        assert_eq!(map_dir_to_side("short"), "short");
        assert_eq!(map_dir_to_side("flat"), "flat");
        assert_eq!(map_dir_to_side(""), "flat");
    }

    #[test]
    fn extract_signal_maps_lowercase_buy() {
        let output = serde_json::json!({
            "signals": [{"dir": "buy", "sl": 1.0, "tp": 2.0}]
        });
        let sig = extract_signal(&output);
        assert_eq!(sig["side"], "long");
        assert_eq!(sig["confidence"], 0.8);
    }
}
