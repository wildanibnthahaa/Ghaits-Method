use serde::{Deserialize, Serialize};

/// Single OHLC candle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    pub time: String,
    pub ms: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

/// Swing point (high or low)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Swing {
    pub swing_type: SwingType,
    pub price: f64,
    pub idx: usize,
    pub ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SwingType {
    High,
    Low,
}

/// Direction of trade
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Direction {
    Buy,
    Sell,
}

/// Breaksolid event
#[derive(Debug, Clone)]
pub struct BreaksolidEvent {
    pub dir: Direction,
    pub level: f64,
    pub time: String,
    pub ms: i64,
    pub idx: usize,
}

/// Fresh breaksolid level with SL
#[derive(Debug, Clone)]
pub struct FreshLevel {
    pub level: f64,
    pub sl: f64,
    pub time: String,
    pub ms: i64,
    pub idx: usize,
}

/// Signal output (method file)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub dir: Direction,
    pub entry: f64,
    pub sl: f64,
    pub tp: f64,
    pub fresh: bool,
    pub time: String,
}

/// Engine output (method file)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodOutput {
    pub engine: String,
    pub symbol: String,
    pub signals: Vec<Signal>,
    pub generated_at: String,
}

/// Trade result (for backtest)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeResult {
    pub dir: Direction,
    pub entry: f64,
    pub sl: f64,
    pub tp: f64,
    pub outcome: String, // "Win", "Loss", "Open"
    pub pips: f64,
    pub entry_time: String,
    pub exit_time: Option<String>,
}

/// Backtest summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestSummary {
    pub total_levels: usize,
    pub filled: usize,
    pub win: usize,
    pub loss: usize,
    pub open: usize,
    pub win_rate: f64,
    pub net_pips: f64,
    pub avg_pips: f64,
}
