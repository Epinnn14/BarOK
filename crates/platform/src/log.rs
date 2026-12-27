//! What BarOK did, in a file of its own: `%LOCALAPPDATA%\BarOK\barok.log`, kept on this computer.
//! It says what happened and what went wrong, never a title, a name, an address or what was copied.
//! At 512 KB the file becomes `barok.old.log` and a new one starts, so at most two are kept.
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

const LIMIT: u64 = 512 * 1024;
static LOCK: Mutex<()> = Mutex::new(());

pub fn file() -> PathBuf {
    crate::util::data_dir().join("barok.log")
}

/// One line, with the local time in front. A log that cannot be written is not worth stopping for.
pub fn write(what: &str) {
    let _held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = file();
    let _ = std::fs::create_dir_all(crate::util::data_dir());
    if path.metadata().is_ok_and(|m| m.len() > LIMIT) {
        let _ = std::fs::rename(&path, path.with_extension("old.log"));
    }
    let line = format!("{}  {}\n", barok_core::date::Date::stamp(crate::util::local_now()), what.replace(['\r', '\n'], " "));
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// `log!("updated to {}", v)`: a line in the log.
#[macro_export]
macro_rules! log {
    ($($a:tt)*) => {
        $crate::log::write(&format!($($a)*))
    };
}
