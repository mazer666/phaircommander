// SPDX-License-Identifier: AGPL-3.0-or-later
//! The desktop application of PhairCommander.
//!
//! WHAT: the crate of the desktop build — the translation of the
//!       configuration into the rules of the subsystems ([{security}]), the
//!       catalogue of the texts and the formats of the values
//!       ([{catalogue}]) and the language of the interface at run time
//!       ([{language}]), the file system of the host machine ([{filesystem}])
//!       and the adapters of the dialog of the multiple rename
//!       ([{rename}]).
//! WHY: the application is the composition root of the workspace: it is the
//!       only crate that may see the core crate, the configuration crate, the
//!       operations crate, the viewer crate and the interface crate at the
//!       same time, because no crate below `crates/` may depend on a sibling
//!       (ADR-0001, option B). The translation of the configuration into the
//!       rules of the subsystems therefore belongs here and nowhere else.
//! EXAMPLE:
//! ```no_run
//! use phaircommander_config::EffectiveSecurity;
//! use phaircommander_desktop::security::SecurityPlan;
//!
//! let rules = EffectiveSecurity::safe();
//! let plan = SecurityPlan::from_effective(&rules);
//! assert!(plan.copy_policy().verifies_checksums());
//! ```

pub mod about;
pub mod archive;
pub mod catalogue;
pub mod composition;
pub mod desktop;
pub mod execute;
pub mod filesystem;
pub mod headless;
pub mod jobs;
pub mod language;
pub mod linux;
pub mod listing;
pub mod preview;
pub mod rename;
pub mod security;
pub mod windows;

pub use security::SecurityPlan;
