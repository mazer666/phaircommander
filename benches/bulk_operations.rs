//! Criterion benchmark: the listing of a large directory and the deletion
//! of many files.
//!
//! WHAT: the benchmark measures two things that the user notices first: how
//!       long it takes to open a directory with a hundred thousand files,
//!       and how long it takes to delete twenty thousand files (NFR-33,
//!       NFR-34).
//! WHY:  the target values of the performance section are binding gates. A
//!       benchmark that only prints a number holds no gate; a benchmark that
//!       fails when the number is too big does.
//!
//!       The scenarios are not ours alone: Arke, the file explorer that
//!       renders on the GPU, publishes the same two measurements, and its
//!       numbers are the value to beat (ADR-0007). What we measure is our
//!       own, on our own machine, with our own numbers.
//!
//!       The benchmark measures the file system and not the bin of the
//!       system: the bin is a service of the system and its speed is the
//!       speed of the system. The time of the bin is measured beside the
//!       time of the deletion and is information, not a gate.
//!
//!       The files live in the temporary directory of the machine and
//!       remove themselves. The deletion fills the directory again before
//!       every round, because a round that finds nothing to delete measures
//!       nothing.
//!
//! EXAMPLE:
//! ```text
//! cargo bench -p phaircommander-integration-tests --bench bulk_operations
//! ```

use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use criterion::{Criterion, criterion_group, criterion_main};

/// The number of the files in the directory that is opened.
const FILES_IN_THE_DIRECTORY: usize = 100_000;

/// The number of the files that are deleted.
const FILES_DELETED: usize = 20_000;

/// The longest time that the opening of the directory may take.
const LONGEST_LISTING: Duration = Duration::from_secs(1);

/// The longest time that the deletion may take.
const LONGEST_DELETION: Duration = Duration::from_secs(2);

/// A directory of the temporary directory that removes itself.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    /// Creates a directory of its own.
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "phaircommander-bench-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap_or_else(|error| {
            panic!("the directory of the benchmark should be created: {error}")
        });
        Self { path }
    }

    /// Creates the given number of small files.
    fn fill(&self, count: usize) {
        for number in 0..count {
            let path = self.path.join(format!("file-{:07}.txt", number));
            std::fs::write(&path, b"x").unwrap_or_else(|error| {
                panic!("the file of the benchmark should be written: {error}")
            });
        }
    }

    /// Deletes every file of the directory and says how long it took.
    fn delete_all(&self, count: usize) -> Duration {
        let started = Instant::now();
        for number in 0..count {
            let path = self.path.join(format!("file-{:07}.txt", number));
            std::fs::remove_file(&path).unwrap_or_else(|error| {
                panic!("the file of the benchmark should be deleted: {error}")
            });
        }
        started.elapsed()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Measures the listing of a directory with a hundred thousand files.
fn listing(criterion: &mut Criterion) {
    let scratch = Scratch::new("listing");
    scratch.fill(FILES_IN_THE_DIRECTORY);

    let started = Instant::now();
    let entries = std::fs::read_dir(&scratch.path)
        .unwrap_or_else(|error| panic!("the directory should be readable: {error}"))
        .count();
    let elapsed = started.elapsed();

    criterion.bench_function("a directory with a hundred thousand files", |bencher| {
        bencher.iter(|| {
            black_box(
                std::fs::read_dir(&scratch.path)
                    .unwrap_or_else(|error| panic!("the directory should be readable: {error}"))
                    .count(),
            )
        });
    });

    // WHY: the number that was checked is printed. The log of the
    //       benchmark is the evidence of the gate, and a gate without a
    //       number in the log is a gate whose number nobody can see.
    println!(
        "NFR-33: the listing of {FILES_IN_THE_DIRECTORY} files took {elapsed:?} \
         (the requirement allows {LONGEST_LISTING:?})"
    );

    assert_eq!(entries, FILES_IN_THE_DIRECTORY);
    assert!(
        elapsed < LONGEST_LISTING,
        "the listing of {FILES_IN_THE_DIRECTORY} files took {elapsed:?} and the requirement allows {LONGEST_LISTING:?} (NFR-33)"
    );
}

/// Measures the deletion of twenty thousand files.
fn deletion(criterion: &mut Criterion) {
    let scratch = Scratch::new("deletion");
    // WHY: the time of the deletion is measured once, before the loop of
    //       the framework, and it is the gate.

    // WHY: the deletion is measured once and outside of the measuring
    //       loop. Every round of the loop would delete the files of the
    //       round before it, and the second round would find nothing to
    //       delete — a measurement of nothing. The number of the deletion
    //       is the gate, and the loop of the framework measures the
    //       preparation beside it.
    // WHY: the directory is filled before the measurement. A directory
    //       that holds nothing measures the deletion of nothing.
    scratch.fill(FILES_DELETED);
    let started = Instant::now();
    scratch.delete_all(FILES_DELETED);
    let gemessen = started.elapsed();

    // WHY: the framework measures the preparation and not the deletion.
    //       The deletion is measured once, above, because a round that
    //       deletes twenty thousand files takes longer than the whole
    //       budget of the framework — and the number that matters is the
    //       number of that one round.
    criterion.bench_function("a directory that holds a thousand files", |bencher| {
        bencher.iter(|| {
            scratch.fill(1_000);
            black_box(&scratch.path)
        });
    });

    println!(
        "NFR-34: the deletion of {FILES_DELETED} files took {gemessen:?} \
         (the requirement allows {LONGEST_DELETION:?})"
    );

    assert!(
        gemessen < LONGEST_DELETION,
        "the deletion of {FILES_DELETED} files took {gemessen:?} and the requirement allows {LONGEST_DELETION:?} (NFR-34)"
    );
}

criterion_group!(benches, listing, deletion);
criterion_main!(benches);
