//! Looks for caches and build folders on the disk, and moves them to the Recycle Bin when asked.
//! Which folders count is decided in `barok_core::sweep`.
use barok_core::sweep::{classify, off_limits, protected, Found, Kind, Markers};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::PCWSTR;
use windows::Win32::UI::Shell::*;

const REPARSE_POINT: u32 = 0x400;
const OFFLINE: u32 = 0x1000;
const RECALL_ON_OPEN: u32 = 0x4_0000;
const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
/// Deeper than any project; a loop of links could never end otherwise.
const DEEPEST: usize = 24;

/// Links lead elsewhere, and files of OneDrive and the like would be downloaded: neither is entered.
fn enter(attributes: u32) -> bool {
    attributes & (REPARSE_POINT | OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) == 0
}

/// The user's folder, where projects, AppData and the caches of package managers live.
pub fn default_roots() -> Vec<String> {
    std::env::var("USERPROFILE").into_iter().collect()
}

/// How many bytes the files under `dir` hold. Links and files that are only in the cloud are not counted.
pub fn size(dir: &Path, stop: &AtomicBool) -> u64 {
    let mut total = 0u64;
    let mut todo = vec![(dir.to_path_buf(), 0usize)];
    while let Some((d, depth)) = todo.pop() {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let Ok(list) = std::fs::read_dir(&d) else { continue };
        for e in list.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if !enter(m.file_attributes()) {
                continue;
            }
            if m.is_dir() {
                if depth < DEEPEST {
                    todo.push((e.path(), depth + 1));
                }
            } else {
                total += m.len();
            }
        }
    }
    total
}

/// Every junk folder under `roots`, with its size. What is found is not entered further.
pub fn scan(roots: &[String], stop: &AtomicBool) -> Vec<Found> {
    let mut found = vec![];
    let mut todo: Vec<(PathBuf, usize)> = roots.iter().map(|r| (PathBuf::from(r), 0)).collect();
    while let Some((d, depth)) = todo.pop() {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let Ok(list) = std::fs::read_dir(&d) else { continue };
        let mut here = Markers::default();
        let mut dirs = vec![];
        for e in list.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                if enter(m.file_attributes()) {
                    dirs.push(e.path());
                }
            } else {
                here.insert(Markers::of_file(&e.file_name().to_string_lossy()));
            }
        }
        for p in dirs {
            let path = p.to_string_lossy().into_owned();
            let name = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if off_limits(&path) || matches!(name.as_str(), ".git" | "$recycle.bin" | "system volume information") {
                continue;
            }
            let inside = if matches!(name.as_str(), "venv" | ".venv" | "env" | ".env") && p.join("pyvenv.cfg").is_file() { Markers::PYVENV_CFG } else { Markers::default() };
            match classify(&path, here, inside).filter(|_| !protected(&path)) {
                Some(kind) => {
                    let bytes = size(&p, stop);
                    found.push(Found { kind, path, bytes });
                }
                None if depth < DEEPEST => todo.push((p, depth + 1)),
                None => {}
            }
        }
    }
    found
}

/// Moves one file or folder to the Recycle Bin. Windows asks first if it is too big for the bin, rather than
/// deleting it for good.
pub fn recycle(path: &Path) -> bool {
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO.0 | FOF_NOCONFIRMATION.0 | FOF_SILENT.0 | FOF_NOERRORUI.0 | FOF_WANTNUKEWARNING.0) as u16,
        ..Default::default()
    };
    unsafe { SHFileOperationW(&mut op) == 0 && !op.fAnyOperationsAborted.as_bool() }
}

/// What a clean-up did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cleaned {
    /// Bytes no longer where they were.
    pub freed: u64,
    pub moved: usize,
    /// In use, gone already, or refused.
    pub kept: usize,
}

/// Moves these folders to the Recycle Bin; of the kinds that must stay, only what is in them. Each path is
/// checked again against what counts as junk, so nothing else can be passed in by mistake.
pub fn clean(folders: &[(Kind, String)], stop: &AtomicBool) -> Cleaned {
    let mut done = Cleaned::default();
    for (kind, path) in folders {
        let p = Path::new(path);
        let parent = p.parent().map(|p| {
            let mut m = Markers::default();
            for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
                m.insert(Markers::of_file(&e.file_name().to_string_lossy()));
            }
            m
        });
        let inside = if p.join("pyvenv.cfg").is_file() { Markers::PYVENV_CFG } else { Markers::default() };
        if protected(path) || classify(path, parent.unwrap_or_default(), inside) != Some(*kind) {
            done.kept += 1;
            continue;
        }
        let items: Vec<PathBuf> = if kind.contents_only() { std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect() } else { vec![p.to_path_buf()] };
        for item in items {
            if stop.load(Ordering::Relaxed) {
                return done;
            }
            let bytes = match std::fs::symlink_metadata(&item) {
                Ok(m) if m.is_dir() && enter(m.file_attributes()) => size(&item, stop),
                Ok(m) => m.len(),
                Err(_) => continue,
            };
            if recycle(&item) && !item.exists() {
                done.freed += bytes;
                done.moved += 1;
            } else {
                done.kept += 1;
            }
        }
    }
    done
}
