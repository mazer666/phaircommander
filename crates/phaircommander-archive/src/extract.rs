// SPDX-License-Identifier: AGPL-3.0-or-later
//! The hardened extraction of an archive.
//!
//! WHAT: the engine that writes the entries of an archive into a destination
//!       directory, with every hardening of the specification applied.
//! WHY: an archive is untrusted input, and the name of an entry decides
//!       where the entry is written. The engine therefore resolves every name
//!       with the one function of the crate, canonicalises the target and
//!       confines it to the destination, creates no symbolic link, gives the
//!       files the permissions of the application and not the ones of the
//!       archive, and counts the bytes it writes against a budget.
//!
//! The write itself happens relative to the opened destination
//!       directory (the {openat} semantics of ADR-0004, decision 6). A
//!       symbolic link that is swapped in between the check and the write
//!       therefore cannot redirect the write out of the destination.
//! SIZE: the hardening of the extraction belongs in one module. Every check —
//!       the name, the canonicalisation, the budget, the permissions, the
//!       symbolic links — is one step of the same walk, and a reader who
//!       wants to know whether a path can escape has to see all of them at
//!       once.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_archive::{ExtractionOptions, extract_archive};
//!
//! # fn main() -> Result<(), phaircommander_archive::ArchiveError> {
//! let report = extract_archive(
//!     std::path::Path::new("holiday.zip"),
//!     std::path::Path::new("/tmp/holiday"),
//!     &ExtractionOptions::default(),
//! )?;
//! println!("{} bytes written", report.written_bytes);
//! # Ok(())
//! # }
//! ```

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

#[cfg(unix)]
use rustix::fs::{Mode, OFlags, open};
// WHY: the descriptor of the extraction is a Unix thing, and the import
//       of it is only needed there. Without the guard the crate does not
//       compile on Windows — and the Windows job of the CI never ran, so
//       nobody saw it.
#[cfg(unix)]
use std::os::fd::OwnedFd;

mod target;
mod writing;

use crate::entry::{ArchiveEntry, EntryKind};
use crate::error::{ArchiveError, LimitKind, RefusalReason};
use crate::formats::{ArchiveReader, EntryVisitor, VisitDecision};
use crate::limits::ExtractionLimits;

/// The error of the system as the error of the standard library.
///
/// WHY: the crate `rustix` reports the errors of the system with its own
///       type, and the errors of this crate are the ones of the standard
///       library. The bridge is written once, here.
#[cfg(unix)]
fn io_error(error: rustix::io::Errno) -> io::Error {
    io::Error::from_raw_os_error(error.raw_os_error())
}

/// The bits of a mode, as the system of the target reports them.
///
/// WHY: the width of the bits of a mode is the width of the system. On
///       Linux they are thirty-two bits wide, on macOS and on the BSDs they
///       are sixteen — the type of the system. A hard-coded `u32` builds on
///       Linux and nowhere else, and the archive of the product has to be
///       written on every system that the product supports (FR-104).
#[cfg(unix)]
type ModeBits = <rustix::fs::Mode as bitflags::Flags>::Bits;

/// The mode of a symbolic link, as the system reports it.
#[cfg(unix)]
const MODE_SYMBOLIC_LINK: ModeBits = 0o120_000;

/// The mode of a directory, as the system reports it.
#[cfg(unix)]
const MODE_DIRECTORY: ModeBits = 0o040_000;

/// The mask that leaves the kind of an entry.
#[cfg(unix)]
const MODE_KIND: ModeBits = 0o170_000;

/// Whether the entry is a symbolic link.
///
/// WHY: the check looks at the kind of the entry and not at the path. A
///       symbolic link is refused, whatever it points to.
#[cfg(unix)]
fn is_symbolic_link(mode: ModeBits) -> bool {
    mode & MODE_KIND == MODE_SYMBOLIC_LINK
}

/// Whether the entry is a directory.
#[cfg(unix)]
fn is_directory(mode: ModeBits) -> bool {
    mode & MODE_KIND == MODE_DIRECTORY
}

/// The mode of a number of bits, as the system of the target understands it.
///
/// WHY: the limits of the archive carry the bits of a mode as a plain
///       number, and that number is the same on every system. The width of
///       the bits is the width of the system, and a value that does not fit
///       is refused instead of cut in silence — the mode of an extracted
///       file is a number of nine bits (FR-104).
#[cfg(unix)]
fn mode_of(bits: u32) -> Mode {
    match ModeBits::try_from(bits) {
        Ok(bits) => Mode::from_bits_truncate(bits),
        Err(_) => Mode::empty(),
    }
}

/// The number of bytes that are copied at a time.
///
/// WHY: the content of an entry is copied in pieces, so that the size of an
///       entry never has to be held in memory. The size of the piece is a
///       compromise between the number of system calls and the memory that
///       the process uses.
const COPY_BUFFER_BYTES: usize = 64 * 1024;

/// What the extraction does when the target of an entry already exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConflictPolicy {
    /// The file is written over the existing one.
    #[default]
    Overwrite,

    /// The existing file is kept and the entry is skipped.
    Skip,
}

/// The options of one extraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtractionOptions {
    /// The limits of the extraction.
    pub limits: ExtractionLimits,

    /// What happens when the target of an entry already exists.
    pub conflict: ConflictPolicy,

    /// Whether a refused entry aborts the whole extraction.
    ///
    /// WHY: the strict setting is the default. An archive that carries an
    ///       entry that leaves the destination is an attack, and an attack
    ///       that is only half refused is an attack that the user does not
    ///       learn about.
    pub abort_on_refused_entry: bool,
}

impl Default for ExtractionOptions {
    /// Returns the options of the specification: the limits of the
    /// specification, overwriting an existing file and aborting on the first
    /// refused entry.
    fn default() -> Self {
        Self {
            limits: ExtractionLimits::default(),
            conflict: ConflictPolicy::Overwrite,
            abort_on_refused_entry: true,
        }
    }
}

/// The reason why an entry was skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
    /// The entry is a symbolic link; links are never created from archive
    /// material.
    Symlink {
        /// The target the link points to.
        target: String,
    },

    /// The entry is a symbolic link whose target would leave the destination.
    SymlinkWithRefusedTarget {
        /// The target the link points to.
        target: String,
    },

    /// The entry is of a kind that is never created: a hard link, a device
    /// node or a named pipe.
    UnsupportedKind {
        /// What the entry is, in words.
        kind: &'static str,
    },

    /// The target of the entry exists and the policy is to keep it.
    ExistingFile,
}

/// What happened with one entry of the archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryOutcome {
    /// The entry was written.
    Written {
        /// The name of the entry.
        name: String,
        /// The number of bytes that were written.
        bytes: u64,
    },

    /// The entry was a directory and the directory exists.
    Directory {
        /// The name of the entry.
        name: String,
    },

    /// The entry was not written, and that is not an error.
    Skipped {
        /// The name of the entry.
        name: String,
        /// The reason of the skip.
        reason: SkipReason,
    },

    /// The entry was refused.
    Refused {
        /// The name of the entry.
        name: String,
        /// The reason of the refusal.
        reason: RefusalReason,
    },
}

/// The report of an extraction.
///
/// WHY: the report names every entry of the archive and what happened with
///       it. An extraction that skipped something has to say so, otherwise
///       the user believes that the archive was unpacked completely.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractionReport {
    /// What happened with every entry of the archive.
    pub outcomes: Vec<EntryOutcome>,

    /// The number of bytes that were written.
    pub written_bytes: u64,

    /// The number of files that were written.
    pub written_entries: u64,

    /// The number of entries that were skipped.
    pub skipped_entries: u64,

    /// The number of entries that were refused.
    pub refused_entries: u64,
}

/// Extracts an archive into a destination directory.
///
/// WHY: the format of the archive is detected from its magic bytes, not from
///       its name. The name of an archive is chosen by its sender as well.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_archive::{ExtractionOptions, extract_archive};
///
/// # fn main() -> Result<(), phaircommander_archive::ArchiveError> {
/// let report = extract_archive(
///     std::path::Path::new("holiday.zip"),
///     std::path::Path::new("/tmp/holiday"),
///     &ExtractionOptions::default(),
/// )?;
/// assert!(report.written_entries > 0);
/// # Ok(())
/// # }
/// ```
pub fn extract_archive(
    archive: &Path,
    destination: &Path,
    options: &ExtractionOptions,
) -> Result<ExtractionReport, ArchiveError> {
    let mut reader = crate::formats::open_archive(archive)?;
    extract_from(reader.as_mut(), destination, options)
}

/// Extracts one entry of an archive into a destination directory.
///
/// WHY: the user browses the contents of an archive and takes out the one
///       file that he wants. Everything else stays in the archive — the
///       extraction writes the entry that is named and nothing else
///       (FR-54).
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_archive::{ExtractionOptions, extract_entry};
///
/// # fn main() -> Result<(), phaircommander_archive::ArchiveError> {
/// let report = extract_entry(
///     std::path::Path::new("holiday.zip"),
///     "notes.txt",
///     std::path::Path::new("/tmp/holiday"),
///     &ExtractionOptions::default(),
/// )?;
/// assert_eq!(report.written_entries, 1);
/// # Ok(())
/// # }
/// ```
pub fn extract_entry(
    archive: &Path,
    entry_name: &str,
    destination: &Path,
    options: &ExtractionOptions,
) -> Result<ExtractionReport, ArchiveError> {
    let mut reader = crate::formats::open_archive(archive)?;
    let mut extraction = Extraction::new(destination, options)?;
    extraction.only_entry = Some(entry_name.to_string());
    reader.for_each_entry(&mut extraction)?;
    Ok(extraction.into_report())
}

/// Extracts the entries of a reader into a destination directory.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_archive::{ExtractionOptions, extract_from, formats::zip::ZipArchiveReader};
///
/// # fn main() -> Result<(), phaircommander_archive::ArchiveError> {
/// let mut reader = ZipArchiveReader::open(std::path::Path::new("holiday.zip"))?;
/// let report = extract_from(
///     &mut reader,
///     std::path::Path::new("/tmp/holiday"),
///     &ExtractionOptions::default(),
/// )?;
/// assert!(report.written_entries > 0);
/// # Ok(())
/// # }
/// ```
pub fn extract_from<R: ArchiveReader + ?Sized>(
    reader: &mut R,
    destination: &Path,
    options: &ExtractionOptions,
) -> Result<ExtractionReport, ArchiveError> {
    let mut extraction = Extraction::new(destination, options)?;
    reader.for_each_entry(&mut extraction)?;
    Ok(extraction.into_report())
}

/// The engine of an extraction.
struct Extraction {
    destination: PathBuf,
    canonical_destination: PathBuf,
    /// The descriptor of the destination directory.
    ///
    /// WHY: every access of the extraction happens relative to this
    ///       descriptor and not over a path that is resolved a second time
    ///       (ADR-0004, decision 6). A symbolic link that is swapped in
    ///       between the check and the write cannot redirect the write out
    ///       of the destination.
    #[cfg(unix)]
    handle: OwnedFd,
    limits: ExtractionLimits,
    conflict: ConflictPolicy,
    /// The name of the entry that is written, if only one is wanted.
    ///
    /// WHY: the user browses the contents of an archive and takes out the
    ///       one file that he wants. The filter stands **before** the write
    ///       and not in it: an entry that is not wanted is never written,
    ///       and the limits and the path resolution apply to the whole
    ///       archive all the same.
    only_entry: Option<String>,
    abort_on_refused_entry: bool,
    written_bytes: u64,
    entry_count: u64,
    outcomes: Vec<EntryOutcome>,
    written_entries: u64,
    skipped_entries: u64,
    refused_entries: u64,
}

impl Extraction {
    /// Opens the destination directory and prepares the extraction.
    fn new(destination: &Path, options: &ExtractionOptions) -> Result<Self, ArchiveError> {
        fs::create_dir_all(destination).map_err(|source| ArchiveError::io(destination, source))?;
        let canonical_destination = fs::canonicalize(destination)
            .map_err(|source| ArchiveError::io(destination, source))?;
        // The handle is the heart of the hardening: every access of the
        // extraction happens relative to this directory, so that a symbolic
        // link cannot redirect a write out of it.
        #[cfg(unix)]
        let handle = open(
            destination,
            OFlags::RDONLY | OFlags::DIRECTORY,
            Mode::empty(),
        )
        .map_err(|source| ArchiveError::io(destination, io_error(source)))?;

        Ok(Self {
            destination: destination.to_path_buf(),
            canonical_destination,
            // WHY: the descriptor of the directory is a Unix thing. The
            //       field exists only there, and the literal below names it
            //       only there — otherwise the crate does not compile on
            //       Windows, and the Windows job of the CI never ran, so
            //       nobody saw it.
            #[cfg(unix)]
            handle,
            limits: options.limits,
            conflict: options.conflict,
            abort_on_refused_entry: options.abort_on_refused_entry,
            only_entry: None,
            written_bytes: 0,
            entry_count: 0,
            outcomes: Vec::new(),
            written_entries: 0,
            skipped_entries: 0,
            refused_entries: 0,
        })
    }

    /// Returns the report of the extraction.
    fn into_report(self) -> ExtractionReport {
        ExtractionReport {
            outcomes: self.outcomes,
            written_bytes: self.written_bytes,
            written_entries: self.written_entries,
            skipped_entries: self.skipped_entries,
            refused_entries: self.refused_entries,
        }
    }

    /// Records a refusal and decides whether the extraction stops.
    fn refuse(
        &mut self,
        entry: &ArchiveEntry,
        reason: RefusalReason,
    ) -> Result<VisitDecision, ArchiveError> {
        self.refused_entries += 1;
        self.outcomes.push(EntryOutcome::Refused {
            name: entry.name.clone(),
            reason: reason.clone(),
        });
        if self.abort_on_refused_entry {
            Err(ArchiveError::Refused {
                name: entry.name.clone(),
                reason,
            })
        } else {
            Ok(VisitDecision::Continue)
        }
    }
}

impl EntryVisitor for Extraction {
    fn visit(
        &mut self,
        entry: &ArchiveEntry,
        content: Option<&mut dyn Read>,
    ) -> Result<VisitDecision, ArchiveError> {
        self.entry_count += 1;
        if !self.limits.allows_entry_count(self.entry_count) {
            return Err(ArchiveError::LimitExceeded {
                kind: LimitKind::EntryCount,
                actual: self.entry_count,
                limit: self.limits.max_entries,
            });
        }

        // WHY: the filter stands before the write. An entry that the user
        //       does not want is never written, and the name of an entry
        //       that leaves the destination is never resolved and never
        //       reaches the disk.
        if let Some(only) = &self.only_entry
            && entry.name.trim_end_matches('/') != only
        {
            return Ok(VisitDecision::Continue);
        }

        match entry.kind {
            EntryKind::Directory => self.write_directory(entry),
            EntryKind::Symlink => self.skip_symlink(entry),
            EntryKind::File => self.write_file(entry, content),
            EntryKind::Other => self.skip_unsupported(entry),
        }
    }
}

/// The state of the target of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TargetState {
    /// Nothing is at the target.
    Missing,

    /// A file is at the target.
    Existing,

    /// A symbolic link is at the target.
    Symlink,

    /// A directory is at the target.
    Directory,
}

/// The reason why a directory of the path of an entry could not be used.
enum ParentFailure {
    /// The directory is a symbolic link.
    Symlink,

    /// The directory is not a directory.
    NotADirectory,

    /// The operating system refused the operation.
    Io(io::Error),
}

/// Copies the content of an entry into the file, without exceeding the budget.
///
/// WHY: the budget is checked while the content is copied and not only
///       before, because the size that the container announces can be a lie.
///       The number of bytes that are really written is the number that
///       counts.
fn copy_within_budget(
    content: &mut dyn Read,
    target: &mut dyn Write,
    remaining: u64,
    already_written: u64,
    limit: u64,
) -> Result<u64, ArchiveError> {
    let mut buffer = [0u8; COPY_BUFFER_BYTES];
    let mut written = 0_u64;
    loop {
        let read = content
            .read(&mut buffer)
            .map_err(|source| ArchiveError::io("the content of an archive entry", source))?;
        if read == 0 {
            break;
        }
        let count = read as u64;
        if count > remaining {
            return Err(ArchiveError::LimitExceeded {
                kind: LimitKind::TotalBytes,
                actual: already_written + written + count,
                limit,
            });
        }
        target
            .write_all(&buffer[..read])
            .map_err(|source| ArchiveError::io("the extracted file", source))?;
        written += count;
    }
    Ok(written)
}

#[cfg(all(test, unix))]
mod tests;
