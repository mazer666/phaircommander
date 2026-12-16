// SPDX-License-Identifier: AGPL-3.0-or-later
//! The resolution of an interface profile.
//!
//! WHAT: the interface that the resolution produces ([`ResolvedInterface`]),
//!       the built-in default of an interaction context ([`default_for`]) and
//!       the resolution itself ([`resolve`]).
//! WHY: the resolution order of the specification (section 7.3) is a
//!       promise that the user can predict. The promise lives in code and
//!       not in a convention, and the resolution is a pure function of the
//!       context, the profile and the platform — so it can be tested
//!       without a window.
//! EXAMPLE:
//! ```no_run
//! use phaircommander_config::profile::{Profile, resolve};
//! use phaircommander_config::InputContext;
//!
//! # fn main() -> Result<(), phaircommander_config::profile::ProfileError> {
//! let profile = Profile::parse("name = \"clean\"\ndescription = \"Only the panels.\"\n")?;
//! let interface = resolve(InputContext::Keyboard, &profile, "linux");
//! assert!(!interface.panels.show_menu_bar);
//! # Ok(())
//! # }
//! ```

use std::collections::BTreeMap;

use super::{CommandVisibility, Profile, ProfileSelection, ResolvedPanels};
use crate::values::InputContext;

/// The interface that the resolution produces.
///
/// WHY: the surface asks for this structure and draws what it holds. The
///       resolution is a pure function of the profile, the context and the
///       platform, so the answer can be tested without a window.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResolvedInterface {
    /// The areas of the interface that exist.
    pub panels: ResolvedPanels,

    /// How the commands are presented.
    pub commands: CommandVisibility,

    /// The decision for a single command, by the name of the action.
    pub per_command: BTreeMap<String, CommandVisibility>,
}

impl ResolvedInterface {
    /// How one command is presented.
    ///
    /// WHY: a command that no layer named keeps the general state. The
    ///       surface therefore asks for one command and not for the whole
    ///       table.
    pub fn visibility_of(&self, action: &str) -> CommandVisibility {
        self.per_command
            .get(action)
            .copied()
            .unwrap_or(self.commands)
    }
}

/// The built-in default of an interaction context.
///
/// WHY: the first step of the resolution order (section 7.3) is the
///       built-in default of the active context. A device without a menu
///       bar and without a pointer does not get one by default.
pub fn default_for(context: InputContext) -> ResolvedInterface {
    match context {
        // WHY: a finger has no hover, no menu bar and no toolbar; the
        //       panels are stacked and the targets are large.
        InputContext::Touch => ResolvedInterface {
            panels: ResolvedPanels {
                show_toolbar: false,
                show_directory_tree: false,
                show_quick_view: false,
                show_job_list: false,
                show_status_bar: true,
                show_menu_bar: false,
                show_command_line: true,
            },
            commands: CommandVisibility::Palette,
            per_command: BTreeMap::new(),
        },
        // WHY: a remote control and a gamepad have no pointer either, but
        //       they have a screen that shows more than a phone.
        InputContext::Dpad | InputContext::Controller => ResolvedInterface {
            panels: ResolvedPanels {
                show_toolbar: false,
                show_directory_tree: true,
                show_quick_view: false,
                show_job_list: true,
                show_status_bar: true,
                show_menu_bar: false,
                show_command_line: true,
            },
            commands: CommandVisibility::Palette,
            per_command: BTreeMap::new(),
        },
        // WHY: the keyboard and the pointer see the whole surface.
        InputContext::Keyboard | InputContext::Pointer | InputContext::Auto => {
            ResolvedInterface::default()
        }
    }
}

/// Resolves the interface of a profile.
///
/// WHY: the order is the order of the specification (section 7.3): the
///       built-in default of the active context, then the profile, then the
///       per-command overrides of that profile, then the per-platform
///       override. The per-platform override is last, so that it can force
///       the menu bar on for a pointer context.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_config::profile::{Profile, resolve};
/// use phaircommander_config::InputContext;
///
/// # fn main() -> Result<(), phaircommander_config::profile::ProfileError> {
/// let profile = Profile::parse("name = \"clean\"\ndescription = \"Only the panels.\"\n")?;
/// let interface = resolve(InputContext::Keyboard, &profile, "linux");
/// assert!(!interface.panels.show_menu_bar);
/// # Ok(())
/// # }
/// ```
pub fn resolve(context: InputContext, profile: &Profile, platform: &str) -> ResolvedInterface {
    // Step 1: the built-in default of the active context.
    let mut interface = default_for(context);

    // Step 2: the profile itself.
    interface.panels.apply(&profile.panels);
    if profile.commands.visibility != CommandVisibility::Visible {
        interface.commands = profile.commands.visibility;
    }

    // Step 3: the per-command overrides of that profile.
    profile.display.apply(&mut interface.per_command);

    // Step 4: the per-platform override, if the profile carries one.
    if let Some(override_of_platform) = profile.platform.get(platform) {
        interface.panels.apply(&override_of_platform.panels);
        if override_of_platform.commands.visibility != CommandVisibility::Visible {
            interface.commands = override_of_platform.commands.visibility;
        }
        override_of_platform
            .display
            .apply(&mut interface.per_command);
    }

    interface
}

/// Resolves the interface of the profile that the selection names.
///
/// WHY: the selection decides which profile is in force, and the resolution
///       decides what that profile means. The two steps are separate, so
///       that a caller can resolve a profile that it holds itself — the
///       settings preview does exactly that.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_config::profile::{Profile, ProfileSelection, resolve_selected};
/// use phaircommander_config::InputContext;
///
/// # fn main() -> Result<(), phaircommander_config::profile::ProfileError> {
/// let profile = Profile::parse("name = \"clean\"\ndescription = \"Only the panels.\"\n")?;
/// let selection = ProfileSelection {
///     default: "clean".to_string(),
///     ..ProfileSelection::default()
/// };
/// let interface = resolve_selected(
///     &selection,
///     std::slice::from_ref(&profile),
///     InputContext::Keyboard,
///     "linux",
/// );
/// assert!(!interface.panels.show_menu_bar);
/// # Ok(())
/// # }
/// ```
pub fn resolve_selected(
    selection: &ProfileSelection,
    profiles: &[Profile],
    context: InputContext,
    platform: &str,
) -> ResolvedInterface {
    let name = selection.profile_for(context.as_str(), platform);

    // WHY: a selection that names a profile that does not exist falls back
    //       to the built-in default of the context. A missing profile must
    //       not empty the surface.
    let profile = profiles.iter().find(|profile| profile.name == name);
    match profile {
        Some(profile) => resolve(context, profile, platform),
        None => default_for(context),
    }
}
