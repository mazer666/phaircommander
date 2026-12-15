// SPDX-License-Identifier: AGPL-3.0-or-later
//! Criterion benchmark: the throughput of a sequential copy.
//!
//! WHAT: the benchmark copies a file of 64 mebibytes twice on the same
//!       medium: once with the raw calls of the standard library and once
//!       with the copy of the product — the adapter of the host machine and
//!       the mode `Quick` of the operations. It compares the two
//!       throughputs and checks the threshold of the specification: the copy
//!       of the product has to reach at least 80 % of the bandwidth of the
//!       medium.
//! WHY:  the specification makes the target values of the performance
//!       section binding gates: "Die folgenden Zielwerte sind verbindende
//!       Gates der CI, keine Absichtserklaerung." A benchmark that only
//!       prints a number does not hold a gate; a benchmark that fails when
//!       the number is too big does.
//!
//!       The comparison is the point, not the absolute number: a copy that
//!       is much slower than the medium costs the user the time of the
//!       copy, and the number of the machine is a number of the machine.
//!
//!       The reference is not a second copy: it is the *reading* and the
//!       *writing* of the same volume on the same medium, measured
//!       separately. A copy does exactly those two things, so the sum of
//!       the two is the time the medium needs for the work of a copy. A
//!       copy that reads its source twice, or that copies a file block by
//!       block and then reads the target again to verify it, needs more
//!       time than that sum — and the factor says so.
//!
//!       The rounds alternate their order, because the medium of a shared
//!       machine is not quiet: the writeback of one round slows the next
//!       one down. An order that never changes would measure that
//!       neighbour and not the copy. The median over the rounds is the
//!       number that means something, because a single round can be
//!       delayed by the machine and a median cannot.
//!
//! EXAMPLE:
//! cargo bench -p phaircommander-desktop --bench sequential_copy

use std::fs;
use std::hint::black_box;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use criterion::{Criterion, criterion_group, criterion_main};
use phaircommander_desktop::filesystem::HostFileSystem;
use phaircommander_ops::copy::copy_one_file;
use phaircommander_ops::edit::JobControl;
use phaircommander_ops::progress::{JobContext, ProgressSink, ProgressUpdate};
use phaircommander_ops::{CopyMode, CopyPolicy};

/// The size of the file that is copied.
const FILE_SIZE: usize = 64 * 1024 * 1024;

/// The size of the block that the benchmark reads and writes.
const BLOCK_SIZE: usize = 64 * 1024;

/// The number of the rounds that are measured.
const ROUNDS: usize = 9;

/// The factor the copy has to reach.
///
/// WHY: the specification demands 80 % of the bandwidth of the medium. The
///       copy reads the file and writes it, and it does the two things that
///       the reading and the writing do — nothing more.
const FACTOR_THRESHOLD: f64 = 0.8;

/// The sink that throws the reports of the job away.
struct Silent;

impl ProgressSink for Silent {
    fn report(&mut self, _update: ProgressUpdate) {}
}

/// The directory of the benchmark and the files that are used.
struct BenchmarkMedium {
    directory: PathBuf,
    source: PathBuf,
    write_target: PathBuf,
    copy_target: PathBuf,
}

impl BenchmarkMedium {
    /// Creates the directory with the file that is copied.
    fn create() -> Self {
        let directory =
            std::env::temp_dir().join(format!("phaircommander-bench-copy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        if let Err(error) = fs::create_dir_all(&directory) {
            panic!("the directory {directory:?} could not be created: {error}");
        }
        let source = directory.join("source.bin");
        let write_target = directory.join("write.bin");
        let copy_target = directory.join("copy.bin");

        // The file is written in blocks, so that the benchmark does not need
        // 64 mebibytes of memory at once.
        let block = vec![b'p'; 1024 * 1024];
        let mut file = match fs::File::create(&source) {
            Ok(file) => file,
            Err(error) => panic!("the file {source:?} could not be created: {error}"),
        };
        for _ in 0..(FILE_SIZE / block.len()) {
            if let Err(error) = file.write_all(&block) {
                panic!("the file {source:?} could not be written: {error}");
            }
        }
        if let Err(error) = file.sync_all() {
            panic!("the file {source:?} could not be flushed: {error}");
        }
        Self {
            directory,
            source,
            write_target,
            copy_target,
        }
    }
}

impl Drop for BenchmarkMedium {
    /// Removes the directory of the benchmark.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

/// Reads the file and throws the content away.
///
/// WHY: the reference is the reading of the medium, and the reading has to
///       do the same work as the reading inside a copy: read the file
///       block by block until the end.
fn read_only(source: &Path) -> Duration {
    let start = Instant::now();
    let mut input = match fs::File::open(source) {
        Ok(file) => file,
        Err(error) => panic!("the file {source:?} could not be opened: {error}"),
    };
    let mut block = vec![0_u8; BLOCK_SIZE];
    let mut bytes = 0_u64;
    loop {
        let read = match input.read(&mut block) {
            Ok(read) => read,
            Err(error) => panic!("the file {source:?} could not be read: {error}"),
        };
        if read == 0 {
            break;
        }
        bytes += read as u64;
    }
    black_box(bytes);
    // WHY: the file handle is closed before the clock is read. The close
    //       costs time on a shared medium, and the copy of the product
    //       closes its handle inside the measured time as well.
    drop(input);
    start.elapsed()
}

/// Writes a file of the size of the source and throws the content away.
///
/// WHY: the reference is the writing of the medium, and the writing has to
///       do the same work as the writing inside a copy: write the volume
///       block by block to a file of the medium.
fn write_only(target: &Path) -> Duration {
    let start = Instant::now();
    let mut output = match fs::File::create(target) {
        Ok(file) => file,
        Err(error) => panic!("the file {target:?} could not be created: {error}"),
    };
    let block = vec![b'w'; BLOCK_SIZE];
    let mut written = 0_u64;
    while (written as usize) < FILE_SIZE {
        if let Err(error) = output.write_all(&block) {
            panic!("the file {target:?} could not be written: {error}");
        }
        written += block.len() as u64;
    }
    if let Err(error) = output.flush() {
        panic!("the file {target:?} could not be flushed: {error}");
    }
    black_box(written);
    drop(output);
    start.elapsed()
}

/// Copies the file with the copy of the product.
fn product_copy(source: &Path, target: &Path) -> Duration {
    let fs = HostFileSystem::new();
    let control = Arc::new(JobControl::new());
    let mut context = JobContext::new(control, Box::new(Silent));
    let start = Instant::now();
    let bytes = match copy_one_file(
        &fs,
        source,
        target,
        CopyMode::Quick,
        &CopyPolicy::strict(),
        &mut context,
    ) {
        Ok(bytes) => bytes,
        Err(error) => panic!("the file {source:?} could not be copied: {error}"),
    };
    black_box(bytes);
    start.elapsed()
}

/// The median of a list of durations.
///
/// WHY: the medium of a shared machine is not quiet, and a single round can
///       be delayed by the writeback of its neighbour. The median is the
///       value that a delay does not move.
fn median(values: &mut [Duration]) -> Duration {
    values.sort();
    values[values.len() / 2]
}

/// The benchmark of the throughput of a sequential copy.
fn sequential_copy(criterion: &mut Criterion) {
    let medium = BenchmarkMedium::create();

    // WHY: both paths run once before the measurement. The first run
    //       fills the page cache of the system, and a comparison between a
    //       warm path and a cold one would say nothing about the copy.
    product_copy(&medium.source, &medium.copy_target);
    read_only(&medium.source);
    write_only(&medium.write_target);

    let mut group = criterion.benchmark_group("sequential_copy");
    group.sample_size(10);
    group.bench_function("copy_64_mib", |bencher| {
        bencher.iter(|| product_copy(&medium.source, &medium.copy_target));
    });
    group.finish();

    // The threshold check: the copy of the product has to reach at least
    // 80 % of the bandwidth of the medium. The reference is the reading and
    // the writing of the same volume on the same medium.
    let mut reads = Vec::with_capacity(ROUNDS);
    let mut writes = Vec::with_capacity(ROUNDS);
    let mut copies = Vec::with_capacity(ROUNDS);
    for round in 0..ROUNDS {
        // WHY: the order of the round changes. A fixed order would let the
        //       writeback of the previous round fall on the same path in
        //       every round, and the benchmark would measure the machine
        //       instead of the copy.
        if round % 2 == 0 {
            reads.push(read_only(&medium.source));
            writes.push(write_only(&medium.write_target));
            copies.push(product_copy(&medium.source, &medium.copy_target));
        } else {
            copies.push(product_copy(&medium.source, &medium.copy_target));
            writes.push(write_only(&medium.write_target));
            reads.push(read_only(&medium.source));
        }
    }

    let read_time = median(&mut reads);
    let write_time = median(&mut writes);
    let copy_time = median(&mut copies);
    let reference = read_time + write_time;
    let factor = reference.as_secs_f64() / copy_time.as_secs_f64();
    println!(
        "sequential copy of {FILE_SIZE} bytes: reading {read_time:?}, writing {write_time:?}, \
         copy {copy_time:?}, factor {factor:.3} (threshold {FACTOR_THRESHOLD:.2})"
    );
    assert!(
        factor >= FACTOR_THRESHOLD,
        "the copy reached the factor {factor:.3} of the bandwidth of the medium, \
         the threshold is {FACTOR_THRESHOLD:.2}"
    );
}

criterion_group!(benches, sequential_copy);
criterion_main!(benches);
