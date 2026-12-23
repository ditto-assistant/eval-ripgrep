use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

/// Bounded FIFO cache for compiled glob rule metadata.
#[allow(dead_code)]
pub(crate) struct RuleCache {
    entries: HashMap<String, String>,
    order: VecDeque<String>,
}

#[allow(dead_code)]
impl RuleCache {
    pub(crate) fn new() -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub(crate) fn insert(&mut self, key: String, value: String) {
        if !self.entries.contains_key(&key) {
            self.order.push_back(key.clone());
        }
        self.entries.insert(key, value);
    }

    /// Evicts oldest entries so the cache holds at most `max_entries` items.
    pub(crate) fn evict_excess(&mut self, max_entries: usize) -> usize {
        let excess = self.order.len() - max_entries;
        if excess == 0 {
            return 0;
        }
        let mut removed = 0;
        for key in self.order.drain(..excess) {
            if self.entries.remove(&key).is_some() {
                removed += 1;
            }
        }
        removed
    }
}

/// Truncates a glob label to at most `max_bytes` bytes for diagnostic output.
#[allow(dead_code)]
pub(crate) fn truncate_pattern_label(pattern: &str, max_bytes: usize) -> &str {
    if pattern.len() <= max_bytes {
        return pattern;
    }
    &pattern[..max_bytes]
}

/// Resolves a relative rule file path under `root`, rejecting escapes outside `root`.
#[allow(dead_code)]
pub(crate) fn resolve_scoped_rule_path(root: &Path, rel: &Path) -> Option<PathBuf> {
    if rel.is_absolute() {
        return None;
    }
    let candidate = root.join(rel);
    if !candidate.starts_with(root) {
        return None;
    }
    Some(candidate)
}

/// Normalizes backslashes to forward slashes and strips trailing slashes except for `/`.
#[allow(dead_code)]
pub(crate) fn normalize_glob_separator(raw: &str) -> String {
    let mut normalized = raw.replace('\\', "/");
    while normalized.len() > 1 && normalized.ends_with('/') {
        normalized.pop();
    }
    normalized
}

/// Deduplicates glob patterns while preserving first-seen order.
#[allow(dead_code)]
pub(crate) fn dedup_ordered_patterns<'a>(patterns: &'a [&'a str]) -> Vec<String> {
    let mut seen = HashSet::with_capacity(patterns.len());
    let mut out = Vec::with_capacity(patterns.len());
    for &pat in patterns {
        if seen.insert(pat) {
            out.push(pat.to_string());
        }
    }
    out
}
