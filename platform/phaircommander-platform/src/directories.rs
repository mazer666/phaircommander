// SPDX-License-Identifier: AGPL-3.0-or-later
//! The directories of the system.
//!
//! WHAT: the base directory in which the operating system keeps the
//!       configuration of the user ([`config_base`]) and the home directory
//!       of the user ([`home_directory`]).
//! WHY: the project decides its own directories instead of taking them from
//!       a crate of the registry. The crate `dirs` pulls `option-ext` into
//!       the tree, and that crate carries the copyleft MPL-2.0 — which
//!       section 9.6 of the specification excludes from every dependency.
//!       The directories are a handful of lines per platform, the
//!       specification names them, and the tree stays free of copyleft.
//!
//! The second reason is the test: the directories come from the
//!       environment of the process, and a test can point the environment
//!       somewhere else. A machine of the CI therefore writes into the
//!       directory of the test and not into the directory of the user.
//!
//! BOUNDARY: this module reads the environment and names the paths. It
//!       creates nothing and it decides nothing about the name of the
//!       application inside the directory — that is the business of the
//!       module of the configuration.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_platform::directories::config_base;
//!
//! match config_base() {
//!     Ok(path) => println!("the base of the configuration is {}", path.display()),
//!     Err(error) => println!("the system names no such directory: {error}"),
//! }
//! ```

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use phaircommander_core::Error;

use crate::host::Platform;

/// The name of the environment variable that holds the home directory on
/// the systems of Unix.
#[cfg(not(windows))]
const HOME_VARIABLE: &str = "HOME";

/// The name of the environment variable that holds the home directory on
/// Windows.
#[cfg(windows)]
const HOME_VARIABLE: &str = "USERPROFILE";

/// The base directory of the configuration of the platform.
///
/// WHY: the place follows the conventions of the operating system: the
///       application support of macOS, the roaming application data of
///       Windows and the configuration directory of the XDG on Linux and on
///       the BSDs. A platform that names no such directory is an error the
///       application has to report, not a reason to guess a path.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_platform::directories::config_base;
///
/// if let Ok(path) = config_base() {
///     println!("the base of the configuration is {}", path.display());
/// }
/// ```
pub fn config_base() -> Result<PathBuf, Error> {
    let home = home_directory().ok();
    let home = home.as_ref().map(|path| path.as_os_str());
    config_base_of(
        super::host::host_platform(),
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        std::env::var_os("APPDATA").as_deref(),
        home,
    )
    .ok_or(Error::NoConfigDirectory)
}

/// The home directory of the user.
///
/// WHY: the home directory is the way to the directories of the user on
///       every platform of the project. A process that runs without one
///       has no place for the configuration of the user, and the error
///       says so.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_platform::directories::home_directory;
///
/// match home_directory() {
///     Ok(path) => println!("the home directory is {}", path.display()),
///     Err(error) => println!("there is no home directory: {error}"),
/// }
/// ```
pub fn home_directory() -> Result<PathBuf, Error> {
    std::env::var_os(HOME_VARIABLE)
        .map(PathBuf::from)
        .ok_or(Error::NoConfigDirectory)
}

/// The base directory for the given platform and the given environment.
///
/// WHY: the function takes the values of the environment as parameters and
///       not from the process, so that a test can ask for every platform
///       without a machine of that platform.
///
/// EXAMPLE:
/// ```
/// use phaircommander_platform::directories::config_base_of;
/// use phaircommander_platform::host::Platform;
///
/// let base = config_base_of(Platform::Linux, None, None, Some("/home/user".as_ref()));
/// assert_eq!(base, Some("/home/user/.config".into()));
/// ```
pub fn config_base_of(
    platform: Platform,
    xdg_config_home: Option<&OsStr>,
    application_data: Option<&OsStr>,
    home: Option<&OsStr>,
) -> Option<PathBuf> {
    match platform {
        Platform::Windows => application_data.map(PathBuf::from),
        Platform::MacOs | Platform::Ios => {
            home.map(|home| Path::new(home).join("Library").join("Application Support"))
        }
        Platform::Linux | Platform::Bsd | Platform::Android => {
            // WHY: the XDG rule says that a relative path is not a
            //       configuration directory, and that the program has to
            //       ignore it and use the home directory.
            if let Some(value) = xdg_config_home
                && Path::new(value).is_absolute()
            {
                return Some(PathBuf::from(value));
            }
            home.map(|home| Path::new(home).join(".config"))
        }
    }
}

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
//       that forbids a panic applies to the production code, and it is
//       enforced there.
mod tests {
    use super::*;

    #[test]
    fn the_xdg_directory_wins_on_linux() {
        // arrange
        let xdg = Some(OsStr::new("/etc/xdg"));

        // act
        let base = config_base_of(Platform::Linux, xdg, None, Some(OsStr::new("/home/user")));

        // assert
        assert_eq!(base, Some(PathBuf::from("/etc/xdg")));
    }

    #[test]
    fn a_relative_xdg_directory_is_ignored() {
        // arrange
        let xdg = Some(OsStr::new("relative/path"));

        // act
        let base = config_base_of(Platform::Linux, xdg, None, Some(OsStr::new("/home/user")));

        // assert
        assert_eq!(base, Some(PathBuf::from("/home/user/.config")));
    }

    #[test]
    fn the_home_directory_is_the_fallback_on_linux() {
        // act
        let base = config_base_of(Platform::Linux, None, None, Some(OsStr::new("/home/user")));

        // assert
        assert_eq!(base, Some(PathBuf::from("/home/user/.config")));
    }

    #[test]
    fn macos_names_the_application_support() {
        // act
        let base = config_base_of(Platform::MacOs, None, None, Some(OsStr::new("/Users/user")));

        // assert
        assert_eq!(
            base,
            Some(PathBuf::from("/Users/user/Library/Application Support"))
        );
    }

    #[test]
    fn windows_names_the_application_data() {
        // act
        let base = config_base_of(
            Platform::Windows,
            None,
            Some(OsStr::new("C:/Users/user/AppData/Roaming")),
            Some(OsStr::new("C:/Users/user")),
        );

        // assert
        assert_eq!(base, Some(PathBuf::from("C:/Users/user/AppData/Roaming")));
    }

    #[test]
    fn a_platform_without_a_directory_names_none() {
        // act
        let base = config_base_of(Platform::Windows, None, None, None);

        // assert
        assert_eq!(base, None);
    }
}
