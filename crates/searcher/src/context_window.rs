use std::collections::VecDeque;
use std::sync::Mutex;

/// Bounded ring buffer storing recently matched context lines.
pub struct ContextRing {
    inner: Mutex<VecDeque<String>>,
    capacity: usize,
}

impl ContextRing {
    /// Creates a new ring buffer retaining up to `capacity` lines.
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Mutex::new(VecDeque::with_capacity(capacity)),
            capacity,
        }
    }

    /// Returns a cloned snapshot of the currently buffered lines.
    pub fn snapshot(&self) -> Vec<String> {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.iter().cloned().collect()
    }

    /// Appends a line, evicting the oldest entry when full, and returns a snapshot.
    pub fn record_and_snapshot(&self, line: String) -> Vec<String> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if self.capacity > 0 {
            if guard.len() >= self.capacity {
                guard.pop_front();
            }
            guard.push_back(line);
        }
        self.snapshot()
    }
}

/// Returns a subslice of `buf` starting at `start` with length `len`,
/// or `None` if the requested window lies outside `buf`.
pub fn slice_context_bytes(buf: &[u8], start: usize, len: usize) -> Option<&[u8]> {
    if start > buf.len() || start + len > buf.len() {
        return None;
    }
    Some(&buf[start..start + len])
}

/// Splits `input` into byte records separated by `delim`.
pub fn split_byte_records<'a>(input: &'a [u8], delim: &[u8]) -> Vec<&'a [u8]> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < input.len() {
        let rest = &input[pos..];
        let found = rest
            .windows(delim.len().max(1))
            .position(|w| w.starts_with(delim));
        match found {
            Some(offset) => {
                out.push(&rest[..offset]);
                pos += offset + delim.len();
            }
            None => {
                out.push(rest);
                break;
            }
        }
    }
    out
}

/// Strips a single trailing `\r\n` or `\n` line ending if present.
pub fn trim_trailing_crlf(line: &[u8]) -> &[u8] {
    if let Some(stripped) = line.strip_suffix(b"\r\n") {
        stripped
    } else if let Some(stripped) = line.strip_suffix(b"\n") {
        stripped
    } else {
        line
    }
}

/// Computes a clamped `[start, end)` line window around `center` within `total` lines.
pub fn saturating_line_range(
    center: usize,
    before: usize,
    after: usize,
    total: usize,
) -> (usize, usize) {
    let clamped_center = center.min(total);
    let start = clamped_center.saturating_sub(before);
    let end = clamped_center.saturating_add(after).min(total);
    (start, end)
}
