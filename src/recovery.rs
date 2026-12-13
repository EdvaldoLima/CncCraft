//! Unsaved work kept aside (#94). While the drawing has changes that are not saved, a copy of it
//! goes into the program's data folder every few minutes. Saving, or choosing not to save, takes
//! the copy away again, so a copy still there at the next start is from a program that ended
//! without being asked (a crash, a hang ended by force, a power cut), and that start offers it back.
//!
//! Each running program keeps its copy under an id of its own: `<id>.cnccraft` is the project as a
//! file, `<id>.json` says which file it belongs to and when it was written. Beside them the program
//! holds `<id>.lock` locked as long as it runs.
// WHY a lock and not a mark written at a clean end: the system lets go of a lock however a program
// ends, so a copy whose lock can be taken is one left behind, while one whose lock is held belongs
// to a second window of the program that is still running and must not be offered.

use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A copy left behind by a program that ended without being asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Left {
    pub id: String,
    /// The project file the drawing belonged to; none for a drawing never saved.
    pub original: Option<PathBuf>,
    /// When the copy was written.
    pub written: SystemTime,
}

/// What `<id>.json` holds.
#[derive(Serialize, Deserialize)]
struct Meta {
    original: Option<PathBuf>,
    /// Seconds since 1970.
    written: u64,
}

/// How many keepers this program began, to give each an id of its own.
static KEPT: AtomicU32 = AtomicU32::new(0);

/// How old a lock without a copy must be before it is tidied away.
// WHY: a program just starting has made its lock but not yet locked it; a minute is far longer
const STRAY_AGE: Duration = Duration::from_secs(60);

/// The folder of the copies.
#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Store {
        Store { dir }
    }

    fn file(&self, id: &str, ext: &str) -> PathBuf {
        self.dir.join(format!("{id}.{ext}"))
    }

    /// Whether the program that keeps the copy `id` is still running: it holds the lock.
    fn held(&self, id: &str) -> bool {
        let Ok(lock) = OpenOptions::new().read(true).write(true).open(self.file(id, "lock")) else { return false };
        // WHY anything but "would block" counts as free: a lock that can't be tried is no proof of
        // a running program, and a copy offered once too often harms less than one never offered
        matches!(lock.try_lock(), Err(TryLockError::WouldBlock))
    }

    /// The copies left behind, the newest first. What a program that ended left without a copy is
    /// tidied away.
    pub fn left_behind(&self) -> Vec<Left> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return Vec::new() };
        let mut left = Vec::new();
        for path in entries.flatten().map(|e| e.path()) {
            let (Some(id), Some(ext)) = (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str())) else { continue };
            match ext {
                "json" if !self.held(id) => {
                    let meta = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Meta>(&t).ok());
                    match meta.filter(|_| self.file(id, "cnccraft").is_file()) {
                        Some(m) => left.push(Left { id: id.to_string(), original: m.original, written: UNIX_EPOCH + Duration::from_secs(m.written) }),
                        // half of a copy (the program ended while writing it) is of no use
                        None => self.remove(id),
                    }
                }
                "lock" if !self.file(id, "json").exists() && !self.held(id) => {
                    let old = path.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age > STRAY_AGE);
                    if old {
                        self.remove(id);
                    }
                }
                _ => {}
            }
        }
        left.sort_by(|a, b| b.written.cmp(&a.written));
        left
    }

    /// The drawing of the copy `id`, as project text.
    pub fn text(&self, id: &str) -> std::io::Result<String> {
        std::fs::read_to_string(self.copy(id))
    }

    /// Where the drawing of the copy `id` lies.
    pub fn copy(&self, id: &str) -> PathBuf {
        self.file(id, "cnccraft")
    }

    /// Take the copy `id` away, with what belongs to it.
    pub fn remove(&self, id: &str) {
        for ext in ["cnccraft", "json", "lock"] {
            let _ = std::fs::remove_file(self.file(id, ext));
        }
    }

    /// Begin keeping copies for the program that runs now.
    pub fn keep(&self) -> std::io::Result<Keeper> {
        std::fs::create_dir_all(&self.dir)?;
        let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        // WHY the count: two keepers begun in the same millisecond (the tests) would share an id
        let id = format!("{since}-{}-{}", std::process::id(), KEPT.fetch_add(1, Ordering::Relaxed));
        let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(self.file(&id, "lock"))?;
        // WHY try: the window must never wait for a lock; one that is taken means no copies
        lock.try_lock().map_err(std::io::Error::from)?;
        let (jobs, inbox) = channel::<Job>();
        let (store, own) = (self.clone(), id.clone());
        // WHY a thread of its own: a large drawing takes a moment to write, and the window must not
        // stand still for it; one thread, so the copies are written and taken away in order
        let worker = std::thread::Builder::new().name("recovery".into()).spawn(move || {
            let _lock: File = lock;
            for job in inbox {
                match job {
                    Job::Write { text, original, written } => store.write(&own, &text, original, written),
                    Job::Remove(id) => store.remove(&id),
                    Job::Clear => {
                        let _ = std::fs::remove_file(store.file(&own, "json"));
                        let _ = std::fs::remove_file(store.file(&own, "cnccraft"));
                    }
                    Job::End { keep } => {
                        if !keep {
                            store.remove(&own);
                        }
                        return;
                    }
                }
            }
        })?;
        Ok(Keeper {
            #[cfg(test)]
            id,
            jobs,
            worker: Some(worker),
        })
    }

    /// Write the copy `id`: the project first, then what it is, so a half-written copy is never
    /// taken for a whole one.
    fn write(&self, id: &str, text: &str, original: Option<PathBuf>, written: SystemTime) {
        let secs = written.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let meta = serde_json::to_string(&Meta { original, written: secs }).unwrap_or_default();
        if crate::safefile::write(&self.file(id, "cnccraft"), text.as_bytes()).is_ok() {
            let _ = crate::safefile::write(&self.file(id, "json"), meta.as_bytes());
        }
    }
}

enum Job {
    Write { text: String, original: Option<PathBuf>, written: SystemTime },
    Remove(String),
    Clear,
    End { keep: bool },
}

/// The running program's own copy, kept by a thread of its own.
pub struct Keeper {
    #[cfg(test)]
    id: String,
    jobs: Sender<Job>,
    worker: Option<JoinHandle<()>>,
}

impl Keeper {
    /// The id the copy is kept under.
    #[cfg(test)]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Keep `text` (the project as a file) as the copy of the drawing that belongs to `original`.
    pub fn write(&self, text: String, original: Option<&Path>) {
        let _ = self.jobs.send(Job::Write { text, original: original.map(Path::to_path_buf), written: SystemTime::now() });
    }

    /// Take the copy `id` another program left behind away, once what was asked before is written.
    // WHY after: the drawing restored from it is safe only once this program's own copy of it is
    // on the disk; a crash in between must not lose both
    pub fn take_over(&self, id: &str) {
        let _ = self.jobs.send(Job::Remove(id.to_string()));
    }

    /// Take the copy away: the drawing is saved, or its changes are not wanted.
    pub fn clear(&self) {
        let _ = self.jobs.send(Job::Clear);
    }

    /// The program ends: the copy stays for the next start (`keep`) or goes. Waits until what was
    /// asked before is done.
    pub fn end(mut self, keep: bool) {
        self.stop(keep);
    }

    fn stop(&mut self, keep: bool) {
        let _ = self.jobs.send(Job::End { keep });
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for Keeper {
    // WHY kept: a program that ends without being asked to (see `end`) has not said its changes may go
    fn drop(&mut self) {
        self.stop(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("cnccraft-recovery-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Store::new(dir)
    }

    /// The files in the folder, sorted.
    fn files(s: &Store) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&s.dir).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
        names.sort();
        names
    }

    /// Lets the keeper's thread do what it was asked: a second one ending waits for nothing, so
    /// the files are looked at through a keeper that is ended and kept.
    fn settle(k: Keeper) -> String {
        let id = k.id().to_string();
        k.end(true);
        id
    }

    #[test]
    fn a_copy_is_written_listed_read_and_taken_away() {
        let s = store("write");
        let k = s.keep().unwrap();
        let original = Path::new("/projects/box.cnccraft");
        k.write("{\"one\":1}".into(), Some(original));
        k.write("{\"two\":2}".into(), Some(original));
        let id = settle(k);
        let left = s.left_behind();
        assert_eq!(left.len(), 1);
        assert_eq!((left[0].id.as_str(), left[0].original.as_deref()), (id.as_str(), Some(original)));
        assert!(left[0].written.elapsed().unwrap() < Duration::from_secs(60));
        assert_eq!(s.text(&id).unwrap(), "{\"two\":2}", "the newest drawing");
        s.remove(&id);
        assert!(s.left_behind().is_empty() && files(&s).is_empty(), "nothing left: {:?}", files(&s));
        let _ = std::fs::remove_dir_all(&s.dir);
    }

    #[test]
    fn a_copy_taken_away_or_ended_with_is_not_offered() {
        let s = store("clear");
        let k = s.keep().unwrap();
        k.write("x".into(), None);
        k.clear();
        settle(k);
        assert!(s.left_behind().is_empty(), "saved, or the changes not wanted: no copy");
        let k = s.keep().unwrap();
        k.write("x".into(), None);
        k.end(false);
        assert!(s.left_behind().is_empty() && files(&s).iter().all(|f| f.ends_with(".lock")), "a program asked to end takes its copy along: {:?}", files(&s));
        let _ = std::fs::remove_dir_all(&s.dir);
    }

    #[test]
    fn the_copy_of_a_program_still_running_is_not_offered_and_one_left_behind_is() {
        let s = store("running");
        let running = s.keep().unwrap();
        running.write("running".into(), None);
        let gone = s.keep().unwrap();
        gone.write("gone".into(), Some(Path::new("/p/a.cnccraft")));
        // the thread writes in its own time: wait for both copies
        for _ in 0..200 {
            if files(&s).iter().filter(|f| f.ends_with(".json")).count() == 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let gone_id = settle(gone);
        let left = s.left_behind();
        assert_eq!(left.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), [gone_id.as_str()], "the running program's copy stays its own");
        running.end(false);
        let _ = std::fs::remove_dir_all(&s.dir);
    }

    #[test]
    fn half_a_copy_and_an_old_lock_without_one_are_tidied_away() {
        let s = store("tidy");
        std::fs::create_dir_all(&s.dir).unwrap();
        // what it is, without the drawing: of no use
        std::fs::write(s.file("1-1", "json"), r#"{"original":null,"written":5}"#).unwrap();
        // a lock that no program holds, without a copy, made long ago
        let stray = s.file("2-2", "lock");
        std::fs::write(&stray, "").unwrap();
        File::options().write(true).open(&stray).unwrap().set_modified(SystemTime::now() - STRAY_AGE * 2).unwrap();
        // one just made: perhaps a program that is starting
        std::fs::write(s.file("3-3", "lock"), "").unwrap();
        assert!(s.left_behind().is_empty());
        assert_eq!(files(&s), ["3-3.lock"]);
        let _ = std::fs::remove_dir_all(&s.dir);
    }

    #[test]
    fn a_copy_taken_over_goes_once_the_own_one_is_written() {
        let s = store("take");
        let gone = s.keep().unwrap();
        gone.write("drawing".into(), Some(Path::new("/p/b.cnccraft")));
        let old = settle(gone);
        let k = s.keep().unwrap();
        k.write(s.text(&old).unwrap(), Some(Path::new("/p/b.cnccraft")));
        k.take_over(&old);
        let own = settle(k);
        let left: Vec<String> = s.left_behind().into_iter().map(|l| l.id).collect();
        assert_eq!(left, [own.clone()], "only the restoring program's copy is left");
        assert_eq!(s.text(&own).unwrap(), "drawing");
        let _ = std::fs::remove_dir_all(&s.dir);
    }

    #[test]
    fn the_newest_copy_comes_first() {
        let s = store("order");
        std::fs::create_dir_all(&s.dir).unwrap();
        for (id, at) in [("old", 100), ("new", 300), ("mid", 200)] {
            std::fs::write(s.file(id, "cnccraft"), "{}").unwrap();
            std::fs::write(s.file(id, "json"), format!(r#"{{"original":null,"written":{at}}}"#)).unwrap();
        }
        let ids: Vec<String> = s.left_behind().into_iter().map(|l| l.id).collect();
        assert_eq!(ids, ["new", "mid", "old"]);
        let _ = std::fs::remove_dir_all(&s.dir);
    }

    #[test]
    fn no_folder_yet_means_nothing_left() {
        assert!(store("none").left_behind().is_empty());
    }
}
