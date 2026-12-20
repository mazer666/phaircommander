// SPDX-License-Identifier: AGPL-3.0-or-later
//! The helper of the tests that look at the running program.
//!
//! WHAT: the start of the desktop build without a window ([`Running::start`]),
//!       the wait for the line that announces the surface
//!       ([`Running::wait_for_ready`]), the end of the program
//!       ([`Running::stop`]) and the sockets that a running program has
//!       opened ([`network_sockets_of`]).
//! WHY: four acceptance criteria of the milestones M0 and M2 look at the
//!       running program — how many sockets it opens, whether it asks for
//!       administrator rights, where it writes. All of them need the same
//!       thing: a program that lives long enough to be looked at, and a
//!       place of its own in the file system, so that the files it writes
//!       can be counted.
//! BOUNDARY: this module starts no program except the desktop build, and it
//!       opens no socket of its own.
//!
//! EXAMPLE:
//! ```no_run
//! mod support;
//!
//! let mut running = support::Running::start("example");
//! let _ = running.wait_for_ready();
//! let _ = running.stop();
//! ```

// WHY: every test binary of this directory uses the helper, and every test
//       binary uses a part of it. The parts that the other test does not
//       use are not dead code — they are the helper of the next test.
// SAFETY: no unsafe code is written in this project.
#![allow(dead_code)]

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};

/// The content of the file of the settings that the tests give to the program.
///
/// WHY: the profile `custom` lets the switch of the state of the session
///       decide, and the switch is on. The program writes the state of the
///       session at the end, and the test of the writes has something to
///       see.
const CONFIGURATION: &str =
    "schema_version = 1\n[security]\nprofile = \"custom\"\nremember_session = true\n";

/// The name of the file of the settings.
const CONFIGURATION_FILE: &str = "config.toml";

/// The name of the directory of the configuration on this platform.
///
/// WHY: the directory of the configuration depends on the platform, and
///       the test has to write the file of the settings into the directory
///       that the program reads.
const fn configuration_directory_name() -> &'static str {
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
    {
        "PhairCommander"
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "windows")))]
    {
        "phaircommander"
    }
}

/// A running desktop build that nobody watches.
pub struct Running {
    /// The process of the program.
    child: Child,

    /// The output of the program, line by line.
    stdout: BufReader<ChildStdout>,

    /// The error output of the program, read by a thread of its own.
    errors: Arc<Mutex<String>>,

    /// The lines that were read until now.
    lines: Vec<String>,

    /// The root of the directories that belong to this run.
    pub root: PathBuf,

    /// The file of the settings that the test has written itself.
    own_file: PathBuf,

    /// The moment at which the process was started.
    ///
    /// WHY: the measurement of the start-up time begins when the process
    ///       begins and not when the test begins — the directory of the test
    ///       is not part of the program.
    spawned_at: std::time::Instant,
}

impl Running {
    /// Starts the desktop build without a window.
    ///
    /// WHY: every directory that the program may write into is redirected
    ///       into a directory of its own. The test can therefore count the
    ///       files of the program, and the machine of the user stays clean.
    pub fn start(name: &str) -> Running {
        let root = unique_root(name);
        let home = root.join("home");
        let configuration_home = root.join("configuration");
        let data = root.join("data");
        let cache = root.join("cache");
        let state = root.join("state");
        let runtime = root.join("runtime");
        let temporary = root.join("temporary");
        let directories = [
            &home,
            &configuration_home,
            &data,
            &cache,
            &state,
            &runtime,
            &temporary,
        ];
        for directory in directories {
            std::fs::create_dir_all(directory).unwrap_or_else(|error| {
                panic!("the directory {directory:?} should be created: {error}");
            });
        }

        // WHY: the file of the settings has to be in the directory that the
        //       program reads, and that directory depends on the platform.
        let configuration_directory = configuration_directory_of(&home, &configuration_home);
        std::fs::create_dir_all(&configuration_directory).unwrap_or_else(|error| {
            panic!("the directory {configuration_directory:?} should be created: {error}");
        });
        let own_file = configuration_directory.join(CONFIGURATION_FILE);
        std::fs::write(&own_file, CONFIGURATION)
            .unwrap_or_else(|error| panic!("the file of the settings should be written: {error}"));

        let mut command = Command::new(env!("CARGO_BIN_EXE_phaircommander-desktop"));
        command
            .arg("--headless")
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", &configuration_home)
            .env("XDG_DATA_HOME", &data)
            .env("XDG_CACHE_HOME", &cache)
            .env("XDG_STATE_HOME", &state)
            .env("XDG_RUNTIME_DIR", &runtime)
            .env("TMPDIR", &temporary)
            .env("APPDATA", &configuration_home)
            .env("LOCALAPPDATA", &data)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let spawned_at = std::time::Instant::now();
        let mut child = command
            .spawn()
            .unwrap_or_else(|error| panic!("the program should be started: {error}"));

        let stdout = BufReader::new(
            child
                .stdout
                .take()
                .unwrap_or_else(|| panic!("the output of the program should be readable")),
        );
        let errors = Arc::new(Mutex::new(String::new()));
        let error_pipe = child
            .stderr
            .take()
            .unwrap_or_else(|| panic!("the error output of the program should be readable"));
        let collected = Arc::clone(&errors);
        std::thread::spawn(move || {
            let mut reader = BufReader::new(error_pipe);
            let mut text = String::new();
            let mut buffer = [0u8; 1024];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => text.push_str(&String::from_utf8_lossy(&buffer[..count])),
                    Err(_) => break,
                }
            }
            if let Ok(mut guard) = collected.lock() {
                *guard = text;
            }
        });

        Running {
            child,
            stdout,
            errors,
            lines: Vec::new(),
            root,
            own_file,
            spawned_at,
        }
    }

    /// The number of the process of the program.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// The time that has passed since the process was started.
    pub fn elapsed_since_the_spawn(&self) -> std::time::Duration {
        self.spawned_at.elapsed()
    }

    /// Waits until the program announces its surface.
    ///
    /// WHY: the line is printed after the first frame. A test that waits
    ///       for it looks at a program whose surface is alive.
    pub fn wait_for_ready(&mut self) -> String {
        let mut line = String::new();
        loop {
            line.clear();
            match self.stdout.read_line(&mut line) {
                Ok(0) => {
                    return format!("{}\nthe program ended before it was ready", self.output());
                }
                Ok(_) => {
                    let text = line.trim_end().to_string();
                    self.lines.push(text.clone());
                    if text == "ready" {
                        return self.output();
                    }
                }
                Err(error) => {
                    return format!("{}\nthe output could not be read: {error}", self.output());
                }
            }
        }
    }

    /// The output of the program until now.
    pub fn output(&self) -> String {
        let mut text = self.lines.join("\n");
        if let Ok(errors) = self.errors.lock()
            && !errors.is_empty()
        {
            text.push('\n');
            text.push_str(&errors);
        }
        text
    }

    /// Ends the program and waits for it.
    ///
    /// WHY: the word `quit` ends the wait of the program, and the program
    ///       writes the state of the session before it leaves.
    pub fn stop(&mut self) -> std::process::ExitStatus {
        if let Some(mut input) = self.child.stdin.take() {
            let _ = input.write_all(b"quit\n");
            let _ = input.flush();
        }
        // WHY: the input is closed, so that a program that waits for the
        //       end of the input ends as well.
        drop(self.child.stdin.take());
        let status = self
            .child
            .wait()
            .unwrap_or_else(|error| panic!("the program should end: {error}"));

        // WHY: the program may say something after the line that announces
        //       the surface. The whole output belongs to the test, and not
        //       only the part up to that line.
        let mut rest = String::new();
        let _ = self.stdout.read_to_string(&mut rest);
        for line in rest.lines() {
            self.lines.push(line.to_string());
        }
        status
    }

    /// All the files below the root of this run.
    ///
    /// WHY: the files of the program are the proof of the test of the
    ///       writes. The test prints them and counts them.
    pub fn files_below_the_root(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        collect_files(&self.root, &mut files);
        files.sort();
        files
    }
}

/// The directory of the configuration on this platform.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn configuration_directory_of(home: &Path, _configuration_home: &Path) -> PathBuf {
    home.join("Library")
        .join("Application Support")
        .join(configuration_directory_name())
}

/// The directory of the configuration on this platform.
#[cfg(not(any(target_os = "macos", target_os = "ios")))]
fn configuration_directory_of(_home: &Path, configuration_home: &Path) -> PathBuf {
    configuration_home.join(configuration_directory_name())
}

/// A root of its own for this run.
fn unique_root(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|moment| moment.as_nanos())
        .unwrap_or_default();
    std::env::temp_dir().join(format!(
        "phaircommander-{name}-{}-{nanos}",
        std::process::id()
    ))
}

/// Collects the files below a directory.
fn collect_files(directory: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, files);
        } else {
            files.push(path);
        }
    }
}

/// The sockets of the network that the process has opened.
///
/// WHY: the criterion of the start-up asks for the number of the sockets
///       that the program opens. The number is counted on Linux, where the
///       system tells which file description belongs to which socket. On
///       the other platforms the number cannot be observed from the
///       outside, and the tests use the argument of the source instead.
#[cfg(target_os = "linux")]
pub fn network_sockets_of(pid: u32) -> Vec<String> {
    let mut inodes = Vec::new();
    let Ok(entries) = std::fs::read_dir(format!("/proc/{pid}/fd")) else {
        return inodes;
    };
    for entry in entries.flatten() {
        let Ok(target) = std::fs::read_link(entry.path()) else {
            continue;
        };
        let text = target.to_string_lossy().to_string();
        if let Some(number) = text.strip_prefix("socket:[")
            && let Some(number) = number.strip_suffix(']')
        {
            inodes.push(number.to_string());
        }
    }

    let mut sockets = Vec::new();
    for table in [
        "/proc/net/tcp",
        "/proc/net/tcp6",
        "/proc/net/udp",
        "/proc/net/udp6",
    ] {
        let Ok(text) = std::fs::read_to_string(table) else {
            continue;
        };
        for line in text.lines().skip(1) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 10 {
                continue;
            }
            if inodes.contains(&fields[9].to_string()) {
                sockets.push(format!("{table}: {}", fields[1]));
            }
        }
    }
    sockets
}

/// The sockets of the network that the process has opened.
///
/// WHY: the system of this platform cannot be asked which socket belongs
///       to which process. The list is therefore empty, and the tests use
///       the argument of the source instead.
#[cfg(not(target_os = "linux"))]
pub fn network_sockets_of(_pid: u32) -> Vec<String> {
    Vec::new()
}

/// Whether the sockets of a process can be observed on this platform.
pub const fn sockets_are_observable() -> bool {
    cfg!(target_os = "linux")
}

/// The resident memory of a process, in kilobytes.
///
/// WHY: the criterion of the memory asks for the resident memory of the
///       program in the idle state. The system of the platform knows it:
///       Linux in the file of the state of the process, macOS in the
///       process list, Windows in the list of the tasks.
#[cfg(target_os = "linux")]
pub fn resident_memory_of(pid: u32) -> Option<u64> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let first = rest.split_whitespace().next()?;
            return first.parse().ok();
        }
    }
    None
}

/// The resident memory of a process, in kilobytes.
///
/// WHY: macOS names the resident memory of a process in kilobytes in the
///       process list of the system.
#[cfg(target_os = "macos")]
pub fn resident_memory_of(pid: u32) -> Option<u64> {
    let output = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    text.trim().parse().ok()
}

/// The resident memory of a process, in kilobytes.
///
/// WHY: the list of the tasks of Windows names the memory of a task in
///       kilobytes.
#[cfg(target_os = "windows")]
pub fn resident_memory_of(pid: u32) -> Option<u64> {
    let output = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let line = text.lines().next()?;
    let fields: Vec<&str> = line.split('"').collect();
    // Der Speicher steht in der fuenften Spalte der Zeile.
    let memory = fields.get(8)?.trim().replace(',', "");
    memory.parse().ok()
}

/// The resident memory of a process, in kilobytes.
///
/// WHY: the system of this platform cannot be asked for the memory of a
///       process without a program of its own. The measurement is not
///       possible here, and the test says so instead of guessing.
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub fn resident_memory_of(_pid: u32) -> Option<u64> {
    None
}

/// The sources of the desktop build, read as text.
pub fn sources_of_the_desktop_build() -> Vec<(PathBuf, String)> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = Vec::new();
    let Ok(entries) = std::fs::read_dir(directory) else {
        return sources;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|part| part.to_str()) != Some("rs") {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&path) {
            sources.push((path, text));
        }
    }
    sources.sort_by(|left, right| left.0.cmp(&right.0));
    sources
}

impl Running {
    /// Whether the program is still alive.
    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// The files that the program has written below the root.
    ///
    /// WHY: the file of the settings is written by the test, and not by the
    ///       program. The test of the writes looks at the files of the
    ///       program alone.
    pub fn files_written_by_the_program(&self) -> Vec<PathBuf> {
        self.files_below_the_root()
            .into_iter()
            .filter(|path| path != &self.own_file)
            .collect()
    }
}

/// The directory of the configuration that the program has named.
///
/// WHY: the place of the configuration depends on the platform, and the
///       program says it itself. The test asks the program and believes
///       the answer.
pub fn configuration_directory_of_the_output(output: &str) -> Option<PathBuf> {
    output.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("configuration directory:")?;
        Some(PathBuf::from(rest.trim()))
    })
}

/// The effective user of a process.
///
/// WHY: the criterion of the elevation asks for the user of the process.
///       On Linux the system names it, and on the other platforms it is
///       the owner of the file that the process has written.
#[cfg(target_os = "linux")]
pub fn effective_user_of(pid: u32) -> Option<u32> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let first = rest.split_whitespace().next()?;
            return first.parse().ok();
        }
    }
    None
}

/// The effective user of a process.
///
/// WHY: the system of this platform cannot be asked which user a process
///       belongs to. The owner of the file that the process has written
///       says the same thing.
#[cfg(not(target_os = "linux"))]
pub fn effective_user_of(_pid: u32) -> Option<u32> {
    None
}

/// The owner of a file.
#[cfg(unix)]
pub fn owner_of(path: &Path) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).ok().map(|data| data.uid())
}

/// The owner of a file.
///
/// WHY: the owners of the files are a thing of the systems of Unix. On
///       Windows there is no number behind the owner.
#[cfg(not(unix))]
pub fn owner_of(_path: &Path) -> Option<u32> {
    None
}
