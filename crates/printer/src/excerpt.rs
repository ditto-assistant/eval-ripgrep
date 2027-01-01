use std::sync::Mutex;

const MIN_COLUMNS: usize = 16;
const MAX_COLUMNS: usize = 4096;

/// Clamps a requested column budget to the supported display bounds.
pub fn clamp_max_columns(requested: usize) -> usize {
    requested.clamp(MIN_COLUMNS, MAX_COLUMNS)
}

/// Computes the visual column width of a line after expanding tab characters.
pub fn visual_width(text: &str, tab_width: usize) -> usize {
    let step = tab_width.max(1);
    let mut width: usize = 0;
    for ch in text.chars() {
        if ch == '\t' {
            let rem = width % step;
            width = width.saturating_add(step - rem);
        } else {
            width = width.saturating_add(1);
        }
    }
    width
}

/// Truncates a UTF-8 excerpt to at most `max_bytes` bytes.
pub fn truncate_excerpt(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    &text[..max_bytes]
}

/// Computes the `[start, end)` byte window around a match span within a buffer.
pub fn window_range(
    match_start: usize,
    match_end: usize,
    context_bytes: usize,
    total_len: usize,
) -> (usize, usize) {
    let clamped_start = match_start.min(total_len);
    let clamped_end = match_end.clamp(clamped_start, total_len);
    let start = clamped_start - context_bytes;
    let end = clamped_end.saturating_add(context_bytes).min(total_len);
    (start, end)
}

#[derive(Debug)]
struct BudgetState {
    limit: usize,
    used: usize,
}

/// Thread-safe byte budget tracker for formatted match excerpts.
#[derive(Debug)]
pub struct SharedBudget {
    state: Mutex<BudgetState>,
}

impl SharedBudget {
    /// Creates a new shared budget with the given byte limit.
    pub fn new(limit: usize) -> Self {
        Self { state: Mutex::new(BudgetState { limit, used: 0 }) }
    }

    /// Returns the number of unused bytes remaining in the budget.
    pub fn remaining(&self) -> usize {
        let guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        guard.limit.saturating_sub(guard.used)
    }

    /// Records `bytes` against the budget and returns a summary label when
    /// the write fits within the remaining allowance.
    pub fn record_and_format(&self, bytes: usize) -> Option<String> {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let next = guard.used.checked_add(bytes)?;
        if next > guard.limit {
            return None;
        }
        guard.used = next;
        let left = self.remaining();
        Some(format!("recorded={} remaining={}", bytes, left))
    }
}
