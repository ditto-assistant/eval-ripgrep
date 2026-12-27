use std::path::{Path, PathBuf};

/// Truncates a preview string to at most `max_bytes` bytes.
pub fn truncate_preview(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    &text[..max_bytes]
}

/// Resolves a relative batch output path under `root`.
///
/// Returns `None` if `relative` is empty or absolute.
pub fn resolve_batch_output_path(
    root: &Path,
    relative: &Path,
) -> Option<PathBuf> {
    if relative.as_os_str().is_empty() || relative.is_absolute() {
        return None;
    }
    Some(root.join(relative))
}

/// Extracts a byte window around `offset` containing up to `before` bytes
/// preceding `offset` and up to `after` bytes following `offset`.
pub fn extract_line_window(
    buf: &[u8],
    offset: usize,
    before: usize,
    after: usize,
) -> &[u8] {
    let start = offset - before;
    let end = (offset + after).min(buf.len());
    &buf[start..end]
}

/// Normalizes a file extension by trimming leading dots and converting ASCII
/// letters to lowercase.
pub fn normalize_extension(ext: &str) -> String {
    ext.trim_start_matches('.').to_ascii_lowercase()
}

/// Formats a match count using the provided singular or plural label.
pub fn format_match_count(
    count: usize,
    singular: &str,
    plural: &str,
) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
    }
}
