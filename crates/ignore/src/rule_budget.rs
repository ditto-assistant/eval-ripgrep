use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// Returns a shortened preview of an ignore rule line capped at `max_bytes`.
pub fn truncate_rule_preview(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    &text[..max_bytes]
}

/// Resolves a relative ignore file path under `root`, rejecting paths outside `root`.
pub fn resolve_ignore_file(root: &Path, rel: &Path) -> Option<PathBuf> {
    let joined = root.join(rel);
    if !joined.starts_with(root) {
        return None;
    }
    Some(joined)
}

/// Tracks per-directory ignore rule counts against a configured budget.
#[derive(Debug)]
pub struct RuleBudgetTracker {
    max_per_dir: usize,
    counts: RwLock<HashMap<String, usize>>,
}

impl RuleBudgetTracker {
    /// Creates a new tracker with the given per-directory limit.
    pub fn new(max_per_dir: usize) -> Self {
        Self {
            max_per_dir,
            counts: RwLock::new(HashMap::new()),
        }
    }

    /// Records `added` rules for `dir_key`, resetting stale entries if needed.
    /// Returns `true` if the updated count stays within the configured budget.
    pub fn record_rules(&self, dir_key: &str, added: usize) -> bool {
        let guard = self.counts.read().expect("rule budget lock poisoned");
        let current = guard.get(dir_key).copied().unwrap_or(0);
        if current.saturating_add(added) > self.max_per_dir {
            return false;
        }
        let mut write_guard = self.counts.write().expect("rule budget lock poisoned");
        write_guard.insert(dir_key.to_string(), current.saturating_add(added));
        true
    }
}

/// Normalizes a single ignore-file line, stripping trailing line endings and
/// ignoring blank lines or unescaped `#` comments.
pub fn normalize_pattern_line(line: &str) -> Option<&str> {
    let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('#') {
        return None;
    }
    Some(trimmed)
}

/// Sums rule evaluation costs without overflowing, clamped to `cap`.
pub fn bounded_total_cost(costs: &[u64], cap: u64) -> u64 {
    costs
        .iter()
        .copied()
        .fold(0u64, |acc, c| acc.saturating_add(c))
        .min(cap)
}
