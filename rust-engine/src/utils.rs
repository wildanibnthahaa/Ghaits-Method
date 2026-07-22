use crate::types::*;

/// Pip value for XAUUSD
pub const PIP: f64 = 0.10;

/// Buffer pips for SL (wick ± buffer). v0.3.0: 10.0 (was 2.0; interim 5.0 revised).
/// Price offset = BUFFER_PIPS * PIP (XAU: 10 * 0.10 = 1.00 price units).
pub const BUFFER_PIPS: f64 = 10.0;

/// Swing detection period (candles each side)
pub const SWING_PERIOD: usize = 3;

/// Fixed SL distance in pips (v2)
pub const SL_PIPS: f64 = 100.0;
pub const MAX_TOUCH: usize = 1;

/// Detect swing points in candle data
pub fn detect_swings(candles: &[Candle], period: usize) -> Vec<Swing> {
    let mut swings = Vec::new();
    
    for i in period..(candles.len() - period) {
        let h = candles[i].high;
        let l = candles[i].low;
        
        let mut is_high = true;
        let mut is_low = true;
        
        for j in 1..=period {
            if candles[i - j].high >= h || candles[i + j].high >= h {
                is_high = false;
            }
            if candles[i - j].low <= l || candles[i + j].low <= l {
                is_low = false;
            }
        }
        
        if is_high {
            swings.push(Swing {
                swing_type: SwingType::High,
                price: h,
                idx: i,
                ms: candles[i].ms,
            });
        }
        if is_low {
            swings.push(Swing {
                swing_type: SwingType::Low,
                price: l,
                idx: i,
                ms: candles[i].ms,
            });
        }
    }
    
    swings
}

/// Find nearest swing above a price
pub fn find_swing_above(swings: &[Swing], price: f64, after_idx: usize) -> Option<&Swing> {
    swings.iter()
        .filter(|s| s.swing_type == SwingType::High && s.price > price && s.idx >= after_idx)
        .min_by_key(|s| (s.price * 1000.0) as i64)
}

/// Find nearest swing below a price
pub fn find_swing_below(swings: &[Swing], price: f64, after_idx: usize) -> Option<&Swing> {
    swings.iter()
        .filter(|s| s.swing_type == SwingType::Low && s.price < price && s.idx >= after_idx)
        .max_by_key(|s| (s.price * 1000.0) as i64)
}

/// Count touches of a level after a given time
pub fn count_touches(candles: &[Candle], level: f64, after_ms: i64) -> usize {
    candles.iter()
        .filter(|c| c.ms > after_ms && c.low <= level && c.high >= level)
        .count()
}

/// Detect all breaksolid events in candle data
pub fn detect_breaksolid(candles: &[Candle]) -> Vec<BreaksolidEvent> {
    let mut events = Vec::new();
    
    for i in 1..candles.len() {
        let c = &candles[i];
        let prev = &candles[i - 1];
        
        if c.close > prev.high {
            events.push(BreaksolidEvent {
                dir: Direction::Buy,
                level: prev.high,
                time: c.time.clone(),
                ms: c.ms,
                idx: i,
            });
        } else if c.close < prev.low {
            events.push(BreaksolidEvent {
                dir: Direction::Sell,
                level: prev.low,
                time: c.time.clone(),
                ms: c.ms,
                idx: i,
            });
        }
    }
    
    events
}

/// Find fresh breaksolid level on a TF
pub fn find_fresh_level(candles: &[Candle], direction: &Direction, after_ms: i64) -> Option<FreshLevel> {
    let breaks = detect_breaksolid(candles);
    
    for b in &breaks {
        if b.dir != *direction || b.ms <= after_ms {
            continue;
        }
        
        let touches = count_touches(candles, b.level, b.ms);
        if touches == 0 {
            // Fresh! Calculate SL (wick-based for H1, fixed for H4)
            let sl = match direction {
                Direction::Buy => candles[b.idx].low - BUFFER_PIPS * PIP,
                Direction::Sell => candles[b.idx].high + BUFFER_PIPS * PIP,
            };
            
            return Some(FreshLevel {
                level: b.level,
                sl,
                time: b.time.clone(),
                ms: b.ms,
                idx: b.idx,
            });
        }
    }
    
    None
}

/// Calculate fixed SL from entry level
pub fn fixed_sl(entry: f64, direction: &Direction) -> f64 {
    match direction {
        Direction::Buy => entry - SL_PIPS * PIP,
        Direction::Sell => entry + SL_PIPS * PIP,
    }
}
