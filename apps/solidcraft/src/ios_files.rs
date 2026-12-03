//! Files on iPadOS, where rfd has no dialogs (docs/ios.md).
//!
//! Open, Import, Save and Choose folder show the system's document picker
//! (`ios_document_picker`). The Library's folder is SolidCraft's in iCloud Drive when the build has
//! one and iCloud is on, else the app's Documents folder, which the Files app shows under
//! On My iPad › SolidCraft (`UIFileSharingEnabled` and `LSSupportsOpeningDocumentsInPlace` in the
//! Info.plist). A program can't be picked: that answer is a cancel.
//!
//! What was picked stays reachable in later runs through bookmarks, kept with the app's settings.
//! Finding the iCloud folder, resolving bookmarks and asking for downloads can wait on the network,
//! so they run on threads.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use objc2_foundation::{NSFileManager, NSString, NSURL};
use serde::{Deserialize, Serialize};
use serde_json::json;
use solidcraft_ui_egui::{Services, SolveApp, documents};

use crate::ios_document_picker;

/// Picked files and folders remembered.
const MAX_PICKED: usize = 64;
/// Largest record file read.
const MAX_RECORD_BYTES: u64 = 4 << 20;
/// How long the launch waits for bookmarks; the rest still resolve afterwards.
const RESOLVE_WAIT: Duration = Duration::from_secs(3);
/// How long an opened design may take to come down from iCloud.
const DOWNLOAD_WAIT: Duration = Duration::from_secs(120);
/// Entries looked at when asking iCloud for the designs, and folders deep.
const MAX_ENTRIES: usize = 2000;
const MAX_DEPTH: usize = 4;

/// The Library has been pointed at Documents once this run (when it had no folder of its own).
static LIBRARY_SET: AtomicBool = AtomicBool::new(false);
/// The Library has been pointed at iCloud Drive, or the choice left alone, this run.
static CLOUD_SET: AtomicBool = AtomicBool::new(false);
/// A design with a file has been open this run, so an empty list means they were closed.
static HAD_OPEN: AtomicBool = AtomicBool::new(false);
/// SolidCraft's folder in iCloud Drive, once looked for (`None`: iCloud is off, or not in this build).
static CLOUD: OnceLock<Option<PathBuf>> = OnceLock::new();
/// The designs being downloaded to be opened, and when that was asked for.
static DOWNLOADS: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());
/// One writer of the record at a time.
static RECORD: Mutex<()> = Mutex::new(());

/// What is kept between runs.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    /// Bookmarks of what was picked, by path, oldest first.
    picked: Vec<(String, Vec<u8>)>,
    /// The Library was moved to iCloud Drive: it isn't again after the user chooses another folder.
    cloud_library: bool,
    /// The app's own folder in the last run. iPadOS may change it when the app is updated.
    home: String,
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

fn record_path() -> Option<PathBuf> {
    Some(home()?.join("Library/Application Support/SolidCraft/picked-files.json"))
}

fn read_record() -> Record {
    let read = || {
        let path = record_path()?;
        let meta = std::fs::metadata(&path).ok()?;
        if !meta.is_file() || meta.len() > MAX_RECORD_BYTES {
            return None;
        }
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    };
    read().unwrap_or_default()
}

/// Change the record and write it.
fn update_record(change: impl FnOnce(&mut Record)) {
    let Ok(_one) = RECORD.lock() else { return };
    let mut record = read_record();
    change(&mut record);
    let extra = record.picked.len().saturating_sub(MAX_PICKED);
    record.picked.drain(..extra);
    let Some(path) = record_path() else { return };
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_vec(&record).map_err(std::io::Error::other))
        .and_then(|bytes| solidcraft_engine::io::write_atomic(&path, &bytes, false));
    if let Err(e) = written {
        log::warn!("picked files not remembered: {e}");
    }
}

/// Keep the bookmark of a file or folder that was picked.
pub fn remember(path: &Path, bookmark: Vec<u8>) {
    let path = path.to_string_lossy().into_owned();
    update_record(|record| {
        record.picked.retain(|(p, _)| *p != path);
        record.picked.push((path, bookmark));
    });
}

/// The app's Documents folder, made when it is missing.
pub fn documents() -> Option<PathBuf> {
    let dir = home()?.join("Documents");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// SolidCraft's folder in iCloud Drive, when there is one and it has been found.
pub fn icloud_folder() -> Option<&'static Path> {
    CLOUD.get()?.as_deref()
}

/// The file services of the iPad build.
pub fn install(services: &mut Services) {
    services.pick_open = Some(Box::new(|_| ios_document_picker::pick_file()));
    services.pick_file = Some(Box::new(|_, _| ios_document_picker::pick_file()));
    services.pick_save = Some(Box::new(|name: &str, _| ios_document_picker::pick_save(name)));
    services.pick_folder = Some(Box::new(ios_document_picker::pick_folder));
    services.pick_program = None;
    services.show_in_folder = None;
    // A recent design that is only in iCloud so far.
    services.can_restore = Some(Box::new(|path| placeholder(Path::new(path)).is_some_and(|p| p.exists())));
    services.restore_file = Some(Box::new(|path| {
        if let Ok(mut downloads) = DOWNLOADS.lock()
            && !downloads.iter().any(|(p, _)| p == path)
        {
            downloads.push((path.to_owned(), Instant::now()));
        }
        ask_download(PathBuf::from(path));
    }));
}

/// The file iCloud keeps in the place of one not downloaded yet: `.Part.sc.icloud`.
fn placeholder(path: &Path) -> Option<PathBuf> {
    Some(path.with_file_name(format!(".{}.icloud", path.file_name()?.to_string_lossy())))
}

/// The file a placeholder stands for, or the file itself.
fn real_file(path: &Path) -> PathBuf {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match name.strip_prefix('.').and_then(|n| n.strip_suffix(".icloud")) {
        Some(real) => path.with_file_name(real),
        None => path.to_path_buf(),
    }
}

fn download(path: &Path) {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    if let Err(e) = NSFileManager::defaultManager().startDownloadingUbiquitousItemAtURL_error(&url) {
        log::warn!("iCloud: {}", e.localizedDescription());
    }
}

fn ask_download(path: PathBuf) {
    spawn("icloud-download", move || download(&path));
}

fn spawn(name: &str, job: impl FnOnce() + Send + 'static) {
    if let Err(e) = std::thread::Builder::new().name(name.into()).spawn(job) {
        log::warn!("{name}: {e}");
    }
}

/// Ask iCloud for the latest of every design in SolidCraft's folder.
fn download_designs(root: &Path) {
    let mut folders = vec![(root.to_path_buf(), 0)];
    let mut seen = 0;
    while let Some((folder, depth)) = folders.pop() {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            seen += 1;
            if seen > MAX_ENTRIES {
                return;
            }
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() && depth < MAX_DEPTH {
                folders.push((entry.path(), depth + 1));
            } else if kind.is_file() {
                let file = real_file(&entry.path());
                if solidcraft_engine::io::is_design_path(&file.to_string_lossy()) {
                    download(&file);
                }
            }
        }
    }
}

/// Find SolidCraft's iCloud Drive folder (the first time asking for it makes it).
fn find_cloud() -> Option<PathBuf> {
    let container = NSFileManager::defaultManager().URLForUbiquityContainerIdentifier(None)?;
    let dir = PathBuf::from(container.path()?.to_string()).join("Documents");
    std::fs::create_dir_all(&dir).map_err(|e| log::warn!("iCloud folder: {e}")).ok()?;
    Some(dir)
}

/// `path` as it is now: what was at (or under) an old path is at the new one.
fn moved(path: &str, moves: &BTreeMap<String, String>) -> Option<String> {
    let (old, new) = moves.iter().filter(|(old, _)| Path::new(path).starts_with(old)).max_by_key(|(old, _)| old.len())?;
    let rest = Path::new(path).strip_prefix(old).ok()?;
    let now = if rest.as_os_str().is_empty() { PathBuf::from(new) } else { Path::new(new).join(rest) };
    Some(now.to_string_lossy().into_owned())
}

/// At launch, with the settings read and before any design opens: look for iCloud Drive, get back
/// access to what was picked in earlier runs, and follow what moved since.
pub fn prepare(app: &mut SolveApp, ctx: &egui::Context) {
    let cloud_ctx = ctx.clone();
    spawn("icloud", move || {
        let found = find_cloud();
        let folder = CLOUD.get_or_init(|| found);
        cloud_ctx.request_repaint();
        if let Some(folder) = folder {
            // Other devices' designs take a while to be listed after the folder is first asked for.
            for wait in [0, 10, 30] {
                std::thread::sleep(Duration::from_secs(wait));
                download_designs(folder);
            }
        }
    });
    let record = read_record();
    let mut moves = BTreeMap::new();
    if let Some(home) = home().map(|h| h.to_string_lossy().into_owned()).filter(|h| *h != record.home) {
        if !record.home.is_empty() {
            moves.insert(record.home.clone(), home.clone());
        }
        update_record(|record| record.home = home);
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let mut waiting = 0;
    for (old, data) in record.picked {
        let tx = tx.clone();
        waiting += 1;
        spawn("bookmark", move || {
            let now = ios_document_picker::resolve(&data).map(|(path, renewed)| {
                let path = path.to_string_lossy().into_owned();
                if path != old || renewed.is_some() {
                    update_record(|record| {
                        if let Some(entry) = record.picked.iter_mut().find(|(p, _)| *p == old) {
                            entry.0.clone_from(&path);
                            if let Some(renewed) = renewed {
                                entry.1 = renewed;
                            }
                        }
                    });
                }
                (old, path)
            });
            let _ = tx.send(now);
        });
    }
    drop(tx);
    let until = Instant::now() + RESOLVE_WAIT;
    for _ in 0..waiting {
        match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(Some((old, path))) if old != path => {
                moves.insert(old, path);
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    if moves.is_empty() {
        return;
    }
    for path in app.preferences.open_designs.iter_mut().chain(app.home.recent.iter_mut()) {
        if let Some(now) = moved(path, &moves) {
            *path = now;
        }
    }
    let opened = std::mem::take(&mut app.home.opened_at);
    app.home.opened_at = opened.into_iter().map(|(path, at)| (moved(&path, &moves).unwrap_or(path), at)).collect();
    let mut prefs = app.library.prefs();
    if let Some(root) = prefs.get("root").and_then(serde_json::Value::as_str).and_then(|root| moved(root, &moves)) {
        prefs["root"] = json!(root);
        app.library.load(Some(&prefs));
    }
}

/// Every frame: the Library's folder, the list of open designs, and downloads asked for.
pub fn tick(app: &mut SolveApp, ctx: &egui::Context) {
    if !LIBRARY_SET.swap(true, Ordering::Relaxed) {
        let mut prefs = app.library.prefs();
        if prefs.get("root").is_none_or(serde_json::Value::is_null)
            && let Some(dir) = documents()
        {
            prefs["root"] = json!(dir);
            app.library.load(Some(&prefs));
        }
    }
    if let Some(cloud) = CLOUD.get()
        && !CLOUD_SET.swap(true, Ordering::Relaxed)
    {
        set_cloud_library(app, cloud.as_deref());
    }
    remember_open(app);
    open_downloaded(app, ctx);
}

/// The Library moves from Documents to iCloud Drive once, and back while iCloud is off.
fn set_cloud_library(app: &mut SolveApp, cloud: Option<&Path>) {
    let mut prefs = app.library.prefs();
    let root = prefs.get("root").and_then(serde_json::Value::as_str).map(PathBuf::from);
    let Some(local) = documents() else { return };
    let moved = read_record().cloud_library;
    let (to, done) = match cloud {
        Some(cloud) if !moved && root.as_ref().is_none_or(|r| *r == local) => (cloud.to_path_buf(), true),
        None if moved && root.as_ref().is_some_and(|r| r.to_string_lossy().contains("/Mobile Documents/")) => (local.clone(), false),
        _ => return,
    };
    // Both stay in the Library's list of folders.
    let mut folders = prefs.get("recent_roots").and_then(serde_json::Value::as_array).cloned().unwrap_or_default();
    for folder in [json!(local), json!(to)] {
        folders.retain(|f| *f != folder);
        folders.insert(0, folder);
    }
    prefs["recent_roots"] = json!(folders);
    prefs["root"] = json!(to);
    app.library.load(Some(&prefs));
    update_record(|record| record.cloud_library = done);
}

/// iPadOS stops the app without a quit, so the designs to reopen are kept up to date as they change.
fn remember_open(app: &mut SolveApp) {
    // While designs load, the list isn't whole.
    if !app.file_load.idle() {
        return;
    }
    let open = documents::open_design_files(app);
    if !open.is_empty() {
        HAD_OPEN.store(true, Ordering::Relaxed);
    }
    if HAD_OPEN.load(Ordering::Relaxed) && app.preferences.open_designs != open {
        app.preferences.open_designs = open;
    }
}

/// Open each design waited for once iCloud has brought it; say so when it doesn't.
fn open_downloaded(app: &mut SolveApp, ctx: &egui::Context) {
    let Ok(mut downloads) = DOWNLOADS.lock() else { return };
    if downloads.is_empty() || app.file_picker_busy() {
        return;
    }
    let (mut ready, mut late) = (Vec::new(), Vec::new());
    downloads.retain(|(path, asked)| {
        if Path::new(path).is_file() {
            ready.push(path.clone());
        } else if asked.elapsed() > DOWNLOAD_WAIT {
            late.push(path.clone());
        } else {
            return true;
        }
        false
    });
    let first = downloads.first().map(|(path, _)| path.clone());
    drop(downloads);
    let name = |path: &str| Path::new(path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let locale = solidcraft_ui_text::Locale::for_language(&app.preferences.language);
    if let Some(path) = &first {
        app.set_status(locale.format("ui.icloud_downloading", &[("name", &name(path))]), false);
        ctx.request_repaint_after(Duration::from_millis(500));
    }
    for path in &late {
        app.set_status(locale.format("ui.icloud_not_downloaded", &[("name", &name(path))]), true);
    }
    for path in &ready {
        app.open_chosen_file(path);
    }
}

/// The app left the screen (`hidden`) or came back. Leaving, iPadOS gives it a few seconds.
pub fn screen(app: &mut SolveApp, hidden: bool) {
    if hidden {
        documents::save_for_leaving(app);
    } else if let Some(folder) = icloud_folder() {
        spawn("icloud-refresh", || download_designs(folder));
    }
}
