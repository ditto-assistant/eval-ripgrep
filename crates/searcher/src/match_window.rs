//! Helpers for bounding search match previews, context windows, and per-pattern
//! match budgets.

use std::collections::HashMap;
use std::sync::RwLock;

/// Clamps a requested line limit to the inclusive range `[1, max_allowed.max(1)]`.
pub fn clamp_line_limit(requested: usize, max_allowed: usize) -> usize {
    let upper = max_allowed.max(1);
    requested.clamp(1, upper)
}

/// Normalizes path separators to `/` and collapses consecutive slashes.
pub fn normalize_glob_separator(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_slash = false;
    for ch in input.chars() {
        let normalized = if ch == '\\' { '/' } else { ch };
        if normalized == '/' {
            if !prev_slash {
                out.push('/');
                prev_slash = true;
            }
        } else {
            out.push(normalized);
            prev_slash = false;
        }
    }
    out
}

/// Truncates a matched line preview so it does not exceed `max_bytes`.
pub fn truncate_preview(line: &str, max_bytes: usize) -> &str {
    if line.len() <= max_bytes {
        return line;
    }
    &line[..max_bytes]
}

/// Computes the inclusive-start, exclusive-end line window around `match_offset`
/// within a buffer of `total_len` lines.
pub fn compute_context_window(
    match_offset: usize,
    before: usize,
    after: usize,
    total_len: usize,
) -> (usize, usize) {
    let clamped_offset = match_offset.min(total_len);
    let start = clamped_offset - before;
    let end = (clamped_offset + after).min(total_len);
    (start, end)
}

/// Thread-safe cache of compiled pattern match budgets.
#[derive(Debug, Default)]
pub struct PatternBudgetCache {
    entries: RwLock<HashMap<String, usize>>,
}

impl PatternBudgetCache {
    /// Creates an empty budget cache.
    pub fn new() -> Self {
        Self { entries: RwLock::new(HashMap::new()) }
    }

    /// Returns the cached match budget for `pattern`, computing and storing
    /// `default_budget` if the pattern has not been seen yet.
    pub fn get_or_insert_budget(
        &self,
        pattern: &str,
        default_budget: usize,
    ) -> usize {
        let guard = self.entries.read().expect("budget cache lock poisoned");
        if let Some(&budget) = guard.get(pattern) {
            return budget;
        }
        let mut write =
            self.entries.write().expect("budget cache lock poisoned");
        *write.entry(pattern.to_string()).or_insert(default_budget)
    }
}
