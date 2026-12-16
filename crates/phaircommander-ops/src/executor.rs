// SPDX-License-Identifier: AGPL-3.0-or-later
//! The execution of a job: what a job kind means in terms of file operations.
//!
//! WHAT: the result of an execution ([{JobResult}]) and the function that
//!       carries out the work of a job ([{execute}]).
//! WHY: the queue knows about jobs and about workers, but not about files.
//!       The mapping from the kind of a job to the file operations belongs
//!       in one place, so that a new kind of job is added here and nowhere
//!       else. The execution collects the failures instead of stopping at the
//!       first one, because a job that copied 400 of 500 files and failed on
//!       the other 100 is a completed job with errors.
//! EXAMPLE:
//! ```no_run
//! use phaircommander_ops::executor::execute;
//! use phaircommander_ops::job::{Job, JobKind, Priority};
//! use phaircommander_ops::progress::{JobContext, ProgressSink, ProgressUpdate};
//! use std::sync::Arc;
//!
//! struct Silent;
//! impl ProgressSink for Silent {
//!     fn report(&mut self, _update: ProgressUpdate) {}
//! }
//!
//! # fn run(fs: &dyn phaircommander_ops::port::FileSystem) -> Result<(), phaircommander_ops::error::OpError> {
//! let control = Arc::new(phaircommander_ops::edit::JobControl::new());
//! let mut context = JobContext::new(control, Box::new(Silent));
//! let job = Job::new(
//!     JobKind::CreateDirectory { path: "/photos".into() },
//!     Priority::Normal,
//! );
//! let result = execute(fs, &job, &mut context)?;
//! assert!(result.errors.is_empty());
//! # Ok(())
//! # }
//! ```
//! BOUNDARY: this module works through the [{crate::port::FileSystem}] of the
//!       operations. It never touches a file system on its own.

use std::path::{Path, PathBuf};

use crate::copy::{CopyRequest, execute_copy};
use crate::error::{JobError, OpError};
use crate::job::{Job, JobKind, JobState};
use crate::port::FileSystem;
use crate::progress::JobContext;
use crate::sync::{Approval, SyncPlan, execute_sync};

/// What the execution of a job produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobResult {
    /// The state the job ends in.
    pub state: JobState,

    /// The failures the job collected.
    pub errors: Vec<JobError>,

    /// The number of items that are done.
    pub items_done: u64,

    /// The number of bytes that are done.
    pub bytes_done: u64,
}

/// Carries out the work of a job.
///
/// WHY: every kind of job ends in the same place: the failures are
/// collected, the progress is reported and the state of the job is decided.
/// The cancellation is the one failure that ends the job instead of being
/// collected, because a cancelled job does not continue with the next item.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_ops::executor::execute;
/// use phaircommander_ops::job::{Job, JobKind, Priority};
/// use phaircommander_ops::progress::{JobContext, ProgressSink, ProgressUpdate};
/// use std::sync::Arc;
///
/// struct Silent;
/// impl ProgressSink for Silent {
///     fn report(&mut self, _update: ProgressUpdate) {}
/// }
///
/// # fn run(fs: &dyn phaircommander_ops::port::FileSystem) -> Result<(), phaircommander_ops::error::OpError> {
/// let control = Arc::new(phaircommander_ops::edit::JobControl::new());
/// let mut context = JobContext::new(control, Box::new(Silent));
/// let job = Job::new(JobKind::Delete { paths: Vec::new() }, Priority::Normal);
/// let result = execute(fs, &job, &mut context)?;
/// assert_eq!(result.state, phaircommander_ops::job::JobState::Done);
/// # Ok(())
/// # }
/// ```
pub fn execute(
    fs: &dyn FileSystem,
    job: &Job,
    context: &mut JobContext,
) -> Result<JobResult, OpError> {
    match &job.kind {
        JobKind::Copy {
            source,
            destination,
            mode,
        } => {
            let request = CopyRequest::new(source.clone(), destination.clone())
                .with_mode(*mode)
                .with_rules(job.rules)
                // WHY: the policy of the job is the policy the job works
                //       with. A job that was changed while it waited has to
                //       copy with the new rule and not with the rule of the
                //       moment it was created (FR-22i).
                .with_policy(job.policy)
                .with_restriction(job.restricted_items.clone());
            let outcome = execute_copy(fs, &request, context)?;
            Ok(JobResult {
                state: state_of(&outcome.errors),
                errors: outcome.errors,
                items_done: context.items_done(),
                bytes_done: context.bytes_done(),
            })
        }
        JobKind::Move {
            source,
            destination,
            mode,
        } => {
            let request = CopyRequest::new(source.clone(), destination.clone())
                .with_mode(*mode)
                .with_policy(job.policy)
                .with_restriction(job.restricted_items.clone());
            let outcome = execute_copy(fs, &request, context)?;
            let mut errors = outcome.errors;
            // WHY: the source of a move goes into the trash, so that the user
            //       can undo the move. A move that is limited to a selection
            //       removes the items of the selection and not the whole
            //       directory — and it removes them at all. A move that
            //       copied the files and left them where they were was a
            //       copy that the user did not ask for (FR-20).
            if errors.is_empty() {
                let sources: Vec<PathBuf> = match &job.restricted_items {
                    Some(items) if !items.is_empty() => items.clone(),
                    _ => vec![source.clone()],
                };
                for path in sources {
                    if let Err(error) = remove_entry(fs, &path) {
                        errors.push(
                            JobError::new(path.clone(), error.code(), error.to_string(), false)
                                .with_arguments(error.message_arguments()),
                        );
                    }
                }
            }
            Ok(JobResult {
                state: state_of(&errors),
                errors,
                items_done: context.items_done(),
                bytes_done: context.bytes_done(),
            })
        }
        JobKind::Sync { plan } => {
            let outcome = execute_sync(fs, plan, Approval::Granted, context)?;
            Ok(JobResult {
                state: state_of(&outcome.errors),
                errors: outcome.errors,
                items_done: context.items_done(),
                bytes_done: context.bytes_done(),
            })
        }
        JobKind::Rename {
            source,
            destination,
        } => match fs.rename(source, destination) {
            Ok(()) => Ok(JobResult {
                state: JobState::Done,
                errors: Vec::new(),
                items_done: context.items_done(),
                bytes_done: context.bytes_done(),
            }),
            Err(error) => Ok(JobResult {
                state: JobState::Failed,
                errors: vec![
                    JobError::new(source.clone(), error.code(), error.to_string(), false)
                        .with_arguments(error.message_arguments()),
                ],
                items_done: context.items_done(),
                bytes_done: context.bytes_done(),
            }),
        },
        JobKind::Delete { paths } => {
            let mut errors = Vec::new();
            for path in paths {
                if let Err(error) = remove_entry(fs, path) {
                    errors.push(
                        JobError::new(path.clone(), error.code(), error.to_string(), true)
                            .with_arguments(error.message_arguments()),
                    );
                }
            }
            Ok(JobResult {
                state: state_of(&errors),
                errors,
                items_done: context.items_done(),
                bytes_done: context.bytes_done(),
            })
        }
        JobKind::CreateDirectory { path } => match fs.create_dir_all(path) {
            Ok(()) => Ok(JobResult {
                state: JobState::Done,
                errors: Vec::new(),
                items_done: context.items_done(),
                bytes_done: context.bytes_done(),
            }),
            Err(error) => Ok(JobResult {
                state: JobState::Failed,
                errors: vec![
                    JobError::new(path.clone(), error.code(), error.to_string(), false)
                        .with_arguments(error.message_arguments()),
                ],
                items_done: context.items_done(),
                bytes_done: context.bytes_done(),
            }),
        },
    }
}

/// The state a job ends in, given the failures it collected.
///
/// WHY: a job that collected a failure is a failed job, but it is a job that
/// ran — the difference matters for the job cue, which shows "failed" with
/// the number of failures and not an empty progress.
fn state_of(errors: &[JobError]) -> JobState {
    if errors.is_empty() {
        JobState::Done
    } else {
        JobState::Failed
    }
}

/// Moves a file or a directory into the trash, whatever it is.
///
/// WHY: the deletion of a file goes into the trash and not into the void
///       (FR-27). The user can undo it there, and the file keeps its data
///       until the trash is emptied. A directory goes as one piece, with
///       everything it holds.
fn remove_entry(fs: &dyn FileSystem, path: &Path) -> Result<(), OpError> {
    match fs.metadata(path) {
        Ok(_) => fs.move_to_trash(path),
        Err(error) => Err(error),
    }
}

/// Builds the job of a synchronisation from a plan that the user confirmed.
///
/// WHY: the plan is the document the user confirms, and no data moves before
/// the plan is confirmed. The job therefore carries the confirmed plan, and
/// a plan that was not confirmed cannot become a job at all.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_ops::copy::CopyMode;
/// use phaircommander_ops::executor::confirmed_job;
/// use phaircommander_ops::job::Priority;
/// use phaircommander_ops::sync::{Approval, SyncPlan};
///
/// # fn run() -> Result<(), phaircommander_ops::error::OpError> {
/// let plan = SyncPlan {
///     mode: CopyMode::SyncMirror,
///     source: "/photos".into(),
///     destination: "/backup".into(),
///     entries: Vec::new(),
/// };
/// let refused = confirmed_job(plan.clone(), Approval::Withheld, Priority::Normal);
/// assert!(refused.is_err());
/// let job = confirmed_job(plan, Approval::Granted, Priority::Normal)?;
/// assert_eq!(job.id().get(), 1);
/// # Ok(())
/// # }
/// ```
pub fn confirmed_job(
    plan: SyncPlan,
    approval: Approval,
    priority: crate::job::Priority,
) -> Result<crate::job::Job, OpError> {
    if approval == Approval::Withheld {
        return Err(OpError::NotConfirmed);
    }
    Ok(crate::job::Job::new(JobKind::Sync { plan }, priority))
}

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
// that forbids a panic applies to the production code, and it is enforced
// there.
mod tests {
    use super::*;
    use crate::copy::{CopyMode, CopyPolicy};
    use crate::fake_fs::FakeFileSystem;
    use crate::job::{JobState, Priority};
    use std::path::Path;
    use std::sync::Arc;

    /// The sink that discards the progress.
    struct Silent;

    impl crate::progress::ProgressSink for Silent {
        fn report(&mut self, _update: crate::progress::ProgressUpdate) {}
    }

    /// A context of a running job.
    fn context() -> crate::progress::JobContext {
        crate::progress::JobContext::new(Arc::new(crate::edit::JobControl::new()), Box::new(Silent))
    }

    #[test]
    fn the_deletion_of_a_file_goes_into_the_trash() {
        // arrange
        // WHY: the deletion of a file is the one operation of a file
        //       manager that can destroy data that the user cannot get back.
        //       The specification therefore names the trash as the default
        //       path of the deletion (FR-27).
        let fs = FakeFileSystem::new();
        fs.write_file(Path::new("/photos/a.txt"), b"payload")
            .unwrap_or_else(|error| panic!("the file should have been written: {error}"));
        let mut context = context();
        let job = Job::new(
            JobKind::Delete {
                paths: vec![Path::new("/photos/a.txt").to_path_buf()],
            },
            Priority::Normal,
        );

        // act
        let result = execute(&fs, &job, &mut context)
            .unwrap_or_else(|error| panic!("the job should have worked: {error}"));

        // assert
        assert_eq!(result.state, JobState::Done);
        // WHY: the file is in the trash and not gone.
        assert_eq!(fs.trashed(), vec![Path::new("/photos/a.txt").to_path_buf()]);
        // WHY: and it is not in the file system any more.
        assert!(fs.metadata(Path::new("/photos/a.txt")).is_err());
    }

    #[test]
    fn the_deletion_of_a_directory_goes_into_the_trash_as_one_piece() {
        // arrange
        let fs = FakeFileSystem::new();
        fs.write_file(Path::new("/photos/ordner/a.txt"), b"payload")
            .unwrap_or_else(|error| panic!("the file should have been written: {error}"));
        fs.create_dir_all(Path::new("/photos/ordner"))
            .unwrap_or_else(|error| panic!("the directory should have been created: {error}"));
        let mut context = context();
        let job = Job::new(
            JobKind::Delete {
                paths: vec![Path::new("/photos/ordner").to_path_buf()],
            },
            Priority::Normal,
        );

        // act
        let result = execute(&fs, &job, &mut context)
            .unwrap_or_else(|error| panic!("the job should have been worked: {error}"));

        // assert
        assert_eq!(result.state, JobState::Done);
        // WHY: the directory goes with everything it holds, and not as a
        //       pile of empty folders.
        let mut trashed = fs.trashed();
        trashed.sort();
        assert_eq!(
            trashed,
            vec![
                Path::new("/photos/ordner").to_path_buf(),
                Path::new("/photos/ordner/a.txt").to_path_buf(),
            ]
        );
    }

    #[test]
    fn a_file_that_cannot_be_moved_into_the_trash_makes_the_job_fail() {
        // arrange
        let fs = FakeFileSystem::new();
        let mut context = context();
        let job = Job::new(
            JobKind::Delete {
                paths: vec![Path::new("/photos/gibt-es-nicht.txt").to_path_buf()],
            },
            Priority::Normal,
        );

        // act
        let result = execute(&fs, &job, &mut context)
            .unwrap_or_else(|error| panic!("the job should have been worked: {error}"));

        // assert
        // WHY: a deletion that did not happen has to be reported. A job
        //       that says "done" while the file is still there teaches the
        //       user that the file is gone.
        assert_eq!(result.state, JobState::Failed);
        assert_eq!(result.errors.len(), 1);
        assert!(fs.trashed().is_empty());
    }

    #[test]
    fn the_copy_compares_the_checksums_only_when_the_rule_says_so() {
        // arrange
        // WHY: the rule "checksum_on_copy" is a setting of the user. A
        //       program that compared the checksums on its own would read
        //       the target a second time on a machine where the user has
        //       switched the comparison off — and it would spend the time
        //       for it.
        let fs = FakeFileSystem::new();
        fs.write_file(Path::new("/photos/a.txt"), b"payload")
            .unwrap_or_else(|error| panic!("the file should have been written: {error}"));
        let mut context = context();
        let job = Job::new(
            JobKind::Copy {
                source: Path::new("/photos").to_path_buf(),
                destination: Path::new("/backup").to_path_buf(),
                mode: CopyMode::Verified,
            },
            Priority::Normal,
        )
        .with_rules(CopyPolicy::new(false, false));

        // act
        let result = execute(&fs, &job, &mut context)
            .unwrap_or_else(|error| panic!("the job should have worked: {error}"));

        // assert
        assert_eq!(result.state, JobState::Done);
        // WHY: the target was not read a second time.
        assert_eq!(fs.checksum_calls(), 0);
    }

    #[test]
    fn the_copy_compares_the_checksums_when_the_rule_is_in_force() {
        // arrange
        let fs = FakeFileSystem::new();
        fs.write_file(Path::new("/photos/a.txt"), b"payload")
            .unwrap_or_else(|error| panic!("the file should have been written: {error}"));
        let mut context = context();
        let job = Job::new(
            JobKind::Copy {
                source: Path::new("/photos").to_path_buf(),
                destination: Path::new("/backup").to_path_buf(),
                mode: CopyMode::Verified,
            },
            Priority::Normal,
        )
        .with_rules(CopyPolicy::strict());

        // act
        let result = execute(&fs, &job, &mut context)
            .unwrap_or_else(|error| panic!("the job should have worked: {error}"));

        // assert
        assert_eq!(result.state, JobState::Done);
        // WHY: the target was read a second time and the checksums were
        //       compared.
        assert_eq!(fs.checksum_calls(), 1);
    }

    #[test]
    fn the_move_of_a_file_leaves_the_source_in_the_trash() {
        // arrange
        let fs = FakeFileSystem::new();
        fs.write_file(Path::new("/photos/a.txt"), b"payload")
            .unwrap_or_else(|error| panic!("the file should have been written: {error}"));
        let mut context = context();
        let job = Job::new(
            JobKind::Move {
                source: Path::new("/photos/a.txt").to_path_buf(),
                destination: Path::new("/backup/a.txt").to_path_buf(),
                mode: CopyMode::Verified,
            },
            Priority::Normal,
        );

        // act
        let result = execute(&fs, &job, &mut context)
            .unwrap_or_else(|error| panic!("the job should have worked: {error}"));

        // assert
        // WHY: the move copies the file and then removes the source. The
        //       removal goes into the trash, so that the user can undo the
        //       move.
        assert_eq!(result.state, JobState::Done);
        assert_eq!(fs.trashed(), vec![Path::new("/photos/a.txt").to_path_buf()]);
    }
}
