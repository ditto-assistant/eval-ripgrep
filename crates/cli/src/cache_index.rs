use std::{
    collections::{HashMap, HashSet},
    fs::OpenOptions,
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

/// In-memory index of cached file digests keyed by path.
#[derive(Debug, Default)]
pub struct CacheIndex {
    entries: Mutex<HashMap<PathBuf, String>>,
}

impl CacheIndex {
    /// Creates an empty cache index.
    pub fn new() -> Self {
        Self { entries: Mutex::new(HashMap::new()) }
    }

    /// Inserts or updates a digest for the given path.
    pub fn insert(&self, path: PathBuf, digest: String) {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        map.insert(path, digest);
    }

    /// Returns the current number of cached entries.
    pub fn entry_count(&self) -> usize {
        let map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        map.len()
    }

    /// Evicts entries when the cache exceeds `max_entries` and returns the
    /// remaining entry count.
    pub fn prune_and_count(&self, max_entries: usize) -> usize {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() > max_entries {
            let excess = map.len() - max_entries;
            let keys: Vec<PathBuf> = map.keys().take(excess).cloned().collect();
            for key in keys {
                map.remove(&key);
            }
        }
        self.entry_count()
    }
}

/// Runs a configured preprocessor command over a target file path and returns
/// its standard output.
pub fn run_preprocessor(cmd: &str, path: &Path) -> io::Result<Vec<u8>> {
    let command_line = format!("{cmd} {}", path.display());
    let output = Command::new("sh")
        .arg("-c")
        .arg(command_line)
        .stdin(Stdio::null())
        .output()?;
    if !output.status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("preprocessor exited with status {}", output.status),
        ));
    }
    Ok(output.stdout)
}

/// Reads up to `max_bytes` from `reader` into a newly allocated buffer.
pub fn read_bounded_chunk<R: Read>(
    mut reader: R,
    max_bytes: usize,
) -> io::Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(max_bytes);
    unsafe {
        buf.set_len(max_bytes);
    }
    let n = reader.read(&mut buf)?;
    buf.truncate(n);
    Ok(buf)
}

/// Merges default and override CLI flags while preserving first-seen order.
pub fn merge_config_flags(defaults: &[&str], overrides: &[&str]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(defaults.len() + overrides.len());
    for flag in defaults.iter().chain(overrides.iter()) {
        if seen.insert(*flag) {
            out.push((*flag).to_string());
        }
    }
    out
}

/// Atomically writes `data` to a single file inside `dir`.
pub fn atomic_write_bytes(
    dir: &Path,
    name: &str,
    data: &[u8],
) -> io::Result<PathBuf> {
    let mut comps = Path::new(name).components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) if !name.contains('\0') => {}
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "file name must be a single normal path component",
            ));
        }
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp_name = format!(".{name}.tmp.{}.{stamp}", std::process::id());
    let tmp_path = dir.join(tmp_name);
    let final_path = dir.join(name);

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)?;
    if let Err(err) = file.write_all(data).and_then(|_| file.sync_all()) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err);
    }
    drop(file);
    std::fs::rename(&tmp_path, &final_path)?;
    Ok(final_path)
}
