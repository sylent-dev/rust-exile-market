//! The folders of the application, the files it writes (never half a file, even after a
//! crash) and how it reads them back (plain files only, bounded).

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// The folders of the application in the user's directories (configuration, cache, log);
/// none when the system gives no home directory.
#[must_use]
pub fn project_directories() -> Option<ProjectDirs> {
    ProjectDirs::from("", "", crate::FOLDER_NAME)
}

/// The cache directory of the application; none when the system gives no home directory.
#[must_use]
pub fn cache_directory() -> Option<PathBuf> {
    project_directories().map(|directories| directories.cache_dir().to_path_buf())
}

/// The folder of what the application writes and can't download again, on this machine alone: its
/// state folder on Linux, its local data folder on the other systems, which have no state folder;
/// none when the system gives no home directory.
#[must_use]
pub fn state_directory() -> Option<PathBuf> {
    project_directories().map(|directories| {
        directories
            .state_dir()
            .unwrap_or_else(|| directories.data_local_dir())
            .to_path_buf()
    })
}

/// A JSON file with the version of the shape of its value.
#[derive(Serialize, Deserialize)]
struct Versioned<T> {
    version: u32,
    value: T,
}

/// Only the version of a JSON file, read when its value doesn't: it tells a file of another
/// version from a broken one.
#[derive(Deserialize)]
struct VersionOnly {
    version: u32,
}

/// The value of the JSON file at `path`, written with `version`; `None` when there is no
/// file, or a file of another version: the shape of the value changed, and the file is taken
/// as missing rather than migrated, its caller doing without it. The file is read once,
/// `max_bytes` at most
/// ([`read_bounded`]); its version alone only when its value doesn't read.
pub fn read_versioned_json<T: DeserializeOwned>(
    path: &Path,
    version: u32,
    max_bytes: u64,
) -> io::Result<Option<T>> {
    let Some(json) = read_bounded(path, max_bytes)? else {
        return Ok(None);
    };
    let found_version = match serde_json::from_slice::<Versioned<T>>(&json) {
        Ok(file) if file.version == version => return Ok(Some(file.value)),
        Ok(file) => file.version,
        Err(error) => match serde_json::from_slice::<VersionOnly>(&json) {
            Ok(file) if file.version != version => file.version,
            // A file of this version whose value doesn't read, or no version at all: the error
            // of the whole read says where the file breaks.
            _ => return Err(io::Error::other(error)),
        },
    };
    log::info!(
        "{} is of version {found_version}: ignored",
        crate::logging::without_home(path).display()
    );
    Ok(None)
}

/// The contents of the file at `path`, `None` when there is no file. What has taken its
/// place can't hold the reading for ever nor fill the memory: an error for what isn't a plain
/// file, told before it is opened (a named pipe is opened once it has a writer), and for a
/// file longer than `max_bytes` (`FileTooLarge`), of which no more is read.
pub fn read_bounded(path: &Path, max_bytes: u64) -> io::Result<Option<Vec<u8>>> {
    let file = match open_plain_file(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    // One byte more tells a longer file.
    let mut bounded = file.take(max_bytes.saturating_add(1));
    let mut contents = Vec::new();
    bounded.read_to_end(&mut contents)?;
    if bounded.limit() == 0 {
        let longer = format!("longer than {max_bytes} bytes");
        return Err(io::Error::new(io::ErrorKind::FileTooLarge, longer));
    }
    Ok(Some(contents))
}

/// Opens the file at `path`, an error when it isn't a plain file (a folder, a named pipe, a
/// device), seen through a link too. Checked before the opening, not on the opened file: one
/// swapped in between is opened as it is.
fn open_plain_file(path: &Path) -> io::Result<fs::File> {
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::other("not a plain file"));
    }
    fs::File::open(path)
}

/// Writes `value` with `version` to the JSON file `name` of `directory`, atomically.
pub fn write_versioned_json<T: Serialize>(
    directory: &Path,
    name: &str,
    version: u32,
    value: &T,
) -> io::Result<()> {
    let json = serde_json::to_vec(&Versioned { version, value }).map_err(io::Error::other)?;
    write_atomically(directory, name, &json)
}

/// The writes of this process so far: each one goes through a new file of its own.
static WRITES: AtomicU64 = AtomicU64::new(0);

/// Writes `contents` to the file `name` of `directory`, created if needed. The contents go to
/// a new file synced to the disk first, then renamed, so that a crash while writing never
/// leaves half a file, and the new file is of this write alone, so that two writes of one
/// file at the same instant, of two threads or of two Exile Market, leave the whole of one
/// of them. A write that fails leaves no new file behind; a crash in the middle of one does,
/// which nothing removes.
pub fn write_atomically(directory: &Path, name: &str, contents: &[u8]) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let new_path = directory.join(new_file_name_of_this_write(name));
    write_through(&new_path, &directory.join(name), contents)
}

/// The new file of one write of `name`: of this process, and of no other of its writes.
fn new_file_name_of_this_write(name: &str) -> String {
    let write = WRITES.fetch_add(1, Ordering::Relaxed);
    new_file_name(name, process_mark(), write)
}

/// Writes `contents` to the file at `path` through a new file at `new_path`, removed when
/// the write fails: no later write goes through its name.
fn write_through(new_path: &Path, path: &Path, contents: &[u8]) -> io::Result<()> {
    let written = write_synced(new_path, contents).and_then(|()| fs::rename(new_path, path));
    if written.is_err() {
        let _ = fs::remove_file(new_path);
    }
    written
}

/// Writes `contents` to a new file at `path`, on the disk when it returns.
fn write_synced(path: &Path, contents: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(contents)?;
    file.sync_all()
}

/// The file the contents of `name` are written to before the rename, by the write number
/// `write` of the process that `process_mark` tells: through one new file for two writes, the
/// longer contents would end the shorter ones.
fn new_file_name(name: &str, process_mark: &str, write: u64) -> String {
    format!("{name}.{process_mark}-{write}.new")
}

/// What tells this process from every other in the names of its new files, since two Exile
/// Market may write one file at the same instant (when the lock of the single instance
/// couldn't be taken).
fn process_mark() -> &'static str {
    static MARK: OnceLock<String> = OnceLock::new();
    MARK.get_or_init(|| {
        let first_write = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        process_mark_of(process::id(), first_write)
    })
}

/// The mark of the process of id `id`, whose first write was at `first_write` since 1970:
/// the id alone is the same for two processes each in a sandbox of its own (2 in each of two
/// runs of a Flatpak, tried on 2026-11-28).
fn process_mark_of(id: u32, first_write: Duration) -> String {
    format!("{id}-{}", first_write.as_nanos())
}

/// A folder of its own for one test, removed when it ends.
#[cfg(test)]
pub struct TestDirectory(pub std::path::PathBuf);

#[cfg(test)]
impl TestDirectory {
    /// The folder `name` of this run of the tests, in the temporary folder of the system:
    /// what an earlier run left there is removed, and the folder itself isn't created.
    pub fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("exile-market-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        Self(path)
    }
}

#[cfg(test)]
impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// More than the files of these tests weigh.
    const MAX_BYTES: u64 = 1024;

    /// The names of the files and folders of `directory`, sorted.
    fn file_names(directory: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(directory)
            .expect("a directory")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .into_string()
                    .expect("a name")
            })
            .collect();
        names.sort();
        names
    }

    #[test]
    fn writes_the_file_without_leaving_the_new_one() {
        let directory = TestDirectory::new("write-atomically");

        write_atomically(&directory.0, "a.txt", b"first").expect("written");
        write_atomically(&directory.0, "a.txt", b"second").expect("written again");

        assert_eq!(
            fs::read(directory.0.join("a.txt")).expect("read"),
            b"second"
        );
        assert_eq!(file_names(&directory.0), ["a.txt"]);
    }

    /// Each part tells two writes apart that the others don't: those of two processes, of
    /// two processes of one id each in its sandbox, and of one process.
    #[test]
    fn the_new_file_of_a_write_is_of_its_process_and_of_that_write_alone() {
        let mark = |id, nanos| process_mark_of(id, Duration::from_nanos(nanos));

        let names = [
            new_file_name("a.txt", &mark(2, 5), 0),
            new_file_name("a.txt", &mark(3, 5), 0),
            new_file_name("a.txt", &mark(2, 6), 0),
            new_file_name("a.txt", &mark(2, 5), 1),
        ];

        assert_eq!(
            names,
            [
                "a.txt.2-5-0.new",
                "a.txt.3-5-0.new",
                "a.txt.2-6-0.new",
                "a.txt.2-5-1.new"
            ]
        );
    }

    /// The tests share the count of the writes: the numbers are compared, not told.
    #[test]
    fn the_new_file_of_a_write_tells_this_process_and_a_number_of_its_own() {
        let number_of = |file_name: String| -> u64 {
            file_name
                .strip_prefix(&format!("a.txt.{}-", process_mark()))
                .and_then(|rest| rest.strip_suffix(".new"))
                .and_then(|number| number.parse().ok())
                .unwrap_or_else(|| panic!("{file_name}"))
        };

        let first = number_of(new_file_name_of_this_write("a.txt"));
        let second = number_of(new_file_name_of_this_write("a.txt"));

        assert!(process_mark().starts_with(&format!("{}-", process::id())));
        assert_ne!(
            process_mark(),
            process_mark_of(process::id(), Duration::ZERO),
            "without the time of its first write"
        );
        assert!(first < second, "{first} {second}");
    }

    /// Through one new file for both, a write would empty the one the other thread is
    /// filling, or rename it away: a write would fail, or leave the end of the longer
    /// contents after the shorter ones.
    #[test]
    fn two_threads_writing_one_file_leave_the_whole_of_one_write() {
        const LONG: [u8; 100] = [b'a'; 100];
        const SHORT: [u8; 1] = *b"b";
        let directory = TestDirectory::new("write-two-threads");
        let write_and_read = |contents: &[u8]| {
            for _ in 0..200 {
                write_atomically(&directory.0, "a.txt", contents).expect("written");
                let read = fs::read(directory.0.join("a.txt")).expect("read");
                assert!(read == LONG || read == SHORT, "{read:?}");
            }
        };

        std::thread::scope(|scope| {
            scope.spawn(|| write_and_read(&LONG));
            scope.spawn(|| write_and_read(&SHORT));
        });

        assert_eq!(file_names(&directory.0), ["a.txt"]);
    }

    #[test]
    fn a_versioned_file_reads_back_with_its_version_only() {
        let directory = TestDirectory::new("versioned-json");
        let path = directory.0.join("a.json");

        write_versioned_json(&directory.0, "a.json", 2, &vec![1, 2]).expect("written");

        assert_eq!(
            read_versioned_json::<Vec<i32>>(&path, 2, MAX_BYTES).unwrap(),
            Some(vec![1, 2])
        );
        assert_eq!(
            read_versioned_json::<Vec<i32>>(&path, 3, MAX_BYTES).unwrap(),
            None
        );
        assert_eq!(
            read_versioned_json::<Vec<i32>>(&directory.0.join("missing.json"), 2, MAX_BYTES)
                .unwrap(),
            None
        );
        fs::write(&path, "{").unwrap();
        assert!(read_versioned_json::<Vec<i32>>(&path, 2, MAX_BYTES).is_err());
    }

    #[test]
    fn a_file_of_another_version_is_ignored_whatever_its_value() {
        let directory = TestDirectory::new("versioned-json-other-shape");
        let path = directory.0.join("a.json");

        write_versioned_json(&directory.0, "a.json", 1, &"another shape").expect("written");

        assert_eq!(
            read_versioned_json::<Vec<i32>>(&path, 2, MAX_BYTES).unwrap(),
            None
        );
    }

    #[test]
    fn a_file_of_its_version_whose_value_doesnt_read_is_an_error() {
        let directory = TestDirectory::new("versioned-json-broken-value");
        let path = directory.0.join("a.json");

        write_versioned_json(&directory.0, "a.json", 2, &"another shape").expect("written");

        assert!(read_versioned_json::<Vec<i32>>(&path, 2, MAX_BYTES).is_err());
    }

    #[test]
    fn a_file_longer_than_its_bound_is_an_error() {
        let directory = TestDirectory::new("read-bounded");
        let path = directory.0.join("a.json");
        write_versioned_json(&directory.0, "a.json", 2, &vec![1, 2]).expect("written");
        let length = fs::metadata(&path).expect("a file").len();

        assert_eq!(
            read_bounded(&path, length).unwrap(),
            Some(fs::read(&path).expect("read"))
        );
        let error = read_bounded(&path, length - 1).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::FileTooLarge);
        assert_eq!(
            error.to_string(),
            format!("longer than {} bytes", length - 1)
        );
        assert!(read_versioned_json::<Vec<i32>>(&path, 2, length - 1).is_err());
    }

    /// Opened, a named pipe without a writer would hold the reading for ever: the reading of
    /// another thread, so that the test fails instead.
    #[cfg(unix)]
    #[test]
    fn a_named_pipe_in_place_of_the_file_is_an_error_at_once() {
        let directory = TestDirectory::new("read-named-pipe");
        let path = directory.0.join("a.json");
        fs::create_dir_all(&directory.0).unwrap();
        let made = process::Command::new("mkfifo").arg(&path).status();
        assert!(made.expect("mkfifo").success());
        let (sender, receiver) = std::sync::mpsc::channel();

        std::thread::spawn(move || {
            let read = read_versioned_json::<Vec<i32>>(&path, 2, MAX_BYTES);
            let _ = sender.send(read.is_err());
        });

        let is_error = receiver.recv_timeout(std::time::Duration::from_secs(10));
        assert_eq!(is_error, Ok(true));
    }

    /// The core review of 2026-11-10: a failure was never tested. The new file can't be
    /// made here, whatever the rights of the user: a folder has its name.
    #[test]
    fn a_failed_write_leaves_the_file_as_it_was() {
        let directory = TestDirectory::new("write-failed");
        write_atomically(&directory.0, "a.txt", b"first").expect("written");
        let new_path = directory.0.join("a.txt.new");
        fs::create_dir(&new_path).unwrap();

        let written = write_through(&new_path, &directory.0.join("a.txt"), b"second");

        assert!(written.is_err());
        assert_eq!(fs::read(directory.0.join("a.txt")).expect("read"), b"first");
    }

    /// The new file is written, but can't take the name: a folder has it.
    #[test]
    fn a_failed_write_leaves_no_new_file() {
        let directory = TestDirectory::new("write-failed-rename");
        fs::create_dir_all(directory.0.join("a.txt")).unwrap();

        let written = write_atomically(&directory.0, "a.txt", b"second");

        assert!(written.is_err());
        assert_eq!(file_names(&directory.0), ["a.txt"]);
    }

    #[test]
    fn a_folder_that_cant_be_made_is_an_error() {
        let directory = TestDirectory::new("write-blocked");
        fs::create_dir_all(&directory.0).unwrap();
        fs::write(directory.0.join("blocked"), "").unwrap();

        let written = write_atomically(&directory.0.join("blocked").join("sub"), "a.txt", b"a");

        assert!(written.is_err());
    }
}
