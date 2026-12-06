use thiserror::Error;

/// Domain error type for `pvectl`.
#[derive(Debug, Error)]
pub enum PvectlError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("missing API token for node '{node}': {reason}")]
    MissingToken { node: String, reason: String },

    #[error("invalid URL '{url}': {reason}")]
    InvalidUrl { url: String, reason: String },

    #[error("Proxmox API error on node '{node}' (HTTP {status}): {message}")]
    Api {
        node: String,
        status: u16,
        message: String,
    },

    #[error("authentication failed on node '{node}': {message}")]
    Auth { node: String, message: String },

    #[error("network error talking to node '{node}': {source}")]
    Network {
        node: String,
        #[source]
        source: reqwest::Error,
    },

    #[error("target not found: '{target}'")]
    NotFound { target: String },

    #[error("target '{target}' is ambiguous across multiple nodes ({matches}); pass --node <NODE> to disambiguate")]
    AmbiguousTarget { target: String, matches: String },

    #[error("invalid MAC address '{mac}': expected 6 octets separated by ':' or '-'")]
    InvalidMac { mac: String },

    #[error("operation timed out after {secs}s: {context}")]
    Timeout { secs: u64, context: String },

    #[error("Proxmox task '{upid}' on node '{node}' failed: {exitstatus}")]
    TaskFailed {
        node: String,
        upid: String,
        exitstatus: String,
    },

    #[error("SSH error on '{host}': {message}")]
    Ssh { host: String, message: String },

    #[error("command execution failed (exit code {exit_code}): {message}")]
    ExecFailed { exit_code: i32, message: String },

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("TOML parse error: {0}")]
    TomlDe(#[from] toml::de::Error),

    #[error("TOML serialize error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, PvectlError>;

impl PvectlError {
    /// Return `true` when the error represents a closed output pipe (`EPIPE`),
    /// including `io::ErrorKind::BrokenPipe` wrapped inside `serde_json::Error`.
    pub fn is_broken_pipe(&self) -> bool {
        match self {
            Self::Io(err) => err.kind() == std::io::ErrorKind::BrokenPipe,
            Self::Json(err) => err.io_error_kind() == Some(std::io::ErrorKind::BrokenPipe),
            _ => false,
        }
    }

    /// Exit code contract: `0` for broken stdout pipe, `1` for config/API/runtime
    /// errors; propagate non-zero exit codes for command execution failures.
    pub fn exit_code(&self) -> i32 {
        if self.is_broken_pipe() {
            return 0;
        }
        match self {
            Self::ExecFailed { exit_code, .. } => {
                if *exit_code == 0 {
                    1
                } else {
                    *exit_code
                }
            }
            _ => 1,
        }
    }
}
