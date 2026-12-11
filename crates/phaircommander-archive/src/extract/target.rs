// SPDX-License-Identifier: AGPL-3.0-or-later
//! The place where a file of an archive may be written.
//!
//! WHAT: the part of the extraction that decides where a file goes: the path
//!       of the target, the directories of the way to it, the check that the
//!       target lies inside the destination and the permissions of the file.
//! WHY: the name of the entry decides the path, and the path is the place
//!       where the entry is written. Every check of this place belongs to one
//!       module, so that a reader who wants to know whether a path can leave
//!       the destination sees all of them at once.
//! SIZE: the checks of the target are one file, and the writing of the entry
//!       is another. Both stay below the limit of the project.
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-archive
//! ```

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use rustix::fs::{AtFlags, Mode, OFlags, mkdirat, openat, statat};
#[cfg(unix)]
use std::os::fd::AsFd;

use super::{Extraction, ParentFailure, TargetState};
#[cfg(unix)]
use super::{io_error, is_directory, is_symbolic_link, mode_of};
use crate::error::{ArchiveError, RefusalReason};

impl Extraction {
    /// Returns the path of the target of an entry on the file system.
    pub(super) fn target_path(&self, relative: &Path) -> PathBuf {
        self.destination.join(relative)
    }
    /// Creates the directories of the path of an entry.
    ///
    /// WHY: the directories are created one by one and every existing one is
    ///       looked at. A directory that is a symbolic link is refused, so
    ///       that an entry cannot be written through a link that points out
    ///       of the destination.
    pub(super) fn create_parent_directories(&self, relative: &Path) -> Result<(), ParentFailure> {
        let parent = match relative.parent() {
            Some(parent) => parent,
            None => return Ok(()),
        };
        let mut current = PathBuf::new();
        for component in parent.components() {
            current.push(component);
            #[cfg(unix)]
            match mkdirat(
                self.handle.as_fd(),
                &current,
                Mode::from_bits_truncate(0o700),
            ) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    let metadata = statat(self.handle.as_fd(), &current, AtFlags::SYMLINK_NOFOLLOW)
                        .map_err(|source| ParentFailure::Io(io_error(source)))?;
                    if is_symbolic_link(metadata.st_mode) {
                        return Err(ParentFailure::Symlink);
                    }
                    if !is_directory(metadata.st_mode) {
                        return Err(ParentFailure::NotADirectory);
                    }
                }
                Err(error) => return Err(ParentFailure::Io(io_error(error))),
            }

            // WHY: Windows has no descriptor of the directory that the
            //       creation could hang on, so the directory is created over
            //       the path there. The check that it is a directory and not
            //       a symbolic link is the same on both systems.
            #[cfg(not(unix))]
            {
                // WHY: the path of the directory hangs under the destination.
                //       The name alone would point at the working directory of
                //       the program and not at the destination of the
                //       extraction.
                let path = self.target_path(&current);
                match fs::symlink_metadata(&path) {
                    Ok(metadata) => {
                        if metadata.file_type().is_symlink() {
                            return Err(ParentFailure::Symlink);
                        }
                        if !metadata.is_dir() {
                            return Err(ParentFailure::NotADirectory);
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        if let Err(error) = fs::create_dir(&path) {
                            return Err(ParentFailure::Io(error));
                        }
                    }
                    Err(error) => return Err(ParentFailure::Io(error)),
                }
            }
        }
        Ok(())
    }
    /// Checks that the target of an entry lies inside the destination.
    ///
    /// WHY: the check is the second half of the rule H3 of the threat model.
    ///       The name of the entry decides the path, and the path is
    ///       canonicalised and compared with the canonical destination.
    pub(super) fn confine(&self, relative: &Path) -> Result<(), RefusalReason> {
        let target = self.target_path(relative);
        let parent = target.parent().unwrap_or(&self.destination);
        let canonical_parent = match fs::canonicalize(parent) {
            Ok(path) => path,
            Err(_) => return Err(RefusalReason::OutsideDestination),
        };
        if !canonical_parent.starts_with(&self.canonical_destination) {
            return Err(RefusalReason::OutsideDestination);
        }
        Ok(())
    }
    /// Looks at the target of an entry.
    pub(super) fn check_target(&self, relative: &Path) -> Result<TargetState, io::Error> {
        let target = self.target_path(relative);
        match fs::symlink_metadata(&target) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    Ok(TargetState::Symlink)
                } else if metadata.is_dir() {
                    Ok(TargetState::Directory)
                } else {
                    Ok(TargetState::Existing)
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(TargetState::Missing),
            Err(error) => Err(error),
        }
    }
    /// Gives a file or a directory the permissions of the application.
    ///
    /// WHY: the mode of an archive is chosen by its sender. The set-user-id,
    ///       the set-group-id and the sticky bit are never carried over, and
    ///       the group and the other never get a write bit.
    #[cfg(unix)]
    pub(super) fn set_mode(&self, relative: &Path, mode: u32) -> Result<(), ArchiveError> {
        #[cfg(unix)]
        {
            let descriptor = openat(
                self.handle.as_fd(),
                relative,
                OFlags::RDONLY | OFlags::NOFOLLOW,
                Mode::empty(),
            )
            .map_err(|source| ArchiveError::io(self.target_path(relative), io_error(source)))?;
            rustix::fs::fchmod(descriptor.as_fd(), mode_of(mode))
                .map_err(|source| ArchiveError::io(self.target_path(relative), io_error(source)))?;
        }
        #[cfg(not(unix))]
        let _ = (relative, mode);

        Ok(())
    }
    /// Gives a file or a directory the permissions of the application.
    ///
    /// WHY: the permission bits of Windows are the read-only flag, and the
    ///       extraction has no reason to make a file read-only.
    #[cfg(not(unix))]
    pub(super) fn set_mode(&self, _relative: &Path, _mode: u32) -> Result<(), ArchiveError> {
        Ok(())
    }
}
