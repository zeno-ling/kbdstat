//! Thin I/O edge: read raw `input_event` structs from /dev/input/event*.
//! Zero-dep on purpose: the 24-byte ABI is stable on x86_64, and this avoids
//! guessing a third-party crate's API. Only press counts are recorded —
//! no timing, no ordering, no content.

use anyhow::{Context, Result};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

fn flush_every() -> Duration {
    Duration::from_secs(
        std::env::var("KBDSTAT_FLUSH_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30),
    )
}
const RESCAN_EVERY: Duration = Duration::from_secs(60);

/// Devices whose `key` capability bitmask has bit 30 (KEY_A) — real keyboards.
pub fn discover_keyboards() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let entries = match std::fs::read_dir("/sys/class/input") {
        Ok(e) => e,
        Err(_) => return out,
    };
    for e in entries.flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with("event") {
            continue;
        }
        let cap = e.path().join("device/capabilities/key");
        let Ok(mask) = std::fs::read_to_string(&cap) else {
            continue;
        };
        if has_bit(&mask, 30) {
            out.push(PathBuf::from("/dev/input").join(&*name));
        }
    }
    out
}

fn has_bit(mask: &str, bit: u32) -> bool {
    let words: Vec<u64> = mask
        .trim()
        .split(' ')
        .filter_map(|w| u64::from_str_radix(w, 16).ok())
        .collect();
    let word = bit / 64;
    let Some(idx) = words.len().checked_sub(1 + word as usize) else {
        return false;
    };
    words[idx] >> (bit % 64) & 1 == 1
}

/// One device thread: blocking-read input_events, send pressed keycodes up.
fn device_thread(path: PathBuf, tx: mpsc::Sender<u16>) -> Result<()> {
    let mut f = File::open(&path).with_context(|| format!("open {}", path.display()))?;
    let mut buf = [0u8; 24]; // struct input_event on x86_64: timeval(16) + u16 + u16 + i32
    loop {
        f.read_exact(&mut buf)?; // blocks; dies with EIO on unplug → rescan picks it up
        let (ty, code, value) = (
            u16::from_le_bytes([buf[16], buf[17]]),
            u16::from_le_bytes([buf[18], buf[19]]),
            i32::from_le_bytes([buf[20], buf[21], buf[22], buf[23]]),
        );
        if ty == 1 && value == 1 {
            tx.send(code)?;
        }
    }
}

pub fn run(state: &Path) -> Result<()> {
    let (tx, rx) = mpsc::channel::<u16>();
    spawn_devices(&tx);
    let mut store = crate::store::Store::load(state)?;
    let mut delta = std::collections::HashMap::new();
    let mut last_flush = std::time::Instant::now();
    let mut last_rescan = last_flush;
    println!(
        "kbdstat: capturing {} keyboard(s), flushing every {}s → {}",
        discover_keyboards().len(),
        flush_every().as_secs(),
        state.display()
    );
    loop {
        match rx.recv_timeout(flush_every()) {
            Ok(code) => *delta.entry(code).or_insert(0) += 1,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => anyhow::bail!("all capture threads died"),
        }
        if last_flush.elapsed() >= flush_every() && !delta.is_empty() {
            store.merge(&delta);
            delta.clear();
            store.updated = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            store.save(state)?;
            last_flush = std::time::Instant::now();
        }
        if last_rescan.elapsed() >= RESCAN_EVERY {
            spawn_devices(&tx);
            last_rescan = std::time::Instant::now();
        }
    }
}

fn spawn_devices(tx: &mpsc::Sender<u16>) {
    // rescan may re-spawn an already-running device; guard via try-open + a
    // simple registry would be over-engineering for a laptop with fixed keys —
    // instead: dedup by path against /proc self-open? Keep simple: spawn only
    // paths we have not spawned since process start.
    for p in discover_keyboards() {
        if SPAWNED.with(|s| s.borrow_mut().insert(p.clone())) {
            let tx = tx.clone();
            std::thread::spawn(move || {
                if let Err(e) = device_thread(p, tx) {
                    eprintln!("kbdstat: device thread ended: {e:#}");
                }
            });
        }
    }
}

thread_local! {
    // actually process-global set of spawned paths
    static SPAWNED: std::cell::RefCell<std::collections::HashSet<PathBuf>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}
