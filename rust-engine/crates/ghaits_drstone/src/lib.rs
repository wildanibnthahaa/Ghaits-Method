//! PyO3 wrapper for the DrStone strategy engine.

use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::fs;

const ABI_VERSION: &str = "1";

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

        let td = match tempfile::tempdir() {
            Ok(d) => d,
            Err(_) => return Ok(flat_signal(py)),
        };

        let meta = serde_json::json!({
            "symbol": self.symbol,
            "anchor": self.bars.last().and_then(|b| b["ts"].as_str()).unwrap_or(""),
        });
        let _ = fs::write(
            td.path().join("case-meta.json"),
            serde_json::to_string(&meta).unwrap_or_default(),
        );

        for tf in &["h4", "h1", "m30", "m15", "m5", "m1"] {
            let data = serde_json::json!({ "candles": self.bars });
            let _ = fs::write(
                td.path().join(format!("candles-{}.json", tf)),
                serde_json::to_string(&data).unwrap_or_default(),
            );
        }

        let case_dir = td.path().to_string_lossy().to_string();
        match ghaith_engine::engines::DrStone::analyze_all(&case_dir) {
            Some(output) => {
                let val = serde_json::to_value(&output).unwrap_or(serde_json::Value::Null);
                let sig = drstone_output_to_signal(&val);
                to_pydict(py, &sig)
            }
            None => Ok(flat_signal(py)),
        }
    }
}

fn flat_signal(py: Python<'_>) -> PyObject {
    let d = PyDict::new(py);
    let _ = d.set_item("side", "flat");
    let _ = d.set_item("confidence", 0.0f64);
    let meta = PyDict::new(py);
    let _ = meta.set_item("engine", "drstone_rust");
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
    meta.set_item("engine", "drstone_rust")?;
    d.set_item("meta", meta)?;
    Ok(d.into_any().unbind())
}

fn drstone_output_to_signal(output: &serde_json::Value) -> serde_json::Value {
    // DrStone output has engines with signals — pick the first signal from any TF
    if let Some(engines) = output["engines"].as_object() {
        for (_tf, result) in engines {
            if let Some(signals) = result["signals"].as_array() {
                if let Some(first) = signals.first() {
                    let dir = first["dir"].as_str().unwrap_or("flat");
                    let side = match dir {
                        "Buy" => "long",
                        "Sell" => "short",
                        _ => "flat",
                    };
                    return serde_json::json!({
                        "side": side,
                        "confidence": 0.8,
                        "sl": first["sl"],
                        "tp": first["tp"],
                    });
                }
            }
        }
    }
    serde_json::json!({"side": "flat", "confidence": 0.0})
}

#[pymodule]
fn ghaits_drstone(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("ABI_VERSION", ABI_VERSION)?;
    m.add_class::<Strategy>()?;
    Ok(())
}
