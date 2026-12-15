// SPDX-License-Identifier: AGPL-3.0-or-later
//! The helpers of the integration tests of the crate.
//!
//! WHAT: a file system that answers every copy after a delay
//!       ([{SlowFileSystem}]) and the helpers that build the arrangement of
//!       a test ([{wait_for}], [{write_many}]).
//! WHY:  a test of a pause, of a cancellation or of a rate needs a job that
//!       runs long enough to be observed. The file system of the memory
//!       answers in the same instant, and a test that looks for a state that
//!       is already gone proves nothing. The slow file system releases the
//!       items one by one, and the test sees the job while it works.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test queued_job_is_editable -- --exact

#![allow(dead_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use phaircommander_ops::error::OpError;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::job::{JobId, JobSnapshot};
use phaircommander_ops::port::{CopyResult, DirEntry, FileInfo, FileSystem};
use phaircommander_ops::queue::JobQueue;

/// A file system that answers every copy after a delay.
///
/// WHY: the delay stands in for the medium of a real machine. The copy of
///       the memory takes no time at all, and a job that is over before the
///       test has looked at it cannot be paused, cancelled or measured.
pub struct SlowFileSystem {
    /// The file system that does the work.
    inner: FakeFileSystem,
    /// The delay of every copy.
    delay: Duration,
    /// The number of the files that were copied.
    copied: AtomicU64,
}

impl SlowFileSystem {
    /// Builds a file system that waits the given time before every copy.
    pub fn new(delay: Duration) -> Self {
        Self {
            inner: FakeFileSystem::new(),
            delay,
            copied: AtomicU64::new(0),
        }
    }

    /// The file system of the memory that does the work.
    pub fn inner(&self) -> &FakeFileSystem {
        &self.inner
    }

    /// The number of the files that were copied.
    pub fn copied(&self) -> u64 {
        self.copied.load(Ordering::SeqCst)
    }

    /// Writes a file and creates the directories above it.
    pub fn write_file(&self, path: &Path, content: &[u8]) -> Result<(), OpError> {
        self.inner.write_file(path, content)
    }

    /// Makes the copies of the given path fail.
    pub fn fail_copy_of(&self, path: &Path) {
        self.inner.fail_copy_of(path);
    }

    /// Lets the copies of the given path succeed again.
    pub fn stop_failing(&self, path: &Path) {
        self.inner.stop_failing(path);
    }

    /// The number of the times a checksum was computed.
    pub fn checksum_calls(&self) -> u64 {
        self.inner.checksum_calls()
    }

    /// The content of a file.
    pub fn read_file(&self, path: &Path) -> Result<Vec<u8>, OpError> {
        self.inner.read_file(path)
    }

    /// Whether a path exists.
    pub fn exists(&self, path: &Path) -> bool {
        self.inner.exists(path)
    }

    /// The information about a path.
    pub fn metadata(&self, path: &Path) -> Result<FileInfo, OpError> {
        self.inner.metadata(path)
    }

    /// Waits the delay and counts the copy.
    fn before_copy(&self) {
        std::thread::sleep(self.delay);
        self.copied.fetch_add(1, Ordering::SeqCst);
    }
}

impl FileSystem for SlowFileSystem {
    fn read_dir(&self, path: &Path) -> Result<Vec<DirEntry>, OpError> {
        self.inner.read_dir(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileInfo, OpError> {
        self.inner.metadata(path)
    }

    fn copy_file(&self, from: &Path, to: &Path) -> Result<u64, OpError> {
        self.before_copy();
        self.inner.copy_file(from, to)
    }

    fn copy_file_checked(&self, from: &Path, to: &Path) -> Result<CopyResult, OpError> {
        self.before_copy();
        self.inner.copy_file_checked(from, to)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), OpError> {
        self.inner.rename(from, to)
    }

    fn move_to_trash(&self, path: &Path) -> Result<(), OpError> {
        self.inner.move_to_trash(path)
    }

    fn remove_file(&self, path: &Path) -> Result<(), OpError> {
        self.inner.remove_file(path)
    }

    fn remove_dir(&self, path: &Path) -> Result<(), OpError> {
        self.inner.remove_dir(path)
    }

    fn create_dir_all(&self, path: &Path) -> Result<(), OpError> {
        self.inner.create_dir_all(path)
    }

    fn checksum(&self, path: &Path) -> Result<u64, OpError> {
        self.inner.checksum(path)
    }

    fn copy_symlink(&self, from: &Path, to: &Path) -> Result<(), OpError> {
        self.inner.copy_symlink(from, to)
    }
}

/// Waits until the job reaches the state that the test waits for.
///
/// WHY: a test of a running job has to wait for the moment in which the
///       job is in the state it waits for. The helper returns the snapshot
///       of that moment, and it fails the test when the state does not come
///       in time — a test that waits without a deadline waits forever.
pub fn wait_for(
    queue: &JobQueue,
    id: JobId,
    condition: impl Fn(&JobSnapshot) -> bool,
    timeout: Duration,
) -> JobSnapshot {
    let deadline = Instant::now() + timeout;
    loop {
        let snapshot = queue.snapshot_of(id).expect("the job is known");
        if condition(&snapshot) {
            return snapshot;
        }
        assert!(
            Instant::now() < deadline,
            "the job did not reach the state: {snapshot:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Writes the given number of files into the directory.
///
/// WHY: the tests of the queue need a tree with many items, because a job
///       that copies two files is over before the test can look at it.
pub fn write_many(fs: &SlowFileSystem, directory: &str, count: usize) -> Vec<PathBuf> {
    (0..count)
        .map(|index| {
            let path = PathBuf::from(format!("{directory}/file-{index:03}.txt"));
            fs.write_file(&path, format!("payload {index}").as_bytes())
                .expect("the file could be written");
            path
        })
        .collect()
}
