// SPDX-License-Identifier: AGPL-3.0-or-later
//! The interface profiles of PhairCommander.
//!
//! WHAT: a profile of the interface ([`Profile`]), the areas of the surface
//!       it decides about ([`PanelFlags`], [`ResolvedPanels`]), the three
//!       states of a command ([`CommandVisibility`]) and the reasons why a
//!       profile cannot be read ([`ProfileError`]).
//! WHY: the profile is a small, readable file that a user can share, so it
//!       carries nothing but interface decisions (FR-145). The resolution
//!       order of the specification (section 7.3) is written down as code
//!       and not as a convention: the built-in default of the active
//!       context, then the selected profile, then the per-command overrides
//!       of that profile, then the per-platform override.
//! BOUNDARY: this module reads and writes profiles. It knows no window and
//!       no widget — the surface asks for a resolved interface and draws
//!       what it is told.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_config::profile::Profile;
//!
//! # fn main() -> Result<(), phaircommander_config::profile::ProfileError> {
//! let profile = Profile::parse("name = \"clean\"\ndescription = \"Only the panels.\"\n")?;
//! assert_eq!(profile.name, "clean");
//! # Ok(())
//! # }
//! ```

mod resolve;

pub use resolve::{ResolvedInterface, default_for, resolve, resolve_selected};

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// How a command is presented.
///
/// WHY: the three states are the difference between a profile and a feature
///       gate. `Visible` writes the command where it belongs, `Palette`
///       keeps it reachable but out of sight, and `Hidden` removes it
///       entirely (ADR-0005, decision 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommandVisibility {
    /// The command is written where it belongs.
    #[default]
    Visible,

    /// The command is reachable through the action palette but not shown.
    Palette,

    /// The command is not offered at all.
    Hidden,
}

/// Which areas of the interface a profile decides about.
///
/// WHY: every flag is optional, because a profile that names only the
///       toolbar says nothing about the other areas — the layer below it
///       decides about them. The resolved interface carries the answer with
///       no gap.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PanelFlags {
    /// Whether the toolbar exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_toolbar: Option<bool>,

    /// Whether the directory tree exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_directory_tree: Option<bool>,

    /// Whether the quick view exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_quick_view: Option<bool>,

    /// Whether the list of the running operations exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_job_list: Option<bool>,

    /// Whether the status bar exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_status_bar: Option<bool>,

    /// Whether the menu bar exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_menu_bar: Option<bool>,

    /// Whether the command line exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_command_line: Option<bool>,
}

/// The areas of the interface, with the answer of the resolution.
///
/// WHY: the resolution has no gap. Every area has a yes or a no, and the
///       surface never has to decide on its own what a missing flag means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedPanels {
    /// Whether the toolbar exists.
    pub show_toolbar: bool,

    /// Whether the directory tree exists.
    pub show_directory_tree: bool,

    /// Whether the quick view exists.
    pub show_quick_view: bool,

    /// Whether the list of the running operations exists.
    pub show_job_list: bool,

    /// Whether the status bar exists.
    pub show_status_bar: bool,

    /// Whether the menu bar exists.
    pub show_menu_bar: bool,

    /// Whether the command line exists.
    pub show_command_line: bool,
}

impl Default for ResolvedPanels {
    fn default() -> Self {
        // WHY: the built-in default shows everything. The clean profile is
        //       the one that removes the furniture.
        Self {
            show_toolbar: true,
            show_directory_tree: true,
            show_quick_view: true,
            show_job_list: true,
            show_status_bar: true,
            show_menu_bar: true,
            show_command_line: true,
        }
    }
}

impl ResolvedPanels {
    /// Applies the flags of a layer to this answer.
    ///
    /// WHY: a layer names only the areas it decides about. The areas it
    ///       does not name keep the answer of the layer below.
    fn apply(&mut self, flags: &PanelFlags) {
        if let Some(value) = flags.show_toolbar {
            self.show_toolbar = value;
        }
        if let Some(value) = flags.show_directory_tree {
            self.show_directory_tree = value;
        }
        if let Some(value) = flags.show_quick_view {
            self.show_quick_view = value;
        }
        if let Some(value) = flags.show_job_list {
            self.show_job_list = value;
        }
        if let Some(value) = flags.show_status_bar {
            self.show_status_bar = value;
        }
        if let Some(value) = flags.show_menu_bar {
            self.show_menu_bar = value;
        }
        if let Some(value) = flags.show_command_line {
            self.show_command_line = value;
        }
    }
}

/// The commands section of a profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandSection {
    /// How the commands are presented.
    #[serde(default)]
    pub visibility: CommandVisibility,
}

/// The per-command overrides of a profile.
///
/// WHY: the list of the hidden commands and the table of the single
///       decisions are two ways to write the same thing: the list is the
///       short form for "hidden", the table decides for one command. The
///       table is the more specific decision and wins over the list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisplayOverrides {
    /// The commands that the profile hides.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<String>,

    /// The decision for a single command.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub commands: BTreeMap<String, CommandVisibility>,
}

impl DisplayOverrides {
    /// Applies the overrides to the decisions of the commands.
    fn apply(&self, decisions: &mut BTreeMap<String, CommandVisibility>) {
        for command in &self.hidden {
            decisions.insert(command.clone(), CommandVisibility::Hidden);
        }
        for (command, visibility) in &self.commands {
            decisions.insert(command.clone(), *visibility);
        }
    }
}

/// The override of a profile for one platform.
///
/// WHY: the last step of the resolution order (section 7.3) is the
///       per-platform override. It lets one file behave differently on a
///       television and on a desktop.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlatformOverride {
    /// The areas of the interface that the platform decides about.
    #[serde(default)]
    pub panels: PanelFlags,

    /// The commands of the platform.
    #[serde(default)]
    pub commands: CommandSection,

    /// The per-command overrides of the platform.
    #[serde(default)]
    pub display: DisplayOverrides,
}

/// A profile of the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// The name of the profile.
    pub name: String,

    /// One line that says what the profile changes.
    pub description: String,

    /// The areas of the interface that the profile decides about.
    #[serde(default)]
    pub panels: PanelFlags,

    /// The commands of the profile.
    #[serde(default)]
    pub commands: CommandSection,

    /// The per-command overrides of the profile.
    #[serde(default)]
    pub display: DisplayOverrides,

    /// The override for one platform, by the name of the platform.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub platform: BTreeMap<String, PlatformOverride>,
}

impl Profile {
    /// Reads a profile from a document in TOML.
    ///
    /// WHY: a profile is a file that a user writes by hand. A key that the
    ///       schema does not know is therefore refused with its name instead
    ///       of being ignored silently.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_config::profile::Profile;
    ///
    /// # fn main() -> Result<(), phaircommander_config::profile::ProfileError> {
    /// let profile = Profile::parse("name = \"full\"\ndescription = \"Everything.\"\n")?;
    /// assert_eq!(profile.name, "full");
    /// # Ok(())
    /// # }
    /// ```
    pub fn parse(source: &str) -> Result<Self, ProfileError> {
        let profile: Profile =
            toml::from_str(source).map_err(|source| ProfileError::Syntax { source })?;
        profile.validate()?;
        Ok(profile)
    }

    /// Reads a profile from a file.
    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Self, ProfileError> {
        let path = path.as_ref();
        let source = std::fs::read_to_string(path).map_err(|source| ProfileError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&source)
    }

    /// Writes the profile as a document in TOML.
    ///
    /// WHY: the export is what makes a profile shareable (FR-144). The
    ///       document carries the profile and nothing else, so that the file
    ///       can be attached to a bug report without carrying user data.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_config::profile::Profile;
    ///
    /// # fn main() -> Result<(), phaircommander_config::profile::ProfileError> {
    /// let profile = Profile::parse("name = \"full\"\ndescription = \"Everything.\"\n")?;
    /// let document = profile.to_toml()?;
    /// assert!(document.contains("name = \"full\""));
    /// # Ok(())
    /// # }
    /// ```
    pub fn to_toml(&self) -> Result<String, ProfileError> {
        toml::to_string_pretty(self).map_err(|source| ProfileError::Write { source })
    }

    /// Checks that the profile carries the values that it must carry.
    fn validate(&self) -> Result<(), ProfileError> {
        if self.name.trim().is_empty() {
            return Err(ProfileError::InvalidValue {
                field: "name",
                reason: "the name of a profile must not be empty",
            });
        }
        if self.description.trim().is_empty() {
            return Err(ProfileError::InvalidValue {
                field: "description",
                reason: "the description of a profile must not be empty",
            });
        }
        Ok(())
    }
}

/// The choice of the profile, per platform and per interaction context.
///
/// WHY: the choice is a visible setting (section 7.1), and a user who works
///       with a finger on a tablet and with a keyboard on the desktop wants
///       two different surfaces without maintaining two files. The choice is
///       therefore a table: the default, one entry per context and one entry
///       per platform.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileSelection {
    /// The name of the profile that is in force when no table says otherwise.
    pub default: String,

    /// The name of the profile per interaction context.
    #[serde(default)]
    pub per_context: BTreeMap<String, String>,

    /// The name of the profile per platform.
    #[serde(default)]
    pub per_platform: BTreeMap<String, String>,
}

impl ProfileSelection {
    /// The name of the profile for the context and the platform.
    ///
    /// WHY: the context wins over the platform, because the context names the
    ///       device in the hand and the platform names the machine on which
    ///       it runs. The default is the last step, and it is the answer when
    ///       neither table names the case.
    pub fn profile_for(&self, context: &str, platform: &str) -> &str {
        if let Some(name) = self.per_context.get(context) {
            return name;
        }
        if let Some(name) = self.per_platform.get(platform) {
            return name;
        }
        &self.default
    }
}

/// The profiles that the user can choose from.
///
/// WHY: the catalogue holds the profiles by their name, so that the choice
///       of the settings is a name and not a copy of the decisions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileCatalog {
    /// The profiles, by their name.
    profiles: BTreeMap<String, Profile>,
}

impl ProfileCatalog {
    /// Builds a catalogue out of the profiles that the caller supplies.
    pub fn new(profiles: impl IntoIterator<Item = Profile>) -> Self {
        let mut catalog = Self::default();
        for profile in profiles {
            catalog.profiles.insert(profile.name.clone(), profile);
        }
        catalog
    }

    /// Reads every profile of a directory.
    ///
    /// WHY: the profiles of the user live in a directory, one file per
    ///       profile, and a file that cannot be read must not stop the other
    ///       ones — the choice of the user is a list, and one broken file in
    ///       it is not a broken application.
    pub fn load_directory(directory: impl AsRef<std::path::Path>) -> Self {
        let mut catalog = Self::default();
        let Ok(entries) = std::fs::read_dir(directory.as_ref()) else {
            return catalog;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("toml") {
                continue;
            }
            if let Ok(profile) = Profile::load(&path) {
                catalog.profiles.insert(profile.name.clone(), profile);
            }
        }
        catalog
    }

    /// The profile with the given name.
    pub fn get(&self, name: &str) -> Option<&Profile> {
        self.profiles.get(name)
    }

    /// The names of the profiles of the catalogue.
    pub fn names(&self) -> Vec<&str> {
        self.profiles.keys().map(String::as_str).collect()
    }
}

/// The reasons why a profile cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    /// The file could not be read.
    #[error("the profile {path} could not be read: {source}")]
    Io {
        /// The path of the file.
        path: std::path::PathBuf,

        /// The error the operating system reported.
        #[source]
        source: std::io::Error,
    },

    /// The file is not valid TOML or carries a key that does not exist.
    #[error("the profile is not valid: {source}")]
    Syntax {
        /// The error the TOML parser reported.
        #[source]
        source: toml::de::Error,
    },

    /// The profile could not be written.
    #[error("the profile could not be written: {source}")]
    Write {
        /// The error the TOML writer reported.
        #[source]
        source: toml::ser::Error,
    },

    /// A value of the profile cannot be used.
    #[error("the value of {field} cannot be used: {reason}")]
    InvalidValue {
        /// The name of the field, written as it is in the file.
        field: &'static str,

        /// The reason why the value was refused.
        reason: &'static str,
    },
}
