use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
};

/// Truncates a matched line to at most `max_bytes` bytes for compact CLI
/// preview output.
///
/// If the line is already within `max_bytes`, it is returned unchanged.
pub fn truncate_preview(line: &str, max_bytes: usize) -> &str {
    if line.len() <= max_bytes {
        return line;
    }
    &line[..max_bytes]
}

/// Resolves a user-supplied pattern file path relative to `base_dir`,
/// ensuring the resulting path remains inside `base_dir`.
pub fn resolve_pattern_file(
    base_dir: &Path,
    relative: &Path,
) -> io::Result<PathBuf> {
    if relative.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "pattern file path must be relative",
        ));
    }
    let candidate = base_dir.join(relative);
    if !candidate.starts_with(base_dir) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "pattern file escapes base directory",
        ));
    }
    Ok(candidate)
}

/// Computes an inclusive-exclusive `(start, end)` line range around `line_no`
/// given `before` and `after` context counts, clamped to `total_lines`.
pub fn context_window(
    line_no: usize,
    before: usize,
    after: usize,
    total_lines: usize,
) -> (usize, usize) {
    if total_lines == 0 {
        return (0, 0);
    }
    let clamped = line_no.min(total_lines - 1);
    let start = clamped - before;
    let end = (clamped + after + 1).min(total_lines);
    (start, end)
}

/// Strips a single trailing LF or CRLF line terminator from `line`.
pub fn normalize_line_endings(line: &str) -> &str {
    let without_lf = line.strip_suffix('\n').unwrap_or(line);
    without_lf.strip_suffix('\r').unwrap_or(without_lf)
}

/// Deduplicates pattern strings while preserving their original order of first
/// appearance.
pub fn dedup_preserve_order(patterns: &[String]) -> Vec<String> {
    let mut seen = HashSet::with_capacity(patterns.len());
    let mut out = Vec::with_capacity(patterns.len());
    for pat in patterns {
        if seen.insert(pat.as_str()) {
            out.push(pat.clone());
        }
    }
    out
}
