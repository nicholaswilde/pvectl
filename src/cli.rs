use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use serde::Serialize;

use crate::config::{CliOverrides, OutputFormat};

/// Fast, agent-friendly CLI for Proxmox VE.
#[derive(Parser, Debug, Clone)]
#[command(name = "pvectl")]
#[command(
    author,
    version = env!("PROJECT_VERSION"),
    about = "A fast, agent-friendly Rust CLI for Proxmox VE",
    long_about = None
)]
pub struct Cli {
    /// Explicit configuration file path
    #[arg(short = 'C', long, global = true, env = "PVECTL_CONFIG")]
    pub config: Option<PathBuf>,

    /// Filter or target a specific Proxmox node
    #[arg(short = 'n', long, global = true, env = "PVECTL_NODE")]
    pub node: Option<String>,

    /// Output format
    #[arg(short = 'o', long, global = true, env = "PVECTL_OUTPUT", value_enum)]
    pub output: Option<OutputFormat>,

    /// Maximum concurrent node/guest requests
    #[arg(long, global = true, env = "PVECTL_CONCURRENCY")]
    pub concurrency: Option<usize>,

    /// Request/operation timeout in seconds (0 disables timeout)
    #[arg(short = 't', long, global = true, env = "PVECTL_TIMEOUT")]
    pub timeout: Option<u64>,

    /// Accept self-signed Proxmox TLS certificates
    #[arg(short = 'k', long, global = true, env = "PVECTL_INSECURE")]
    pub insecure: bool,

    #[command(subcommand)]
    pub command: Commands,
}

impl Cli {
    /// Convert global CLI flags into config override structure.
    pub fn overrides(&self) -> CliOverrides {
        CliOverrides {
            config_path: self.config.clone(),
            node: self.node.clone(),
            output: self.output,
            concurrency: self.concurrency,
            timeout_secs: self.timeout,
            insecure: self.insecure,
            ssh_control_master: None,
            ssh_control_persist: None,
            guest_cache_ttl: None,
            token_id: None,
        }
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// List nodes, LXC containers, and QEMU VMs across configured nodes
    Ls(LsArgs),

    /// Execute a command on a single guest or fan out in parallel
    Exec(ExecArgs),

    /// Copy local file(s) or directories into a guest (LXC via pct push, QEMU via SSH)
    Push(PushArgs),

    /// Copy a file or directory from a guest to the local machine (LXC via pct pull, QEMU via SSH)
    Pull(PullArgs),

    /// Resolve and print a guest's primary IP address
    Ip(IpArgs),

    /// Resolve a guest target (VMID or hostname) to its owning node and metadata
    Resolve(ResolveArgs),

    /// Create and manage LXC containers
    Ct(CtArgs),

    /// Manage QEMU virtual machines
    Vm(VmArgs),

    /// Manage and run commands on Proxmox host nodes
    Node(NodeArgs),

    /// Inspect Proxmox cluster quorum and membership status
    Cluster(ClusterArgs),

    /// Manage guest snapshots
    Snap(SnapArgs),

    /// Fetch and filter node syslog entries
    Logs(LogsArgs),

    /// List recent, running, or failed node tasks
    Tasks(TasksArgs),

    /// Inspect node storage pools and capacity across configured nodes
    Storage(StorageArgs),

    /// Wake an offline node via Wake-on-LAN and poll readiness
    Wake(WakeArgs),

    /// List, upload, prune, or refresh LXC OS templates across nodes and storages
    Templates(TemplatesArgs),

    /// Write a starter .pvectl.toml configuration file
    Init(InitArgs),

    /// Manage Proxmox API tokens in the OS keyring
    Auth(AuthArgs),

    /// Verify Proxmox API reachability, tokens, and SSH connectivity
    Doctor,

    /// Generate shell autocompletions script
    Completions {
        /// Target shell
        shell: Shell,
    },

    /// Generate UNIX roff man page
    #[command(hide = true)]
    Man,

    /// Self-update pvectl from GitHub Releases
    Update,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum GuestTypeFilter {
    Lxc,
    Vm,
}

impl GuestTypeFilter {
    /// Convert CLI guest type filter into `GuestKind`.
    pub fn into_guest_kind(self) -> crate::pve::models::GuestKind {
        match self {
            Self::Lxc => crate::pve::models::GuestKind::Lxc,
            Self::Vm => crate::pve::models::GuestKind::Qemu,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ResourceTypeFilter {
    Lxc,
    Vm,
    Node,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum StatusFilter {
    #[default]
    Running,
    Stopped,
}

impl StatusFilter {
    /// Return the lowercase Proxmox guest status string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Stopped => "stopped",
        }
    }
}

#[derive(Args, Debug, Clone)]
pub struct LsArgs {
    /// Filter by resource type
    #[arg(long = "type", value_enum)]
    pub resource_type: Option<ResourceTypeFilter>,

    /// Filter by status
    #[arg(long, value_enum)]
    pub status: Option<StatusFilter>,
}

#[derive(Args, Debug, Clone)]
pub struct ExecArgs {
    /// Guest hostname or VMID (omit when using --all or --match)
    pub target: Option<String>,

    /// Execute across all discovered guests
    #[arg(long)]
    pub all: bool,

    /// Glob pattern matching guest hostname (e.g. 'web-*')
    #[arg(long = "match", value_name = "GLOB")]
    pub match_glob: Option<String>,

    /// Restrict target resolution or fan-out to running guests
    #[arg(long)]
    pub running: bool,

    /// Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)
    #[arg(long = "type", value_enum)]
    pub guest_type: Option<GuestTypeFilter>,

    /// Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)
    #[arg(long)]
    pub fuzzy: bool,

    /// Working directory inside the guest before running the command
    #[arg(long, value_name = "DIR")]
    pub cwd: Option<String>,

    /// Environment variable to set inside the guest (KEY=VAL, repeatable)
    #[arg(long = "env", value_name = "KEY=VAL")]
    pub env: Vec<String>,

    /// Local script file to execute on the guest(s)
    #[arg(long, value_name = "PATH")]
    pub script: Option<PathBuf>,

    /// Stream stdout/stderr directly to the terminal (single-target only; defaults timeout to 0 unless -t/--timeout is set)
    #[arg(long)]
    pub stream: bool,

    /// Forward stdin to the remote command (single-target only)
    #[arg(long)]
    pub stdin: bool,

    /// Command and arguments to execute inside guest(s) (or positional args when using --script)
    #[arg(last = true, required_unless_present = "script")]
    pub cmd: Vec<String>,
}

#[derive(Args, Debug, Clone)]
pub struct PushArgs {
    /// Local source path(s) followed by remote destination (<target>:<remote_path>)
    #[arg(required = true, num_args = 2.., value_name = "PATH")]
    pub paths: Vec<String>,

    /// File mode in octal (defaults to local file permissions on Unix; e.g. 0755)
    #[arg(short = 'm', long, visible_alias = "perms", value_name = "OCTAL")]
    pub mode: Option<String>,

    /// Create missing remote parent directories before copying
    #[arg(long)]
    pub mkdir: bool,

    /// Copy directories recursively
    #[arg(short = 'r', long)]
    pub recursive: bool,

    /// Restrict target resolution to running guests
    #[arg(long)]
    pub running: bool,

    /// Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)
    #[arg(long = "type", value_enum)]
    pub guest_type: Option<GuestTypeFilter>,

    /// Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)
    #[arg(long)]
    pub fuzzy: bool,

    /// Transfer directly via Proxmox QEMU guest agent API (no SSH; single-file QEMU VMs only)
    #[arg(long)]
    pub agent: bool,
}

impl PushArgs {
    /// Split `paths` into `(local_sources, remote_destination)`.
    pub fn split_sources_and_remote(&self) -> crate::error::Result<(&[String], &str)> {
        if self.paths.len() < 2 {
            return Err(crate::error::PvectlError::InvalidInput(
                "push requires at least one local source and a <target>:<remote_path> destination"
                    .to_string(),
            ));
        }
        let (sources, remote) = self.paths.split_at(self.paths.len() - 1);
        Ok((sources, remote[0].as_str()))
    }
}

#[derive(Args, Debug, Clone)]
pub struct PullArgs {
    /// Remote source (<target>:<remote_path>)
    pub remote: String,

    /// Local destination file or directory path
    pub local: PathBuf,

    /// Copy directories recursively
    #[arg(short = 'r', long)]
    pub recursive: bool,

    /// Restrict target resolution to running guests
    #[arg(long)]
    pub running: bool,

    /// Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)
    #[arg(long = "type", value_enum)]
    pub guest_type: Option<GuestTypeFilter>,

    /// Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)
    #[arg(long)]
    pub fuzzy: bool,

    /// Transfer directly via Proxmox QEMU guest agent API (no SSH; single-file QEMU VMs only)
    #[arg(long)]
    pub agent: bool,
}

#[derive(Args, Debug, Clone)]
pub struct IpArgs {
    /// Guest hostname or VMID
    pub target: String,

    /// Filter or fast-path by guest type (`--type lxc` with `-n <node>` and numeric `<vmid>` resolves IP via `pct exec` without API calls)
    #[arg(long = "type", value_enum)]
    pub guest_type: Option<GuestTypeFilter>,

    /// Print IPv6 address instead of IPv4
    #[arg(long)]
    pub ipv6: bool,

    /// Restrict target resolution to running guests
    #[arg(long)]
    pub running: bool,

    /// Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)
    #[arg(long)]
    pub fuzzy: bool,
}

#[derive(Args, Debug, Clone)]
pub struct ResolveArgs {
    /// Guest hostname or VMID
    pub target: String,

    /// Filter resolution by guest type
    #[arg(long = "type", value_enum)]
    pub guest_type: Option<GuestTypeFilter>,

    /// Restrict target resolution to running guests
    #[arg(long)]
    pub running: bool,

    /// Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)
    #[arg(long)]
    pub fuzzy: bool,

    /// Also fetch the guest's primary IP address (defaults to IPv4 unless --ipv6 is set)
    #[arg(long = "with-ip")]
    pub with_ip: bool,

    /// Select IPv4 address only (default for --with-ip; implies --with-ip)
    #[arg(long, conflicts_with = "ipv6")]
    pub ipv4: bool,

    /// Select IPv6 address only (implies --with-ip)
    #[arg(long, conflicts_with = "ipv4")]
    pub ipv6: bool,
}

#[derive(Args, Debug, Clone)]
pub struct CtArgs {
    #[command(subcommand)]
    pub command: CtCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum CtCommands {
    /// Create an LXC container (use --dry-run to preview commands)
    Create(CtCreateArgs),
    /// Start an LXC container (or multiple with --all / --match)
    Start(GuestPowerArgs),
    /// Stop an LXC container (or multiple with --all / --match)
    Stop(GuestPowerArgs),
    /// Gracefully shut down an LXC container (or multiple with --all / --match)
    Shutdown(GuestPowerArgs),
    /// Restart an LXC container (or multiple with --all / --match)
    #[command(alias = "reboot")]
    Restart(GuestPowerArgs),
    /// Inspect LXC container status
    Status {
        /// Container hostname or VMID
        target: String,
    },
    /// Inspect LXC container configuration
    Config {
        /// Container hostname or VMID
        target: String,
    },
    /// Update LXC container configuration keys (key=value...)
    Set(GuestSetArgs),
    /// Clone an LXC container or template
    Clone(GuestCloneArgs),
    /// Export an existing LXC container as an OS template (with vzdump lock check)
    Export(CtExportArgs),
    /// Create a vzdump backup archive for an LXC container
    Backup(GuestBackupArgs),
    /// Restore an LXC container from a vzdump backup archive
    Restore(CtRestoreArgs),
    /// Convert an LXC container between privileged and unprivileged modes
    Convert(CtConvertArgs),
    /// Migrate an LXC container to another cluster node
    Migrate(GuestMigrateArgs),
    /// Convert an LXC container into a template
    Template {
        /// Container hostname, VMID, or alias
        target: String,
    },
    /// Resize an LXC container disk (e.g. `rootfs +10G`)
    Resize(GuestResizeArgs),
    /// Manage semicolon-delimited tags on an LXC container
    Tag(GuestTagArgs),
    /// Show RRD resource usage stats for an LXC container
    Stats(GuestStatsArgs),
    /// Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections
    Wait(GuestWaitArgs),
    /// Destroy (remove) an LXC container (requires --force/--yes)
    #[command(alias = "delete", alias = "destroy")]
    Rm(GuestRmArgs),
}

/// Arguments for guest power actions (`start`, `stop`, `shutdown`, `restart`).
#[derive(Args, Debug, Clone, Default)]
pub struct GuestPowerArgs {
    /// Guest hostname, VMID, or alias (omit when using --all or --match)
    pub target: Option<String>,

    /// Execute across all discovered guests of this type
    #[arg(long)]
    pub all: bool,

    /// Glob pattern matching guest hostname (e.g. 'web-*')
    #[arg(long = "match", value_name = "GLOB")]
    pub match_glob: Option<String>,

    /// Wait for the Proxmox task(s) to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

/// Backup mode passed to `vzdump --mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BackupMode {
    #[default]
    Snapshot,
    Suspend,
    Stop,
}

impl BackupMode {
    /// Flag value passed to Proxmox `vzdump`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Snapshot => "snapshot",
            Self::Suspend => "suspend",
            Self::Stop => "stop",
        }
    }
}

/// Arguments for creating a vzdump backup of an LXC container or QEMU VM (`pvectl ct|vm backup`).
#[derive(Args, Debug, Clone)]
pub struct GuestBackupArgs {
    /// Guest hostname, VMID, or alias
    pub target: String,

    /// Target backup storage pool (Proxmox default when omitted)
    #[arg(long, value_name = "STORAGE")]
    pub storage: Option<String>,

    /// Compression format passed to vzdump
    #[arg(long, value_enum, default_value_t = ExportCompress::Zstd)]
    pub compress: ExportCompress,

    /// Backup mode passed to vzdump
    #[arg(long, value_enum, default_value_t = BackupMode::Snapshot)]
    pub mode: BackupMode,

    /// Wait for the Proxmox backup task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

pub type CtBackupArgs = GuestBackupArgs;

/// Arguments for restoring an LXC container from a backup archive (`pvectl ct restore`).
#[derive(Args, Debug, Clone)]
pub struct CtRestoreArgs {
    /// Destination container VMID
    pub vmid: u64,

    /// Backup archive volume ID or path (e.g. local:backup/vzdump-lxc-101-...tar.zst)
    pub archive: String,

    /// Target rootfs storage pool
    #[arg(long, value_name = "STORAGE")]
    pub storage: Option<String>,

    /// Restore as a privileged container (unprivileged=0)
    #[arg(long, conflicts_with = "unprivileged")]
    pub privileged: bool,

    /// Restore as an unprivileged container (unprivileged=1)
    #[arg(long, conflicts_with = "privileged")]
    pub unprivileged: bool,

    /// Overwrite an existing container with the same VMID
    #[arg(long)]
    pub force: bool,

    /// Wait for the Proxmox restore task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for converting an LXC container between privileged and unprivileged (`pvectl ct convert`).
#[derive(Args, Debug, Clone)]
#[command(group(
    clap::ArgGroup::new("mode")
        .required(true)
        .args(["privileged", "unprivileged"])
))]
pub struct CtConvertArgs {
    /// Container hostname, VMID, or alias
    pub target: String,

    /// Convert container to privileged (unprivileged=0)
    #[arg(long)]
    pub privileged: bool,

    /// Convert container to unprivileged (unprivileged=1)
    #[arg(long)]
    pub unprivileged: bool,

    /// Storage pool used for the temporary vzdump backup archive
    #[arg(
        long = "backup-storage",
        default_value = "local",
        value_name = "STORAGE"
    )]
    pub backup_storage: String,

    /// Rootfs storage pool for the restored container (defaults to lxc_defaults.storage)
    #[arg(long = "target-storage", value_name = "STORAGE")]
    pub target_storage: Option<String>,

    /// Preview conversion plan without mutating the container
    #[arg(long)]
    pub dry_run: bool,
}

/// Compression format for `ct export` and `templates refresh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportCompress {
    #[default]
    Zstd,
    Gzip,
    Lzo,
    None,
}

impl ExportCompress {
    /// Flag value passed to `vzdump --compress`.
    pub fn vzdump_arg(self) -> &'static str {
        match self {
            Self::Zstd => "zstd",
            Self::Gzip => "gzip",
            Self::Lzo => "lzo",
            Self::None => "0",
        }
    }

    /// Expected template archive filename extension.
    pub fn archive_ext(self) -> &'static str {
        match self {
            Self::Zstd => ".tar.zst",
            Self::Gzip => ".tar.gz",
            Self::Lzo => ".tar.lzo",
            Self::None => ".tar",
        }
    }
}

/// Arguments for exporting an LXC container to a template archive via `vzdump`.
#[derive(Args, Debug, Clone)]
pub struct CtExportArgs {
    /// Container hostname or VMID
    pub target: String,

    /// Destination template filename (extension auto-appended if omitted)
    #[arg(long, value_name = "NAME")]
    pub dest: String,

    /// Compression format passed to vzdump
    #[arg(long, value_enum, default_value_t = ExportCompress::Zstd)]
    pub compress: ExportCompress,

    /// Target template cache directory on the Proxmox host
    #[arg(long, default_value = "/var/lib/vz/template/cache", value_name = "DIR")]
    pub dumpdir: String,

    /// Proxmox storage name to refresh after export
    #[arg(long, default_value = "local", value_name = "STORAGE")]
    pub storage: String,

    /// Overwrite destination template if it already exists
    #[arg(long)]
    pub force: bool,

    /// Preview commands without executing vzdump
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args, Debug, Clone)]
pub struct VmArgs {
    #[command(subcommand)]
    pub command: VmCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum VmCommands {
    /// Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)
    Create(VmCreateArgs),
    /// Start a QEMU VM (or multiple with --all / --match)
    Start(GuestPowerArgs),
    /// Force-stop a QEMU VM (or multiple with --all / --match)
    Stop(GuestPowerArgs),
    /// Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)
    Shutdown(GuestPowerArgs),
    /// Reboot a QEMU VM (or multiple with --all / --match)
    #[command(alias = "reboot")]
    Restart(GuestPowerArgs),
    /// Suspend a running QEMU VM
    Suspend {
        /// VM hostname, VMID, or alias
        target: String,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
    },
    /// Resume a suspended QEMU VM
    Resume {
        /// VM hostname, VMID, or alias
        target: String,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
    },
    /// Hard-reset a running QEMU VM
    Reset {
        /// VM hostname, VMID, or alias
        target: String,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
    },
    /// Inspect QEMU VM status
    Status {
        /// VM hostname or VMID
        target: String,
    },
    /// Inspect QEMU VM configuration
    Config {
        /// VM hostname or VMID
        target: String,
    },
    /// Update QEMU VM configuration keys (key=value...)
    Set(GuestSetArgs),
    /// Clone a QEMU VM or template
    Clone(GuestCloneArgs),
    /// Create a vzdump backup archive for a QEMU VM
    Backup(GuestBackupArgs),
    /// Restore a QEMU VM from a vzdump backup archive
    Restore(VmRestoreArgs),
    /// Migrate a QEMU VM to another cluster node
    Migrate(GuestMigrateArgs),
    /// Convert a QEMU VM into a template
    Template {
        /// VM hostname, VMID, or alias
        target: String,
    },
    /// Resize a QEMU VM disk (e.g. `scsi0 +10G`)
    Resize(GuestResizeArgs),
    /// Manage semicolon-delimited tags on a QEMU VM
    Tag(GuestTagArgs),
    /// Show RRD resource usage stats for a QEMU VM
    Stats(GuestStatsArgs),
    /// Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections
    Wait(GuestWaitArgs),
    /// Destroy (remove) a QEMU VM (requires --force/--yes)
    #[command(alias = "delete", alias = "destroy")]
    Rm(GuestRmArgs),
}

/// Arguments for creating a QEMU VM (`pvectl vm create`).
#[derive(Args, Debug, Clone)]
pub struct VmCreateArgs {
    /// Virtual machine name
    pub name: String,

    /// Explicit VMID (auto-allocated via cluster/nextid if omitted)
    #[arg(long)]
    pub vmid: Option<u64>,

    /// Memory in MiB
    #[arg(long, default_value_t = 2048)]
    pub memory: u64,

    /// CPU cores per socket
    #[arg(long, default_value_t = 2)]
    pub cores: u32,

    /// CPU sockets
    #[arg(long, default_value_t = 1)]
    pub sockets: u32,

    /// Proxmox guest OS type (e.g. 'l26', 'win11')
    #[arg(long, default_value = "l26")]
    pub ostype: String,

    /// SCSI controller model
    #[arg(long, default_value = "virtio-scsi-single")]
    pub scsihw: String,

    /// Primary disk storage pool (creates scsi0=<storage>:<disk_gb> when set)
    #[arg(long, value_name = "STORAGE")]
    pub storage: Option<String>,

    /// Primary disk size in GiB when --storage is set (0 to skip disk)
    #[arg(long, default_value_t = 32)]
    pub disk_gb: u32,

    /// Network bridge (creates net0=virtio,bridge=<bridge> when set)
    #[arg(long, value_name = "BRIDGE")]
    pub bridge: Option<String>,

    /// ISO volume ID or spec for CD-ROM drive ide2 (e.g. 'local:iso/debian.iso')
    #[arg(long, value_name = "VOLID")]
    pub iso: Option<String>,

    /// Disable QEMU guest agent (enabled by default)
    #[arg(long = "no-agent")]
    pub no_agent: bool,

    /// Start VM immediately after creation
    #[arg(long)]
    pub start: bool,

    /// Extra Proxmox QEMU config key=value pairs (repeatable)
    #[arg(long = "set", value_name = "KEY=VALUE")]
    pub set: Vec<String>,

    /// Wait for the Proxmox create task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,

    /// Print planned VM creation payload without creating the VM
    #[arg(long)]
    pub dry_run: bool,
}

/// Arguments for restoring a QEMU VM from a backup archive (`pvectl vm restore`).
#[derive(Args, Debug, Clone)]
pub struct VmRestoreArgs {
    /// Destination VMID
    pub vmid: u64,

    /// Backup archive volume ID or path (e.g. local:backup/vzdump-qemu-201-...vma.zst)
    pub archive: String,

    /// Target disk storage pool
    #[arg(long, value_name = "STORAGE")]
    pub storage: Option<String>,

    /// Overwrite an existing VM with the same VMID
    #[arg(long)]
    pub force: bool,

    /// Start VM immediately after restore
    #[arg(long)]
    pub start: bool,

    /// Wait for the Proxmox restore task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for migrating an LXC container or QEMU VM (`pvectl ct|vm migrate`).
#[derive(Args, Debug, Clone)]
pub struct GuestMigrateArgs {
    /// Guest hostname, VMID, or alias
    pub target: String,

    /// Destination cluster node name
    #[arg(long = "to", value_name = "NODE")]
    pub to: String,

    /// Perform online/live migration (QEMU: online=1; LXC: restart=1)
    #[arg(long, visible_alias = "restart")]
    pub online: bool,

    /// Wait for the Proxmox migration task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for resizing an LXC container or QEMU VM disk (`pvectl ct|vm resize`).
#[derive(Args, Debug, Clone)]
pub struct GuestResizeArgs {
    /// Guest hostname, VMID, or alias
    pub target: String,

    /// Disk key to resize (e.g. 'rootfs', 'mp0', 'scsi0', 'virtio0')
    pub disk: String,

    /// New size or increment (e.g. '+10G', '32G', '+512M')
    pub size: String,
}

/// Arguments for managing tags on an LXC container or QEMU VM (`pvectl ct|vm tag`).
#[derive(Args, Debug, Clone)]
pub struct GuestTagArgs {
    #[command(subcommand)]
    pub command: GuestTagCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum GuestTagCommands {
    /// Add one or more tags while preserving existing tags
    Add {
        /// Guest hostname, VMID, or alias
        target: String,
        /// Tag(s) to add (comma/semicolon-separated or repeated)
        #[arg(required = true, value_name = "TAG")]
        tags: Vec<String>,
    },
    /// Remove one or more tags while preserving remaining tags
    #[command(alias = "del", alias = "remove")]
    Rm {
        /// Guest hostname, VMID, or alias
        target: String,
        /// Tag(s) to remove (comma/semicolon-separated or repeated)
        #[arg(required = true, value_name = "TAG")]
        tags: Vec<String>,
    },
    /// Replace all tags on the guest (or clear all tags with --clear)
    Set {
        /// Guest hostname, VMID, or alias
        target: String,
        /// Tag(s) to assign (comma/semicolon-separated or repeated)
        #[arg(required_unless_present = "clear", value_name = "TAG")]
        tags: Vec<String>,
        /// Clear all tags from the guest
        #[arg(long, conflicts_with = "tags")]
        clear: bool,
    },
}

/// RRD telemetry timeframe (`hour`, `day`, `week`, `month`, `year`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RrdTimeframe {
    #[default]
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl RrdTimeframe {
    /// Query value passed to Proxmox `/rrddata?timeframe=...`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hour => "hour",
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }
}

/// Arguments for inspecting guest RRD resource usage (`pvectl ct|vm stats`).
#[derive(Args, Debug, Clone)]
pub struct GuestStatsArgs {
    /// Guest hostname, VMID, or alias
    pub target: String,

    /// RRD aggregation timeframe
    #[arg(long, value_enum, default_value_t = RrdTimeframe::Hour)]
    pub timeframe: RrdTimeframe,
}

/// Arguments for polling guest status, primary IP, readiness, and/or TCP ports (`pvectl ct wait`, `pvectl vm wait`).
#[derive(Args, Debug, Clone, Default)]
pub struct GuestWaitArgs {
    /// Guest hostname, VMID, or alias
    pub target: String,

    /// Target guest status to wait for
    #[arg(long, value_enum, default_value_t = StatusFilter::Running)]
    pub status: StatusFilter,

    /// Wait for a non-loopback primary IP address to be assigned
    #[arg(long)]
    pub ip: bool,

    /// Wait for guest readiness (LXC: pct exec; QEMU: guest-agent ping with SSH fallback)
    #[arg(long)]
    pub ready: bool,

    /// Wait until TCP port(s) on the guest are accepting connections (repeatable)
    #[arg(long = "port", value_name = "PORT", value_delimiter = ',', value_parser = clap::value_parser!(u16).range(1..))]
    pub ports: Vec<u16>,
}

/// Arguments for updating LXC container or QEMU VM configuration keys.
#[derive(Args, Debug, Clone)]
pub struct GuestSetArgs {
    /// Guest hostname or VMID
    pub target: String,

    /// Configuration key=value pairs (e.g. usb0=host=0bc2:ab31, memory=4096)
    #[arg(required = true, value_name = "KEY=VALUE")]
    pub pairs: Vec<String>,
}

#[derive(Args, Debug, Clone)]
pub struct NodeArgs {
    #[command(subcommand)]
    pub command: NodeCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum NodeCommands {
    /// Execute a command directly on one or all Proxmox host nodes over SSH
    Exec(NodeExecArgs),

    /// Copy local file(s) or directories to Proxmox host node(s) over SSH
    Push(NodePushArgs),

    /// Copy a file or directory from a Proxmox host node over SSH
    Pull(NodePullArgs),

    /// Inspect host USB devices via the Proxmox VE API (no SSH required)
    Usb(NodeUsbArgs),

    /// Show RRD resource usage stats for Proxmox host node(s)
    Stats(NodeStatsArgs),
}

#[derive(Args, Debug, Clone)]
pub struct NodeStatsArgs {
    /// Optional configured Proxmox node name (defaults to -n/--node or all nodes)
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// RRD aggregation timeframe
    #[arg(long, value_enum, default_value_t = RrdTimeframe::Hour)]
    pub timeframe: RrdTimeframe,
}

#[derive(Args, Debug, Clone)]
pub struct ClusterArgs {
    #[command(subcommand)]
    pub command: ClusterCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum ClusterCommands {
    /// Show cluster quorum state and member votes
    Status,
}

#[derive(Args, Debug, Clone, Default)]
pub struct NodeExecArgs {
    /// Configured Proxmox node name (omit when using --all)
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Execute across all configured Proxmox nodes
    #[arg(long)]
    pub all: bool,

    /// Working directory on the Proxmox host before running the command
    #[arg(long, value_name = "DIR")]
    pub cwd: Option<String>,

    /// Environment variable to set on the Proxmox host (KEY=VAL, repeatable)
    #[arg(long = "env", value_name = "KEY=VAL")]
    pub env: Vec<String>,

    /// Local script file to execute on the Proxmox host(s)
    #[arg(long, value_name = "PATH")]
    pub script: Option<PathBuf>,

    /// Stream stdout/stderr directly to the terminal (single-target only)
    #[arg(long)]
    pub stream: bool,

    /// Forward stdin to the remote command (single-target only)
    #[arg(long)]
    pub stdin: bool,

    /// Command and arguments to execute on the Proxmox host(s) (or positional args when using --script)
    #[arg(last = true, required_unless_present = "script")]
    pub cmd: Vec<String>,
}

#[derive(Args, Debug, Clone)]
pub struct NodePushArgs {
    /// Local source path(s) followed by remote destination (<node>:<remote_path>, or <remote_path> with --all)
    #[arg(required = true, num_args = 2.., value_name = "PATH")]
    pub paths: Vec<String>,

    /// Push to all configured Proxmox nodes
    #[arg(long)]
    pub all: bool,

    /// File mode in octal (defaults to local file permissions on Unix; e.g. 0755)
    #[arg(short = 'm', long, visible_alias = "perms", value_name = "OCTAL")]
    pub mode: Option<String>,

    /// Create missing remote parent directories before copying
    #[arg(long)]
    pub mkdir: bool,

    /// Copy directories recursively
    #[arg(short = 'r', long)]
    pub recursive: bool,
}

impl NodePushArgs {
    /// Split `paths` into `(local_sources, remote_destination)`.
    pub fn split_sources_and_remote(&self) -> crate::error::Result<(&[String], &str)> {
        if self.paths.len() < 2 {
            return Err(crate::error::PvectlError::InvalidInput(
                "node push requires at least one local source and a remote destination".to_string(),
            ));
        }
        let (sources, remote) = self.paths.split_at(self.paths.len() - 1);
        Ok((sources, remote[0].as_str()))
    }
}

#[derive(Args, Debug, Clone)]
pub struct NodePullArgs {
    /// Remote source (<node>:<remote_path>)
    pub remote: String,

    /// Local destination file or directory path
    pub local: PathBuf,

    /// Copy directories recursively
    #[arg(short = 'r', long)]
    pub recursive: bool,
}

#[derive(Args, Debug, Clone)]
pub struct NodeUsbArgs {
    /// Optional configured Proxmox node name (defaults to -n/--node or all nodes)
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,
}

/// Arguments for cloning an LXC container or QEMU VM.
#[derive(Args, Debug, Clone)]
pub struct GuestCloneArgs {
    /// Source guest hostname or VMID
    pub source: String,

    /// New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)
    #[arg(long, visible_alias = "hostname")]
    pub name: Option<String>,

    /// VMID for the cloned guest (auto-allocated via cluster/nextid if omitted)
    #[arg(long)]
    pub newid: Option<u64>,

    /// Target Proxmox node for the clone
    #[arg(long = "target", value_name = "NODE")]
    pub target_node: Option<String>,

    /// Target storage pool for a full clone
    #[arg(long)]
    pub storage: Option<String>,

    /// Create a full independent copy instead of a linked clone
    #[arg(long)]
    pub full: bool,

    /// Wait for the Proxmox task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for destroying (removing) an LXC container or QEMU VM.
#[derive(Args, Debug, Clone)]
pub struct GuestRmArgs {
    /// Guest hostname or VMID
    pub target: String,

    /// Confirm destructive guest removal (required safety guard)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,

    /// Also remove guest from backup jobs, HA, and other configurations
    #[arg(long)]
    pub purge: bool,

    /// Wait for the Proxmox task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct CtCreateArgs {
    /// Container hostname
    pub hostname: String,

    /// Explicit container VMID (auto-allocated via cluster/nextid if omitted)
    #[arg(long)]
    pub vmid: Option<u64>,

    /// Template volid or partial match (auto-resolves newest matching volid; defaults to lxc_defaults.template_match)
    #[arg(long)]
    pub template: Option<String>,

    /// Rootfs storage pool
    #[arg(long)]
    pub storage: Option<String>,

    /// Memory in MiB
    #[arg(long)]
    pub memory: Option<u64>,

    /// CPU cores
    #[arg(long)]
    pub cores: Option<u32>,

    /// Rootfs size in GiB
    #[arg(long)]
    pub rootfs_gb: Option<u32>,

    /// Network bridge
    #[arg(long)]
    pub bridge: Option<String>,

    /// DNS nameserver(s) (passed to `pct create --nameserver`)
    #[arg(long, visible_alias = "dns", value_name = "DNS")]
    pub nameserver: Option<String>,

    /// Static IPv4/IPv6 CIDR (e.g. `192.168.1.50/24`) or `dhcp`
    #[arg(long, value_name = "CIDR")]
    pub ip: Option<String>,

    /// Default gateway IP address (used with static `--ip` or `--pin-dhcp`)
    #[arg(long, value_name = "IP")]
    pub gw: Option<String>,

    /// Acquire a DHCP lease on start and pin it as a static IP via `pct set --net0`
    #[arg(long)]
    pub pin_dhcp: bool,

    /// Command run locally whose first stdout line sets the container root password
    #[arg(long, value_name = "CMD")]
    pub password_cmd: Option<String>,

    /// Local SSH public keys file uploaded for container root access
    #[arg(long, value_name = "PATH")]
    pub ssh_public_keys: Option<PathBuf>,

    /// Packages to install during bootstrap (space- or comma-separated; implies `--bootstrap`)
    #[arg(long, value_name = "LIST")]
    pub packages: Option<String>,

    /// Print generated pct create / bootstrap commands without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Run idempotent post-create bootstrap (openssh-server, syncthing, purge cloud-init)
    #[arg(long)]
    pub bootstrap: bool,

    /// Keep the partial container instead of stopping and purging it on create/bootstrap failure
    #[arg(long)]
    pub no_rollback: bool,
}

#[derive(Args, Debug, Clone)]
pub struct SnapArgs {
    #[command(subcommand)]
    pub command: SnapCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum SnapCommands {
    /// List snapshots for a guest
    Ls {
        /// Guest hostname or VMID
        target: String,
    },
    /// Create a snapshot
    Create {
        /// Guest hostname or VMID
        target: String,
        /// Snapshot name
        name: String,
        /// Optional snapshot description
        #[arg(long)]
        description: Option<String>,
        /// Include RAM state (QEMU VMs only)
        #[arg(long)]
        vmstate: bool,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
    },
    /// Rollback a guest to a snapshot
    Rollback {
        /// Guest hostname or VMID
        target: String,
        /// Snapshot name
        name: String,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
    },
    /// Delete a snapshot
    #[command(alias = "delete", alias = "rm")]
    Del {
        /// Guest hostname or VMID
        target: String,
        /// Snapshot name
        name: String,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum LogLevel {
    Err,
    Warn,
    Info,
}

#[derive(Args, Debug, Clone)]
pub struct LogsArgs {
    /// Minimum severity level filter
    #[arg(long, value_enum)]
    pub level: Option<LogLevel>,

    /// Filter syslog lines by service/tag substring
    #[arg(long)]
    pub service: Option<String>,

    /// Maximum log entries per node
    #[arg(long, default_value_t = 50)]
    pub limit: usize,

    /// Start time filter: relative duration (e.g. '30m', '1h', '2d'), 'YYYY-MM-DD[ HH:MM:SS]', or 'all' (defaults to config '[defaults].logs_since' or '1h')
    #[arg(long)]
    pub since: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum TaskStatusFilter {
    Running,
    Ok,
    Error,
}

#[derive(Args, Debug, Clone)]
#[command(args_conflicts_with_subcommands = false)]
pub struct TasksArgs {
    /// Maximum tasks to fetch per node
    #[arg(long, default_value_t = 50)]
    pub limit: usize,

    /// Filter tasks by status
    #[arg(long, value_enum)]
    pub status: Option<TaskStatusFilter>,

    /// Show only failed tasks (alias for --status error)
    #[arg(long)]
    pub errors: bool,

    #[command(subcommand)]
    pub command: Option<TasksCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum TasksCommands {
    /// Inspect status of a specific task UPID
    Status {
        /// Proxmox task UPID (e.g. UPID:pve04:...)
        upid: String,
    },
    /// Wait for a specific task UPID to complete
    Wait {
        /// Proxmox task UPID (e.g. UPID:pve04:...)
        upid: String,
        /// Override timeout in seconds (defaults to global --timeout)
        #[arg(long)]
        timeout: Option<u64>,
    },
    /// Read log lines for a specific task UPID
    Log {
        /// Proxmox task UPID (e.g. UPID:pve04:...)
        upid: String,
        /// Maximum log lines to fetch
        #[arg(long)]
        limit: Option<usize>,
    },
}

#[derive(Args, Debug, Clone)]
#[command(args_conflicts_with_subcommands = false)]
pub struct StorageArgs {
    /// Filter storage pools by supported content type (e.g. 'iso', 'vztmpl', 'images', 'backup')
    #[arg(long)]
    pub content: Option<String>,

    /// Show only active storage pools
    #[arg(long)]
    pub active: bool,

    #[command(subcommand)]
    pub command: Option<StorageCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum StorageCommands {
    /// List volumes inside a storage pool
    #[command(alias = "ls")]
    Content(StorageContentArgs),
    /// Download a remote file URL directly to Proxmox storage
    Download(StorageDownloadArgs),
    /// Delete a volume from Proxmox storage (requires --force/--yes)
    #[command(alias = "delete", alias = "del")]
    Rm(StorageRmArgs),
}

/// Arguments for listing storage contents (`pvectl storage content`).
#[derive(Args, Debug, Clone)]
pub struct StorageContentArgs {
    /// Storage pool name (e.g. 'local', 'local-lvm')
    pub storage: String,

    /// Filter by content type (e.g. 'iso', 'backup', 'vztmpl', 'images')
    #[arg(long)]
    pub content: Option<String>,
}

/// Arguments for downloading a URL directly to Proxmox storage (`pvectl storage download`).
#[derive(Args, Debug, Clone)]
pub struct StorageDownloadArgs {
    /// Target storage pool name (e.g. 'local')
    pub storage: String,

    /// Remote HTTP/HTTPS URL to download
    pub url: String,

    /// Target filename on storage
    #[arg(long, value_name = "NAME")]
    pub filename: String,

    /// Content type ('iso' or 'vztmpl')
    #[arg(long, default_value = "iso")]
    pub content: String,

    /// Optional expected checksum digest
    #[arg(long)]
    pub checksum: Option<String>,

    /// Checksum algorithm (e.g. 'sha256', 'sha512', 'md5')
    #[arg(long = "checksum-algorithm", value_name = "ALGO")]
    pub checksum_algorithm: Option<String>,

    /// Wait for the download task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for deleting a volume from Proxmox storage (`pvectl storage rm`).
#[derive(Args, Debug, Clone)]
pub struct StorageRmArgs {
    /// Volume ID to delete (e.g. 'local:iso/debian.iso')
    pub volid: String,

    /// Confirm destructive volume removal (required safety guard)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,

    /// Wait for the delete task to complete if Proxmox returns a UPID
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug, Clone)]
pub struct WakeArgs {
    /// Node name from config
    pub node: String,

    /// SSH relay host to dispatch WoL packet from (overrides node.wol_relay)
    #[arg(long)]
    pub via: Option<String>,

    /// Wait until TCP port 22 and Proxmox API port 8006 become reachable
    #[arg(long)]
    pub wait: bool,

    /// Only check whether the node is already reachable without sending WoL
    #[arg(long)]
    pub check_only: bool,

    /// Send WoL packet even if node already appears reachable
    #[arg(long)]
    pub force: bool,
}

#[derive(Args, Debug, Clone)]
#[command(args_conflicts_with_subcommands = false)]
pub struct TemplatesArgs {
    /// Filter templates by storage name (when listing)
    #[arg(long)]
    pub storage: Option<String>,

    #[command(subcommand)]
    pub command: Option<TemplatesCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum TemplatesCommands {
    /// List available LXC OS templates across nodes and storages
    Ls {
        /// Filter templates by storage name
        #[arg(long)]
        storage: Option<String>,
    },
    /// Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage
    Upload(TemplatesUploadArgs),
    /// Prune older LXC templates while keeping the newest N per node/storage
    Prune(TemplatesPruneArgs),
    /// Rebuild and sanitize an updated LXC OS template using a temporary builder container
    Refresh(TemplatesRefreshArgs),
}

/// Arguments for uploading a local template archive (`pvectl templates upload`).
#[derive(Args, Debug, Clone)]
pub struct TemplatesUploadArgs {
    /// Local template archive file path (.tar.zst, .tar.xz, .tar.gz, etc.)
    pub file: PathBuf,

    /// Upload to all configured Proxmox nodes
    #[arg(long)]
    pub all: bool,

    /// Destination Proxmox template storage name
    #[arg(long, default_value = "local", value_name = "STORAGE")]
    pub storage: String,
}

/// Arguments for pruning old templates (`pvectl templates prune`).
#[derive(Args, Debug, Clone)]
pub struct TemplatesPruneArgs {
    /// Number of newest matching templates to keep per node and storage
    #[arg(long, value_name = "N")]
    pub keep: usize,

    /// Filter templates by substring or glob pattern (e.g. 'debian-13-*')
    #[arg(long = "match", value_name = "PATTERN")]
    pub match_pattern: Option<String>,

    /// Restrict pruning to a specific template storage name
    #[arg(long, value_name = "STORAGE")]
    pub storage: Option<String>,

    /// Preview templates that would be deleted without removing them
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args, Debug, Clone)]
pub struct TemplatesRefreshArgs {
    /// Base template volid or partial match (defaults to lxc_defaults.template_match)
    #[arg(long, value_name = "VOLID")]
    pub base: Option<String>,

    /// Explicit destination template filename (auto-generated from OS metadata if omitted)
    #[arg(long, value_name = "NAME")]
    pub dest: Option<String>,

    /// Explicit temporary builder VMID (auto-allocated via cluster/nextid if omitted)
    #[arg(long, conflicts_with = "all")]
    pub vmid: Option<u64>,

    /// Builder container rootfs storage pool (defaults to lxc_defaults.storage)
    #[arg(long)]
    pub storage: Option<String>,

    /// Proxmox storage name holding templates to refresh after export
    #[arg(long, default_value = "local", value_name = "STORAGE")]
    pub template_storage: String,

    /// Target template cache directory on the Proxmox host
    #[arg(long, default_value = "/var/lib/vz/template/cache", value_name = "DIR")]
    pub dumpdir: String,

    /// Builder container network bridge (defaults to lxc_defaults.bridge)
    #[arg(long)]
    pub bridge: Option<String>,

    /// Compression format passed to vzdump
    #[arg(long, value_enum, default_value_t = ExportCompress::Zstd)]
    pub compress: ExportCompress,

    /// Refresh templates across all configured Proxmox nodes
    #[arg(long)]
    pub all: bool,

    /// After refreshing, prune older matching templates keeping the N newest per node and storage
    #[arg(long, value_name = "N")]
    pub prune_keep: Option<usize>,

    /// Overwrite destination template if --dest already exists
    #[arg(long)]
    pub force: bool,

    /// Preview builder/update/export plan without mutating the node
    #[arg(long)]
    pub dry_run: bool,
}

impl Default for TemplatesRefreshArgs {
    fn default() -> Self {
        Self {
            base: None,
            dest: None,
            vmid: None,
            storage: None,
            template_storage: "local".to_string(),
            dumpdir: "/var/lib/vz/template/cache".to_string(),
            bridge: None,
            compress: ExportCompress::Zstd,
            all: false,
            prune_keep: None,
            force: false,
            dry_run: false,
        }
    }
}

#[derive(Args, Debug, Clone)]
pub struct InitArgs {
    /// Overwrite existing .pvectl.toml
    #[arg(long)]
    pub force: bool,
}

#[derive(Args, Debug, Clone)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub command: AuthCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum AuthCommands {
    /// Store a node API token in the OS keyring (reads from --stdin or hidden prompt)
    Set {
        /// Node name from config (or keyring account fallback)
        node: String,
        /// Read API token from standard input instead of interactive prompt
        #[arg(long)]
        stdin: bool,
    },
    /// Remove a node API token from the OS keyring
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Node name from config (or keyring account fallback)
        node: String,
    },
    /// Show API token resolution status per configured node (env vs keyring vs missing)
    Status,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli_debug_assert() {
        Cli::command().debug_assert();
    }

    #[test]
    fn test_parse_ls_and_globals() {
        let cli = Cli::try_parse_from([
            "pvectl",
            "--node",
            "pve04",
            "--output",
            "json",
            "--concurrency",
            "4",
            "--timeout",
            "60",
            "--insecure",
            "ls",
            "--type",
            "lxc",
            "--status",
            "running",
        ])
        .unwrap();

        assert_eq!(cli.node.as_deref(), Some("pve04"));
        assert_eq!(cli.output, Some(OutputFormat::Json));
        assert_eq!(cli.concurrency, Some(4));
        assert_eq!(cli.timeout, Some(60));
        assert!(cli.insecure);
        match cli.command {
            Commands::Ls(args) => {
                assert_eq!(args.resource_type, Some(ResourceTypeFilter::Lxc));
                assert_eq!(args.status, Some(StatusFilter::Running));
            }
            _ => panic!("expected ls command"),
        }
    }

    #[test]
    fn test_parse_exec_fanout_and_single() {
        let single = Cli::try_parse_from(["pvectl", "exec", "web01", "--", "uname", "-a"]).unwrap();
        match single.command {
            Commands::Exec(args) => {
                assert_eq!(args.target.as_deref(), Some("web01"));
                assert!(!args.all);
                assert!(!args.stream);
                assert!(!args.stdin);
                assert_eq!(args.cmd, vec!["uname", "-a"]);
            }
            _ => panic!("expected exec"),
        }

        let streamed = Cli::try_parse_from([
            "pvectl", "exec", "web01", "--stream", "--", "apt", "upgrade", "-y",
        ])
        .unwrap();
        match streamed.command {
            Commands::Exec(args) => {
                assert_eq!(args.target.as_deref(), Some("web01"));
                assert!(args.stream);
                assert_eq!(args.cmd, vec!["apt", "upgrade", "-y"]);
            }
            _ => panic!("expected exec"),
        }

        for argv in [
            vec![
                "pvectl",
                "--timeout",
                "0",
                "exec",
                "web01",
                "--stream",
                "--",
                "cargo",
                "build",
            ],
            vec![
                "pvectl",
                "exec",
                "web01",
                "--timeout",
                "0",
                "--",
                "cargo",
                "build",
            ],
        ] {
            let parsed = Cli::try_parse_from(argv).unwrap();
            assert_eq!(parsed.timeout, Some(0));
            assert!(matches!(parsed.command, Commands::Exec(_)));
        }

        let fanout = Cli::try_parse_from([
            "pvectl",
            "exec",
            "--all",
            "--match",
            "web-*",
            "--running",
            "--",
            "uptime",
        ])
        .unwrap();
        match fanout.command {
            Commands::Exec(args) => {
                assert!(args.target.is_none());
                assert!(args.all);
                assert_eq!(args.match_glob.as_deref(), Some("web-*"));
                assert!(args.running);
                assert_eq!(args.cmd, vec!["uptime"]);
            }
            _ => panic!("expected exec"),
        }
    }

    #[test]
    fn test_parse_exec_stdin_push_pull() {
        let exec_stdin = Cli::try_parse_from([
            "pvectl", "exec", "--stdin", "caddy", "--", "tee", "/etc/foo",
        ])
        .unwrap();
        match exec_stdin.command {
            Commands::Exec(args) => {
                assert_eq!(args.target.as_deref(), Some("caddy"));
                assert!(args.stdin);
                assert!(!args.stream);
                assert_eq!(args.cmd, vec!["tee", "/etc/foo"]);
            }
            _ => panic!("expected exec"),
        }

        let exec_both = Cli::try_parse_from([
            "pvectl", "exec", "--stdin", "--stream", "caddy", "--", "cat",
        ])
        .unwrap();
        match exec_both.command {
            Commands::Exec(args) => {
                assert!(args.stdin);
                assert!(args.stream);
                assert_eq!(args.cmd, vec!["cat"]);
            }
            _ => panic!("expected exec"),
        }

        let push_default = Cli::try_parse_from([
            "pvectl",
            "push",
            "./update.sh",
            "caddy:/usr/local/bin/update.sh",
        ])
        .unwrap();
        match push_default.command {
            Commands::Push(args) => {
                assert_eq!(
                    args.paths,
                    vec!["./update.sh", "caddy:/usr/local/bin/update.sh"]
                );
                assert!(args.mode.is_none());
                assert!(!args.mkdir);
                assert!(!args.recursive);
                assert!(!args.running);
                assert!(!args.fuzzy);
                let (sources, remote) = args.split_sources_and_remote().unwrap();
                assert_eq!(sources, &["./update.sh".to_string()]);
                assert_eq!(remote, "caddy:/usr/local/bin/update.sh");
            }
            _ => panic!("expected push"),
        }

        for (flag, val) in [("-m", "755"), ("--mode", "0755"), ("--perms", "0644")] {
            let push_mode = Cli::try_parse_from([
                "pvectl",
                "push",
                "./update.sh",
                "caddy:/usr/local/bin/update.sh",
                flag,
                val,
            ])
            .unwrap();
            match push_mode.command {
                Commands::Push(args) => assert_eq!(args.mode.as_deref(), Some(val)),
                _ => panic!("expected push"),
            }
        }

        let pull = Cli::try_parse_from([
            "pvectl",
            "pull",
            "caddy:/etc/webhook/hooks.json",
            "./hooks.json",
        ])
        .unwrap();
        match pull.command {
            Commands::Pull(args) => {
                assert_eq!(args.remote, "caddy:/etc/webhook/hooks.json");
                assert_eq!(args.local, PathBuf::from("./hooks.json"));
                assert!(!args.recursive);
                assert!(!args.running);
                assert!(!args.fuzzy);
            }
            _ => panic!("expected pull"),
        }

        let push_flags = Cli::try_parse_from([
            "pvectl",
            "push",
            "--running",
            "--fuzzy",
            "./update.sh",
            "cad:/tmp/update.sh",
        ])
        .unwrap();
        match push_flags.command {
            Commands::Push(args) => {
                assert!(args.running);
                assert!(args.fuzzy);
            }
            _ => panic!("expected push"),
        }

        let pull_flags = Cli::try_parse_from([
            "pvectl",
            "pull",
            "--running",
            "--fuzzy",
            "cad:/tmp/update.sh",
            "./update.sh",
        ])
        .unwrap();
        match pull_flags.command {
            Commands::Pull(args) => {
                assert!(args.running);
                assert!(args.fuzzy);
            }
            _ => panic!("expected pull"),
        }
    }

    #[test]
    fn test_parse_push_mkdir_multi_and_recursive_pull() {
        let multi = Cli::try_parse_from([
            "pvectl",
            "push",
            "--mkdir",
            "./a.json",
            "./b.sh",
            "caddy:/etc/webhook/",
        ])
        .unwrap();
        match multi.command {
            Commands::Push(args) => {
                assert!(args.mkdir);
                assert!(!args.recursive);
                let (sources, remote) = args.split_sources_and_remote().unwrap();
                assert_eq!(sources, &["./a.json".to_string(), "./b.sh".to_string()]);
                assert_eq!(remote, "caddy:/etc/webhook/");
            }
            _ => panic!("expected push"),
        }

        let rec_push = Cli::try_parse_from([
            "pvectl",
            "push",
            "-r",
            "--mkdir",
            "-m",
            "0644",
            "./conf.d/",
            "caddy:/etc/traefik/conf.d/",
        ])
        .unwrap();
        match rec_push.command {
            Commands::Push(args) => {
                assert!(args.mkdir);
                assert!(args.recursive);
                assert_eq!(args.mode.as_deref(), Some("0644"));
                let (sources, remote) = args.split_sources_and_remote().unwrap();
                assert_eq!(sources, &["./conf.d/".to_string()]);
                assert_eq!(remote, "caddy:/etc/traefik/conf.d/");
            }
            _ => panic!("expected push"),
        }

        let mixed = Cli::try_parse_from([
            "pvectl",
            "push",
            "--recursive",
            "./a.txt",
            "./dir",
            "caddy:/etc/app/",
            "--perms",
            "640",
        ])
        .unwrap();
        match mixed.command {
            Commands::Push(args) => {
                assert!(args.recursive);
                assert_eq!(args.mode.as_deref(), Some("640"));
                let (sources, remote) = args.split_sources_and_remote().unwrap();
                assert_eq!(sources, &["./a.txt".to_string(), "./dir".to_string()]);
                assert_eq!(remote, "caddy:/etc/app/");
            }
            _ => panic!("expected push"),
        }

        assert!(Cli::try_parse_from(["pvectl", "push", "./only-one"]).is_err());

        for flag in ["-r", "--recursive"] {
            let rec_pull = Cli::try_parse_from([
                "pvectl",
                "pull",
                flag,
                "caddy:/etc/traefik/conf.d",
                "./local-conf",
            ])
            .unwrap();
            match rec_pull.command {
                Commands::Pull(args) => {
                    assert!(args.recursive);
                    assert_eq!(args.remote, "caddy:/etc/traefik/conf.d");
                    assert_eq!(args.local, PathBuf::from("./local-conf"));
                }
                _ => panic!("expected pull"),
            }
        }
    }

    #[test]
    fn test_parse_ct_snap_logs_wake_templates() {
        let ct = Cli::try_parse_from([
            "pvectl",
            "--node",
            "pve04",
            "ct",
            "create",
            "app01",
            "--vmid",
            "210",
            "--template",
            "debian-13",
            "--dry-run",
            "--bootstrap",
        ])
        .unwrap();
        assert!(matches!(
            ct.command,
            Commands::Ct(CtArgs {
                command: CtCommands::Create(CtCreateArgs {
                    dry_run: true,
                    bootstrap: true,
                    vmid: Some(210),
                    ..
                })
            })
        ));

        let snap = Cli::try_parse_from(["pvectl", "snap", "del", "105", "pre-upgrade"]).unwrap();
        assert!(matches!(
            snap.command,
            Commands::Snap(SnapArgs {
                command: SnapCommands::Del { .. }
            })
        ));

        let logs = Cli::try_parse_from([
            "pvectl",
            "logs",
            "--level",
            "warn",
            "--service",
            "pvedaemon",
            "--limit",
            "25",
            "--since",
            "1h",
        ])
        .unwrap();
        match logs.command {
            Commands::Logs(a) => {
                assert_eq!(a.level, Some(LogLevel::Warn));
                assert_eq!(a.service.as_deref(), Some("pvedaemon"));
                assert_eq!(a.limit, 25);
                assert_eq!(a.since.as_deref(), Some("1h"));
            }
            _ => panic!("expected logs"),
        }

        let wake = Cli::try_parse_from([
            "pvectl",
            "--timeout",
            "90",
            "wake",
            "pve03",
            "--via",
            "pve04",
            "--wait",
            "--force",
        ])
        .unwrap();
        assert_eq!(wake.timeout, Some(90));
        assert!(matches!(
            wake.command,
            Commands::Wake(WakeArgs {
                wait: true,
                force: true,
                check_only: false,
                ..
            })
        ));

        let tpl = Cli::try_parse_from(["pvectl", "templates", "--storage", "local"]).unwrap();
        assert!(matches!(
            tpl.command,
            Commands::Templates(TemplatesArgs {
                storage: Some(_),
                command: None
            })
        ));

        let tpl_ls =
            Cli::try_parse_from(["pvectl", "templates", "ls", "--storage", "local"]).unwrap();
        assert!(matches!(
            tpl_ls.command,
            Commands::Templates(TemplatesArgs {
                command: Some(TemplatesCommands::Ls { storage: Some(_) }),
                ..
            })
        ));

        let tpl_refresh = Cli::try_parse_from([
            "pvectl",
            "templates",
            "refresh",
            "--node",
            "pve04",
            "--base",
            "local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst",
            "--storage",
            "local-lvm",
            "--compress",
            "zstd",
            "--dry-run",
        ])
        .unwrap();
        assert_eq!(tpl_refresh.node.as_deref(), Some("pve04"));
        match tpl_refresh.command {
            Commands::Templates(TemplatesArgs {
                command: Some(TemplatesCommands::Refresh(r)),
                ..
            }) => {
                assert_eq!(
                    r.base.as_deref(),
                    Some("local:vztmpl/debian-13-standard_13.0-1_amd64.tar.zst")
                );
                assert_eq!(r.storage.as_deref(), Some("local-lvm"));
                assert_eq!(r.compress, ExportCompress::Zstd);
                assert!(!r.all);
                assert_eq!(r.prune_keep, None);
                assert!(r.dry_run);
            }
            _ => panic!("expected templates refresh"),
        }

        let tpl_refresh_all = Cli::try_parse_from([
            "pvectl",
            "templates",
            "refresh",
            "--all",
            "--prune-keep",
            "2",
        ])
        .unwrap();
        assert!(tpl_refresh_all.node.is_none());
        match tpl_refresh_all.command {
            Commands::Templates(TemplatesArgs {
                command: Some(TemplatesCommands::Refresh(r)),
                ..
            }) => {
                assert!(r.all);
                assert_eq!(r.prune_keep, Some(2));
                assert!(!r.dry_run);
            }
            _ => panic!("expected templates refresh --all"),
        }

        let tpl_refresh_prune_dry = Cli::try_parse_from([
            "pvectl",
            "-n",
            "pve04",
            "templates",
            "refresh",
            "--prune-keep",
            "1",
            "--dry-run",
        ])
        .unwrap();
        assert_eq!(tpl_refresh_prune_dry.node.as_deref(), Some("pve04"));
        match tpl_refresh_prune_dry.command {
            Commands::Templates(TemplatesArgs {
                command: Some(TemplatesCommands::Refresh(r)),
                ..
            }) => {
                assert!(!r.all);
                assert_eq!(r.prune_keep, Some(1));
                assert!(r.dry_run);
            }
            _ => panic!("expected templates refresh --prune-keep --dry-run"),
        }

        assert!(
            Cli::try_parse_from(["pvectl", "templates", "refresh", "--all", "--vmid", "900",])
                .is_err()
        );

        let ct_export = Cli::try_parse_from([
            "pvectl",
            "ct",
            "export",
            "101",
            "--dest",
            "debian-13-custom",
            "--compress",
            "gzip",
            "--force",
            "--dry-run",
        ])
        .unwrap();
        match ct_export.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Export(e),
            }) => {
                assert_eq!(e.target, "101");
                assert_eq!(e.dest, "debian-13-custom");
                assert_eq!(e.compress, ExportCompress::Gzip);
                assert!(e.force);
                assert!(e.dry_run);
            }
            _ => panic!("expected ct export"),
        }

        let tpl_upload_node = Cli::try_parse_from([
            "pvectl",
            "templates",
            "upload",
            "/tmp/debian-13.tar.zst",
            "-n",
            "pve04",
            "--storage",
            "local",
        ])
        .unwrap();
        assert_eq!(tpl_upload_node.node.as_deref(), Some("pve04"));
        match tpl_upload_node.command {
            Commands::Templates(TemplatesArgs {
                command: Some(TemplatesCommands::Upload(u)),
                ..
            }) => {
                assert_eq!(u.file, PathBuf::from("/tmp/debian-13.tar.zst"));
                assert!(!u.all);
                assert_eq!(u.storage, "local");
            }
            _ => panic!("expected templates upload"),
        }

        let tpl_upload_all = Cli::try_parse_from([
            "pvectl",
            "templates",
            "upload",
            "/tmp/debian-13.tar.xz",
            "--all",
        ])
        .unwrap();
        match tpl_upload_all.command {
            Commands::Templates(TemplatesArgs {
                command: Some(TemplatesCommands::Upload(u)),
                ..
            }) => {
                assert!(u.all);
                assert_eq!(u.storage, "local");
            }
            _ => panic!("expected templates upload --all"),
        }

        let tpl_prune = Cli::try_parse_from([
            "pvectl",
            "templates",
            "prune",
            "--keep",
            "2",
            "--match",
            "debian-13-*",
            "--dry-run",
        ])
        .unwrap();
        match tpl_prune.command {
            Commands::Templates(TemplatesArgs {
                command: Some(TemplatesCommands::Prune(p)),
                ..
            }) => {
                assert_eq!(p.keep, 2);
                assert_eq!(p.match_pattern.as_deref(), Some("debian-13-*"));
                assert!(p.dry_run);
            }
            _ => panic!("expected templates prune"),
        }

        let ct_backup = Cli::try_parse_from([
            "pvectl",
            "ct",
            "backup",
            "101",
            "--storage",
            "nas-backup",
            "--compress",
            "zstd",
            "--mode",
            "stop",
            "--wait",
        ])
        .unwrap();
        match ct_backup.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Backup(b),
            }) => {
                assert_eq!(b.target, "101");
                assert_eq!(b.storage.as_deref(), Some("nas-backup"));
                assert_eq!(b.compress, ExportCompress::Zstd);
                assert_eq!(b.mode, BackupMode::Stop);
                assert!(b.wait);
            }
            _ => panic!("expected ct backup"),
        }

        let ct_restore = Cli::try_parse_from([
            "pvectl",
            "ct",
            "restore",
            "101",
            "local:backup/vzdump-lxc-101.tar.zst",
            "--storage",
            "local-lvm",
            "--privileged",
            "--force",
            "--wait",
        ])
        .unwrap();
        match ct_restore.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Restore(r),
            }) => {
                assert_eq!(r.vmid, 101);
                assert_eq!(r.archive, "local:backup/vzdump-lxc-101.tar.zst");
                assert_eq!(r.storage.as_deref(), Some("local-lvm"));
                assert!(r.privileged);
                assert!(!r.unprivileged);
                assert!(r.force);
                assert!(r.wait);
            }
            _ => panic!("expected ct restore"),
        }
        assert!(Cli::try_parse_from([
            "pvectl",
            "ct",
            "restore",
            "101",
            "local:backup/vzdump-lxc-101.tar.zst",
            "--privileged",
            "--unprivileged",
        ])
        .is_err());

        let ct_convert = Cli::try_parse_from([
            "pvectl",
            "ct",
            "convert",
            "101",
            "--privileged",
            "--backup-storage",
            "local",
            "--target-storage",
            "local-lvm",
            "--dry-run",
        ])
        .unwrap();
        match ct_convert.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Convert(c),
            }) => {
                assert_eq!(c.target, "101");
                assert!(c.privileged);
                assert!(!c.unprivileged);
                assert_eq!(c.backup_storage, "local");
                assert_eq!(c.target_storage.as_deref(), Some("local-lvm"));
                assert!(c.dry_run);
            }
            _ => panic!("expected ct convert"),
        }
        assert!(Cli::try_parse_from(["pvectl", "ct", "convert", "101"]).is_err());
        assert!(Cli::try_parse_from([
            "pvectl",
            "ct",
            "convert",
            "101",
            "--privileged",
            "--unprivileged",
        ])
        .is_err());
    }

    #[test]
    fn test_parse_utility_commands() {
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ip", "101", "--ipv6"])
                .unwrap()
                .command,
            Commands::Ip(IpArgs { ipv6: true, .. })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "init", "--force"])
                .unwrap()
                .command,
            Commands::Init(InitArgs { force: true })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "doctor"]).unwrap().command,
            Commands::Doctor
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "completions", "bash"])
                .unwrap()
                .command,
            Commands::Completions { shell: Shell::Bash }
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "man"]).unwrap().command,
            Commands::Man
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "update"]).unwrap().command,
            Commands::Update
        ));
    }

    #[test]
    fn test_parse_ct_shutdown_and_vm_commands() {
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ct", "shutdown", "101"])
                .unwrap()
                .command,
            Commands::Ct(CtArgs {
                command: CtCommands::Shutdown(GuestPowerArgs {
                    target: Some(ref target),
                    wait: false,
                    all: false,
                    match_glob: None,
                })
            }) if target == "101"
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ct", "reboot", "101", "--wait"])
                .unwrap()
                .command,
            Commands::Ct(CtArgs {
                command: CtCommands::Restart(GuestPowerArgs {
                    target: Some(ref target),
                    wait: true,
                    all: false,
                    match_glob: None,
                })
            }) if target == "101"
        ));

        for (subcmd, check) in [
            ("start", "start"),
            ("stop", "stop"),
            ("shutdown", "shutdown"),
            ("restart", "restart"),
            ("reboot", "restart"),
            ("status", "status"),
        ] {
            let parsed = Cli::try_parse_from(["pvectl", "vm", subcmd, "k3s-node1"]).unwrap();
            match (parsed.command, check) {
                (
                    Commands::Vm(VmArgs {
                        command:
                            VmCommands::Start(GuestPowerArgs {
                                target: Some(target),
                                wait: false,
                                ..
                            }),
                    }),
                    "start",
                )
                | (
                    Commands::Vm(VmArgs {
                        command:
                            VmCommands::Stop(GuestPowerArgs {
                                target: Some(target),
                                wait: false,
                                ..
                            }),
                    }),
                    "stop",
                )
                | (
                    Commands::Vm(VmArgs {
                        command:
                            VmCommands::Shutdown(GuestPowerArgs {
                                target: Some(target),
                                wait: false,
                                ..
                            }),
                    }),
                    "shutdown",
                )
                | (
                    Commands::Vm(VmArgs {
                        command:
                            VmCommands::Restart(GuestPowerArgs {
                                target: Some(target),
                                wait: false,
                                ..
                            }),
                    }),
                    "restart",
                )
                | (
                    Commands::Vm(VmArgs {
                        command: VmCommands::Status { target },
                    }),
                    "status",
                ) => assert_eq!(target, "k3s-node1"),
                _ => panic!("unexpected parse result for vm {subcmd}"),
            }
        }
    }

    #[test]
    fn test_parse_wait_flags_and_tasks() {
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ct", "start", "101", "--wait"])
                .unwrap()
                .command,
            Commands::Ct(CtArgs {
                command: CtCommands::Start(GuestPowerArgs {
                    target: Some(ref target),
                    wait: true,
                    ..
                })
            }) if target == "101"
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "vm", "shutdown", "201", "--wait"])
                .unwrap()
                .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Shutdown(GuestPowerArgs {
                    target: Some(ref target),
                    wait: true,
                    ..
                })
            }) if target == "201"
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "snap", "create", "101", "pre", "--wait"])
                .unwrap()
                .command,
            Commands::Snap(SnapArgs {
                command: SnapCommands::Create { wait: true, .. }
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "snap", "rollback", "101", "pre", "--wait"])
                .unwrap()
                .command,
            Commands::Snap(SnapArgs {
                command: SnapCommands::Rollback { wait: true, .. }
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "snap", "del", "101", "pre", "--wait"])
                .unwrap()
                .command,
            Commands::Snap(SnapArgs {
                command: SnapCommands::Del { wait: true, .. }
            })
        ));

        let tasks = Cli::try_parse_from([
            "pvectl", "-n", "pve04", "tasks", "--limit", "25", "--status", "running", "--errors",
        ])
        .unwrap();
        assert_eq!(tasks.node.as_deref(), Some("pve04"));
        match tasks.command {
            Commands::Tasks(a) => {
                assert_eq!(a.limit, 25);
                assert_eq!(a.status, Some(TaskStatusFilter::Running));
                assert!(a.errors);
            }
            _ => panic!("expected tasks"),
        }

        let tasks_default = Cli::try_parse_from(["pvectl", "tasks"]).unwrap();
        match tasks_default.command {
            Commands::Tasks(a) => {
                assert_eq!(a.limit, 50);
                assert_eq!(a.status, None);
                assert!(!a.errors);
            }
            _ => panic!("expected tasks"),
        }
    }

    #[test]
    fn test_parse_storage() {
        let def = Cli::try_parse_from(["pvectl", "storage"]).unwrap();
        match def.command {
            Commands::Storage(a) => {
                assert!(a.content.is_none());
                assert!(!a.active);
            }
            _ => panic!("expected storage"),
        }

        let filtered = Cli::try_parse_from([
            "pvectl",
            "-n",
            "pve04",
            "--concurrency",
            "2",
            "-o",
            "json",
            "storage",
            "--content",
            "iso",
            "--active",
        ])
        .unwrap();
        assert_eq!(filtered.node.as_deref(), Some("pve04"));
        assert_eq!(filtered.concurrency, Some(2));
        assert_eq!(filtered.output, Some(OutputFormat::Json));
        match filtered.command {
            Commands::Storage(a) => {
                assert_eq!(a.content.as_deref(), Some("iso"));
                assert!(a.active);
            }
            _ => panic!("expected storage"),
        }
    }

    #[test]
    fn test_parse_auth() {
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "auth", "set", "pve04"])
                .unwrap()
                .command,
            Commands::Auth(AuthArgs {
                command: AuthCommands::Set { node, stdin: false }
            }) if node == "pve04"
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "auth", "set", "pve04", "--stdin"])
                .unwrap()
                .command,
            Commands::Auth(AuthArgs {
                command: AuthCommands::Set { node, stdin: true }
            }) if node == "pve04"
        ));
        // Token must never be accepted as a CLI positional argument
        assert!(
            Cli::try_parse_from(["pvectl", "auth", "set", "pve04", "root@pam!id=secret"]).is_err()
        );

        for sub in ["rm", "delete", "del"] {
            assert!(matches!(
                Cli::try_parse_from(["pvectl", "auth", sub, "pve04"])
                    .unwrap()
                    .command,
                Commands::Auth(AuthArgs {
                    command: AuthCommands::Rm { node }
                }) if node == "pve04"
            ));
        }

        let status =
            Cli::try_parse_from(["pvectl", "-n", "pve04", "-o", "json", "auth", "status"]).unwrap();
        assert_eq!(status.node.as_deref(), Some("pve04"));
        assert_eq!(status.output, Some(OutputFormat::Json));
        assert!(matches!(
            status.command,
            Commands::Auth(AuthArgs {
                command: AuthCommands::Status
            })
        ));
    }

    #[test]
    fn test_parse_guest_clone_and_rm() {
        let ct_clone = Cli::try_parse_from([
            "pvectl",
            "ct",
            "clone",
            "9000",
            "--hostname",
            "web01",
            "--newid",
            "150",
            "--target",
            "pve05",
            "--storage",
            "local-lvm",
            "--full",
            "--wait",
        ])
        .unwrap();
        match ct_clone.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Clone(a),
            }) => {
                assert_eq!(a.source, "9000");
                assert_eq!(a.name.as_deref(), Some("web01"));
                assert_eq!(a.newid, Some(150));
                assert_eq!(a.target_node.as_deref(), Some("pve05"));
                assert_eq!(a.storage.as_deref(), Some("local-lvm"));
                assert!(a.full);
                assert!(a.wait);
            }
            _ => panic!("expected ct clone"),
        }

        let ct_clone_name =
            Cli::try_parse_from(["pvectl", "ct", "clone", "9000", "--name", "web02"]).unwrap();
        match ct_clone_name.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Clone(a),
            }) => {
                assert_eq!(a.source, "9000");
                assert_eq!(a.name.as_deref(), Some("web02"));
                assert_eq!(a.newid, None);
                assert!(!a.full);
                assert!(!a.wait);
            }
            _ => panic!("expected ct clone"),
        }

        let vm_clone = Cli::try_parse_from([
            "pvectl", "vm", "clone", "9001", "--name", "k3s-02", "--wait",
        ])
        .unwrap();
        match vm_clone.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Clone(a),
            }) => {
                assert_eq!(a.source, "9001");
                assert_eq!(a.name.as_deref(), Some("k3s-02"));
                assert!(a.wait);
            }
            _ => panic!("expected vm clone"),
        }

        let vm_clone_host =
            Cli::try_parse_from(["pvectl", "vm", "clone", "9001", "--hostname", "k3s-03"]).unwrap();
        match vm_clone_host.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Clone(a),
            }) => assert_eq!(a.name.as_deref(), Some("k3s-03")),
            _ => panic!("expected vm clone"),
        }

        for (sub, flag) in [
            ("rm", "--force"),
            ("delete", "--yes"),
            ("destroy", "-y"),
            ("rm", "-f"),
        ] {
            let parsed =
                Cli::try_parse_from(["pvectl", "ct", sub, "101", flag, "--purge", "--wait"])
                    .unwrap();
            match parsed.command {
                Commands::Ct(CtArgs {
                    command: CtCommands::Rm(a),
                }) => {
                    assert_eq!(a.target, "101");
                    assert!(a.force);
                    assert!(a.purge);
                    assert!(a.wait);
                }
                _ => panic!("expected ct rm"),
            }
        }

        for (sub, flag) in [("rm", "--yes"), ("delete", "--force"), ("destroy", "-y")] {
            let parsed =
                Cli::try_parse_from(["pvectl", "vm", sub, "200", flag, "--purge"]).unwrap();
            match parsed.command {
                Commands::Vm(VmArgs {
                    command: VmCommands::Rm(a),
                }) => {
                    assert_eq!(a.target, "200");
                    assert!(a.force);
                    assert!(a.purge);
                    assert!(!a.wait);
                }
                _ => panic!("expected vm rm"),
            }
        }

        let ct_full = Cli::try_parse_from([
            "pvectl",
            "ct",
            "create",
            "web01",
            "--nameserver",
            "192.168.1.88 192.168.1.250",
            "--ip",
            "192.168.1.50/24",
            "--gw",
            "192.168.1.1",
            "--pin-dhcp",
            "--password-cmd",
            "pass show proxmox/lxc-default-password",
            "--ssh-public-keys",
            "/tmp/id_ed25519.pub",
            "--packages",
            "openssh-server micro python3",
            "--no-rollback",
        ])
        .unwrap();
        match ct_full.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Create(a),
            }) => {
                assert_eq!(a.hostname, "web01");
                assert_eq!(a.vmid, None);
                assert_eq!(a.nameserver.as_deref(), Some("192.168.1.88 192.168.1.250"));
                assert_eq!(a.ip.as_deref(), Some("192.168.1.50/24"));
                assert_eq!(a.gw.as_deref(), Some("192.168.1.1"));
                assert!(a.pin_dhcp);
                assert_eq!(
                    a.password_cmd.as_deref(),
                    Some("pass show proxmox/lxc-default-password")
                );
                assert_eq!(
                    a.ssh_public_keys.as_deref(),
                    Some(std::path::Path::new("/tmp/id_ed25519.pub"))
                );
                assert_eq!(a.packages.as_deref(), Some("openssh-server micro python3"));
                assert!(a.no_rollback);
            }
            _ => panic!("expected ct create"),
        }

        let ct_dns_alias =
            Cli::try_parse_from(["pvectl", "ct", "create", "web02", "--dns", "1.1.1.1"]).unwrap();
        match ct_dns_alias.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Create(a),
            }) => assert_eq!(a.nameserver.as_deref(), Some("1.1.1.1")),
            _ => panic!("expected ct create with --dns"),
        }
    }

    #[test]
    fn test_parse_guest_config_set_and_node_exec() {
        let vm_cfg = Cli::try_parse_from(["pvectl", "vm", "config", "100", "-o", "json"]).unwrap();
        assert_eq!(vm_cfg.output, Some(OutputFormat::Json));
        match vm_cfg.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Config { target },
            }) => assert_eq!(target, "100"),
            _ => panic!("expected vm config"),
        }

        let ct_cfg = Cli::try_parse_from(["pvectl", "ct", "config", "caddy"]).unwrap();
        match ct_cfg.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Config { target },
            }) => assert_eq!(target, "caddy"),
            _ => panic!("expected ct config"),
        }

        let vm_set = Cli::try_parse_from([
            "pvectl",
            "vm",
            "set",
            "100",
            "usb0=host=0bc2:ab31",
            "memory=4096",
        ])
        .unwrap();
        match vm_set.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Set(a),
            }) => {
                assert_eq!(a.target, "100");
                assert_eq!(a.pairs, vec!["usb0=host=0bc2:ab31", "memory=4096"]);
            }
            _ => panic!("expected vm set"),
        }

        let ct_set =
            Cli::try_parse_from(["pvectl", "ct", "set", "101", "memory=2048", "cores=2"]).unwrap();
        match ct_set.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Set(a),
            }) => {
                assert_eq!(a.target, "101");
                assert_eq!(a.pairs, vec!["memory=2048", "cores=2"]);
            }
            _ => panic!("expected ct set"),
        }

        assert!(Cli::try_parse_from(["pvectl", "vm", "set", "100"]).is_err());

        let node_exec =
            Cli::try_parse_from(["pvectl", "node", "exec", "pve01", "--", "lsusb"]).unwrap();
        match node_exec.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Exec(a),
            }) => {
                assert_eq!(a.node.as_deref(), Some("pve01"));
                assert!(!a.all);
                assert!(!a.stream);
                assert!(!a.stdin);
                assert_eq!(a.cmd, vec!["lsusb"]);
            }
            _ => panic!("expected node exec"),
        }

        let node_exec_flags = Cli::try_parse_from([
            "pvectl", "node", "exec", "pve01", "--stream", "--stdin", "--", "dmesg", "-w",
        ])
        .unwrap();
        match node_exec_flags.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Exec(a),
            }) => {
                assert_eq!(a.node.as_deref(), Some("pve01"));
                assert!(!a.all);
                assert!(a.stream);
                assert!(a.stdin);
                assert_eq!(a.cmd, vec!["dmesg", "-w"]);
            }
            _ => panic!("expected node exec with flags"),
        }

        let node_exec_all =
            Cli::try_parse_from(["pvectl", "node", "exec", "--all", "--", "uname", "-a"]).unwrap();
        match node_exec_all.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Exec(a),
            }) => {
                assert!(a.node.is_none());
                assert!(a.all);
                assert_eq!(a.cmd, vec!["uname", "-a"]);
            }
            _ => panic!("expected node exec --all"),
        }

        let node_exec_parity = Cli::try_parse_from([
            "pvectl",
            "node",
            "exec",
            "pve01",
            "--cwd",
            "/var/log",
            "--env",
            "FOO=bar",
            "--env",
            "BAZ=qux",
            "--script",
            "./host.sh",
        ])
        .unwrap();
        match node_exec_parity.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Exec(a),
            }) => {
                assert_eq!(a.node.as_deref(), Some("pve01"));
                assert_eq!(a.cwd.as_deref(), Some("/var/log"));
                assert_eq!(a.env, vec!["FOO=bar", "BAZ=qux"]);
                assert_eq!(a.script.as_deref(), Some(std::path::Path::new("./host.sh")));
                assert!(a.cmd.is_empty());
            }
            _ => panic!("expected node exec parity flags"),
        }

        let node_exec_script_args = Cli::try_parse_from([
            "pvectl",
            "node",
            "exec",
            "--all",
            "--script",
            "./host.sh",
            "--",
            "--flag",
            "val",
        ])
        .unwrap();
        match node_exec_script_args.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Exec(a),
            }) => {
                assert!(a.all);
                assert_eq!(a.script.as_deref(), Some(std::path::Path::new("./host.sh")));
                assert_eq!(a.cmd, vec!["--flag", "val"]);
            }
            _ => panic!("expected node exec --all --script"),
        }

        assert!(Cli::try_parse_from(["pvectl", "node", "exec", "pve01"]).is_err());

        let node_push = Cli::try_parse_from([
            "pvectl",
            "node",
            "push",
            "-m",
            "0755",
            "--mkdir",
            "-r",
            "a.sh",
            "b.sh",
            "pve01:/usr/local/bin/",
        ])
        .unwrap();
        match node_push.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Push(a),
            }) => {
                assert!(!a.all);
                assert_eq!(a.mode.as_deref(), Some("0755"));
                assert!(a.mkdir);
                assert!(a.recursive);
                let (sources, remote) = a.split_sources_and_remote().unwrap();
                assert_eq!(sources, &["a.sh", "b.sh"]);
                assert_eq!(remote, "pve01:/usr/local/bin/");
            }
            _ => panic!("expected node push"),
        }

        let node_push_all = Cli::try_parse_from([
            "pvectl",
            "node",
            "push",
            "--all",
            "setup.sh",
            "/tmp/setup.sh",
        ])
        .unwrap();
        match node_push_all.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Push(a),
            }) => {
                assert!(a.all);
                let (sources, remote) = a.split_sources_and_remote().unwrap();
                assert_eq!(sources, &["setup.sh"]);
                assert_eq!(remote, "/tmp/setup.sh");
            }
            _ => panic!("expected node push --all"),
        }

        let node_pull =
            Cli::try_parse_from(["pvectl", "node", "pull", "-r", "pve01:/etc/pve", "./backup"])
                .unwrap();
        match node_pull.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Pull(a),
            }) => {
                assert_eq!(a.remote, "pve01:/etc/pve");
                assert_eq!(a.local, PathBuf::from("./backup"));
                assert!(a.recursive);
            }
            _ => panic!("expected node pull"),
        }

        let node_usb_default = Cli::try_parse_from(["pvectl", "node", "usb"]).unwrap();
        match node_usb_default.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Usb(a),
            }) => {
                assert!(a.node.is_none());
            }
            _ => panic!("expected node usb"),
        }

        let node_usb_pos =
            Cli::try_parse_from(["pvectl", "node", "usb", "pve01", "-o", "json"]).unwrap();
        assert_eq!(node_usb_pos.output, Some(OutputFormat::Json));
        match node_usb_pos.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Usb(a),
            }) => {
                assert_eq!(a.node.as_deref(), Some("pve01"));
            }
            _ => panic!("expected node usb with positional node"),
        }

        let node_usb_flag = Cli::try_parse_from(["pvectl", "node", "usb", "-n", "pve04"]).unwrap();
        assert_eq!(node_usb_flag.node.as_deref(), Some("pve04"));
        match node_usb_flag.command {
            Commands::Node(NodeArgs {
                command: NodeCommands::Usb(a),
            }) => {
                assert!(a.node.is_none());
            }
            _ => panic!("expected node usb with -n flag"),
        }
    }

    #[test]
    fn test_parse_exec_running_fuzzy_ip_and_cluster_status() {
        let exec_single = Cli::try_parse_from([
            "pvectl",
            "exec",
            "--running",
            "--fuzzy",
            "home_app",
            "--",
            "uptime",
        ])
        .unwrap();
        match exec_single.command {
            Commands::Exec(a) => {
                assert_eq!(a.target.as_deref(), Some("home_app"));
                assert!(a.running);
                assert!(a.fuzzy);
                assert!(!a.all);
                assert_eq!(a.cmd, vec!["uptime"]);
            }
            _ => panic!("expected exec"),
        }

        let ip_flags =
            Cli::try_parse_from(["pvectl", "ip", "--running", "--fuzzy", "home_app", "--ipv6"])
                .unwrap();
        match ip_flags.command {
            Commands::Ip(a) => {
                assert_eq!(a.target, "home_app");
                assert_eq!(a.guest_type, None);
                assert!(a.running);
                assert!(a.fuzzy);
                assert!(a.ipv6);
            }
            _ => panic!("expected ip"),
        }

        let cluster = Cli::try_parse_from(["pvectl", "-o", "json", "cluster", "status"]).unwrap();
        assert_eq!(cluster.output, Some(OutputFormat::Json));
        assert!(matches!(
            cluster.command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Status
            })
        ));
    }

    #[test]
    fn test_parse_resolve_command() {
        let basic = Cli::try_parse_from(["pvectl", "resolve", "caddy"]).unwrap();
        match basic.command {
            Commands::Resolve(a) => {
                assert_eq!(a.target, "caddy");
                assert_eq!(a.guest_type, None);
                assert!(!a.running);
                assert!(!a.fuzzy);
                assert!(!a.with_ip);
                assert!(!a.ipv4);
                assert!(!a.ipv6);
            }
            _ => panic!("expected resolve"),
        }

        let full = Cli::try_parse_from([
            "pvectl",
            "resolve",
            "--type",
            "lxc",
            "--running",
            "--fuzzy",
            "--with-ip",
            "-n",
            "pve04",
            "-o",
            "json",
            "home_assistant",
        ])
        .unwrap();
        assert_eq!(full.node.as_deref(), Some("pve04"));
        assert_eq!(full.output, Some(OutputFormat::Json));
        match full.command {
            Commands::Resolve(a) => {
                assert_eq!(a.target, "home_assistant");
                assert_eq!(a.guest_type, Some(GuestTypeFilter::Lxc));
                assert!(a.running);
                assert!(a.fuzzy);
                assert!(a.with_ip);
                assert!(!a.ipv4);
                assert!(!a.ipv6);
            }
            _ => panic!("expected resolve"),
        }

        match Cli::try_parse_from(["pvectl", "resolve", "--with-ip", "--ipv4", "caddy"])
            .unwrap()
            .command
        {
            Commands::Resolve(a) => {
                assert!(a.with_ip);
                assert!(a.ipv4);
                assert!(!a.ipv6);
            }
            _ => panic!("expected resolve"),
        }

        match Cli::try_parse_from(["pvectl", "resolve", "--with-ip", "--ipv6", "caddy"])
            .unwrap()
            .command
        {
            Commands::Resolve(a) => {
                assert!(a.with_ip);
                assert!(!a.ipv4);
                assert!(a.ipv6);
            }
            _ => panic!("expected resolve"),
        }

        match Cli::try_parse_from(["pvectl", "resolve", "--ipv4", "caddy"])
            .unwrap()
            .command
        {
            Commands::Resolve(a) => {
                assert!(!a.with_ip);
                assert!(a.ipv4);
                assert!(!a.ipv6);
            }
            _ => panic!("expected resolve"),
        }

        match Cli::try_parse_from(["pvectl", "resolve", "--ipv6", "caddy"])
            .unwrap()
            .command
        {
            Commands::Resolve(a) => {
                assert!(!a.with_ip);
                assert!(!a.ipv4);
                assert!(a.ipv6);
            }
            _ => panic!("expected resolve"),
        }

        assert!(Cli::try_parse_from([
            "pvectl",
            "resolve",
            "--with-ip",
            "--ipv4",
            "--ipv6",
            "caddy",
        ])
        .is_err());
        assert!(Cli::try_parse_from(["pvectl", "resolve", "--ipv4", "--ipv6", "caddy"]).is_err());

        let vm = Cli::try_parse_from(["pvectl", "resolve", "--type", "vm", "200"]).unwrap();
        match vm.command {
            Commands::Resolve(a) => {
                assert_eq!(a.target, "200");
                assert_eq!(a.guest_type, Some(GuestTypeFilter::Vm));
            }
            _ => panic!("expected resolve"),
        }

        assert!(Cli::try_parse_from(["pvectl", "resolve", "--type", "node", "pve04"]).is_err());
        assert!(Cli::try_parse_from(["pvectl", "resolve"]).is_err());
    }

    #[test]
    fn test_parse_exec_cwd_env_script_and_stream_timeout() {
        let with_cwd_env = Cli::try_parse_from([
            "pvectl",
            "exec",
            "--cwd",
            "/opt/app",
            "--env",
            "FOO=bar",
            "--env",
            "MSG=hello world, x=1",
            "caddy",
            "--",
            "docker",
            "compose",
            "ps",
        ])
        .unwrap();
        match with_cwd_env.command {
            Commands::Exec(a) => {
                assert_eq!(a.target.as_deref(), Some("caddy"));
                assert_eq!(a.cwd.as_deref(), Some("/opt/app"));
                assert_eq!(a.env, vec!["FOO=bar", "MSG=hello world, x=1"]);
                assert_eq!(a.script, None);
                assert_eq!(a.cmd, vec!["docker", "compose", "ps"]);
            }
            _ => panic!("expected exec"),
        }

        let script_only =
            Cli::try_parse_from(["pvectl", "exec", "--script", "./deploy.sh", "caddy"]).unwrap();
        match script_only.command {
            Commands::Exec(a) => {
                assert_eq!(a.target.as_deref(), Some("caddy"));
                assert_eq!(
                    a.script.as_deref(),
                    Some(PathBuf::from("./deploy.sh").as_path())
                );
                assert!(a.cmd.is_empty());
            }
            _ => panic!("expected exec"),
        }

        let script_with_args = Cli::try_parse_from([
            "pvectl",
            "exec",
            "--script",
            "./deploy.sh",
            "caddy",
            "--",
            "--dry-run",
            "prod",
        ])
        .unwrap();
        match script_with_args.command {
            Commands::Exec(a) => {
                assert_eq!(a.target.as_deref(), Some("caddy"));
                assert_eq!(
                    a.script.as_deref(),
                    Some(PathBuf::from("./deploy.sh").as_path())
                );
                assert_eq!(a.cmd, vec!["--dry-run", "prod"]);
            }
            _ => panic!("expected exec"),
        }

        // Missing both --script and -- <cmd...> fails
        assert!(Cli::try_parse_from(["pvectl", "exec", "caddy"]).is_err());

        // --stream leaves cli.timeout == None unless -t/--timeout is explicitly given
        let stream_default =
            Cli::try_parse_from(["pvectl", "exec", "--stream", "caddy", "--", "uptime"]).unwrap();
        assert_eq!(stream_default.timeout, None);

        let stream_before = Cli::try_parse_from([
            "pvectl", "-t", "60", "exec", "--stream", "caddy", "--", "uptime",
        ])
        .unwrap();
        assert_eq!(stream_before.timeout, Some(60));

        let stream_after = Cli::try_parse_from([
            "pvectl",
            "exec",
            "--timeout",
            "60",
            "--stream",
            "caddy",
            "--",
            "uptime",
        ])
        .unwrap();
        assert_eq!(stream_after.timeout, Some(60));
    }

    #[test]
    fn test_parse_guest_type_on_exec_push_pull() {
        let exec_lxc =
            Cli::try_parse_from(["pvectl", "exec", "--type", "lxc", "101", "--", "id"]).unwrap();
        match exec_lxc.command {
            Commands::Exec(a) => {
                assert_eq!(a.guest_type, Some(GuestTypeFilter::Lxc));
                assert_eq!(a.target.as_deref(), Some("101"));
            }
            _ => panic!("expected exec"),
        }

        let push_vm = Cli::try_parse_from([
            "pvectl",
            "push",
            "--type",
            "vm",
            "./local.txt",
            "201:/tmp/remote.txt",
        ])
        .unwrap();
        match push_vm.command {
            Commands::Push(a) => assert_eq!(a.guest_type, Some(GuestTypeFilter::Vm)),
            _ => panic!("expected push"),
        }

        let pull_lxc = Cli::try_parse_from([
            "pvectl",
            "pull",
            "--type",
            "lxc",
            "101:/etc/hosts",
            "./hosts",
        ])
        .unwrap();
        match pull_lxc.command {
            Commands::Pull(a) => assert_eq!(a.guest_type, Some(GuestTypeFilter::Lxc)),
            _ => panic!("expected pull"),
        }

        assert!(
            Cli::try_parse_from(["pvectl", "exec", "--type", "node", "pve04", "--", "id"]).is_err()
        );
        assert!(Cli::try_parse_from(["pvectl", "push", "--type", "node", "a", "1:/b"]).is_err());
        assert!(Cli::try_parse_from(["pvectl", "pull", "--type", "node", "1:/b", "a"]).is_err());

        let ip_lxc = Cli::try_parse_from(["pvectl", "ip", "--type", "lxc", "101"]).unwrap();
        match ip_lxc.command {
            Commands::Ip(a) => {
                assert_eq!(a.guest_type, Some(GuestTypeFilter::Lxc));
                assert_eq!(a.target, "101");
                assert!(!a.ipv6);
            }
            _ => panic!("expected ip"),
        }

        let ip_vm = Cli::try_parse_from(["pvectl", "ip", "--type", "vm", "201", "--ipv6"]).unwrap();
        match ip_vm.command {
            Commands::Ip(a) => {
                assert_eq!(a.guest_type, Some(GuestTypeFilter::Vm));
                assert_eq!(a.target, "201");
                assert!(a.ipv6);
            }
            _ => panic!("expected ip"),
        }

        assert!(Cli::try_parse_from(["pvectl", "ip", "--type", "node", "pve04"]).is_err());
    }

    #[test]
    fn test_parse_ct_and_vm_wait() {
        let ct_basic = Cli::try_parse_from(["pvectl", "ct", "wait", "101"]).unwrap();
        match ct_basic.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(a),
            }) => {
                assert_eq!(a.target, "101");
                assert_eq!(a.status, StatusFilter::Running);
                assert!(!a.ip);
                assert!(!a.ready);
                assert!(a.ports.is_empty());
            }
            _ => panic!("expected ct wait"),
        }

        let ct_full = Cli::try_parse_from([
            "pvectl", "ct", "wait", "caddy", "--ip", "--ready", "--port", "9000", "-t", "60",
        ])
        .unwrap();
        assert_eq!(ct_full.timeout, Some(60));
        match ct_full.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(a),
            }) => {
                assert_eq!(a.target, "caddy");
                assert_eq!(a.status, StatusFilter::Running);
                assert!(a.ip);
                assert!(a.ready);
                assert_eq!(a.ports, vec![9000]);
            }
            _ => panic!("expected ct wait with flags"),
        }

        let ct_stopped =
            Cli::try_parse_from(["pvectl", "ct", "wait", "101", "--status", "stopped"]).unwrap();
        match ct_stopped.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(a),
            }) => {
                assert_eq!(a.target, "101");
                assert_eq!(a.status, StatusFilter::Stopped);
                assert!(a.ports.is_empty());
            }
            _ => panic!("expected ct wait --status stopped"),
        }

        let ct_multi_port = Cli::try_parse_from([
            "pvectl", "ct", "wait", "101", "--port", "80", "--port", "9000",
        ])
        .unwrap();
        match ct_multi_port.command {
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(a),
            }) => {
                assert_eq!(a.ports, vec![80, 9000]);
            }
            _ => panic!("expected ct wait repeatable --port"),
        }

        let vm_ip = Cli::try_parse_from(["pvectl", "vm", "wait", "omv", "--ip"]).unwrap();
        match vm_ip.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(a),
            }) => {
                assert_eq!(a.target, "omv");
                assert_eq!(a.status, StatusFilter::Running);
                assert!(a.ip);
                assert!(!a.ready);
                assert!(a.ports.is_empty());
            }
            _ => panic!("expected vm wait --ip"),
        }

        let vm_ready = Cli::try_parse_from([
            "pvectl", "vm", "wait", "201", "--status", "running", "--ready", "--port", "80,443",
            "-n", "pve04",
        ])
        .unwrap();
        assert_eq!(vm_ready.node.as_deref(), Some("pve04"));
        match vm_ready.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(a),
            }) => {
                assert_eq!(a.target, "201");
                assert_eq!(a.status, StatusFilter::Running);
                assert!(!a.ip);
                assert!(a.ready);
                assert_eq!(a.ports, vec![80, 443]);
            }
            _ => panic!("expected vm wait --ready"),
        }

        let vm_stopped =
            Cli::try_parse_from(["pvectl", "vm", "wait", "201", "--status", "stopped"]).unwrap();
        match vm_stopped.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(a),
            }) => {
                assert_eq!(a.status, StatusFilter::Stopped);
            }
            _ => panic!("expected vm wait --status stopped"),
        }

        assert!(Cli::try_parse_from(["pvectl", "ct", "wait"]).is_err());
        assert!(Cli::try_parse_from(["pvectl", "vm", "wait"]).is_err());
        assert!(
            Cli::try_parse_from(["pvectl", "ct", "wait", "101", "--status", "paused"]).is_err()
        );
        assert!(Cli::try_parse_from(["pvectl", "ct", "wait", "101", "--port", "0"]).is_err());
        assert!(Cli::try_parse_from(["pvectl", "vm", "wait", "201", "--port", "70000"]).is_err());
        assert!(Cli::try_parse_from(["pvectl", "vm", "wait", "201", "--port", "abc"]).is_err());
    }

    #[test]
    fn test_parse_tier1_vm_lifecycle_and_bulk_power() {
        let vm_create_def = Cli::try_parse_from(["pvectl", "vm", "create", "web-vm"]).unwrap();
        match vm_create_def.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Create(a),
            }) => {
                assert_eq!(a.name, "web-vm");
                assert_eq!(a.memory, 2048);
                assert_eq!(a.cores, 2);
                assert_eq!(a.sockets, 1);
                assert_eq!(a.ostype, "l26");
                assert_eq!(a.scsihw, "virtio-scsi-single");
                assert_eq!(a.disk_gb, 32);
                assert!(!a.no_agent);
                assert!(!a.start);
                assert!(!a.dry_run);
            }
            _ => panic!("expected vm create"),
        }

        let vm_create_full = Cli::try_parse_from([
            "pvectl",
            "-n",
            "pve04",
            "vm",
            "create",
            "db-vm",
            "--vmid",
            "301",
            "--memory",
            "4096",
            "--cores",
            "4",
            "--sockets",
            "2",
            "--ostype",
            "win11",
            "--scsihw",
            "lsi",
            "--storage",
            "local-lvm",
            "--disk-gb",
            "64",
            "--bridge",
            "vmbr1",
            "--iso",
            "local:iso/debian.iso",
            "--no-agent",
            "--start",
            "--set",
            "balloon=0",
            "--set",
            "tags=prod",
            "--wait",
            "--dry-run",
        ])
        .unwrap();
        match vm_create_full.command {
            Commands::Vm(VmArgs {
                command: VmCommands::Create(a),
            }) => {
                assert_eq!(a.vmid, Some(301));
                assert_eq!(a.memory, 4096);
                assert_eq!(a.cores, 4);
                assert_eq!(a.sockets, 2);
                assert_eq!(a.storage.as_deref(), Some("local-lvm"));
                assert_eq!(a.bridge.as_deref(), Some("vmbr1"));
                assert_eq!(a.iso.as_deref(), Some("local:iso/debian.iso"));
                assert!(a.no_agent);
                assert!(a.start);
                assert!(a.wait);
                assert!(a.dry_run);
                assert_eq!(a.set, vec!["balloon=0", "tags=prod"]);
            }
            _ => panic!("expected vm create full"),
        }

        let vm_bak = Cli::try_parse_from([
            "pvectl",
            "vm",
            "backup",
            "201",
            "--storage",
            "nas",
            "--mode",
            "stop",
            "--wait",
        ])
        .unwrap();
        assert!(matches!(
            vm_bak.command,
            Commands::Vm(VmArgs {
                command: VmCommands::Backup(GuestBackupArgs {
                    mode: BackupMode::Stop,
                    wait: true,
                    ..
                })
            })
        ));

        let vm_res = Cli::try_parse_from([
            "pvectl",
            "vm",
            "restore",
            "205",
            "local:backup/vzdump-qemu-201.vma.zst",
            "--storage",
            "local-lvm",
            "--force",
            "--start",
            "--wait",
        ])
        .unwrap();
        assert!(matches!(
            vm_res.command,
            Commands::Vm(VmArgs {
                command: VmCommands::Restore(VmRestoreArgs {
                    vmid: 205,
                    force: true,
                    start: true,
                    wait: true,
                    ..
                })
            })
        ));

        for (sub, kind) in [
            ("suspend", "suspend"),
            ("resume", "resume"),
            ("reset", "reset"),
        ] {
            let parsed = Cli::try_parse_from(["pvectl", "vm", sub, "201", "--wait"]).unwrap();
            match (parsed.command, kind) {
                (
                    Commands::Vm(VmArgs {
                        command: VmCommands::Suspend { target, wait: true },
                    }),
                    "suspend",
                )
                | (
                    Commands::Vm(VmArgs {
                        command: VmCommands::Resume { target, wait: true },
                    }),
                    "resume",
                )
                | (
                    Commands::Vm(VmArgs {
                        command: VmCommands::Reset { target, wait: true },
                    }),
                    "reset",
                ) => assert_eq!(target, "201"),
                _ => panic!("unexpected parse for vm {sub}"),
            }
        }

        let bulk_ct = Cli::try_parse_from(["pvectl", "ct", "start", "--all", "--wait"]).unwrap();
        assert!(matches!(
            bulk_ct.command,
            Commands::Ct(CtArgs {
                command: CtCommands::Start(GuestPowerArgs {
                    target: None,
                    all: true,
                    match_glob: None,
                    wait: true,
                })
            })
        ));

        let bulk_vm = Cli::try_parse_from(["pvectl", "vm", "stop", "--match", "k3s-*"]).unwrap();
        assert!(matches!(
            bulk_vm.command,
            Commands::Vm(VmArgs {
                command: VmCommands::Stop(GuestPowerArgs {
                    target: None,
                    all: false,
                    match_glob: Some(ref g),
                    wait: false,
                })
            }) if g == "k3s-*"
        ));
    }

    #[test]
    fn test_parse_tier1_migrate_template_resize_tag_stats() {
        let ct_mig = Cli::try_parse_from([
            "pvectl",
            "ct",
            "migrate",
            "101",
            "--to",
            "pve02",
            "--restart",
            "--wait",
        ])
        .unwrap();
        assert!(matches!(
            ct_mig.command,
            Commands::Ct(CtArgs {
                command: CtCommands::Migrate(GuestMigrateArgs {
                    ref target,
                    ref to,
                    online: true,
                    wait: true,
                })
            }) if target == "101" && to == "pve02"
        ));

        let vm_tpl = Cli::try_parse_from(["pvectl", "vm", "template", "201"]).unwrap();
        assert!(matches!(
            vm_tpl.command,
            Commands::Vm(VmArgs {
                command: VmCommands::Template { ref target }
            }) if target == "201"
        ));

        let vm_rsz =
            Cli::try_parse_from(["pvectl", "vm", "resize", "201", "scsi0", "+10G"]).unwrap();
        assert!(matches!(
            vm_rsz.command,
            Commands::Vm(VmArgs {
                command: VmCommands::Resize(GuestResizeArgs {
                    ref target,
                    ref disk,
                    ref size,
                })
            }) if target == "201" && disk == "scsi0" && size == "+10G"
        ));

        let ct_tag_add =
            Cli::try_parse_from(["pvectl", "ct", "tag", "add", "101", "prod", "web"]).unwrap();
        assert!(matches!(
            ct_tag_add.command,
            Commands::Ct(CtArgs {
                command: CtCommands::Tag(GuestTagArgs {
                    command: GuestTagCommands::Add { ref target, ref tags }
                })
            }) if target == "101" && tags == &vec!["prod", "web"]
        ));

        let vm_tag_clear =
            Cli::try_parse_from(["pvectl", "vm", "tag", "set", "201", "--clear"]).unwrap();
        assert!(matches!(
            vm_tag_clear.command,
            Commands::Vm(VmArgs {
                command: VmCommands::Tag(GuestTagArgs {
                    command: GuestTagCommands::Set { clear: true, .. }
                })
            })
        ));
        assert!(Cli::try_parse_from(["pvectl", "vm", "tag", "set", "201"]).is_err());

        let ct_stats =
            Cli::try_parse_from(["pvectl", "ct", "stats", "101", "--timeframe", "week"]).unwrap();
        assert!(matches!(
            ct_stats.command,
            Commands::Ct(CtArgs {
                command: CtCommands::Stats(GuestStatsArgs {
                    ref target,
                    timeframe: RrdTimeframe::Week,
                })
            }) if target == "101"
        ));

        let node_stats =
            Cli::try_parse_from(["pvectl", "node", "stats", "pve04", "--timeframe", "day"])
                .unwrap();
        assert!(matches!(
            node_stats.command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Stats(NodeStatsArgs {
                    node: Some(ref n),
                    timeframe: RrdTimeframe::Day,
                })
            }) if n == "pve04"
        ));
    }

    #[test]
    fn test_parse_tier1_tasks_storage_and_agent_transfer() {
        let t_status = Cli::try_parse_from(["pvectl", "tasks", "status", "UPID:pve04:1"]).unwrap();
        assert!(matches!(
            t_status.command,
            Commands::Tasks(TasksArgs {
                command: Some(TasksCommands::Status { ref upid }),
                ..
            }) if upid == "UPID:pve04:1"
        ));

        let t_wait =
            Cli::try_parse_from(["pvectl", "tasks", "wait", "UPID:pve04:1", "--timeout", "30"])
                .unwrap();
        assert!(matches!(
            t_wait.command,
            Commands::Tasks(TasksArgs {
                command: Some(TasksCommands::Wait {
                    timeout: Some(30),
                    ..
                }),
                ..
            })
        ));

        let t_log =
            Cli::try_parse_from(["pvectl", "tasks", "log", "UPID:pve04:1", "--limit", "20"])
                .unwrap();
        assert!(matches!(
            t_log.command,
            Commands::Tasks(TasksArgs {
                command: Some(TasksCommands::Log {
                    limit: Some(20),
                    ..
                }),
                ..
            })
        ));

        let s_content =
            Cli::try_parse_from(["pvectl", "storage", "content", "local", "--content", "iso"])
                .unwrap();
        assert!(matches!(
            s_content.command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Content(StorageContentArgs {
                    ref storage,
                    content: Some(ref c),
                })),
                ..
            }) if storage == "local" && c == "iso"
        ));

        let s_dl = Cli::try_parse_from([
            "pvectl",
            "storage",
            "download",
            "local",
            "https://example.com/debian.iso",
            "--filename",
            "debian.iso",
            "--content",
            "iso",
            "--checksum",
            "abc",
            "--checksum-algorithm",
            "sha256",
            "--wait",
        ])
        .unwrap();
        assert!(matches!(
            s_dl.command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Download(StorageDownloadArgs {
                    wait: true,
                    ..
                })),
                ..
            })
        ));

        let s_rm =
            Cli::try_parse_from(["pvectl", "storage", "rm", "local:iso/debian.iso", "--force"])
                .unwrap();
        assert!(matches!(
            s_rm.command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Rm(StorageRmArgs { force: true, .. })),
                ..
            })
        ));

        let push_agent =
            Cli::try_parse_from(["pvectl", "push", "--agent", "/tmp/a.txt", "201:/tmp/a.txt"])
                .unwrap();
        assert!(matches!(
            push_agent.command,
            Commands::Push(PushArgs { agent: true, .. })
        ));

        let pull_agent =
            Cli::try_parse_from(["pvectl", "pull", "--agent", "201:/tmp/a.txt", "/tmp/a.txt"])
                .unwrap();
        assert!(matches!(
            pull_agent.command,
            Commands::Pull(PullArgs { agent: true, .. })
        ));
    }
}
