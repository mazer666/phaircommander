// SPDX-License-Identifier: AGPL-3.0-or-later
//! Criterion benchmark: the throughput of the checksum.
//!
//! WHAT: the benchmark computes the checksum of 64 mebibytes of data in the
//!       memory and measures how many megabytes per second the checksum of
//!       the product reaches. It checks the threshold: the checksum has to
//!       be faster than the medium it runs on.
//! WHY:  the verified copy is the default mode of the product, and it
//!       computes the checksum of the source while it copies and the
//!       checksum of the target after it. The copy therefore reads the file
//!       twice and computes two checksums over it. A checksum that is
//!       slower than the medium would make the verified copy slower than
//!       the plain copy, and the criterion of the performance section — the
//!       copy reaches at least 80 % of the bandwidth of the medium
//!       (NFR-06) — could not hold for the mode the user gets by default.
//!
//!       The measurement reads no file: it measures the checksum alone, so
//!       that the number says something about the checksum and not about
//!       the medium.
//!
//! EXAMPLE:
//! cargo bench -p phaircommander-core --bench checksum_throughput

use std::hint::black_box;
use std::time::Instant;

use criterion::{Criterion, criterion_group, criterion_main};
use phaircommander_core::checksum::Crc32;

/// The number of bytes that the benchmark checksums.
const SIZE: usize = 64 * 1024 * 1024;

/// The number of bytes that the checksum has to process per second.
///
/// WHY: the medium of the measurement copies about 1 GiB per second, and
///       the checksum is computed twice over the copied volume. A
///       checksum that is slower than that would cost more time than the
///       copy itself. The plain algorithm of the product reached 390 MB/s
///       and would not have reached this threshold — the threshold has
///       teeth.
const THROUGHPUT_THRESHOLD: u64 = 1_000_000_000;

/// The benchmark of the throughput of the checksum.
fn checksum_throughput(criterion: &mut Criterion) {
    let data = vec![0x5a_u8; SIZE];

    let mut group = criterion.benchmark_group("checksum");
    group.sample_size(10);
    group.bench_function("crc32_64_mib", |bencher| {
        bencher.iter(|| {
            let mut checksum = Crc32::new();
            checksum.update(black_box(&data));
            black_box(checksum.finish());
        });
    });
    group.finish();

    // The threshold check: the checksum has to be faster than the medium
    // that carries the copy.
    let start = Instant::now();
    let mut checksum = Crc32::new();
    checksum.update(&data);
    let value = black_box(checksum.finish());
    let elapsed = start.elapsed();
    let per_second = (SIZE as f64 / elapsed.as_secs_f64()) as u64;
    println!(
        "checksum of {SIZE} bytes in {elapsed:?} => {per_second} bytes per second \
         (threshold {THROUGHPUT_THRESHOLD}, value {value:08x})"
    );
    assert!(
        per_second >= THROUGHPUT_THRESHOLD,
        "the checksum reached {per_second} bytes per second, the threshold is \
         {THROUGHPUT_THRESHOLD}"
    );
}

criterion_group!(benches, checksum_throughput);
criterion_main!(benches);
