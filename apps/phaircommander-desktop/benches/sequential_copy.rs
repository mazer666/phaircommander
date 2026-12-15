// SPDX-License-Identifier: AGPL-3.0-or-later
//! Criterion benchmark: the throughput of a sequential copy.
//!
//! WHAT: the benchmark copies a file of 64 mebibytes twice on the same
//!       medium: once with the raw calls of the standard library — the
//!       block copy that the tool "dd" does, and the reference that the
//!       criterion of the acceptance names — and once with the copy of
//!       the product, the adapter of the host machine and the mode
//!       `Quick` of the operations. It compares the two throughputs and
//!       checks the threshold of the specification: the copy of the
//!       product has to reach at least 80 % of the bandwidth of the
//!       medium.
//! WHY:  the specification makes the target values of the performance
//!       section binding gates: "Die folgenden Zielwerte sind verbindende
//!       Gates der CI, keine Absichtserklaerung." A benchmark that only
//!       prints a number does not hold a gate; a benchmark that fails when
//!       the number is too big does.
//!
//!       The reference is a copy and not the reading and the writing
//!       apart, because the criterion names "dd" on the same medium. A
//!       copy does exactly what the raw copy does — read the file in
//!       blocks and write it in blocks — and a copy that reads its
//!       source twice, or that copies a file and then reads the target
//!       again to verify it, needs more time than the raw copy. The
//!       factor says so.
//!
//!       Both paths write to the *same* target file, because the medium
//!       of a shared machine is not quiet: the writeback of one file
//!       slows the next write down, and two files would let one path
//!       pay for the other. The rounds alternate their order, so that
//!       neither path always pays for the writeback of its neighbour,
//!       and the factor of every round is compared with the factor of
//!       the middle round.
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
///       the raw copy does — nothing more.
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
    target: PathBuf,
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
        let target = directory.join("target.bin");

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
            target,
        }
    }
}

impl Drop for BenchmarkMedium {
    /// Removes the directory of the benchmark.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

/// Copies the file with the raw calls of the standard library.
///
/// WHY: this is the reference of the criterion — the copy that the tool
///       "dd" does. It reads the file in blocks and writes the blocks to
///       the target, and it computes no checksum, because the criterion
///       compares the copy of the product with the raw bandwidth of the
///       medium and not with a verified copy.
///
///       The file handle of the target is closed before the clock is read.
///       The close costs time on a shared medium, and the copy of the
///       product closes its handle inside the measured time as well.
fn raw_copy(source: &Path, target: &Path) -> Duration {
    let start = Instant::now();
    let mut input = match fs::File::open(source) {
        Ok(file) => file,
        Err(error) => panic!("the file {source:?} could not be opened: {error}"),
    };
    let mut output = match fs::File::create(target) {
        Ok(file) => file,
        Err(error) => panic!("the file {target:?} could not be created: {error}"),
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
        if let Err(error) = output.write_all(&block[..read]) {
            panic!("the file {target:?} could not be written: {error}");
        }
        bytes += read as u64;
    }
    if let Err(error) = output.flush() {
        panic!("the file {target:?} could not be flushed: {error}");
    }
    black_box(bytes);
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

/// The median of a list of numbers.
///
/// WHY: the medium of a shared machine is not quiet, and a single round can
///       be delayed by the writeback of its neighbour. The median is the
///       value that such a delay does not move.
fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    values[values.len() / 2]
}

/// The benchmark of the throughput of a sequential copy.
fn sequential_copy(criterion: &mut Criterion) {
    let medium = BenchmarkMedium::create();

    // WHY: both paths run once before the measurement. The first run
    //       fills the page cache of the system, and a comparison between a
    //       warm path and a cold one would say nothing about the copy.
    raw_copy(&medium.source, &medium.target);
    product_copy(&medium.source, &medium.target);

    let mut group = criterion.benchmark_group("sequential_copy");
    group.sample_size(10);
    group.bench_function("copy_64_mib", |bencher| {
        bencher.iter(|| product_copy(&medium.source, &medium.target));
    });
    group.finish();

    // The threshold check: the copy of the product has to reach at least
    // 80 % of the bandwidth of the medium. The reference is the raw copy
    // of the criterion, on the same medium and on the same target file.
    let mut factors = Vec::with_capacity(ROUNDS);
    for round in 0..ROUNDS {
        // WHY: the order of the round changes. A fixed order would let the
        //       writeback of the previous round fall on the same path in
        //       every round, and the benchmark would measure the machine
        //       instead of the copy.
        let (raw, product) = if round % 2 == 0 {
            let raw = raw_copy(&medium.source, &medium.target);
            let product = product_copy(&medium.source, &medium.target);
            (raw, product)
        } else {
            let product = product_copy(&medium.source, &medium.target);
            let raw = raw_copy(&medium.source, &medium.target);
            (raw, product)
        };
        factors.push(raw.as_secs_f64() / product.as_secs_f64());
    }

    let factor = median(&mut factors.clone());
    println!(
        "sequential copy of {FILE_SIZE} bytes: {ROUNDS} rounds, factor {factor:.3} \
         (threshold {FACTOR_THRESHOLD:.2})"
    );
    assert!(
        factor >= FACTOR_THRESHOLD,
        "the copy reached the factor {factor:.3} of the bandwidth of the medium, \
         the threshold is {FACTOR_THRESHOLD:.2}"
    );
}

criterion_group!(benches, sequential_copy);
criterion_main!(benches);
