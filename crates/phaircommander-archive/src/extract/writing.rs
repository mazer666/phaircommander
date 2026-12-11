// SPDX-License-Identifier: AGPL-3.0-or-later
//! The writing of the entries of an archive.
//!
//! WHAT: the part of the extraction that writes a directory, a file or nothing
//!       at all, and that resolves the name of the entry on the way.
//! WHY: the write is the step that touches the file system, and every step
//!       before it — the limit of the size, the resolution of the name, the
//!       check of the target — exists for this step.
//! SIZE: the writing of the entries is one file, and the checks of the target
//!       are another. Both stay below the limit of the project.
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-archive
//! ```

#[cfg(not(unix))]
use std::fs;
use std::io::{self, Read};
#[cfg(not(unix))]
use std::path::Path;
use std::path::PathBuf;

#[cfg(unix)]
use rustix::fs::{AtFlags, Mode, OFlags, mkdirat, openat, statat};
#[cfg(unix)]
use std::os::fd::AsFd;

use super::{
    ConflictPolicy, EntryOutcome, Extraction, ParentFailure, SkipReason, TargetState,
    copy_within_budget,
};
#[cfg(unix)]
use super::{io_error, is_symbolic_link, mode_of};
use crate::entry::ArchiveEntry;
use crate::entry_name::resolve_entry_name;
use crate::error::{ArchiveError, LimitKind, RefusalReason};
use crate::formats::VisitDecision;
use crate::limits::{EXTRACTED_DIRECTORY_MODE, EXTRACTED_FILE_MODE};

impl Extraction {
    /// Writes the directory of an entry.
    pub(super) fn write_directory(
        &mut self,
        entry: &ArchiveEntry,
    ) -> Result<VisitDecision, ArchiveError> {
        let relative = match self.resolve_name(entry) {
            Ok(relative) => relative,
            Err(reason) => return self.refuse(entry, reason),
        };

        if let Err(failure) = self.create_parent_directories(&relative) {
            return match failure {
                ParentFailure::Symlink => self.refuse(entry, RefusalReason::SymlinkInPath),
                ParentFailure::NotADirectory => self.refuse(entry, RefusalReason::NotAFile),
                ParentFailure::Io(source) => {
                    Err(ArchiveError::io(self.target_path(&relative), source))
                }
            };
        }

        #[cfg(unix)]
        match mkdirat(
            self.handle.as_fd(),
            &relative,
            Mode::from_bits_truncate(0o700),
        ) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                let metadata = statat(self.handle.as_fd(), &relative, AtFlags::SYMLINK_NOFOLLOW)
                    .map_err(|source| {
                        ArchiveError::io(self.target_path(&relative), io_error(source))
                    })?;
                if is_symbolic_link(metadata.st_mode) {
                    return self.refuse(entry, RefusalReason::SymlinkTarget);
                }
            }
            Err(error) => {
                return Err(ArchiveError::io(
                    self.target_path(&relative),
                    io_error(error),
                ));
            }
        }

        // WHY: the directory of an entry is created over the path on Windows,
        //       because there is no descriptor of the destination to hang the
        //       creation on. A symbolic link in the place of the directory is
        //       refused there as well.
        #[cfg(not(unix))]
        match fs::create_dir(self.target_path(&relative)) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                match fs::symlink_metadata(self.target_path(&relative)) {
                    Ok(metadata) if metadata.file_type().is_symlink() => {
                        return self.refuse(entry, RefusalReason::SymlinkTarget);
                    }
                    Ok(_) => {}
                    Err(error) => {
                        return Err(ArchiveError::io(self.target_path(&relative), error));
                    }
                }
            }
            Err(error) => {
                return Err(ArchiveError::io(self.target_path(&relative), error));
            }
        }

        if let Err(reason) = self.confine(&relative) {
            return self.refuse(entry, reason);
        }

        self.set_mode(&relative, EXTRACTED_DIRECTORY_MODE)?;
        self.outcomes.push(EntryOutcome::Directory {
            name: entry.name.clone(),
        });
        Ok(VisitDecision::Continue)
    }
    /// Writes the file of an entry.
    pub(super) fn write_file(
        &mut self,
        entry: &ArchiveEntry,
        content: Option<&mut dyn Read>,
    ) -> Result<VisitDecision, ArchiveError> {
        let relative = match self.resolve_name(entry) {
            Ok(relative) => relative,
            Err(reason) => return self.refuse(entry, reason),
        };

        // The limit is checked before the write, and the size that is
        // checked is the size the container announces.
        if !self.limits.allows_entry_size(entry.size) {
            return Err(ArchiveError::LimitExceeded {
                kind: LimitKind::SingleEntryBytes,
                actual: entry.size,
                limit: self.limits.max_entry_bytes,
            });
        }

        let mut content = match content {
            Some(content) => content,
            None => return self.refuse(entry, RefusalReason::MissingContent),
        };

        if let Err(failure) = self.create_parent_directories(&relative) {
            return match failure {
                ParentFailure::Symlink => self.refuse(entry, RefusalReason::SymlinkInPath),
                ParentFailure::NotADirectory => self.refuse(entry, RefusalReason::NotAFile),
                ParentFailure::Io(source) => {
                    Err(ArchiveError::io(self.target_path(&relative), source))
                }
            };
        }

        // The target is looked at immediately before the access, and the
        // canonicalised path is compared with the destination.
        match self.check_target(&relative) {
            Ok(TargetState::Symlink) => {
                return self.refuse(entry, RefusalReason::SymlinkTarget);
            }
            Ok(TargetState::Directory) => {
                return self.refuse(entry, RefusalReason::NotAFile);
            }
            Ok(TargetState::Existing) if self.conflict == ConflictPolicy::Skip => {
                self.skipped_entries += 1;
                self.outcomes.push(EntryOutcome::Skipped {
                    name: entry.name.clone(),
                    reason: SkipReason::ExistingFile,
                });
                return Ok(VisitDecision::Continue);
            }
            Ok(TargetState::Existing) | Ok(TargetState::Missing) => {}
            Err(source) => {
                return Err(ArchiveError::io(self.target_path(&relative), source));
            }
        }

        if let Err(reason) = self.confine(&relative) {
            return self.refuse(entry, reason);
        }

        // The write happens relative to the opened destination directory.
        #[cfg(unix)]
        let mut file = {
            let descriptor = openat(
                self.handle.as_fd(),
                &relative,
                OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC,
                mode_of(EXTRACTED_FILE_MODE),
            )
            .map_err(|source| ArchiveError::io(self.target_path(&relative), io_error(source)))?;
            std::fs::File::from(descriptor)
        };

        // WHY: Windows has no descriptor of the directory that the write
        //       could hang on, so the file is opened over the path there. The
        //       confinement of the target was checked above, and the path
        //       stands under the destination because the name was resolved
        //       with the one resolver of the crate.
        #[cfg(not(unix))]
        let mut file = {
            let path = self.target_path(&relative);
            std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&path)
                .map_err(|source| ArchiveError::io(path, source))?
        };

        let remaining = self
            .limits
            .max_total_bytes
            .saturating_sub(self.written_bytes);
        let written = copy_within_budget(
            &mut content,
            &mut file,
            remaining,
            self.written_bytes,
            self.limits.max_total_bytes,
        )?;

        self.set_mode(&relative, EXTRACTED_FILE_MODE)?;
        self.written_bytes += written;
        self.written_entries += 1;
        self.outcomes.push(EntryOutcome::Written {
            name: entry.name.clone(),
            bytes: written,
        });
        Ok(VisitDecision::Continue)
    }
    /// Skips a symbolic link.
    ///
    /// WHY: a symbolic link is never created from archive material. The link
    ///       could point anywhere, and a later entry of the same archive
    ///       would then be written through it. The entry is reported, so
    ///       that the user learns that the archive contains something that
    ///       was not unpacked.
    pub(super) fn skip_symlink(
        &mut self,
        entry: &ArchiveEntry,
    ) -> Result<VisitDecision, ArchiveError> {
        let target = entry.link_target.clone().unwrap_or_default();
        let reason = match resolve_entry_name(&target) {
            Ok(_) => SkipReason::Symlink { target },
            Err(_) => SkipReason::SymlinkWithRefusedTarget { target },
        };
        self.skipped_entries += 1;
        self.outcomes.push(EntryOutcome::Skipped {
            name: entry.name.clone(),
            reason,
        });
        Ok(VisitDecision::Continue)
    }
    /// Skips an entry of a kind that is never created.
    pub(super) fn skip_unsupported(
        &mut self,
        entry: &ArchiveEntry,
    ) -> Result<VisitDecision, ArchiveError> {
        self.skipped_entries += 1;
        self.outcomes.push(EntryOutcome::Skipped {
            name: entry.name.clone(),
            reason: SkipReason::UnsupportedKind {
                kind: "a hard link, a device node or a named pipe",
            },
        });
        Ok(VisitDecision::Continue)
    }
    /// Resolves the name of an entry and refuses the names that may not be
    /// written.
    pub(super) fn resolve_name(&self, entry: &ArchiveEntry) -> Result<PathBuf, RefusalReason> {
        if entry.name_is_lossy {
            return Err(RefusalReason::InvalidName);
        }
        resolve_entry_name(&entry.name).map_err(RefusalReason::Name)
    }
}
