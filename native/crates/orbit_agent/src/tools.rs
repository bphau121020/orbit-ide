use futures::future::{Either, FutureExt, select};
use futures::io::AsyncReadExt;
use sha2::{Digest, Sha256};
use smol::process::{Command, Stdio};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
#[cfg(windows)]
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 256 * 1024;
const MAX_RESULTS: usize = 512;
const MAX_DEPTH: usize = 32;
const REPARSE_POINT: u32 = 0x400;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolOutcome {
    Success,
    Denied,
    ApprovalRequired,
    Cancelled,
    TimedOut,
    Failed,
    OutcomeUnknown,
    Conflict,
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolValue {
    None,
    Text(String),
    Diagnostics(Vec<DiagnosticRecord>),
    Bytes { size: usize, sha256: String },
    Entries(Vec<String>),
    Metadata(FileMetadata),
    Command(CommandOutput),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticRecord {
    pub path: String,
    pub start_line: u32,
    pub start_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub severity: String,
    pub message: String,
    pub source: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolResult {
    pub outcome: ToolOutcome,
    pub message: String,
    pub value: ToolValue,
}

impl ToolResult {
    pub fn success(message: impl Into<String>, value: ToolValue) -> Self {
        Self {
            outcome: ToolOutcome::Success,
            message: message.into(),
            value,
        }
    }

    pub fn failure(outcome: ToolOutcome, message: impl Into<String>) -> Self {
        Self {
            outcome,
            message: message.into(),
            value: ToolValue::None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileMetadata {
    pub path: String,
    pub size: u64,
    pub is_directory: bool,
    pub readonly: bool,
    pub modified_unix_ms: Option<u128>,
    pub sha256: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub truncated: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolOperation {
    ReadFile {
        path: PathBuf,
    },
    ListDirectory {
        path: PathBuf,
    },
    SearchFiles {
        path: PathBuf,
        query: String,
    },
    SearchText {
        path: PathBuf,
        query: String,
    },
    InspectMetadata {
        path: PathBuf,
    },
    CreateFile {
        path: PathBuf,
        contents: String,
    },
    EditFile {
        path: PathBuf,
        expected_sha256: String,
        replacement: String,
    },
    ApplyPatch {
        path: PathBuf,
        expected_sha256: String,
        old_text: String,
        new_text: String,
    },
    Rename {
        from: PathBuf,
        to: PathBuf,
    },
    CreateDirectory {
        path: PathBuf,
    },
    Delete {
        path: PathBuf,
    },
    ExecuteCommand(CommandSpec),
    InspectDiagnostics {
        path: PathBuf,
    },
    GitStatus {
        git_executable: PathBuf,
        cwd: PathBuf,
    },
    GitDiff {
        git_executable: PathBuf,
        cwd: PathBuf,
    },
}

impl ToolOperation {
    pub fn kind(&self) -> crate::ToolKind {
        match self {
            Self::ReadFile { .. }
            | Self::ListDirectory { .. }
            | Self::InspectMetadata { .. }
            | Self::SearchFiles { .. }
            | Self::SearchText { .. }
            | Self::InspectDiagnostics { .. } => crate::ToolKind::Read,
            Self::CreateFile { .. }
            | Self::EditFile { .. }
            | Self::ApplyPatch { .. }
            | Self::Rename { .. }
            | Self::CreateDirectory { .. } => crate::ToolKind::Write,
            Self::Delete { .. } => crate::ToolKind::Delete,
            Self::ExecuteCommand(_) => crate::ToolKind::Terminal,
            Self::GitStatus { .. } | Self::GitDiff { .. } => crate::ToolKind::Git,
        }
    }

    pub fn target(&self) -> String {
        match self {
            Self::ReadFile { path }
            | Self::ListDirectory { path }
            | Self::SearchFiles { path, .. }
            | Self::SearchText { path, .. }
            | Self::InspectMetadata { path }
            | Self::InspectDiagnostics { path }
            | Self::CreateFile { path, .. }
            | Self::EditFile { path, .. }
            | Self::ApplyPatch { path, .. }
            | Self::CreateDirectory { path }
            | Self::Delete { path } => path.display().to_string(),
            Self::Rename { from, to } => format!("{} -> {}", from.display(), to.display()),
            Self::ExecuteCommand(spec) => {
                format!("{} @ {}", spec.executable.display(), spec.cwd.display())
            }
            Self::GitStatus { cwd, .. } | Self::GitDiff { cwd, .. } => cwd.display().to_string(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandSpec {
    pub executable: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: BTreeMap<String, String>,
    pub timeout_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolError {
    InvalidWorkspace,
    InvalidPath(String),
    OutsideWorkspace,
    ReparsePoint,
    ProtectedPath,
    CaseCollision,
    BinaryFile,
    TooLarge,
    Conflict(String),
    Io(String),
    InvalidCommand(String),
}

impl std::fmt::Display for ToolError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWorkspace => formatter.write_str("active workspace is invalid"),
            Self::InvalidPath(path) => write!(formatter, "invalid path: {path}"),
            Self::OutsideWorkspace => formatter.write_str("path is outside the active workspace"),
            Self::ReparsePoint => formatter.write_str("junction, symlink or reparse point denied"),
            Self::ProtectedPath => formatter.write_str("protected or credential path denied"),
            Self::CaseCollision => formatter.write_str("case-insensitive path collision"),
            Self::BinaryFile => formatter.write_str("binary file is not a text coding fixture"),
            Self::TooLarge => formatter.write_str("bounded tool limit exceeded"),
            Self::Conflict(message) => write!(formatter, "revision conflict: {message}"),
            Self::Io(message) => write!(formatter, "tool I/O error: {message}"),
            Self::InvalidCommand(message) => write!(formatter, "invalid command: {message}"),
        }
    }
}

impl std::error::Error for ToolError {}

#[derive(Clone, Debug)]
pub struct WorkspaceBoundary {
    root: PathBuf,
    executable_roots: Vec<PathBuf>,
}

impl WorkspaceBoundary {
    pub fn new(root: impl AsRef<Path>) -> Result<Self, ToolError> {
        let root = fs::canonicalize(root).map_err(io_error)?;
        if !root.is_dir() || contains_reparse(&root)? {
            return Err(ToolError::InvalidWorkspace);
        }
        Ok(Self {
            root,
            executable_roots: Vec::new(),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn with_executable_root(mut self, root: impl AsRef<Path>) -> Result<Self, ToolError> {
        let root = fs::canonicalize(root).map_err(io_error)?;
        if !root.is_dir() || contains_reparse(&root)? {
            return Err(ToolError::InvalidWorkspace);
        }
        self.executable_roots.push(root);
        Ok(self)
    }

    fn existing(&self, input: &Path) -> Result<PathBuf, ToolError> {
        let candidate = absolute_candidate(&self.root, input);
        if unsafe_windows_path(&candidate) {
            return Err(ToolError::InvalidPath(candidate.display().to_string()));
        }
        let resolved = fs::canonicalize(&candidate).map_err(io_error)?;
        self.check_resolved(&resolved)?;
        Ok(resolved)
    }

    fn create_target(&self, input: &Path) -> Result<PathBuf, ToolError> {
        let candidate = absolute_candidate(&self.root, input);
        let parent = candidate
            .parent()
            .ok_or(ToolError::InvalidPath(candidate.display().to_string()))?;
        let parent = self.existing(parent)?;
        let name = candidate
            .file_name()
            .ok_or_else(|| ToolError::InvalidPath(candidate.display().to_string()))?;
        if unsafe_windows_name(name) {
            return Err(ToolError::InvalidPath(name.to_string_lossy().into_owned()));
        }
        let target = parent.join(name);
        if target.exists() {
            return Err(ToolError::Conflict("target already exists".to_owned()));
        }
        for entry in fs::read_dir(&parent).map_err(io_error)? {
            let entry = entry.map_err(io_error)?;
            if lower_name(entry.file_name().as_os_str()) == lower_name(name) {
                return Err(ToolError::CaseCollision);
            }
        }
        self.check_resolved(&parent)?;
        if protected_path(&target) {
            return Err(ToolError::ProtectedPath);
        }
        Ok(target)
    }

    fn check_resolved(&self, path: &Path) -> Result<(), ToolError> {
        if !within_root(&self.root, path) {
            return Err(ToolError::OutsideWorkspace);
        }
        if protected_path(path) {
            return Err(ToolError::ProtectedPath);
        }
        if contains_reparse(path)? {
            return Err(ToolError::ReparsePoint);
        }
        Ok(())
    }

    fn executable(&self, path: &Path) -> Result<PathBuf, ToolError> {
        if !path.is_absolute() {
            return Err(ToolError::InvalidCommand(
                "executable must be absolute".to_owned(),
            ));
        }
        let executable = fs::canonicalize(path).map_err(io_error)?;
        if contains_reparse(&executable)?
            || !self
                .executable_roots
                .iter()
                .any(|root| within_root(root, &executable))
        {
            return Err(ToolError::InvalidCommand(
                "executable is outside the configured tool roots".to_owned(),
            ));
        }
        let name = lower_name(executable.file_name().unwrap_or_default());
        if matches!(
            name.as_str(),
            "cmd.exe"
                | "powershell.exe"
                | "pwsh.exe"
                | "bash"
                | "sh"
                | "wsl.exe"
                | "cargo.exe"
                | "npm.cmd"
                | "pip.exe"
        ) {
            return Err(ToolError::InvalidCommand(
                "shell or package-manager executable denied".to_owned(),
            ));
        }
        Ok(executable)
    }
}

#[derive(Clone, Debug)]
pub struct ToolRegistry {
    boundary: WorkspaceBoundary,
}

pub trait NativeBufferCoordinator: Send + Sync {
    fn execute(&self, operation: ToolOperation) -> ToolResult;
}

impl ToolRegistry {
    pub fn new(boundary: WorkspaceBoundary) -> Self {
        Self { boundary }
    }

    pub fn root(&self) -> &Path {
        self.boundary.root()
    }

    pub fn execute_user_command(&self, spec: CommandSpec) -> ToolResult {
        match self.execute_inner(ToolOperation::ExecuteCommand(spec)) {
            Ok(result) => result,
            Err(error) => ToolResult::failure(
                match error {
                    ToolError::InvalidCommand(_) | ToolError::InvalidPath(_) => ToolOutcome::Denied,
                    ToolError::OutsideWorkspace
                    | ToolError::ReparsePoint
                    | ToolError::ProtectedPath => ToolOutcome::Denied,
                    _ => ToolOutcome::Failed,
                },
                error.to_string(),
            ),
        }
    }

    pub fn execute(&self, operation: ToolOperation) -> ToolResult {
        if matches!(operation, ToolOperation::ExecuteCommand(_)) {
            return ToolResult::failure(
                ToolOutcome::Unavailable,
                "agent command execution requires an OS-backed sandbox",
            );
        }
        match self.execute_inner(operation) {
            Ok(result) => result,
            Err(error) => ToolResult::failure(
                match error {
                    ToolError::Conflict(_) => ToolOutcome::Conflict,
                    ToolError::InvalidCommand(_) | ToolError::InvalidPath(_) => ToolOutcome::Denied,
                    ToolError::ReparsePoint
                    | ToolError::ProtectedPath
                    | ToolError::OutsideWorkspace => ToolOutcome::Denied,
                    _ => ToolOutcome::Failed,
                },
                error.to_string(),
            ),
        }
    }

    fn execute_inner(&self, operation: ToolOperation) -> Result<ToolResult, ToolError> {
        match operation {
            ToolOperation::ReadFile { path } => {
                let path = self.boundary.existing(&path)?;
                let bytes = read_bounded(&path)?;
                let text = String::from_utf8(bytes).map_err(|_| ToolError::BinaryFile)?;
                Ok(ToolResult::success("file read", ToolValue::Text(text)))
            }
            ToolOperation::ListDirectory { path } => {
                let path = self.boundary.existing(&path)?;
                if !path.is_dir() {
                    return Err(ToolError::InvalidPath(path.display().to_string()));
                }
                let mut entries = Vec::new();
                for entry in fs::read_dir(path).map_err(io_error)? {
                    let entry = entry.map_err(io_error)?;
                    if protected_path(&entry.path()) {
                        continue;
                    }
                    entries.push(entry.file_name().to_string_lossy().into_owned());
                    if entries.len() >= MAX_RESULTS {
                        break;
                    }
                }
                entries.sort();
                Ok(ToolResult::success(
                    "directory listed",
                    ToolValue::Entries(entries),
                ))
            }
            ToolOperation::SearchFiles { path, query } => {
                let path = self.boundary.existing(&path)?;
                let mut results = Vec::new();
                walk(&path, &self.boundary, 0, &mut |entry| {
                    if results.len() < MAX_RESULTS
                        && entry
                            .file_name()
                            .and_then(|name| name.to_str())
                            .is_some_and(|name| name.contains(&query))
                    {
                        results.push(entry.display().to_string());
                    }
                    Ok(())
                })?;
                Ok(ToolResult::success(
                    "file search complete",
                    ToolValue::Entries(results),
                ))
            }
            ToolOperation::SearchText { path, query } => {
                let path = self.boundary.existing(&path)?;
                let mut results = Vec::new();
                walk(&path, &self.boundary, 0, &mut |entry| {
                    if results.len() >= MAX_RESULTS || !entry.is_file() {
                        return Ok(());
                    }
                    if let Ok(bytes) = read_bounded(entry) {
                        if let Ok(text) = String::from_utf8(bytes) {
                            for (line, value) in text.lines().enumerate() {
                                if value.contains(&query) {
                                    results.push(format!(
                                        "{}:{}:{}",
                                        entry.display(),
                                        line + 1,
                                        value
                                    ));
                                    if results.len() >= MAX_RESULTS {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    Ok(())
                })?;
                Ok(ToolResult::success(
                    "text search complete",
                    ToolValue::Entries(results),
                ))
            }
            ToolOperation::InspectMetadata { path } => {
                let path = self.boundary.existing(&path)?;
                Ok(ToolResult::success(
                    "metadata inspected",
                    ToolValue::Metadata(metadata(&path)?),
                ))
            }
            ToolOperation::CreateFile { path, contents } => {
                if contents.len() as u64 > MAX_FILE_BYTES {
                    return Err(ToolError::TooLarge);
                }
                let path = self.boundary.create_target(&path)?;
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                    .map_err(io_error)?;
                file.write_all(contents.as_bytes()).map_err(io_error)?;
                Ok(ToolResult::success(
                    "file created",
                    ToolValue::Bytes {
                        size: contents.len(),
                        sha256: digest(contents.as_bytes()),
                    },
                ))
            }
            ToolOperation::EditFile {
                path,
                expected_sha256,
                replacement,
            } => {
                let path = self.boundary.existing(&path)?;
                let current = read_bounded(&path)?;
                check_revision(&current, &expected_sha256)?;
                if replacement.len() as u64 > MAX_FILE_BYTES {
                    return Err(ToolError::TooLarge);
                }
                fs::write(&path, replacement.as_bytes()).map_err(io_error)?;
                Ok(ToolResult::success(
                    "file edited",
                    ToolValue::Bytes {
                        size: replacement.len(),
                        sha256: digest(replacement.as_bytes()),
                    },
                ))
            }
            ToolOperation::ApplyPatch {
                path,
                expected_sha256,
                old_text,
                new_text,
            } => {
                let path = self.boundary.existing(&path)?;
                let current =
                    String::from_utf8(read_bounded(&path)?).map_err(|_| ToolError::BinaryFile)?;
                check_revision(current.as_bytes(), &expected_sha256)?;
                if current.matches(&old_text).count() != 1 {
                    return Err(ToolError::Conflict(
                        "patch context is not unique".to_owned(),
                    ));
                }
                let replacement = current.replacen(&old_text, &new_text, 1);
                if replacement.len() as u64 > MAX_FILE_BYTES {
                    return Err(ToolError::TooLarge);
                }
                fs::write(&path, replacement.as_bytes()).map_err(io_error)?;
                Ok(ToolResult::success(
                    "patch applied",
                    ToolValue::Bytes {
                        size: replacement.len(),
                        sha256: digest(replacement.as_bytes()),
                    },
                ))
            }
            ToolOperation::Rename { from, to } => {
                let from = self.boundary.existing(&from)?;
                let to = self.boundary.create_target(&to)?;
                fs::rename(from, to).map_err(io_error)?;
                Ok(ToolResult::success("path renamed", ToolValue::None))
            }
            ToolOperation::CreateDirectory { path } => {
                let path = self.boundary.create_target(&path)?;
                fs::create_dir(&path).map_err(io_error)?;
                Ok(ToolResult::success("directory created", ToolValue::None))
            }
            ToolOperation::Delete { path } => {
                let path = self.boundary.existing(&path)?;
                if path == self.boundary.root() {
                    return Err(ToolError::ProtectedPath);
                }
                if path.is_dir() {
                    return Err(ToolError::InvalidPath(
                        "recursive delete is unavailable".to_owned(),
                    ));
                }
                fs::remove_file(path).map_err(io_error)?;
                Ok(ToolResult::success("file deleted", ToolValue::None))
            }
            ToolOperation::ExecuteCommand(spec) => self.execute_command(spec),
            ToolOperation::InspectDiagnostics { .. } => Ok(ToolResult::failure(
                ToolOutcome::Unavailable,
                "diagnostics provider is not registered",
            )),
            ToolOperation::GitStatus {
                git_executable,
                cwd,
            } => self.git(git_executable, cwd, false),
            ToolOperation::GitDiff {
                git_executable,
                cwd,
            } => self.git(git_executable, cwd, true),
        }
    }

    fn execute_command(&self, spec: CommandSpec) -> Result<ToolResult, ToolError> {
        let executable = self.boundary.executable(&spec.executable)?;
        let cwd = self.boundary.existing(&spec.cwd)?;
        if !cwd.is_dir() || spec.timeout_ms == 0 || spec.timeout_ms > 300_000 {
            return Err(ToolError::InvalidCommand(
                "invalid cwd or timeout".to_owned(),
            ));
        }
        for key in spec.env.keys() {
            let upper = key.to_ascii_uppercase();
            if ["KEY", "TOKEN", "SECRET", "PASSWORD", "CREDENTIAL"]
                .iter()
                .any(|part| upper.contains(part))
            {
                return Err(ToolError::InvalidCommand(
                    "secret environment variable denied".to_owned(),
                ));
            }
        }
        let mut command = Command::new(executable);
        command
            .args(spec.args)
            .current_dir(cwd)
            .env_clear()
            .envs(spec.env)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let deadline = std::time::Instant::now() + Duration::from_millis(spec.timeout_ms);
        let (stdout, stderr, status, timed_out) = smol::block_on(async move {
            let mut child = command.spawn().map_err(io_error)?;
            let mut stdout = child
                .stdout
                .take()
                .ok_or_else(|| ToolError::Io("stdout unavailable".to_owned()))?;
            let mut stderr = child
                .stderr
                .take()
                .ok_or_else(|| ToolError::Io("stderr unavailable".to_owned()))?;
            let stdout_future = async move { read_output(&mut stdout).await };
            let stderr_future = async move { read_output(&mut stderr).await };
            let monitor = monitor_child(child, deadline);
            let (stdout, stderr, status) = futures::join!(stdout_future, stderr_future, monitor);
            let (status, timed_out) = status?;
            Ok::<_, ToolError>((stdout?, stderr?, status, timed_out))
        })?;
        let truncated = stdout.1 || stderr.1;
        let output = CommandOutput {
            exit_code: status.code(),
            stdout: stdout.0,
            stderr: stderr.0,
            truncated,
        };
        if timed_out {
            return Ok(ToolResult {
                outcome: ToolOutcome::TimedOut,
                message: "command timed out and was terminated".to_owned(),
                value: ToolValue::Command(output),
            });
        }
        if output.exit_code == Some(0) {
            Ok(ToolResult::success(
                "command completed",
                ToolValue::Command(output),
            ))
        } else {
            Ok(ToolResult {
                outcome: ToolOutcome::Failed,
                message: "command exited unsuccessfully".to_owned(),
                value: ToolValue::Command(output),
            })
        }
    }

    fn git(&self, executable: PathBuf, cwd: PathBuf, diff: bool) -> Result<ToolResult, ToolError> {
        let mut env = BTreeMap::new();
        env.insert("GIT_TERMINAL_PROMPT".to_owned(), "0".to_owned());
        env.insert("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned());
        env.insert("GIT_CONFIG_GLOBAL".to_owned(), "NUL".to_owned());
        let spec = CommandSpec {
            executable,
            args: if diff {
                vec![
                    "--no-pager".to_owned(),
                    "--no-optional-locks".to_owned(),
                    "diff".to_owned(),
                    "--no-ext-diff".to_owned(),
                    "--no-color".to_owned(),
                ]
            } else {
                vec![
                    "--no-pager".to_owned(),
                    "--no-optional-locks".to_owned(),
                    "status".to_owned(),
                    "--short".to_owned(),
                ]
            },
            cwd,
            env,
            timeout_ms: 30_000,
        };
        self.execute_command(spec)
    }
}

async fn monitor_child(
    mut child: smol::process::Child,
    deadline: std::time::Instant,
) -> Result<(std::process::ExitStatus, bool), ToolError> {
    let wait = child.status().fuse();
    let timeout = smol::Timer::at(deadline).fuse();
    futures::pin_mut!(wait, timeout);
    match select(wait, timeout).await {
        Either::Left((status, _)) => Ok((status.map_err(io_error)?, false)),
        Either::Right((_, _)) => {
            let _ = child.kill();
            Ok((child.status().await.map_err(io_error)?, true))
        }
    }
}

fn absolute_candidate(root: &Path, input: &Path) -> PathBuf {
    if input.is_absolute() {
        input.to_owned()
    } else {
        root.join(input)
    }
}

fn within_root(root: &Path, path: &Path) -> bool {
    let root = lower_path(root);
    let path = lower_path(path);
    path == root || path.starts_with(&(root.clone() + "\\")) || path.starts_with(&(root + "/"))
}

fn lower_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .to_ascii_lowercase()
}

fn lower_name(name: &std::ffi::OsStr) -> String {
    name.to_string_lossy().to_ascii_lowercase()
}

fn protected_path(path: &Path) -> bool {
    path.components().any(|component| {
        let value = component.as_os_str().to_string_lossy().to_ascii_lowercase();
        value == ".env"
            || value.starts_with(".env.")
            || value.contains("credential")
            || value.contains("secret")
            || value == "id_rsa"
            || value == "id_ed25519"
            || value.ends_with(".pem")
            || value.ends_with(".key")
    })
}

fn unsafe_windows_path(path: &Path) -> bool {
    path.components().any(|component| match component {
        Component::Normal(value) => unsafe_windows_name(value),
        _ => false,
    })
}

fn unsafe_windows_name(name: &std::ffi::OsStr) -> bool {
    let value = name.to_string_lossy();
    if value.contains(':') || value.ends_with('.') || value.ends_with(' ') {
        return true;
    }
    let stem = value
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        stem.as_str(),
        "con"
            | "prn"
            | "aux"
            | "nul"
            | "clock$"
            | "com1"
            | "com2"
            | "com3"
            | "com4"
            | "com5"
            | "com6"
            | "com7"
            | "com8"
            | "com9"
            | "lpt1"
            | "lpt2"
            | "lpt3"
            | "lpt4"
            | "lpt5"
            | "lpt6"
            | "lpt7"
            | "lpt8"
            | "lpt9"
    )
}

fn contains_reparse(path: &Path) -> Result<bool, ToolError> {
    let mut current = Some(path);
    while let Some(value) = current {
        if let Ok(metadata) = fs::symlink_metadata(value) {
            if metadata.file_type().is_symlink() {
                return Ok(true);
            }
            #[cfg(windows)]
            if metadata.file_attributes() & REPARSE_POINT != 0 {
                return Ok(true);
            }
        }
        current = value.parent();
    }
    Ok(false)
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, ToolError> {
    let metadata = fs::metadata(path).map_err(io_error)?;
    if metadata.len() > MAX_FILE_BYTES {
        return Err(ToolError::TooLarge);
    }
    let mut file = File::open(path).map_err(io_error)?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut bytes).map_err(io_error)?;
    Ok(bytes)
}

async fn read_output<R: futures::io::AsyncRead + Unpin>(
    reader: &mut R,
) -> Result<(String, bool), ToolError> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 8192];
    let mut truncated = false;
    loop {
        let count = reader.read(&mut buffer).await.map_err(io_error)?;
        if count == 0 {
            break;
        }
        let kept = count.min(MAX_OUTPUT_BYTES - bytes.len());
        bytes.extend_from_slice(&buffer[..kept]);
        truncated |= kept < count;
    }
    Ok((String::from_utf8_lossy(&bytes).into_owned(), truncated))
}

fn check_revision(bytes: &[u8], expected: &str) -> Result<(), ToolError> {
    if digest(bytes) != expected.to_ascii_lowercase() {
        return Err(ToolError::Conflict("source revision changed".to_owned()));
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn content_revision(value: &str) -> String {
    digest(value.as_bytes())
}

fn metadata(path: &Path) -> Result<FileMetadata, ToolError> {
    let value = fs::metadata(path).map_err(io_error)?;
    let modified_unix_ms = value
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis());
    let sha256 = if value.is_file() {
        Some(digest(&read_bounded(path)?))
    } else {
        None
    };
    Ok(FileMetadata {
        path: path.display().to_string(),
        size: value.len(),
        is_directory: value.is_dir(),
        readonly: value.permissions().readonly(),
        modified_unix_ms,
        sha256,
    })
}

fn walk<F>(
    path: &Path,
    boundary: &WorkspaceBoundary,
    depth: usize,
    visit: &mut F,
) -> Result<(), ToolError>
where
    F: FnMut(&Path) -> Result<(), ToolError>,
{
    if depth > MAX_DEPTH || protected_path(path) {
        return Ok(());
    }
    visit(path)?;
    if !path.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(path).map_err(io_error)? {
        let entry = entry.map_err(io_error)?;
        let child = entry.path();
        if protected_path(&child) || contains_reparse(&child)? {
            continue;
        }
        if !within_root(boundary.root(), &child) {
            return Err(ToolError::OutsideWorkspace);
        }
        walk(&child, boundary, depth + 1, visit)?;
    }
    Ok(())
}

fn io_error(error: io::Error) -> ToolError {
    ToolError::Io(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture_root(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("orbit-tool-{label}-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn cleanup(path: &Path) {
        let _ = fs::remove_dir_all(path);
    }

    #[test]
    fn read_search_metadata_and_revision_conflict_are_bounded() {
        let root = fixture_root("read");
        let file = root.join("src.txt");
        fs::write(&file, "alpha\nbeta\n").unwrap();
        let registry = ToolRegistry::new(WorkspaceBoundary::new(&root).unwrap());
        let read = registry.execute(ToolOperation::ReadFile { path: file.clone() });
        assert_eq!(read.outcome, ToolOutcome::Success);
        let search = registry.execute(ToolOperation::SearchText {
            path: root.clone(),
            query: "beta".to_owned(),
        });
        assert_eq!(search.outcome, ToolOutcome::Success);
        let metadata = registry.execute(ToolOperation::InspectMetadata { path: file.clone() });
        let expected = match metadata.value {
            ToolValue::Metadata(value) => value.sha256.unwrap(),
            _ => panic!("unexpected metadata result"),
        };
        let conflict = registry.execute(ToolOperation::EditFile {
            path: file,
            expected_sha256: "00".repeat(32),
            replacement: "new".to_owned(),
        });
        assert_eq!(conflict.outcome, ToolOutcome::Conflict);
        assert_eq!(expected, digest(b"alpha\nbeta\n"));
        cleanup(&root);
    }

    #[test]
    fn mutation_operations_require_exact_revision_and_protect_paths() {
        let root = fixture_root("mutation");
        let registry = ToolRegistry::new(WorkspaceBoundary::new(&root).unwrap());
        let created = root.join("created.txt");
        let result = registry.execute(ToolOperation::CreateFile {
            path: created.clone(),
            contents: "old".to_owned(),
        });
        assert_eq!(result.outcome, ToolOutcome::Success);
        let edited = registry.execute(ToolOperation::ApplyPatch {
            path: created.clone(),
            expected_sha256: digest(b"old"),
            old_text: "old".to_owned(),
            new_text: "new".to_owned(),
        });
        assert_eq!(edited.outcome, ToolOutcome::Success);
        let renamed = root.join("renamed.txt");
        assert_eq!(
            registry
                .execute(ToolOperation::Rename {
                    from: created,
                    to: renamed.clone(),
                })
                .outcome,
            ToolOutcome::Success
        );
        assert_eq!(
            registry
                .execute(ToolOperation::Delete { path: renamed })
                .outcome,
            ToolOutcome::Success
        );
        assert_eq!(
            registry
                .execute(ToolOperation::ReadFile {
                    path: PathBuf::from("..")
                })
                .outcome,
            ToolOutcome::Denied
        );
        assert_eq!(
            registry
                .execute(ToolOperation::CreateFile {
                    path: root.join("file.txt:secret"),
                    contents: "blocked".to_owned(),
                })
                .outcome,
            ToolOutcome::Denied
        );
        assert_eq!(
            registry
                .execute(ToolOperation::CreateFile {
                    path: root.join("CON.txt"),
                    contents: "blocked".to_owned(),
                })
                .outcome,
            ToolOutcome::Denied
        );
        cleanup(&root);
    }

    #[test]
    fn binary_and_protected_paths_are_not_exposed() {
        let root = fixture_root("protected");
        fs::write(root.join("binary.bin"), [0, 159, 146, 150]).unwrap();
        fs::write(root.join(".env"), "TOKEN=secret").unwrap();
        let registry = ToolRegistry::new(WorkspaceBoundary::new(&root).unwrap());
        assert_eq!(
            registry
                .execute(ToolOperation::ReadFile {
                    path: root.join("binary.bin")
                })
                .outcome,
            ToolOutcome::Failed
        );
        assert_eq!(
            registry
                .execute(ToolOperation::ReadFile {
                    path: root.join(".env")
                })
                .outcome,
            ToolOutcome::Denied
        );
        cleanup(&root);
    }

    #[test]
    fn agent_command_requires_os_sandbox() {
        let root = fixture_root("command");
        let executable = std::env::current_exe().unwrap();
        let executable_root = executable.parent().unwrap();
        let boundary = WorkspaceBoundary::new(&root)
            .unwrap()
            .with_executable_root(executable_root)
            .unwrap();
        let registry = ToolRegistry::new(boundary);
        let result = registry.execute(ToolOperation::ExecuteCommand(CommandSpec {
            executable,
            args: vec!["--help".to_owned()],
            cwd: root.clone(),
            env: BTreeMap::new(),
            timeout_ms: 30_000,
        }));
        assert_eq!(result.outcome, ToolOutcome::Unavailable);
        cleanup(&root);
    }

    #[test]
    fn command_probe_child() {
        let Ok(mode) = std::env::var("ORBIT_TEST_CHILD_MODE") else {
            return;
        };
        assert!(std::env::var_os("PATH").is_none());
        assert!(
            std::env::current_dir()
                .unwrap()
                .join("fixture-marker")
                .is_file()
        );
        eprintln!("probe stderr");
        if mode == "timeout" {
            std::thread::sleep(Duration::from_secs(5));
        }
        println!("probe stdout");
        println!("{}", "x".repeat(MAX_OUTPUT_BYTES * 2));
        eprintln!("after output");
        std::process::exit(17);
    }

    #[test]
    fn explicit_child_drains_large_output_and_times_out() {
        let root = fixture_root("command-drain");
        fs::write(root.join("fixture-marker"), b"").unwrap();
        let executable = std::env::current_exe().unwrap();
        let registry = ToolRegistry::new(
            WorkspaceBoundary::new(&root)
                .unwrap()
                .with_executable_root(executable.parent().unwrap())
                .unwrap(),
        );
        let run = |mode: &str, timeout_ms| {
            registry.execute_user_command(CommandSpec {
                executable: executable.clone(),
                args: vec![
                    "--exact".into(),
                    "tools::tests::command_probe_child".into(),
                    "--nocapture".into(),
                ],
                cwd: root.clone(),
                env: BTreeMap::from([("ORBIT_TEST_CHILD_MODE".into(), mode.into())]),
                timeout_ms,
            })
        };
        let result = run("nonzero", 10000);
        assert_eq!(result.outcome, ToolOutcome::Failed);
        let ToolValue::Command(output) = result.value else {
            panic!("no output")
        };
        assert_eq!(output.exit_code, Some(17));
        assert!(output.stdout.contains("probe stdout"));
        assert!(output.stderr.contains("after output"));
        assert!(output.truncated);
        assert_eq!(output.stdout.len(), MAX_OUTPUT_BYTES);
        assert_eq!(run("timeout", 500).outcome, ToolOutcome::TimedOut);
        cleanup(&root);
    }

    #[test]
    fn user_controlled_command_uses_typed_process_path_without_shell_fallback() {
        let root = fixture_root("user-command");
        let executable = std::env::current_exe().unwrap();
        let executable_root = executable.parent().unwrap();
        let boundary = WorkspaceBoundary::new(&root)
            .unwrap()
            .with_executable_root(executable_root)
            .unwrap();
        let registry = ToolRegistry::new(boundary);
        let result = registry.execute_user_command(CommandSpec {
            executable: executable.clone(),
            args: vec!["--help".to_owned()],
            cwd: root.clone(),
            env: BTreeMap::new(),
            timeout_ms: 30_000,
        });
        assert_eq!(result.outcome, ToolOutcome::Success);
        assert!(matches!(
            result.value,
            ToolValue::Command(CommandOutput {
                exit_code: Some(0),
                ..
            })
        ));
        assert_eq!(
            registry
                .execute(ToolOperation::ExecuteCommand(CommandSpec {
                    executable,
                    args: vec!["--help".to_owned()],
                    cwd: root.clone(),
                    env: BTreeMap::new(),
                    timeout_ms: 30_000,
                }))
                .outcome,
            ToolOutcome::Unavailable
        );
        cleanup(&root);
    }
}
