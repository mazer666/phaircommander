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
//!       The benchmark measures the plain algorithm of the crate as well and
//!       proves that the threshold has teeth: the plain algorithm has to
//!       stay *below* the threshold. A threshold that every algorithm would
//!       reach is not a gate.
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

/// The polynomial of the CRC-32, in its reversed form.
const POLYNOMIAL: u32 = 0xedb8_8320;

/// The checksum of the plain algorithm, one table lookup per byte.
///
/// WHY: the algorithm that the crate carried before the fast path — one
///       lookup and one shift per byte — is written down here, so that the
///       benchmark can show that the threshold separates the two of them.
fn plain_checksum(bytes: &[u8]) -> u32 {
    let mut table = [0_u32; 256];
    for (index, entry) in table.iter_mut().enumerate() {
        let mut value = index as u32;
        for _ in 0..8 {
            value = if value & 1 == 1 {
                POLYNOMIAL ^ (value >> 1)
            } else {
                value >> 1
            };
        }
        *entry = value;
    }
    let mut state = 0xFFFF_FFFF_u32;
    for byte in bytes {
        let index = ((state ^ u32::from(*byte)) & 0xFF) as usize;
        state = table[index] ^ (state >> 8);
    }
    !state
}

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

    // The negative proof: the plain algorithm of the crate has to stay below
    // the threshold. Without this check the threshold could be a number
    // that every algorithm reaches, and the benchmark would be a measurement
    // without a gate.
    let start = Instant::now();
    let plain_value = black_box(plain_checksum(&data));
    let elapsed = start.elapsed();
    let plain_per_second = (SIZE as f64 / elapsed.as_secs_f64()) as u64;
    println!(
        "the plain algorithm checksums {SIZE} bytes in {elapsed:?} => \
         {plain_per_second} bytes per second (value {plain_value:08x})"
    );
    assert_eq!(
        plain_value, value,
        "the two algorithms compute other checksums"
    );
    assert!(
        plain_per_second < THROUGHPUT_THRESHOLD,
        "the plain algorithm reached {plain_per_second} bytes per second and \
         would not have failed the threshold {THROUGHPUT_THRESHOLD} — the \
         threshold has no teeth"
    );
}

criterion_group!(benches, checksum_throughput);
criterion_main!(benches);
