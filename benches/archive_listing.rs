//! Criterion benchmark: the listing of an archive.
//!
//! WHAT: the benchmark builds a ZIP container with 5,000 entries in a
//!       temporary directory and measures the work a file panel has to do to
//!       show it: opening the container and handing every entry to the
//!       visitor that collects them. It also checks the threshold of the
//!       specification: the listing of 5,000 entries has to be ready in less
//!       than 500 milliseconds.
//! WHY:  the specification makes the target values of the performance
//!       section binding gates: "Die folgenden Zielwerte sind verbindliche
//!       Gates der CI, keine Absichtserklaerung." A benchmark that only
//!       prints a number does not hold a gate; a benchmark that fails when
//!       the number is too big does.
//!
//!       The container is written by the writer of the project and read by
//!       the reader of the project, so that the measurement covers the
//!       adapter and not only the file system: the entries of a container
//!       have to be decoded before the panel can show them, and the decoding
//!       is the work that the panel waits for.
//!
//!       The content of the entries is not read during the measurement. A
//!       listing shows the names and the sizes, and a file manager that
//!       reads the content of every entry to list it would be slower than
//!       one that does not.
//!
//! EXAMPLE:
//! cargo bench -p phaircommander-integration-tests --bench archive_listing

use std::fs;
use std::hint::black_box;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use criterion::{Criterion, criterion_group, criterion_main};
use phaircommander_archive::formats::zip::ZipArchiveWriter;
use phaircommander_archive::formats::{ArchiveWriter, EntryVisitor, VisitDecision, open_archive};
use phaircommander_archive::{ArchiveEntry, ArchiveError};

/// The number of entries the container of the benchmark holds.
///
/// WHY: the specification names 5,000 entries as the case of the
///       requirement "Archivliste mit 5.000 Eintraegen < 500 ms".
const ENTRY_COUNT: usize = 5_000;

/// The threshold of the specification for this measurement.
const THRESHOLD: Duration = Duration::from_millis(500);

/// The number of bytes every entry carries.
const ENTRY_SIZE: usize = 64;

/// The visitor that counts the entries of a container.
struct CountingVisitor {
    count: usize,
    total_size: u64,
}

impl EntryVisitor for CountingVisitor {
    fn visit(
        &mut self,
        entry: &ArchiveEntry,
        _content: Option<&mut dyn std::io::Read>,
    ) -> Result<VisitDecision, ArchiveError> {
        self.count += 1;
        self.total_size += entry.size;
        Ok(VisitDecision::Continue)
    }
}

/// The container of the benchmark and its path.
struct BenchmarkArchive {
    path: PathBuf,
}

impl BenchmarkArchive {
    /// Creates a container with ENTRY_COUNT entries.
    fn create() -> Self {
        let path = std::env::temp_dir().join(format!(
            "phaircommander-bench-archive-{}-{ENTRY_COUNT}.zip",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        let mut writer = match ZipArchiveWriter::create(&path) {
            Ok(writer) => writer,
            Err(error) => panic!("the container {path:?} could not be created: {error}"),
        };
        let payload = vec![b'p'; ENTRY_SIZE];
        for index in 0..ENTRY_COUNT {
            let name = format!("photos/image-{index:06}.jpg");
            let mut content = Cursor::new(payload.as_slice());
            if let Err(error) = writer.add_file(&name, ENTRY_SIZE as u64, &mut content) {
                panic!("the entry {name:?} could not be written: {error}");
            }
        }
        drop(writer);
        Self { path }
    }

    /// Returns the path of the container.
    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for BenchmarkArchive {
    /// Removes the container of the benchmark.
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Opens the container and returns the number of its entries.
fn list_entries(archive: &Path) -> (usize, u64) {
    let mut reader = match open_archive(archive) {
        Ok(reader) => reader,
        Err(error) => panic!("the container {archive:?} could not be opened: {error}"),
    };
    let mut visitor = CountingVisitor {
        count: 0,
        total_size: 0,
    };
    if let Err(error) = reader.for_each_entry(&mut visitor) {
        panic!("the entries of {archive:?} could not be read: {error}");
    }
    (visitor.count, visitor.total_size)
}

/// Measures the listing a number of times and returns the median duration.
fn measure_median(archive: &Path, runs: usize) -> Duration {
    let mut durations: Vec<Duration> = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        let (count, size) = list_entries(archive);
        durations.push(start.elapsed());
        black_box((count, size));
    }
    durations.sort();
    durations[durations.len() / 2]
}

/// The benchmark of the listing of an archive.
fn archive_listing(criterion: &mut Criterion) {
    let archive = BenchmarkArchive::create();

    let mut group = criterion.benchmark_group("archive_listing");
    group.sample_size(20);
    group.bench_function("list_5_000_entries", |bencher| {
        bencher.iter(|| list_entries(archive.path()));
    });
    group.finish();

    // The threshold check. The measurement of the criterion run above is the
    // detailed result; this is the gate: the listing of 5,000 entries has to
    // be ready in less than 500 milliseconds, otherwise the milestone is not
    // reached.
    let median = measure_median(archive.path(), 5);
    println!(
        "listing of an archive with {ENTRY_COUNT} entries: median {median:?} (threshold {THRESHOLD:?})"
    );
    assert!(
        median < THRESHOLD,
        "the listing of {ENTRY_COUNT} entries took {median:?}, the threshold is {THRESHOLD:?}"
    );
}

criterion_group!(benches, archive_listing);
criterion_main!(benches);
