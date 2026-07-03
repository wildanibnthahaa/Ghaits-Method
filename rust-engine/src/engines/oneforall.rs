use crate::engines::drstone::{DrStone, DrStoneOutput};
use crate::engines::nakama::NakamaEngine;
use serde::Serialize;
use std::collections::HashMap;

pub struct OneForAll;

#[derive(Debug, Clone, Serialize)]
pub struct OneForAllOutput {
    pub case_id: String,
    pub drstone: Option<DrStoneOutput>,
    pub nakama: HashMap<String, serde_json::Value>,
    pub total_signals: usize,
    pub generated_at: String,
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
