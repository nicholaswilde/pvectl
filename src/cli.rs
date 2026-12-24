use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use serde::Serialize;

use crate::config::{CliOverrides, OutputFormat};

fn parse_positive_usize(s: &str) -> std::result::Result<usize, String> {
    let n = s
        .parse::<usize>()
        .map_err(|_| format!("invalid integer '{s}': value must be at least 1"))?;
    if n == 0 {
        return Err("value must be at least 1".to_string());
    }
    Ok(n)
}

fn parse_vmid(s: &str) -> std::result::Result<u64, String> {
    let n = s
        .parse::<u64>()
        .map_err(|_| format!("invalid integer '{s}': VMID must be in 100..=999999999"))?;
    if !(100..=999_999_999).contains(&n) {
        return Err("VMID must be in 100..=999999999".to_string());
    }
    Ok(n)
}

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

    /// Inspect Proxmox cluster quorum, status, metrics, and day-2 operations
    Cluster(ClusterArgs),

    /// Inspect Ceph health, status, pools, OSDs, and monitors
    Ceph(CephArgs),

    /// Manage Proxmox cluster, node, and guest firewall rules, aliases, and security groups
    #[command(alias = "fw")]
    Firewall(FirewallArgs),

    /// Manage Proxmox Software-Defined Networking (SDN) zones, vnets, and apply
    Sdn(SdnArgs),

    /// Manage Proxmox RBAC users, roles, and ACLs
    Access(AccessArgs),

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

    /// Run inside a login shell (bash -lc / sh -lc) so /etc/profile and ~/.profile PATH/env are loaded (non-interactive; does not source interactive ~/.bashrc entries—use --path or export in ~/.profile)
    #[arg(short = 'l', long)]
    pub login: bool,

    /// Prepend directory to PATH inside the guest (repeatable; useful for ~/.bashrc-only tool paths like /root/.cargo/bin)
    #[arg(long = "path", value_name = "DIR")]
    pub path: Vec<String>,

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
    /// Manage LXC container mountpoints (`mp0`, volume or bind mounts)
    Mount(CtMountArgs),
    /// Manage LXC container network interfaces (`net0`, `net1`, ...)
    Net(GuestNetArgs),
    /// Show RRD resource usage stats for an LXC container
    Stats(GuestStatsArgs),
    /// Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections
    Wait(GuestWaitArgs),
    /// Print the Proxmox web UI console URL for an LXC container
    Console(GuestConsoleArgs),
    /// Move an LXC container volume to another storage or container
    #[command(name = "move-volume")]
    MoveVolume(CtMoveVolumeArgs),
    /// Show pending configuration changes awaiting reboot
    Pending(GuestPendingArgs),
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
    #[arg(value_parser = parse_vmid)]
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
    /// Hard-reset a running QEMU VM (requires --force/--yes)
    Reset {
        /// VM hostname, VMID, or alias
        target: String,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
        /// Confirm destructive hard reset (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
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
    /// Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)
    Disk(VmDiskArgs),
    /// Manage QEMU VM network interfaces (`net0`, `net1`, ...)
    Net(GuestNetArgs),
    /// Configure QEMU VM Cloud-Init settings
    Cloudinit(VmCloudinitArgs),
    /// Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)
    Pci(VmPciArgs),
    /// Manage QEMU VM USB passthrough devices (`usb0`, ...)
    Usb(VmUsbArgs),
    /// Show RRD resource usage stats for a QEMU VM
    Stats(GuestStatsArgs),
    /// Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections
    Wait(GuestWaitArgs),
    /// Print the Proxmox web UI console URL for a QEMU VM
    Console(GuestConsoleArgs),
    /// Move a QEMU VM disk to another storage or VM
    #[command(name = "move-disk")]
    MoveDisk(VmMoveDiskArgs),
    /// Show pending configuration changes awaiting reboot
    Pending(GuestPendingArgs),
    /// Query or control the QEMU guest agent
    Agent(VmAgentArgs),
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
    #[arg(long, value_parser = parse_vmid)]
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
    #[arg(value_parser = parse_vmid)]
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

    /// Inspect host PCI devices via the Proxmox VE API (no SSH required)
    Pci(NodePciArgs),

    /// Inspect and control host systemd services via the Proxmox VE API
    Services(NodeServicesArgs),

    /// Inspect and refresh host APT package updates and versions via the Proxmox VE API
    Apt(NodeAptArgs),

    /// Inspect and configure host APT repositories via the Proxmox VE API
    Repo(NodeRepoArgs),

    /// Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API
    Cert(NodeCertArgs),

    /// Inspect or set host Proxmox subscription status via the Proxmox VE API
    Subscription(NodeSubscriptionArgs),

    /// Inspect and manage host network interfaces via the Proxmox VE API
    Net(NodeNetArgs),

    /// Show RRD resource usage stats for Proxmox host node(s)
    Stats(NodeStatsArgs),

    /// Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API
    #[command(alias = "disk")]
    Disks(NodeDisksArgs),

    /// Show node CPU, memory, kernel, and uptime status via the Proxmox VE API
    Status {
        /// Optional configured Proxmox node name (defaults to -n/--node or all nodes)
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },

    /// Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)
    Power(NodePowerArgs),

    /// Inspect or update node DNS settings via the Proxmox VE API
    Dns(NodeDnsArgs),

    /// Inspect or update node `/etc/hosts` via the Proxmox VE API
    Hosts(NodeHostsArgs),

    /// Inspect or update node timezone via the Proxmox VE API
    Time(NodeTimeArgs),

    /// Read structured systemd journal lines from a Proxmox node via the Proxmox VE API
    Journal(NodeJournalArgs),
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

/// Shared `--all` flag for multi-cluster/standalone fan-out reads.
#[derive(Args, Debug, Clone, Default)]
pub struct AllClustersArgs {
    /// Aggregate results across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum ClusterCommands {
    /// Show cluster quorum state and member votes
    Status(AllClustersArgs),
    /// Manage cluster PCI/USB hardware mappings
    Mapping(ClusterMappingArgs),
    /// Read cluster event log
    Log(ClusterLogArgs),
    /// Manage cluster vzdump backup schedules
    #[command(name = "backup-schedule")]
    BackupSchedule(ClusterBackupScheduleArgs),
    /// Manage cluster High Availability (HA) resources and groups
    Ha(ClusterHaArgs),
    /// Manage cluster resource pools
    Pool(ClusterPoolArgs),
    /// Manage cluster ZFS replication jobs
    Replication(ClusterReplicationArgs),
    /// Manage cluster external metric servers (InfluxDB / Graphite)
    #[command(alias = "metric")]
    Metrics(ClusterMetricsArgs),
    /// Create a new Proxmox VE cluster (`POST /cluster/config`)
    Create(ClusterCreateArgs),
    /// Fetch cluster join information and fingerprint (`GET /cluster/config/join`)
    #[command(name = "join-info")]
    JoinInfo,
    /// Join an existing Proxmox VE cluster (`POST /cluster/config/join`)
    Join(ClusterJoinArgs),
    /// Query single-call cluster resource inventory (`GET /cluster/resources`)
    #[command(alias = "res")]
    Resources(ClusterResourcesArgs),
    /// Read or update cluster-wide options (`GET`/`PUT /cluster/options`)
    Options(ClusterOptionsArgs),
    /// Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)
    #[command(alias = "notify")]
    Notifications(ClusterNotificationsArgs),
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

    /// Run inside a login shell (bash -lc / sh -lc) so /etc/profile and ~/.profile PATH/env are loaded (non-interactive; does not source interactive ~/.bashrc entries)
    #[arg(short = 'l', long)]
    pub login: bool,

    /// Prepend directory to PATH on the Proxmox host (repeatable; useful for ~/.bashrc-only tool paths like /root/.cargo/bin)
    #[arg(long = "path", value_name = "DIR")]
    pub path: Vec<String>,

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

/// Arguments for `pvectl node pci`.
#[derive(Args, Debug, Clone)]
pub struct NodePciArgs {
    /// Optional configured Proxmox node name (defaults to -n/--node or all nodes)
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,
}

/// Arguments for `pvectl node services`.
#[derive(Args, Debug, Clone)]
pub struct NodeServicesArgs {
    #[command(subcommand)]
    pub command: Option<NodeServicesCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum NodeServicesCommands {
    /// List systemd services on Proxmox node(s)
    #[command(alias = "list")]
    Ls {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Start a service on a Proxmox node
    Start(NodeServiceActionArgs),
    /// Stop a service on a Proxmox node
    Stop(NodeServiceActionArgs),
    /// Restart a service on a Proxmox node
    Restart(NodeServiceActionArgs),
    /// Reload a service on a Proxmox node
    Reload(NodeServiceActionArgs),
}

/// Arguments for `pvectl node services start|stop|restart|reload`.
#[derive(Args, Debug, Clone)]
pub struct NodeServiceActionArgs {
    /// Service name (e.g. 'pveproxy', 'sshd')
    pub service: String,

    /// Configured Proxmox node name (required if multiple nodes configured and -n/--node omitted)
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Wait for the Proxmox task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for `pvectl node apt`.
#[derive(Args, Debug, Clone)]
pub struct NodeAptArgs {
    #[command(subcommand)]
    pub command: Option<NodeAptCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum NodeAptCommands {
    /// List pending APT package updates
    Updates {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Refresh APT package index (`apt update`)
    Update {
        /// Configured Proxmox node name (defaults to -n/--node or sole configured node)
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
        /// Send notification email if updates are found
        #[arg(long)]
        notify: bool,
        /// Wait for the Proxmox task to complete
        #[arg(long)]
        wait: bool,
    },
    /// List installed Proxmox package versions
    Versions {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
}

/// Arguments for `pvectl node repo`.
#[derive(Args, Debug, Clone)]
pub struct NodeRepoArgs {
    #[command(subcommand)]
    pub command: Option<NodeRepoCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum NodeRepoCommands {
    /// List configured APT repositories and standard handles
    #[command(alias = "list")]
    Ls {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Add a standard APT repository handle (e.g. 'no-subscription')
    Add {
        /// Standard repository handle (e.g. 'no-subscription', 'pvetest')
        handle: String,
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Enable an APT repository entry by file path and 0-based index
    Enable {
        /// Sources file path (e.g. '/etc/apt/sources.list.d/pve-enterprise.list')
        path: String,
        /// Zero-based repository entry index inside the file
        index: usize,
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Disable an APT repository entry by file path and 0-based index
    Disable {
        /// Sources file path (e.g. '/etc/apt/sources.list.d/pve-enterprise.list')
        path: String,
        /// Zero-based repository entry index inside the file
        index: usize,
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
}

/// Arguments for `pvectl node cert`.
#[derive(Args, Debug, Clone)]
pub struct NodeCertArgs {
    #[command(subcommand)]
    pub command: Option<NodeCertCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum NodeCertCommands {
    /// List node TLS certificates
    #[command(alias = "list")]
    Ls {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Renew (or order) an ACME certificate on a node
    Renew {
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
        /// Force renewal even if certificate is not near expiry
        #[arg(long)]
        force: bool,
        /// Order a fresh ACME certificate (POST) instead of renewing (PUT)
        #[arg(long)]
        order: bool,
        /// Wait for the Proxmox task to complete
        #[arg(long)]
        wait: bool,
    },
    /// Upload a custom PEM certificate chain and private key
    Upload(NodeCertUploadArgs),
}

/// Arguments for `pvectl node cert upload`.
#[derive(Args, Debug, Clone)]
pub struct NodeCertUploadArgs {
    /// Path to PEM certificate (or fullchain) file
    #[arg(long, value_name = "PATH")]
    pub cert: PathBuf,

    /// Path to PEM private key file
    #[arg(long, value_name = "PATH")]
    pub key: PathBuf,

    /// Overwrite existing custom certificate
    #[arg(long)]
    pub force: bool,

    /// Restart pveproxy after uploading
    #[arg(long)]
    pub restart: bool,

    /// Configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,
}

/// Arguments for `pvectl node subscription`.
#[derive(Args, Debug, Clone)]
pub struct NodeSubscriptionArgs {
    #[command(subcommand)]
    pub command: Option<NodeSubscriptionCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum NodeSubscriptionCommands {
    /// Inspect node subscription status
    Get {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Set node subscription key
    Set {
        /// Proxmox VE subscription key
        key: String,
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Refresh node subscription status (`POST /nodes/{node}/subscription`)
    Update {
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
        /// Force subscription refresh even if recently checked
        #[arg(long)]
        force: bool,
    },
}

/// Arguments for `pvectl node net`.
#[derive(Args, Debug, Clone)]
pub struct NodeNetArgs {
    #[command(subcommand)]
    pub command: Option<NodeNetCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum NodeNetCommands {
    /// List network interfaces on Proxmox node(s)
    #[command(alias = "list")]
    Ls {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
        /// Filter by interface type (e.g. 'bridge', 'bond', 'eth', 'vlan')
        #[arg(long = "type", value_name = "TYPE")]
        iface_type: Option<String>,
    },
    /// Create a Linux bridge interface (`POST /nodes/{node}/network`)
    Bridge(NodeNetBridgeArgs),
    /// Create a Linux bond interface (`POST /nodes/{node}/network`)
    Bond(NodeNetBondArgs),
    /// Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)
    Update(NodeNetUpdateArgs),
    /// Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Interface name (e.g. 'vmbr1', 'bond0')
        iface: String,
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
        /// Confirm destructive network interface deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
    /// Apply pending network configuration changes (`PUT /nodes/{node}/network`)
    Apply {
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
        /// Wait for the Proxmox task to complete if a UPID is returned
        #[arg(long)]
        wait: bool,
    },
    /// Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)
    Revert {
        /// Configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
        /// Confirm reverting pending network changes (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl node net bridge`.
#[derive(Args, Debug, Clone)]
pub struct NodeNetBridgeArgs {
    /// Bridge interface name (e.g. 'vmbr1')
    pub iface: String,

    /// Configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Space-separated bridge ports (e.g. 'eno1' or 'eno1 eno2')
    #[arg(long)]
    pub ports: Option<String>,

    /// IPv4/IPv6 CIDR address (e.g. '192.168.10.2/24')
    #[arg(long)]
    pub cidr: Option<String>,

    /// Default gateway IP address
    #[arg(long)]
    pub gateway: Option<String>,

    /// Enable VLAN-aware bridge
    #[arg(long)]
    pub vlan_aware: bool,

    /// Enable autostart on boot (`true` or `false`)
    #[arg(long)]
    pub autostart: Option<bool>,

    /// Interface comments
    #[arg(long)]
    pub comments: Option<String>,

    /// Extra Proxmox network parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl node net bond`.
#[derive(Args, Debug, Clone)]
pub struct NodeNetBondArgs {
    /// Bond interface name (e.g. 'bond0')
    pub iface: String,

    /// Configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Space-separated slave interfaces (e.g. 'eno1 eno2')
    #[arg(long)]
    pub slaves: Option<String>,

    /// Bond mode (e.g. 'active-backup', '802.3ad', 'balance-rr')
    #[arg(long, default_value = "active-backup")]
    pub mode: String,

    /// Transmit hash policy (e.g. 'layer2+3', 'layer3+4')
    #[arg(long)]
    pub xmit_hash_policy: Option<String>,

    /// IPv4/IPv6 CIDR address
    #[arg(long)]
    pub cidr: Option<String>,

    /// Default gateway IP address
    #[arg(long)]
    pub gateway: Option<String>,

    /// Enable autostart on boot (`true` or `false`)
    #[arg(long)]
    pub autostart: Option<bool>,

    /// Interface comments
    #[arg(long)]
    pub comments: Option<String>,

    /// Extra Proxmox network parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl node net update`.
#[derive(Args, Debug, Clone)]
pub struct NodeNetUpdateArgs {
    /// Interface name (e.g. 'vmbr0', 'eno1')
    pub iface: String,

    /// Interface type required by Proxmox API (e.g. 'bridge', 'bond', 'eth', 'vlan')
    #[arg(long = "type", value_name = "TYPE")]
    pub iface_type: String,

    /// Configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// IPv4/IPv6 CIDR address
    #[arg(long)]
    pub cidr: Option<String>,

    /// Default gateway IP address
    #[arg(long)]
    pub gateway: Option<String>,

    /// Bridge ports
    #[arg(long)]
    pub ports: Option<String>,

    /// Bond slaves
    #[arg(long)]
    pub slaves: Option<String>,

    /// Enable autostart on boot (`true` or `false`)
    #[arg(long)]
    pub autostart: Option<bool>,

    /// Interface comments
    #[arg(long)]
    pub comments: Option<String>,

    /// Comma-separated attributes to delete from the interface config
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra Proxmox network parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster mapping`.
#[derive(Args, Debug, Clone)]
pub struct ClusterMappingArgs {
    /// Aggregate device mappings across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub kind: ClusterMappingKind,
}

#[derive(Subcommand, Debug, Clone)]
pub enum ClusterMappingKind {
    /// Manage cluster PCI resource mappings
    Pci(ClusterMappingKindArgs),
    /// Manage cluster USB resource mappings
    Usb(ClusterMappingKindArgs),
}

#[derive(Args, Debug, Clone)]
pub struct ClusterMappingKindArgs {
    /// Aggregate device mappings across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterMappingCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum ClusterMappingCommands {
    /// List cluster hardware mappings
    #[command(alias = "list")]
    Ls(AllClustersArgs),
    /// Create or update a cluster hardware mapping
    Set(ClusterMappingSetArgs),
    /// Remove a cluster hardware mapping
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Mapping ID
        id: String,
        /// Confirm destructive mapping deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl cluster mapping pci|usb set`.
#[derive(Args, Debug, Clone)]
pub struct ClusterMappingSetArgs {
    /// Mapping ID
    pub id: String,

    /// Proxmox mapping spec (`node=<node>,path=<...>,id=<vend:prod>,...`, repeatable)
    #[arg(long = "map", required = true, value_name = "SPEC")]
    pub map: Vec<String>,

    /// Mapping description
    #[arg(long)]
    pub description: Option<String>,

    /// Extra Proxmox mapping parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster log`.
#[derive(Args, Debug, Clone)]
pub struct ClusterLogArgs {
    /// Maximum log entries to return
    #[arg(long, default_value_t = 50, value_parser = parse_positive_usize)]
    pub limit: usize,

    /// Aggregate cluster logs across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,
}

/// Arguments for `pvectl cluster backup-schedule`.
#[derive(Args, Debug, Clone)]
pub struct ClusterBackupScheduleArgs {
    /// Aggregate backup schedules across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterBackupScheduleCommands>,
}

/// Arguments for `pvectl cluster backup-schedule ls`.
#[derive(Args, Debug, Clone, Default)]
pub struct ClusterBackupLsArgs {
    /// Aggregate backup schedules across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum ClusterBackupScheduleCommands {
    /// List cluster backup schedules
    #[command(alias = "list")]
    Ls(ClusterBackupLsArgs),
    /// Create a cluster backup schedule
    Create(ClusterBackupCreateArgs),
    /// Update an existing cluster backup schedule
    Update(ClusterBackupUpdateArgs),
    /// Remove a cluster backup schedule
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Backup job ID
        id: String,
        /// Confirm destructive backup schedule deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl cluster backup-schedule create`.
#[derive(Args, Debug, Clone)]
pub struct ClusterBackupCreateArgs {
    /// Backup schedule in systemd calendar format (e.g. 'daily', '02:00', 'sun 03:00')
    #[arg(long)]
    pub schedule: String,

    /// Target backup storage ID
    #[arg(long)]
    pub storage: String,

    /// Comma-separated VMIDs to back up
    #[arg(long)]
    pub vmid: Option<String>,

    /// Back up all guests
    #[arg(long)]
    pub all: bool,

    /// Limit backup job to a specific cluster node
    #[arg(long = "target-node", value_name = "NODE")]
    pub target_node: Option<String>,

    /// Backup mode (`snapshot`, `suspend`, `stop`)
    #[arg(long)]
    pub mode: Option<String>,

    /// Compression algorithm (`zstd`, `lzo`, `gzip`, `0`)
    #[arg(long)]
    pub compress: Option<String>,

    /// Enable (`true`) or disable (`false`) schedule
    #[arg(long)]
    pub enabled: Option<bool>,

    /// Schedule comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Extra Proxmox backup schedule parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster backup-schedule update`.
#[derive(Args, Debug, Clone)]
pub struct ClusterBackupUpdateArgs {
    /// Backup job ID
    pub id: String,

    /// Backup schedule in systemd calendar format
    #[arg(long)]
    pub schedule: Option<String>,

    /// Target backup storage ID
    #[arg(long)]
    pub storage: Option<String>,

    /// Comma-separated VMIDs to back up
    #[arg(long)]
    pub vmid: Option<String>,

    /// Back up all guests (`true` or `false`)
    #[arg(long)]
    pub all: Option<bool>,

    /// Limit backup job to a specific cluster node
    #[arg(long = "target-node", value_name = "NODE")]
    pub target_node: Option<String>,

    /// Backup mode (`snapshot`, `suspend`, `stop`)
    #[arg(long)]
    pub mode: Option<String>,

    /// Compression algorithm (`zstd`, `lzo`, `gzip`, `0`)
    #[arg(long)]
    pub compress: Option<String>,

    /// Enable (`true`) or disable (`false`) schedule
    #[arg(long)]
    pub enabled: Option<bool>,

    /// Schedule comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Comma-separated option names to remove
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra Proxmox backup schedule parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster ha`.
#[derive(Args, Debug, Clone)]
pub struct ClusterHaArgs {
    /// Aggregate HA resources, groups, or rules across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterHaCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum ClusterHaCommands {
    /// List HA managed resources
    #[command(alias = "list")]
    Ls(AllClustersArgs),
    /// List HA failover groups (defaults to listing groups)
    Groups(ClusterHaGroupsArgs),
    /// Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)
    Rules(ClusterHaRulesArgs),
    /// Add a guest to HA management
    Add(ClusterHaAddArgs),
    /// Update an HA managed resource
    Update(ClusterHaUpdateArgs),
    /// Remove a resource from HA management
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// HA resource SID (e.g. 'vm:100', 'ct:101')
        sid: String,
        /// Confirm destructive HA resource removal (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl cluster ha add`.
#[derive(Args, Debug, Clone)]
pub struct ClusterHaAddArgs {
    /// HA resource SID (e.g. 'vm:100', 'ct:101')
    pub sid: String,

    /// Requested resource state (`started`, `stopped`, `enabled`, `disabled`, `ignored`)
    #[arg(long)]
    pub state: Option<String>,

    /// HA group name (deprecated on Proxmox VE 9+; use 'cluster ha rules')
    #[arg(long)]
    pub group: Option<String>,

    /// Maximum restart attempts
    #[arg(long)]
    pub max_restart: Option<u64>,

    /// Maximum relocate attempts
    #[arg(long)]
    pub max_relocate: Option<u64>,

    /// Resource comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Extra Proxmox HA parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster ha groups`.
#[derive(Args, Debug, Clone, Default)]
pub struct ClusterHaGroupsArgs {
    /// Aggregate HA failover groups across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterHaGroupsCommands>,
}

/// Subcommands for `pvectl cluster ha groups`.
#[derive(Subcommand, Debug, Clone)]
pub enum ClusterHaGroupsCommands {
    /// List HA failover groups
    #[command(alias = "list")]
    Ls(AllClustersArgs),
}

/// Arguments for `pvectl cluster ha rules`.
#[derive(Args, Debug, Clone, Default)]
pub struct ClusterHaRulesArgs {
    /// Aggregate HA rules across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterHaRulesCommands>,
}

/// Subcommands for `pvectl cluster ha rules`.
#[derive(Subcommand, Debug, Clone)]
pub enum ClusterHaRulesCommands {
    /// List HA affinity rules (Proxmox VE 9+)
    #[command(alias = "list")]
    Ls(AllClustersArgs),
    /// Create an HA affinity rule (Proxmox VE 9+)
    #[command(alias = "create")]
    Add(ClusterHaRuleAddArgs),
    /// Update an HA affinity rule (Proxmox VE 9+)
    Update(ClusterHaRuleUpdateArgs),
    /// Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// HA rule name
        rule: String,
        /// Confirm destructive HA rule deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl cluster ha rules add`.
#[derive(Args, Debug, Clone)]
pub struct ClusterHaRuleAddArgs {
    /// HA rule name
    pub rule: String,

    /// Rule type (`node-affinity` or `resource-affinity`)
    #[arg(long = "type", value_name = "TYPE")]
    pub rule_type: String,

    /// Comma-separated HA resource SIDs (e.g. 'vm:100,ct:101')
    #[arg(long)]
    pub resources: String,

    /// Comma-separated target nodes with optional priority (e.g. 'pve01:2,pve02:1')
    #[arg(long)]
    pub nodes: Option<String>,

    /// Resource affinity (`positive` or `negative`)
    #[arg(long)]
    pub affinity: Option<String>,

    /// Enforce strict node affinity (`true` or `false`)
    #[arg(long)]
    pub strict: Option<bool>,

    /// Disable (`true`) or enable (`false`) rule
    #[arg(long)]
    pub disable: Option<bool>,

    /// Rule comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Extra Proxmox HA rule parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster ha rules update`.
#[derive(Args, Debug, Clone)]
pub struct ClusterHaRuleUpdateArgs {
    /// HA rule name
    pub rule: String,

    /// Rule type (`node-affinity` or `resource-affinity`; required by Proxmox VE 9 API)
    #[arg(long = "type", value_name = "TYPE")]
    pub rule_type: String,

    /// Comma-separated HA resource SIDs (e.g. 'vm:100,ct:101')
    #[arg(long)]
    pub resources: Option<String>,

    /// Comma-separated target nodes with optional priority (e.g. 'pve01:2,pve02:1')
    #[arg(long)]
    pub nodes: Option<String>,

    /// Resource affinity (`positive` or `negative`)
    #[arg(long)]
    pub affinity: Option<String>,

    /// Enforce strict node affinity (`true` or `false`)
    #[arg(long)]
    pub strict: Option<bool>,

    /// Disable (`true`) or enable (`false`) rule
    #[arg(long)]
    pub disable: Option<bool>,

    /// Rule comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Comma-separated option names to remove
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra Proxmox HA rule parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster ha update`.
#[derive(Args, Debug, Clone)]
pub struct ClusterHaUpdateArgs {
    /// HA resource SID (e.g. 'vm:100', 'ct:101')
    pub sid: String,

    /// Requested resource state (`started`, `stopped`, `enabled`, `disabled`, `ignored`)
    #[arg(long)]
    pub state: Option<String>,

    /// HA group name (deprecated on Proxmox VE 9+; use 'cluster ha rules')
    #[arg(long)]
    pub group: Option<String>,

    /// Maximum restart attempts
    #[arg(long)]
    pub max_restart: Option<u64>,

    /// Maximum relocate attempts
    #[arg(long)]
    pub max_relocate: Option<u64>,

    /// Resource comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Comma-separated option names to remove
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra Proxmox HA parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster pool`.
#[derive(Args, Debug, Clone)]
pub struct ClusterPoolArgs {
    /// Aggregate resource pools across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterPoolCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum ClusterPoolCommands {
    /// List resource pools
    #[command(alias = "list")]
    Ls(AllClustersArgs),
    /// Show details and members of a resource pool
    Show {
        /// Pool ID
        poolid: String,
        /// Query this pool across all independent clusters and standalone nodes
        #[arg(long)]
        all: bool,
    },
    /// Create a resource pool
    Create {
        /// Pool ID
        poolid: String,
        /// Pool description/comment
        #[arg(long)]
        comment: Option<String>,
    },
    /// Update a resource pool's comment or members
    Update(ClusterPoolUpdateArgs),
    /// Delete a resource pool
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Pool ID
        poolid: String,
        /// Confirm destructive pool deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl cluster pool update`.
#[derive(Args, Debug, Clone)]
pub struct ClusterPoolUpdateArgs {
    /// Pool ID
    pub poolid: String,

    /// Pool description/comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Comma-separated VMIDs to add (or remove with --delete)
    #[arg(long)]
    pub vms: Option<String>,

    /// Comma-separated storage IDs to add (or remove with --delete)
    #[arg(long)]
    pub storage: Option<String>,

    /// Remove specified --vms / --storage members instead of adding them
    #[arg(long)]
    pub delete: bool,

    /// Allow moving guests from another pool
    #[arg(long)]
    pub allow_move: bool,
}

/// Arguments for `pvectl cluster replication`.
#[derive(Args, Debug, Clone)]
pub struct ClusterReplicationArgs {
    /// Aggregate replication jobs across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterReplicationCommands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum ClusterReplicationCommands {
    /// List cluster replication jobs
    #[command(alias = "list")]
    Ls(AllClustersArgs),
    /// Create a cluster replication job
    Create(ClusterReplicationCreateArgs),
    /// Update a cluster replication job
    Update(ClusterReplicationUpdateArgs),
    /// Delete a cluster replication job
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Replication job ID (e.g. '100-0')
        id: String,
        /// Confirm destructive replication job deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
        /// Pass `force=1` to Proxmox to remove the job without waiting for target cleanup
        #[arg(long)]
        force_remove: bool,
        /// Keep replicated data on target node
        #[arg(long)]
        keep: bool,
    },
}

/// Arguments for `pvectl cluster replication create`.
#[derive(Args, Debug, Clone)]
pub struct ClusterReplicationCreateArgs {
    /// Replication job ID (e.g. '100-0')
    pub id: String,

    /// Target cluster node
    #[arg(long)]
    pub target: String,

    /// Replication plugin type
    #[arg(long = "type", default_value = "local")]
    pub job_type: String,

    /// Schedule in systemd calendar format (default in Proxmox is '*/15')
    #[arg(long)]
    pub schedule: Option<String>,

    /// Rate limit in MB/s
    #[arg(long)]
    pub rate: Option<f64>,

    /// Create job in disabled state
    #[arg(long)]
    pub disable: bool,

    /// Job comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Extra Proxmox replication parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster replication update`.
#[derive(Args, Debug, Clone)]
pub struct ClusterReplicationUpdateArgs {
    /// Replication job ID (e.g. '100-0')
    pub id: String,

    /// Schedule in systemd calendar format
    #[arg(long)]
    pub schedule: Option<String>,

    /// Rate limit in MB/s
    #[arg(long)]
    pub rate: Option<f64>,

    /// Disable (`true`) or enable (`false`) job
    #[arg(long)]
    pub disable: Option<bool>,

    /// Job comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Comma-separated option names to remove
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra Proxmox replication parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl ct mount`.
#[derive(Args, Debug, Clone)]
pub struct CtMountArgs {
    #[command(subcommand)]
    pub command: CtMountCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum CtMountCommands {
    /// Add or update an LXC container mountpoint (`mp0`, volume or bind mount)
    Add(CtMountAddArgs),
    /// Remove an LXC container mountpoint (`mp0`, ...)
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Container hostname, VMID, or alias
        target: String,
        /// Mountpoint key or index (e.g. 'mp0' or '0')
        id: String,
        /// Confirm destructive mountpoint removal (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl ct mount add`.
#[derive(Args, Debug, Clone)]
pub struct CtMountAddArgs {
    /// Container hostname, VMID, or alias
    pub target: String,

    /// Mountpoint key or index (e.g. 'mp0' or '0')
    pub id: String,

    /// Storage volume (e.g. 'local-lvm:10') or host bind-mount path (e.g. '/mnt/data')
    #[arg(long)]
    pub volume: String,

    /// Container mount path (e.g. '/mnt/data')
    #[arg(long = "mp", visible_alias = "path")]
    pub mp: String,

    /// Mount read-only
    #[arg(long)]
    pub ro: bool,

    /// Include mountpoint in backups (`true` or `false`)
    #[arg(long)]
    pub backup: Option<bool>,

    /// Additional comma-separated mount options (e.g. 'acl=1,replicate=0')
    #[arg(long)]
    pub extra: Option<String>,
}

/// Arguments for `pvectl ct|vm net`.
#[derive(Args, Debug, Clone)]
pub struct GuestNetArgs {
    #[command(subcommand)]
    pub command: GuestNetCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum GuestNetCommands {
    /// Add or update a guest network interface (`net0`, `net1`, ...)
    Add(GuestNetAddArgs),
    /// Remove a guest network interface (`net0`, `net1`, ...)
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Guest hostname, VMID, or alias
        target: String,
        /// Interface key or index (e.g. 'net1' or '1')
        device: String,
        /// Confirm destructive network interface removal (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl ct|vm net add`.
#[derive(Args, Debug, Clone)]
pub struct GuestNetAddArgs {
    /// Guest hostname, VMID, or alias
    pub target: String,

    /// Interface key or index (e.g. 'net1' or '1')
    pub device: String,

    /// Host bridge name (e.g. 'vmbr0')
    #[arg(long)]
    pub bridge: String,

    /// NIC model for QEMU (default 'virtio') or LXC type
    #[arg(long)]
    pub model: Option<String>,

    /// LXC interface name (default `eth<idx>`)
    #[arg(long)]
    pub name: Option<String>,

    /// MAC address
    #[arg(long)]
    pub mac: Option<String>,

    /// LXC IPv4 CIDR or 'dhcp'
    #[arg(long)]
    pub ip: Option<String>,

    /// LXC IPv4 gateway
    #[arg(long)]
    pub gw: Option<String>,

    /// VLAN tag
    #[arg(long)]
    pub tag: Option<u16>,

    /// Enable Proxmox firewall on interface
    #[arg(long)]
    pub firewall: bool,

    /// Additional comma-separated interface options
    #[arg(long)]
    pub extra: Option<String>,
}

/// Arguments for `pvectl vm disk`.
#[derive(Args, Debug, Clone)]
pub struct VmDiskArgs {
    #[command(subcommand)]
    pub command: VmDiskCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum VmDiskCommands {
    /// Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)
    Add(VmDiskAddArgs),
    /// Remove (detach) a virtual disk from a QEMU VM
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// VM hostname, VMID, or alias
        target: String,
        /// Disk device key (e.g. 'scsi1', 'virtio0')
        device: String,
        /// Confirm destructive disk removal (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl vm disk add`.
#[derive(Args, Debug, Clone)]
pub struct VmDiskAddArgs {
    /// VM hostname, VMID, or alias
    pub target: String,

    /// Disk device key (e.g. 'scsi1', 'virtio0')
    pub device: String,

    /// Target storage pool ID (e.g. 'local-lvm')
    #[arg(long)]
    pub storage: String,

    /// Disk size in GiB
    #[arg(long)]
    pub size: u64,

    /// Disk image format (e.g. 'raw', 'qcow2')
    #[arg(long)]
    pub format: Option<String>,

    /// Additional comma-separated disk options (e.g. 'discard=on,ssd=1')
    #[arg(long)]
    pub extra: Option<String>,
}

/// Arguments for `pvectl vm cloudinit`.
#[derive(Args, Debug, Clone)]
pub struct VmCloudinitArgs {
    #[command(subcommand)]
    pub command: VmCloudinitCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum VmCloudinitCommands {
    /// Configure Cloud-Init parameters on a QEMU VM
    Set(Box<VmCloudinitSetArgs>),
    /// Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)
    Dump {
        /// VM hostname, VMID, or alias
        target: String,
        /// Cloud-Init config type to dump
        #[arg(long = "type", value_enum, default_value_t = CloudinitDumpType::User)]
        dump_type: CloudinitDumpType,
    },
    /// Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)
    #[command(alias = "regen")]
    Regenerate {
        /// VM hostname, VMID, or alias
        target: String,
    },
}

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudinitDumpType {
    User,
    Network,
    Meta,
}

impl CloudinitDumpType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Network => "network",
            Self::Meta => "meta",
        }
    }
}

/// Arguments for `pvectl vm cloudinit set`.
#[derive(Args, Debug, Clone)]
pub struct VmCloudinitSetArgs {
    /// VM hostname, VMID, or alias
    pub target: String,

    /// Cloud-Init default user
    #[arg(long)]
    pub ciuser: Option<String>,

    /// Cloud-Init user password
    #[arg(long)]
    pub cipassword: Option<String>,

    /// SSH public key(s) string or path to public key file (URL-encoded automatically)
    #[arg(long)]
    pub sshkeys: Option<String>,

    /// Shortcut for `ipconfig0` (e.g. 'ip=dhcp' or 'ip=192.0.2.50/24,gw=192.0.2.1')
    #[arg(long)]
    pub ipconfig0: Option<String>,

    /// Additional `ipconfig<N>` entry (`IDX=CFG`, e.g. `1=ip=dhcp`, repeatable)
    #[arg(long = "ipconfig", value_name = "IDX=CFG")]
    pub ipconfig: Vec<String>,

    /// DNS nameserver(s)
    #[arg(long)]
    pub nameserver: Option<String>,

    /// DNS search domain(s)
    #[arg(long)]
    pub searchdomain: Option<String>,

    /// Custom Cloud-Init snippets (`user=...,network=...`)
    #[arg(long)]
    pub cicustom: Option<String>,

    /// Extra Cloud-Init config pairs (`key=value`)
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl vm pci`.
#[derive(Args, Debug, Clone)]
pub struct VmPciArgs {
    #[command(subcommand)]
    pub command: VmPciCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum VmPciCommands {
    /// Attach a PCI passthrough device (`hostpci0`, ...)
    Add(VmPciAddArgs),
    /// Remove a PCI passthrough device (`hostpci0`, ...)
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// VM hostname, VMID, or alias
        target: String,
        /// PCI device key or index (e.g. 'hostpci0' or '0')
        device: String,
        /// Confirm destructive PCI device removal (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl vm pci add`.
#[derive(Args, Debug, Clone)]
pub struct VmPciAddArgs {
    /// VM hostname, VMID, or alias
    pub target: String,

    /// PCI device key or index (e.g. 'hostpci0' or '0')
    pub device: String,

    /// Host PCI BDF address (e.g. '0000:01:00.0')
    #[arg(long, conflicts_with = "mapping")]
    pub host: Option<String>,

    /// Cluster PCI resource mapping ID
    #[arg(long, conflicts_with = "host")]
    pub mapping: Option<String>,

    /// Expose device as PCIe
    #[arg(long)]
    pub pcie: bool,

    /// Set ROM BAR (`true` or `false`)
    #[arg(long)]
    pub rombar: Option<bool>,

    /// Set Primary GPU (`x-vga=1`)
    #[arg(long = "x-vga", visible_alias = "xvga")]
    pub xvga: bool,

    /// Mediated device type
    #[arg(long)]
    pub mdev: Option<String>,

    /// Additional comma-separated PCI options
    #[arg(long)]
    pub extra: Option<String>,
}

/// Arguments for `pvectl vm usb`.
#[derive(Args, Debug, Clone)]
pub struct VmUsbArgs {
    #[command(subcommand)]
    pub command: VmUsbCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum VmUsbCommands {
    /// Attach a USB passthrough device (`usb0`, ...)
    Add(VmUsbAddArgs),
    /// Remove a USB passthrough device (`usb0`, ...)
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// VM hostname, VMID, or alias
        target: String,
        /// USB device key or index (e.g. 'usb0' or '0')
        device: String,
        /// Confirm destructive USB device removal (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl vm usb add`.
#[derive(Args, Debug, Clone)]
pub struct VmUsbAddArgs {
    /// VM hostname, VMID, or alias
    pub target: String,

    /// USB device key or index (e.g. 'usb0' or '0')
    pub device: String,

    /// Host USB ID or port (e.g. '1d6b:0002' or '1-2')
    #[arg(long, conflicts_with_all = ["mapping", "spice"])]
    pub host: Option<String>,

    /// Cluster USB resource mapping ID
    #[arg(long, conflicts_with_all = ["host", "spice"])]
    pub mapping: Option<String>,

    /// Pass through via SPICE USB redirection
    #[arg(long, conflicts_with_all = ["host", "mapping"])]
    pub spice: bool,

    /// Enable USB 3.0 controller support (`usb3=1`)
    #[arg(long)]
    pub usb3: bool,

    /// Additional comma-separated USB options
    #[arg(long)]
    pub extra: Option<String>,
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
    #[arg(long, value_parser = parse_vmid)]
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
    #[arg(long, value_parser = parse_vmid)]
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
    /// Rollback a guest to a snapshot (requires --force/--yes)
    Rollback {
        /// Guest hostname or VMID
        target: String,
        /// Snapshot name
        name: String,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
        /// Confirm destructive snapshot rollback (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
    /// Delete a snapshot (requires --force/--yes)
    #[command(alias = "delete", alias = "rm")]
    Del {
        /// Guest hostname or VMID
        target: String,
        /// Snapshot name
        name: String,
        /// Wait for the Proxmox task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
        /// Confirm destructive snapshot deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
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

    /// Filter syslog entries by systemd service name (forwarded to Proxmox API)
    #[arg(long)]
    pub service: Option<String>,

    /// Maximum log entries per node
    #[arg(long, default_value_t = 50, value_parser = parse_positive_usize)]
    pub limit: usize,

    /// Start time filter: 'now', relative duration (e.g. '0s', '30m', '1h', '2d'), 'YYYY-MM-DD[ HH:MM:SS]', or 'all' (defaults to config '[defaults].logs_since' or '1h'; 'all' scans the full Proxmox journal and may time out on large journals—prefer a bounded window or increase -t/--timeout)
    #[arg(long)]
    pub since: Option<String>,

    /// End time filter: 'now', relative duration (e.g. '0s', '30m', '1h', '2d'), or 'YYYY-MM-DD[ HH:MM:SS]'
    #[arg(long)]
    pub until: Option<String>,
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
    #[arg(long, default_value_t = 50, value_parser = parse_positive_usize)]
    pub limit: usize,

    /// Starting task offset for pagination (0-based; forwarded as start)
    #[arg(long)]
    pub start: Option<u64>,

    /// Filter tasks by status
    #[arg(long, value_enum)]
    pub status: Option<TaskStatusFilter>,

    /// Show only failed tasks (alias for --status error)
    #[arg(long)]
    pub errors: bool,

    /// Start time as UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]
    #[arg(long)]
    pub since: Option<String>,

    /// End time as UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]
    #[arg(long)]
    pub until: Option<String>,

    /// Filter tasks by Proxmox task type (e.g. 'vzstart', 'vzdump'; forwarded as typefilter)
    #[arg(long = "type", value_name = "TYPE")]
    pub task_type: Option<String>,

    /// Filter tasks by guest VMID
    #[arg(long, value_parser = parse_vmid)]
    pub vmid: Option<u64>,

    /// Filter tasks by guest hostname, VMID, or alias (auto-scopes to its owning node)
    #[arg(long, value_name = "TARGET", conflicts_with = "vmid")]
    pub guest: Option<String>,

    /// Filter tasks by Proxmox user (e.g. 'root@pam'; forwarded as userfilter)
    #[arg(long)]
    pub user: Option<String>,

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
        #[arg(long, value_parser = parse_positive_usize)]
        limit: Option<usize>,
    },
    /// Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)
    #[command(alias = "cancel")]
    Stop {
        /// Proxmox task UPID (e.g. UPID:pve04:...)
        upid: String,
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

/// Arguments for `pvectl storage defs`.
#[derive(Args, Debug, Clone, Default)]
pub struct StorageDefsArgs {
    /// Aggregate storage definitions across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum StorageCommands {
    /// List cluster-wide storage definitions (`GET /storage`)
    #[command(alias = "definitions")]
    Defs(StorageDefsArgs),
    /// Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)
    Info {
        /// Full volume ID (`<storage>:<volume>`, e.g. `local:iso/debian.iso`)
        volid: String,
    },
    /// Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)
    Scan(Box<StorageScanArgs>),
    /// Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)
    Upload(StorageUploadArgs),
    /// Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)
    #[command(name = "prune-backups", alias = "prune")]
    PruneBackups(StoragePruneBackupsArgs),
    /// List volumes inside a storage pool
    #[command(alias = "ls")]
    Content(StorageContentArgs),
    /// Download a remote file URL directly to Proxmox storage
    Download(StorageDownloadArgs),
    /// Delete a volume from Proxmox storage (requires --force/--yes)
    #[command(alias = "delete", alias = "del")]
    Rm(StorageRmArgs),
    /// Add a cluster storage definition (`POST /storage`)
    #[command(alias = "create")]
    Add(StorageDefAddArgs),
    /// Update a cluster storage definition (`PUT /storage/{storage}`)
    Update(StorageDefUpdateArgs),
    /// Remove a cluster storage definition (`DELETE /storage/{storage}`)
    #[command(name = "rm-def", alias = "delete-def", alias = "del-def")]
    RmDef {
        /// Storage definition ID
        storage: String,
        /// Confirm destructive storage definition removal (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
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
    #[arg(long, conflicts_with_all = ["force", "wait"])]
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

    /// Confirm destructive template pruning (required unless --dry-run is set)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,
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
    #[arg(long, conflicts_with = "all", value_parser = parse_vmid)]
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
    /// Remove a node API token from the OS keyring (requires --force/--yes)
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Node name from config (or keyring account fallback)
        node: String,
        /// Confirm destructive keyring token removal (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
    /// Show API token resolution status per configured node (env vs keyring vs missing)
    Status,
}

/// Web UI console type for `pvectl ct|vm console`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ConsoleType {
    #[default]
    Novnc,
    Xtermjs,
    Spice,
}

impl ConsoleType {
    /// Query parameter key expected by the Proxmox VE web UI.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Novnc => "novnc",
            Self::Xtermjs => "xtermjs",
            Self::Spice => "spice",
        }
    }
}

/// Arguments for `pvectl ct console` / `pvectl vm console`.
#[derive(Args, Debug, Clone)]
pub struct GuestConsoleArgs {
    /// Guest hostname, VMID, or alias
    pub target: String,

    /// Proxmox web console viewer type
    #[arg(long = "console-type", value_enum, default_value_t = ConsoleType::Novnc)]
    pub console_type: ConsoleType,
}

/// Arguments for adding a cluster storage definition (`pvectl storage add`).
#[derive(Args, Debug, Clone)]
pub struct StorageDefAddArgs {
    /// Storage ID
    pub storage: String,

    /// Storage plugin type (e.g. `dir`, `nfs`, `cifs`, `zfspool`, `lvmthin`, `pbs`)
    #[arg(long = "type", value_name = "TYPE")]
    pub storage_type: String,

    /// Allowed content types (comma-separated, e.g. `images,rootdir,iso,vztmpl,backup`)
    #[arg(long)]
    pub content: Option<String>,

    /// Comma-separated list of cluster nodes allowed to use this storage
    #[arg(long)]
    pub nodes: Option<String>,

    /// Enable (`true`) or disable (`false`) the storage definition
    #[arg(long)]
    pub enable: Option<bool>,

    /// Extra Proxmox storage parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for updating a cluster storage definition (`pvectl storage update`).
#[derive(Args, Debug, Clone)]
pub struct StorageDefUpdateArgs {
    /// Storage ID
    pub storage: String,

    /// Allowed content types (comma-separated)
    #[arg(long)]
    pub content: Option<String>,

    /// Comma-separated list of cluster nodes
    #[arg(long)]
    pub nodes: Option<String>,

    /// Enable (`true`) or disable (`false`) the storage definition
    #[arg(long)]
    pub enable: Option<bool>,

    /// Comma-separated option keys to delete
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra Proxmox storage parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

// --- Tier 3: Ceph (#62) ---

/// Arguments for `pvectl ceph`.
#[derive(Args, Debug, Clone)]
pub struct CephArgs {
    #[command(subcommand)]
    pub command: CephCommands,
}

/// Subcommands for `pvectl ceph`.
#[derive(Subcommand, Debug, Clone)]
pub enum CephCommands {
    /// Show a compact, agent-friendly Ceph cluster health summary
    Health(CephNodeTargetArgs),
    /// Show detailed Ceph cluster status
    Status(CephNodeTargetArgs),
    /// List, create, or delete Ceph pools
    #[command(alias = "pool")]
    Pools(CephPoolsArgs),
    /// List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)
    #[command(alias = "osd")]
    Osds(CephNodeTargetArgs),
    /// List Ceph monitors
    #[command(alias = "mon", alias = "mons")]
    Monitors(CephNodeTargetArgs),
}

/// Optional target node argument for Ceph queries.
#[derive(Args, Debug, Clone, Default)]
pub struct CephNodeTargetArgs {
    /// Optional configured Proxmox node name (overrides -n/--node)
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,
}

/// Arguments for `pvectl ceph pools`.
#[derive(Args, Debug, Clone)]
pub struct CephPoolsArgs {
    #[command(subcommand)]
    pub command: Option<CephPoolsCommands>,
}

/// Subcommands for `pvectl ceph pools`.
#[derive(Subcommand, Debug, Clone)]
pub enum CephPoolsCommands {
    /// List Ceph pools
    Ls(CephNodeTargetArgs),
    /// Create a Ceph pool
    #[command(alias = "add")]
    Create(CephPoolCreateArgs),
    /// Delete a Ceph pool (requires --force/--yes)
    #[command(alias = "delete", alias = "del")]
    Rm(CephPoolRmArgs),
}

/// Arguments for `pvectl ceph pools create`.
#[derive(Args, Debug, Clone)]
pub struct CephPoolCreateArgs {
    /// Pool name
    pub name: String,

    /// Replica count (`size`)
    #[arg(long)]
    pub size: Option<u64>,

    /// Minimum replica count (`min_size`)
    #[arg(long = "min-size")]
    pub min_size: Option<u64>,

    /// Placement group count (`pg_num`)
    #[arg(long = "pg-num")]
    pub pg_num: Option<u64>,

    /// CRUSH rule name
    #[arg(long = "crush-rule")]
    pub crush_rule: Option<String>,

    /// Ceph pool application (`rbd`, `cephfs`, `rgw`)
    #[arg(long)]
    pub application: Option<String>,

    /// Automatically add Proxmox storage definitions for the pool
    #[arg(long = "add-storages")]
    pub add_storages: Option<bool>,

    /// Wait for the pool creation task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,

    /// Extra Ceph pool parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl ceph pools rm`.
#[derive(Args, Debug, Clone)]
pub struct CephPoolRmArgs {
    /// Pool name
    pub name: String,

    /// Also remove associated Proxmox storage definitions
    #[arg(long = "remove-storages")]
    pub remove_storages: bool,

    /// Confirm destructive pool deletion (required safety guard)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,

    /// Wait for the pool deletion task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,
}

// --- Tier 3: Firewall (#63) ---

/// Scope for firewall rules and aliases when `--guest` is not specified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FirewallScope {
    Cluster,
    Node,
}

/// Shared firewall target selector (cluster, node, or guest).
#[derive(Args, Debug, Clone, Default)]
pub struct FirewallTargetArgs {
    /// Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)
    #[arg(long, value_enum)]
    pub scope: Option<FirewallScope>,

    /// Guest hostname, VMID, or alias (targets guest firewall)
    #[arg(long, value_name = "TARGET")]
    pub guest: Option<String>,

    /// Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest
    #[arg(long = "guest-type", value_enum)]
    pub guest_type: Option<GuestTypeFilter>,
}

/// Shared firewall target + `--all` selector for read commands (`rules ls`, `aliases ls`, `options get`, `ipset ls`).
#[derive(Args, Debug, Clone, Default)]
pub struct FirewallReadTargetArgs {
    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// Aggregate cluster-scoped results across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,
}

/// Shared payload arguments for adding a firewall rule or security group rule.
#[derive(Args, Debug, Clone)]
pub struct FirewallRulePayloadArgs {
    /// Rule direction/type (`in`, `out`, `forward`, or `group`)
    #[arg(long, alias = "rule-type", value_name = "DIR")]
    pub direction: String,

    /// Rule action (`ACCEPT`, `DROP`, `REJECT`, or security group name)
    #[arg(long)]
    pub action: String,

    /// Enable (`true`) or disable (`false`) the rule
    #[arg(long)]
    pub enable: Option<bool>,

    /// Protocol (`tcp`, `udp`, `icmp`, etc.)
    #[arg(long)]
    pub proto: Option<String>,

    /// Source IP/CIDR or alias
    #[arg(long)]
    pub source: Option<String>,

    /// Destination IP/CIDR or alias
    #[arg(long)]
    pub dest: Option<String>,

    /// Source port or range
    #[arg(long)]
    pub sport: Option<String>,

    /// Destination port or range
    #[arg(long)]
    pub dport: Option<String>,

    /// Network interface name (e.g. `net0`, `vmbr0`)
    #[arg(long)]
    pub iface: Option<String>,

    /// Predefined Proxmox firewall macro (e.g. `SSH`, `HTTP`)
    #[arg(long = "macro", value_name = "MACRO")]
    pub macro_name: Option<String>,

    /// Log level (`emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`, `nolog`)
    #[arg(long)]
    pub log: Option<String>,

    /// Rule comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Insert rule at explicit position index
    #[arg(long)]
    pub pos: Option<u64>,

    /// Extra Proxmox firewall rule parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl firewall`.
#[derive(Args, Debug, Clone)]
pub struct FirewallArgs {
    #[command(subcommand)]
    pub command: FirewallCommands,
}

/// Subcommands for `pvectl firewall`.
#[derive(Subcommand, Debug, Clone)]
pub enum FirewallCommands {
    /// List, add, or delete firewall rules
    #[command(alias = "rule")]
    Rules(FirewallRulesArgs),
    /// List, create, update, or delete firewall aliases
    #[command(alias = "alias")]
    Aliases(FirewallAliasesArgs),
    /// Manage cluster firewall security groups and their rules
    #[command(alias = "group", alias = "sg")]
    Groups(FirewallGroupsArgs),
    /// Read or update firewall options at cluster, node, or guest scope
    #[command(alias = "option")]
    Options(FirewallOptionsArgs),
    /// Manage firewall IP sets and CIDR entries across cluster, node, or guest scope
    #[command(alias = "ipsets")]
    Ipset(FirewallIpsetArgs),
    /// Read node firewall log entries (`GET /nodes/{node}/firewall/log`)
    #[command(alias = "logs")]
    Log(FirewallLogArgs),
}

/// Arguments for `pvectl firewall log`.
#[derive(Args, Debug, Clone)]
pub struct FirewallLogArgs {
    /// Optional configured Proxmox node name (defaults to -n/--node or all nodes; conflicts with a different -n/--node)
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Fan out across all configured nodes concurrently
    #[arg(long)]
    pub all: bool,

    /// Maximum log entries to return
    #[arg(long, default_value_t = 50, value_parser = parse_positive_usize)]
    pub limit: usize,

    /// Starting line offset for pagination
    #[arg(long)]
    pub start: Option<u64>,

    /// Start time as UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]
    #[arg(long)]
    pub since: Option<String>,

    /// End time as UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]
    #[arg(long)]
    pub until: Option<String>,
}

/// Arguments for `pvectl firewall rules`.
#[derive(Args, Debug, Clone, Default)]
pub struct FirewallRulesArgs {
    /// Aggregate cluster-scoped rules across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<FirewallRulesCommands>,
}

/// Subcommands for `pvectl firewall rules`.
#[derive(Subcommand, Debug, Clone)]
pub enum FirewallRulesCommands {
    /// List firewall rules
    Ls(FirewallReadTargetArgs),
    /// Add a firewall rule
    Add(Box<FirewallRuleAddArgs>),
    /// Delete a firewall rule by position
    #[command(alias = "delete", alias = "del")]
    Rm(FirewallRuleRmArgs),
}

/// Arguments for `pvectl firewall rules add`.
#[derive(Args, Debug, Clone)]
pub struct FirewallRuleAddArgs {
    #[command(flatten)]
    pub target: FirewallTargetArgs,

    #[command(flatten)]
    pub rule: FirewallRulePayloadArgs,
}

/// Arguments for `pvectl firewall rules rm`.
#[derive(Args, Debug, Clone)]
pub struct FirewallRuleRmArgs {
    /// Rule position index (`pos`)
    pub pos: u64,

    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// Confirm destructive firewall rule deletion (required safety guard)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,
}

/// Arguments for `pvectl firewall aliases`.
#[derive(Args, Debug, Clone, Default)]
pub struct FirewallAliasesArgs {
    /// Aggregate cluster-scoped aliases across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<FirewallAliasesCommands>,
}

/// Subcommands for `pvectl firewall aliases`.
#[derive(Subcommand, Debug, Clone)]
pub enum FirewallAliasesCommands {
    /// List firewall aliases
    Ls(FirewallReadTargetArgs),
    /// Create a firewall alias
    #[command(alias = "add")]
    Create(FirewallAliasCreateArgs),
    /// Update a firewall alias
    #[command(alias = "set")]
    Update(FirewallAliasUpdateArgs),
    /// Delete a firewall alias
    #[command(alias = "delete", alias = "del")]
    Rm(FirewallAliasRmArgs),
}

/// Arguments for `pvectl firewall aliases create`.
#[derive(Args, Debug, Clone)]
pub struct FirewallAliasCreateArgs {
    /// Alias name
    pub name: String,

    /// IP address or CIDR block
    pub cidr: String,

    /// Optional alias comment
    #[arg(long)]
    pub comment: Option<String>,

    #[command(flatten)]
    pub target: FirewallTargetArgs,
}

/// Arguments for `pvectl firewall aliases update`.
#[derive(Args, Debug, Clone)]
pub struct FirewallAliasUpdateArgs {
    /// Existing alias name
    pub name: String,

    /// New IP address or CIDR block
    pub cidr: String,

    /// Optional alias comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Rename the alias
    #[arg(long)]
    pub rename: Option<String>,

    #[command(flatten)]
    pub target: FirewallTargetArgs,
}

/// Arguments for `pvectl firewall aliases rm`.
#[derive(Args, Debug, Clone)]
pub struct FirewallAliasRmArgs {
    /// Alias name
    pub name: String,

    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// Confirm destructive firewall alias deletion (required safety guard)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,
}

/// Arguments for `pvectl firewall groups`.
#[derive(Args, Debug, Clone, Default)]
pub struct FirewallGroupsArgs {
    /// Aggregate security groups across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<FirewallGroupsCommands>,
}

/// Subcommands for `pvectl firewall groups`.
#[derive(Subcommand, Debug, Clone)]
pub enum FirewallGroupsCommands {
    /// List cluster firewall security groups
    Ls(AllClustersArgs),
    /// Create a cluster firewall security group
    #[command(alias = "add")]
    Create {
        /// Security group name
        name: String,
        /// Optional comment
        #[arg(long)]
        comment: Option<String>,
    },
    /// Delete a cluster firewall security group
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Security group name
        name: String,
        /// Confirm destructive security group deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
    /// List, add, or delete rules inside a security group
    #[command(alias = "rule")]
    Rules(Box<FirewallGroupRulesArgs>),
}

/// Arguments for `pvectl firewall groups rules`.
#[derive(Args, Debug, Clone)]
pub struct FirewallGroupRulesArgs {
    /// Security group name
    pub group: String,

    /// Aggregate security group rules across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<FirewallGroupRulesCommands>,
}

/// Subcommands for `pvectl firewall groups rules <GROUP>`.
#[derive(Subcommand, Debug, Clone)]
pub enum FirewallGroupRulesCommands {
    /// List rules in the security group
    Ls(AllClustersArgs),
    /// Add a rule to the security group
    Add(Box<FirewallRulePayloadArgs>),
    /// Delete a rule from the security group by position
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Rule position index (`pos`)
        pos: u64,
        /// Confirm destructive security group rule deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

// --- Tier 3: SDN (#64) ---

/// Arguments for `pvectl sdn`.
#[derive(Args, Debug, Clone)]
pub struct SdnArgs {
    #[command(subcommand)]
    pub command: SdnCommands,
}

/// Subcommands for `pvectl sdn`.
#[derive(Subcommand, Debug, Clone)]
pub enum SdnCommands {
    /// List, create, or delete SDN zones
    #[command(alias = "zone")]
    Zones(SdnZonesArgs),
    /// List, create, or delete SDN virtual networks (vnets)
    #[command(alias = "vnet")]
    Vnets(SdnVnetsArgs),
    /// Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)
    Apply {
        /// Wait for the SDN reload task to complete (bounded by --timeout)
        #[arg(long)]
        wait: bool,
    },
}

/// Arguments for `pvectl sdn zones`.
#[derive(Args, Debug, Clone)]
pub struct SdnZonesArgs {
    /// Aggregate SDN zones across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<SdnZonesCommands>,
}

/// Subcommands for `pvectl sdn zones`.
#[derive(Subcommand, Debug, Clone)]
pub enum SdnZonesCommands {
    /// List SDN zones
    Ls(AllClustersArgs),
    /// Create an SDN zone
    #[command(alias = "add")]
    Create(SdnZoneCreateArgs),
    /// Delete an SDN zone
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Zone ID
        zone: String,
        /// Confirm destructive SDN zone deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl sdn zones create`.
#[derive(Args, Debug, Clone)]
pub struct SdnZoneCreateArgs {
    /// Zone ID
    pub zone: String,

    /// Zone plugin type (`simple`, `vlan`, `qinq`, `vxlan`, `evpn`)
    #[arg(long = "type", value_name = "TYPE")]
    pub zone_type: String,

    /// Underlying bridge name (for `vlan` / `qinq` zones)
    #[arg(long)]
    pub bridge: Option<String>,

    /// Zone MTU
    #[arg(long)]
    pub mtu: Option<u64>,

    /// Comma-separated cluster node names
    #[arg(long)]
    pub nodes: Option<String>,

    /// Service VLAN tag
    #[arg(long)]
    pub tag: Option<u64>,

    /// IPAM plugin ID
    #[arg(long)]
    pub ipam: Option<String>,

    /// DNS plugin ID
    #[arg(long)]
    pub dns: Option<String>,

    /// DNS domain name
    #[arg(long)]
    pub dnszone: Option<String>,

    /// Extra SDN zone parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl sdn vnets`.
#[derive(Args, Debug, Clone)]
pub struct SdnVnetsArgs {
    /// Aggregate SDN vnets across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<SdnVnetsCommands>,
}

/// Subcommands for `pvectl sdn vnets`.
#[derive(Subcommand, Debug, Clone)]
pub enum SdnVnetsCommands {
    /// List SDN vnets
    Ls(AllClustersArgs),
    /// Create an SDN vnet
    #[command(alias = "add")]
    Create(SdnVnetCreateArgs),
    /// Delete an SDN vnet
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Vnet ID
        vnet: String,
        /// Confirm destructive SDN vnet deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl sdn vnets create`.
#[derive(Args, Debug, Clone)]
pub struct SdnVnetCreateArgs {
    /// Vnet ID
    pub vnet: String,

    /// Owning SDN zone ID
    #[arg(long)]
    pub zone: String,

    /// Optional vnet alias/description
    #[arg(long)]
    pub alias: Option<String>,

    /// VLAN/VXLAN tag
    #[arg(long)]
    pub tag: Option<u64>,

    /// Enable (`true`) or disable (`false`) VLAN awareness
    #[arg(long)]
    pub vlanaware: Option<bool>,

    /// Extra SDN vnet parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

// --- Tier 3: RBAC Access (#65) ---

/// Arguments for `pvectl access`.
#[derive(Args, Debug, Clone)]
pub struct AccessArgs {
    #[command(subcommand)]
    pub command: AccessCommands,
}

/// Subcommands for `pvectl access`.
#[derive(Subcommand, Debug, Clone)]
pub enum AccessCommands {
    /// List, create, or delete RBAC users
    #[command(alias = "user")]
    Users(AccessUsersArgs),
    /// List, create, update, or delete RBAC roles
    #[command(alias = "role")]
    Roles(AccessRolesArgs),
    /// List or update RBAC ACLs
    #[command(alias = "acl")]
    Acls(AccessAclsArgs),
    /// List, create, or delete user API tokens
    #[command(alias = "tokens")]
    Token(AccessTokenArgs),
    /// List, create, update, or delete RBAC groups
    #[command(alias = "group")]
    Groups(AccessGroupsArgs),
    /// List or sync authentication realms/domains
    #[command(alias = "domain", alias = "realms")]
    Domains(AccessDomainsArgs),
}

/// Arguments for `pvectl access users`.
#[derive(Args, Debug, Clone)]
pub struct AccessUsersArgs {
    /// Aggregate users across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<AccessUsersCommands>,
}

/// Subcommands for `pvectl access users`.
#[derive(Subcommand, Debug, Clone)]
pub enum AccessUsersCommands {
    /// List RBAC users
    Ls(AllClustersArgs),
    /// Create an RBAC user
    #[command(alias = "add")]
    Create(Box<AccessUserCreateArgs>),
    /// Delete an RBAC user
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Full user ID including realm (e.g. `alice@pve`)
        userid: String,
        /// Confirm destructive user deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl access users create`.
#[derive(Args, Debug, Clone)]
pub struct AccessUserCreateArgs {
    /// Full user ID including realm (e.g. `alice@pve`)
    pub userid: String,

    /// Direct user password (prefer --password-env or --password-cmd)
    #[arg(long)]
    pub password: Option<String>,

    /// Name of environment variable containing the user password
    #[arg(long = "password-env", value_name = "VAR")]
    pub password_env: Option<String>,

    /// Command whose first stdout line provides the user password
    #[arg(long = "password-cmd", value_name = "CMD")]
    pub password_cmd: Option<String>,

    /// Email address
    #[arg(long)]
    pub email: Option<String>,

    /// First name
    #[arg(long)]
    pub firstname: Option<String>,

    /// Last name
    #[arg(long)]
    pub lastname: Option<String>,

    /// Account expiration Unix timestamp (0 for never)
    #[arg(long)]
    pub expire: Option<i64>,

    /// Enable (`true`) or disable (`false`) the user account
    #[arg(long)]
    pub enable: Option<bool>,

    /// User comment
    #[arg(long)]
    pub comment: Option<String>,

    /// Comma-separated group IDs
    #[arg(long)]
    pub groups: Option<String>,

    /// Extra Proxmox user parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl access roles`.
#[derive(Args, Debug, Clone)]
pub struct AccessRolesArgs {
    /// Aggregate roles across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<AccessRolesCommands>,
}

/// Subcommands for `pvectl access roles`.
#[derive(Subcommand, Debug, Clone)]
pub enum AccessRolesCommands {
    /// List RBAC roles
    Ls(AllClustersArgs),
    /// Create an RBAC role
    #[command(alias = "add")]
    Create(AccessRoleCreateArgs),
    /// Update an RBAC role's privileges
    #[command(alias = "set")]
    Update(AccessRoleUpdateArgs),
    /// Delete an RBAC role
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Role ID
        roleid: String,
        /// Confirm destructive role deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl access roles create`.
#[derive(Args, Debug, Clone)]
pub struct AccessRoleCreateArgs {
    /// Role ID
    pub roleid: String,

    /// Comma-separated privilege list (e.g. `VM.Audit,Datastore.Audit`)
    #[arg(long)]
    pub privs: String,
}

/// Arguments for `pvectl access roles update`.
#[derive(Args, Debug, Clone)]
pub struct AccessRoleUpdateArgs {
    /// Role ID
    pub roleid: String,

    /// Comma-separated privilege list
    #[arg(long)]
    pub privs: String,

    /// Append privileges to existing role rather than replacing
    #[arg(long)]
    pub append: bool,
}

/// Arguments for `pvectl access acls`.
#[derive(Args, Debug, Clone)]
pub struct AccessAclsArgs {
    /// Aggregate ACL entries across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<AccessAclsCommands>,
}

/// Subcommands for `pvectl access acls`.
#[derive(Subcommand, Debug, Clone)]
pub enum AccessAclsCommands {
    /// List RBAC ACL entries
    Ls(AllClustersArgs),
    /// Create, update, or remove an RBAC ACL entry
    #[command(alias = "update")]
    Set(AccessAclSetArgs),
}

/// Arguments for `pvectl access acls set`.
#[derive(Args, Debug, Clone)]
pub struct AccessAclSetArgs {
    /// ACL path (e.g. `/`, `/vms/101`, `/storage/local`)
    pub path: String,

    /// Comma-separated role IDs
    #[arg(long)]
    pub roles: String,

    /// Comma-separated user IDs
    #[arg(long)]
    pub users: Option<String>,

    /// Comma-separated group IDs
    #[arg(long)]
    pub groups: Option<String>,

    /// Comma-separated API token IDs
    #[arg(long)]
    pub tokens: Option<String>,

    /// Propagate ACL to child objects (`true` or `false`)
    #[arg(long)]
    pub propagate: Option<bool>,

    /// Remove the specified ACL entry instead of adding it
    #[arg(long)]
    pub delete: bool,

    /// Extra ACL parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

// --- Tier 3: Cluster Metrics & Lifecycle (#66) ---

/// Arguments for `pvectl cluster metrics`.
#[derive(Args, Debug, Clone)]
pub struct ClusterMetricsArgs {
    /// Aggregate metric servers across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterMetricsCommands>,
}

/// Subcommands for `pvectl cluster metrics`.
#[derive(Subcommand, Debug, Clone)]
pub enum ClusterMetricsCommands {
    /// List external metric servers
    Ls(AllClustersArgs),
    /// Show detailed configuration of a metric server
    #[command(alias = "get")]
    Show {
        /// Metric server ID
        id: String,
        /// Query this metric server across all independent clusters and standalone nodes
        #[arg(long)]
        all: bool,
    },
    /// Create an external metric server
    #[command(alias = "add")]
    Create(ClusterMetricCreateArgs),
    /// Update an external metric server
    Update(ClusterMetricUpdateArgs),
    /// Delete an external metric server
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Metric server ID
        id: String,
        /// Confirm destructive metric server deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl cluster metrics create`.
#[derive(Args, Debug, Clone)]
pub struct ClusterMetricCreateArgs {
    /// Metric server ID
    pub id: String,

    /// Metric server type (`influxdb` or `graphite`)
    #[arg(long = "type", value_name = "TYPE")]
    pub server_type: String,

    /// Metric server hostname or IP
    #[arg(long)]
    pub server: String,

    /// Metric server port
    #[arg(long)]
    pub port: u16,

    /// Transport protocol (`udp`, `tcp`)
    #[arg(long)]
    pub proto: Option<String>,

    /// Disable (`true`) or enable (`false`) this metric server
    #[arg(long)]
    pub disable: Option<bool>,

    /// Metric server HTTP/network timeout in seconds
    #[arg(long = "server-timeout", value_name = "SECS")]
    pub server_timeout: Option<u64>,

    /// UDP MTU size
    #[arg(long)]
    pub mtu: Option<u64>,

    /// InfluxDB bucket
    #[arg(long)]
    pub bucket: Option<String>,

    /// InfluxDB organization
    #[arg(long)]
    pub organization: Option<String>,

    /// Direct InfluxDB API token (prefer --token-env or --token-cmd)
    #[arg(long)]
    pub token: Option<String>,

    /// Name of environment variable containing the InfluxDB token
    #[arg(long = "token-env", value_name = "VAR")]
    pub token_env: Option<String>,

    /// Command whose first stdout line provides the InfluxDB token
    #[arg(long = "token-cmd", value_name = "CMD")]
    pub token_cmd: Option<String>,

    /// InfluxDB protocol (`udp`, `http`, `https`)
    #[arg(long)]
    pub influxdbproto: Option<String>,

    /// Graphite root path prefix
    #[arg(long)]
    pub path: Option<String>,

    /// Extra metric server parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster metrics update`.
#[derive(Args, Debug, Clone)]
pub struct ClusterMetricUpdateArgs {
    /// Metric server ID
    pub id: String,

    /// Metric server hostname or IP
    #[arg(long)]
    pub server: Option<String>,

    /// Metric server port
    #[arg(long)]
    pub port: Option<u16>,

    /// Transport protocol (`udp`, `tcp`)
    #[arg(long)]
    pub proto: Option<String>,

    /// Disable (`true`) or enable (`false`) this metric server
    #[arg(long)]
    pub disable: Option<bool>,

    /// Metric server HTTP/network timeout in seconds
    #[arg(long = "server-timeout", value_name = "SECS")]
    pub server_timeout: Option<u64>,

    /// UDP MTU size
    #[arg(long)]
    pub mtu: Option<u64>,

    /// InfluxDB bucket
    #[arg(long)]
    pub bucket: Option<String>,

    /// InfluxDB organization
    #[arg(long)]
    pub organization: Option<String>,

    /// Direct InfluxDB API token (prefer --token-env or --token-cmd)
    #[arg(long)]
    pub token: Option<String>,

    /// Name of environment variable containing the InfluxDB token
    #[arg(long = "token-env", value_name = "VAR")]
    pub token_env: Option<String>,

    /// Command whose first stdout line provides the InfluxDB token
    #[arg(long = "token-cmd", value_name = "CMD")]
    pub token_cmd: Option<String>,

    /// InfluxDB protocol (`udp`, `http`, `https`)
    #[arg(long)]
    pub influxdbproto: Option<String>,

    /// Graphite root path prefix
    #[arg(long)]
    pub path: Option<String>,

    /// Comma-separated option keys to delete
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra metric server parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster create`.
#[derive(Args, Debug, Clone)]
pub struct ClusterCreateArgs {
    /// New cluster name
    pub clustername: String,

    /// Primary corosync ring0 address/IP (`link0`)
    #[arg(long)]
    pub link0: Option<String>,

    /// Secondary corosync ring1 address/IP (`link1`)
    #[arg(long)]
    pub link1: Option<String>,

    /// Wait for the cluster creation task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,

    /// Extra cluster creation parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

/// Arguments for `pvectl cluster join`.
#[derive(Args, Debug, Clone)]
pub struct ClusterJoinArgs {
    /// Hostname or IP of an existing cluster peer
    pub hostname: String,

    /// Expected TLS certificate SHA-256 fingerprint of the peer
    #[arg(long)]
    pub fingerprint: String,

    /// Direct root password for peer authentication (prefer --password-env or --password-cmd)
    #[arg(long)]
    pub password: Option<String>,

    /// Name of environment variable containing the peer password
    #[arg(long = "password-env", value_name = "VAR")]
    pub password_env: Option<String>,

    /// Command whose first stdout line provides the peer password
    #[arg(long = "password-cmd", value_name = "CMD")]
    pub password_cmd: Option<String>,

    /// Local corosync link0 address/IP (`link0`)
    #[arg(long)]
    pub link0: Option<String>,

    /// Force cluster join even if configuration warnings exist
    #[arg(long)]
    pub force: bool,

    /// Wait for the cluster join task to complete (bounded by --timeout)
    #[arg(long)]
    pub wait: bool,

    /// Extra cluster join parameters as `key=value`
    #[arg(long = "extra", value_name = "KEY=VAL")]
    pub extra: Vec<String>,
}

// --- Tier 4 Argument Structs (#67-#72) ---

/// Supported storage scan types for `pvectl storage scan`.
#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageScanType {
    Nfs,
    Cifs,
    Iscsi,
    Lvm,
    Lvmthin,
    Pbs,
    Zfs,
}

impl StorageScanType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Nfs => "nfs",
            Self::Cifs => "cifs",
            Self::Iscsi => "iscsi",
            Self::Lvm => "lvm",
            Self::Lvmthin => "lvmthin",
            Self::Pbs => "pbs",
            Self::Zfs => "zfs",
        }
    }
}

/// Arguments for `pvectl storage scan`.
#[derive(Args, Debug, Clone)]
pub struct StorageScanArgs {
    /// Storage backend type to scan
    #[arg(value_enum)]
    pub scan_type: StorageScanType,

    /// Remote server address (required for nfs, cifs, iscsi, pbs)
    #[arg(long)]
    pub server: Option<String>,

    /// Optional authentication username (cifs, pbs)
    #[arg(long)]
    pub username: Option<String>,

    /// Optional authentication password (cifs, pbs)
    #[arg(long)]
    pub password: Option<String>,

    /// Name of environment variable containing scan password
    #[arg(long = "password-env", value_name = "VAR")]
    pub password_env: Option<String>,

    /// Command whose first stdout line provides scan password
    #[arg(long = "password-cmd", value_name = "CMD")]
    pub password_cmd: Option<String>,

    /// Optional SMB domain (cifs)
    #[arg(long)]
    pub domain: Option<String>,

    /// Optional PBS TLS certificate fingerprint
    #[arg(long)]
    pub fingerprint: Option<String>,

    /// Optional remote port (pbs)
    #[arg(long)]
    pub port: Option<u16>,

    /// Volume group name (required for lvmthin)
    #[arg(long)]
    pub vg: Option<String>,
}

/// Content types accepted by `pvectl storage upload`.
#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageUploadContent {
    Iso,
    Vztmpl,
}

impl StorageUploadContent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Iso => "iso",
            Self::Vztmpl => "vztmpl",
        }
    }
}

/// Arguments for `pvectl storage upload`.
#[derive(Args, Debug, Clone)]
pub struct StorageUploadArgs {
    /// Target storage pool name (e.g. `local`)
    pub storage: String,

    /// Local ISO or template archive file path
    pub file: PathBuf,

    /// Content type (`iso` or `vztmpl`)
    #[arg(long, value_enum, default_value_t = StorageUploadContent::Iso)]
    pub content: StorageUploadContent,

    /// Override remote filename on storage
    #[arg(long)]
    pub filename: Option<String>,

    /// Wait for upload task completion if Proxmox returns a UPID
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for `pvectl storage prune-backups`.
#[derive(Args, Debug, Clone)]
pub struct StoragePruneBackupsArgs {
    /// Target storage pool name (e.g. `local`)
    pub storage: String,

    /// Preview backups to keep/prune without deleting (`GET .../prunebackups`)
    #[arg(long)]
    pub dry_run: bool,

    /// Explicit Proxmox `prune-backups` retention spec (e.g. `keep-last=3,keep-daily=7`)
    #[arg(long = "prune-backups", value_name = "SPEC")]
    pub prune_backups: Option<String>,

    /// Keep all backups
    #[arg(long = "keep-all")]
    pub keep_all: bool,

    /// Keep the last N backups
    #[arg(long = "keep-last")]
    pub keep_last: Option<u64>,

    /// Keep hourly backups for N hours
    #[arg(long = "keep-hourly")]
    pub keep_hourly: Option<u64>,

    /// Keep daily backups for N days
    #[arg(long = "keep-daily")]
    pub keep_daily: Option<u64>,

    /// Keep weekly backups for N weeks
    #[arg(long = "keep-weekly")]
    pub keep_weekly: Option<u64>,

    /// Keep monthly backups for N months
    #[arg(long = "keep-monthly")]
    pub keep_monthly: Option<u64>,

    /// Keep yearly backups for N years
    #[arg(long = "keep-yearly")]
    pub keep_yearly: Option<u64>,

    /// Restrict pruning to a specific VMID
    #[arg(long, value_parser = parse_vmid)]
    pub vmid: Option<u64>,

    /// Restrict pruning to guest type (`qemu` or `lxc`)
    #[arg(long = "type")]
    pub backup_type: Option<String>,

    /// Wait for the prune task to complete if Proxmox returns a UPID
    #[arg(long)]
    pub wait: bool,

    /// Confirm destructive backup pruning (required unless --dry-run is set)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,
}

/// Arguments for `pvectl node disks`.
#[derive(Args, Debug, Clone)]
pub struct NodeDisksArgs {
    #[command(subcommand)]
    pub command: Option<NodeDisksCommands>,
}

/// Subcommands for `pvectl node disks`.
#[derive(Subcommand, Debug, Clone)]
pub enum NodeDisksCommands {
    /// List physical disks on Proxmox node(s)
    Ls(NodeDisksLsArgs),
    /// Inspect SMART health and attributes for a physical disk
    Smart(NodeDisksSmartArgs),
    /// List, inspect, or create ZFS pools
    Zfs(NodeDisksZfsArgs),
    /// List LVM volume groups
    Lvm {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// List LVM-thin pools
    Lvmthin {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// List directory storage mounts
    Dir {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)
    Wipe(NodeDisksWipeArgs),
}

/// Arguments for `pvectl node disks ls`.
#[derive(Args, Debug, Clone, Default)]
pub struct NodeDisksLsArgs {
    /// Optional configured Proxmox node name (defaults to -n/--node or all nodes)
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Include disk partitions in output
    #[arg(long)]
    pub include_partitions: bool,

    /// Skip querying SMART health during disk listing
    #[arg(long)]
    pub skip_smart: bool,

    /// Filter by disk usage type (`unused` or `journal_disks`)
    #[arg(long = "type")]
    pub disk_type: Option<String>,
}

/// Arguments for `pvectl node disks smart`.
#[derive(Args, Debug, Clone)]
pub struct NodeDisksSmartArgs {
    /// Device path (e.g. `/dev/sda` or `/dev/nvme0n1`)
    pub disk: String,

    /// Optional configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Only return SMART health status without full attribute table
    #[arg(long)]
    pub health_only: bool,
}

/// Arguments for `pvectl node disks zfs`.
#[derive(Args, Debug, Clone)]
pub struct NodeDisksZfsArgs {
    #[command(subcommand)]
    pub command: Option<NodeDisksZfsCommands>,
}

/// Subcommands for `pvectl node disks zfs`.
#[derive(Subcommand, Debug, Clone)]
pub enum NodeDisksZfsCommands {
    /// List ZFS pools
    Ls {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Inspect details of a single ZFS pool
    Show {
        /// ZFS pool name
        name: String,
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)
    Create(NodeDisksZfsCreateArgs),
}

/// Arguments for `pvectl node disks zfs create`.
#[derive(Args, Debug, Clone)]
pub struct NodeDisksZfsCreateArgs {
    /// ZFS pool name
    pub name: String,

    /// Comma-separated device paths (e.g. `/dev/sdb,/dev/sdc`)
    #[arg(long, value_delimiter = ',')]
    pub devices: Vec<String>,

    /// RAID level (`single`, `mirror`, `raid10`, `raidz`, `raidz2`, `raidz3`)
    #[arg(long, default_value = "single")]
    pub raidlevel: String,

    /// Pool ashift exponent (e.g. 12)
    #[arg(long)]
    pub ashift: Option<u8>,

    /// Compression algorithm (`on`, `off`, `lz4`, `zstd`, `gzip`, `lzjb`)
    #[arg(long)]
    pub compression: Option<String>,

    /// Register the ZFS pool as Proxmox storage
    #[arg(long = "add-storage")]
    pub add_storage: bool,

    /// Optional configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Wait for the ZFS create task to complete
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for `pvectl node disks wipe`.
#[derive(Args, Debug, Clone)]
pub struct NodeDisksWipeArgs {
    /// Device path to wipe (e.g. `/dev/sdb`)
    pub disk: String,

    /// Optional configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Confirm destructive disk wipe (required safety guard)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,

    /// Wait for the wipe task to complete
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for `pvectl node power`.
#[derive(Args, Debug, Clone)]
pub struct NodePowerArgs {
    #[command(subcommand)]
    pub command: NodePowerCommands,
}

/// Subcommands for `pvectl node power`.
#[derive(Subcommand, Debug, Clone)]
pub enum NodePowerCommands {
    /// Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)
    Reboot {
        /// Configured Proxmox node name
        node: String,
        /// Confirm node reboot (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
    /// Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)
    Shutdown {
        /// Configured Proxmox node name
        node: String,
        /// Confirm node shutdown (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl node dns`.
#[derive(Args, Debug, Clone)]
pub struct NodeDnsArgs {
    #[command(subcommand)]
    pub command: Option<NodeDnsCommands>,
}

/// Subcommands for `pvectl node dns`.
#[derive(Subcommand, Debug, Clone)]
pub enum NodeDnsCommands {
    /// Inspect node DNS configuration
    Get {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Update node DNS configuration
    Set(NodeDnsSetArgs),
}

/// Arguments for `pvectl node dns set`.
#[derive(Args, Debug, Clone)]
pub struct NodeDnsSetArgs {
    /// Optional configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Search domain
    #[arg(long)]
    pub search: Option<String>,

    /// Primary DNS server
    #[arg(long)]
    pub dns1: Option<String>,

    /// Secondary DNS server
    #[arg(long)]
    pub dns2: Option<String>,

    /// Tertiary DNS server
    #[arg(long)]
    pub dns3: Option<String>,
}

/// Arguments for `pvectl node hosts`.
#[derive(Args, Debug, Clone)]
pub struct NodeHostsArgs {
    #[command(subcommand)]
    pub command: Option<NodeHostsCommands>,
}

/// Subcommands for `pvectl node hosts`.
#[derive(Subcommand, Debug, Clone)]
pub enum NodeHostsCommands {
    /// Read node `/etc/hosts`
    Get {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Write node `/etc/hosts`
    Set(NodeHostsSetArgs),
}

/// Arguments for `pvectl node hosts set`.
#[derive(Args, Debug, Clone)]
pub struct NodeHostsSetArgs {
    /// Optional configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Literal `/etc/hosts` contents
    #[arg(long)]
    pub data: Option<String>,

    /// Path to file containing `/etc/hosts` contents
    #[arg(long)]
    pub file: Option<PathBuf>,

    /// Optional optimistic concurrency digest from `node hosts get`
    #[arg(long)]
    pub digest: Option<String>,
}

/// Arguments for `pvectl node time`.
#[derive(Args, Debug, Clone)]
pub struct NodeTimeArgs {
    #[command(subcommand)]
    pub command: Option<NodeTimeCommands>,
}

/// Subcommands for `pvectl node time`.
#[derive(Subcommand, Debug, Clone)]
pub enum NodeTimeCommands {
    /// Read node timezone and system time
    Get {
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
    /// Set node timezone
    Set {
        /// IANA timezone (e.g. `America/Los_Angeles` or `UTC`)
        timezone: String,
        /// Optional configured Proxmox node name
        #[arg(id = "target_node", value_name = "NODE")]
        node: Option<String>,
    },
}

/// Arguments for `pvectl node journal`.
#[derive(Args, Debug, Clone, Default)]
pub struct NodeJournalArgs {
    /// Optional configured Proxmox node name
    #[arg(id = "target_node", value_name = "NODE")]
    pub node: Option<String>,

    /// Fan out across all configured nodes concurrently
    #[arg(long)]
    pub all: bool,

    /// Limit to last N journal entries
    #[arg(
        long,
        visible_alias = "limit",
        value_parser = parse_positive_usize,
        conflicts_with_all = ["since", "until", "startcursor", "endcursor"]
    )]
    pub lastentries: Option<usize>,

    /// Start time as UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]
    #[arg(long, conflicts_with = "startcursor")]
    pub since: Option<String>,

    /// End time as UNIX epoch seconds, 'now', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]
    #[arg(long, conflicts_with = "endcursor")]
    pub until: Option<String>,

    /// Journal start cursor
    #[arg(long, conflicts_with = "since")]
    pub startcursor: Option<String>,

    /// Journal end cursor
    #[arg(long, conflicts_with = "until")]
    pub endcursor: Option<String>,
}

/// Arguments for `pvectl vm move-disk`.
#[derive(Args, Debug, Clone)]
pub struct VmMoveDiskArgs {
    /// VM hostname, VMID, or alias
    pub target: String,

    /// Disk key to move (e.g. `scsi0`, `virtio0`)
    pub disk: String,

    /// Target storage pool name
    #[arg(long)]
    pub storage: Option<String>,

    /// Delete the original disk after moving
    #[arg(long)]
    pub delete: bool,

    /// Target disk image format (`raw`, `qcow2`, `vmdk`)
    #[arg(long)]
    pub format: Option<String>,

    /// Optional target VMID to reassign the disk to
    #[arg(long = "target-vmid", value_parser = parse_vmid)]
    pub target_vmid: Option<u64>,

    /// Optional target disk slot on `--target-vmid`
    #[arg(long = "target-disk")]
    pub target_disk: Option<String>,

    /// Wait for the move task to complete
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for `pvectl ct move-volume`.
#[derive(Args, Debug, Clone)]
pub struct CtMoveVolumeArgs {
    /// Container hostname, VMID, or alias
    pub target: String,

    /// Volume key to move (e.g. `rootfs`, `mp0`)
    pub volume: String,

    /// Target storage pool name
    #[arg(long)]
    pub storage: Option<String>,

    /// Delete the original volume after moving
    #[arg(long)]
    pub delete: bool,

    /// Optional target container VMID to reassign the volume to
    #[arg(long = "target-vmid", value_parser = parse_vmid)]
    pub target_vmid: Option<u64>,

    /// Optional target volume slot on `--target-vmid`
    #[arg(long = "target-volume")]
    pub target_volume: Option<String>,

    /// Wait for the move task to complete
    #[arg(long)]
    pub wait: bool,
}

/// Arguments for `pvectl ct|vm pending`.
#[derive(Args, Debug, Clone)]
pub struct GuestPendingArgs {
    /// Guest hostname, VMID, or alias
    pub target: String,

    /// Show all config keys, not just entries with pending or deleted changes
    #[arg(long)]
    pub all: bool,
}

/// Arguments for `pvectl vm agent`.
#[derive(Args, Debug, Clone)]
pub struct VmAgentArgs {
    #[command(subcommand)]
    pub command: VmAgentCommands,
}

/// Subcommands for `pvectl vm agent`.
#[derive(Subcommand, Debug, Clone)]
pub enum VmAgentCommands {
    /// Ping the QEMU guest agent
    Ping {
        /// VM hostname, VMID, or alias
        target: String,
    },
    /// Query supported QEMU guest agent commands and version
    Info {
        /// VM hostname, VMID, or alias
        target: String,
    },
    /// Query guest OS info via QEMU guest agent
    Osinfo {
        /// VM hostname, VMID, or alias
        target: String,
    },
    /// Query guest filesystem mounts via QEMU guest agent
    Fsinfo {
        /// VM hostname, VMID, or alias
        target: String,
    },
    /// Query guest network interfaces via QEMU guest agent
    #[command(alias = "net")]
    Network {
        /// VM hostname, VMID, or alias
        target: String,
    },
    /// Trigger graceful guest shutdown via QEMU guest agent
    Shutdown {
        /// VM hostname, VMID, or alias
        target: String,
    },
    /// Set a guest user's password via QEMU guest agent
    #[command(name = "set-password")]
    SetPassword(VmAgentSetPasswordArgs),
}

/// Arguments for `pvectl vm agent set-password`.
#[derive(Args, Debug, Clone)]
pub struct VmAgentSetPasswordArgs {
    /// VM hostname, VMID, or alias
    pub target: String,

    /// Guest username
    #[arg(long)]
    pub username: String,

    /// New password (avoid shell history; prefer --password-env or --password-cmd)
    #[arg(long)]
    pub password: Option<String>,

    /// Name of environment variable containing the new password
    #[arg(long = "password-env", value_name = "VAR")]
    pub password_env: Option<String>,

    /// Command whose first stdout line provides the new password
    #[arg(long = "password-cmd", value_name = "CMD")]
    pub password_cmd: Option<String>,

    /// Pass password already crypted (base64 crypt hash)
    #[arg(long)]
    pub crypted: bool,
}

/// Arguments for `pvectl firewall options`.
#[derive(Args, Debug, Clone, Default)]
pub struct FirewallOptionsArgs {
    /// Aggregate cluster-scoped firewall options across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<FirewallOptionsCommands>,
}

/// Subcommands for `pvectl firewall options`.
#[derive(Subcommand, Debug, Clone)]
pub enum FirewallOptionsCommands {
    /// Read firewall options
    Get(FirewallReadTargetArgs),
    /// Update firewall options
    Set(Box<FirewallOptionsSetArgs>),
}

/// Arguments for `pvectl firewall options set`.
#[derive(Args, Debug, Clone)]
pub struct FirewallOptionsSetArgs {
    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// Enable or disable firewall (`true`/`false`)
    #[arg(long)]
    pub enable: Option<bool>,

    /// Default inbound policy (`ACCEPT`, `DROP`, `REJECT`)
    #[arg(long = "policy-in")]
    pub policy_in: Option<String>,

    /// Default outbound policy (`ACCEPT`, `DROP`, `REJECT`)
    #[arg(long = "policy-out")]
    pub policy_out: Option<String>,

    /// Default forward policy (`ACCEPT`, `DROP`, `REJECT`)
    #[arg(long = "policy-forward")]
    pub policy_forward: Option<String>,

    /// Log ratelimit string
    #[arg(long = "log-ratelimit")]
    pub log_ratelimit: Option<String>,

    /// Inbound log level (`emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`, `nolog`)
    #[arg(long = "log-level-in")]
    pub log_level_in: Option<String>,

    /// Outbound log level
    #[arg(long = "log-level-out")]
    pub log_level_out: Option<String>,

    /// Enable DHCP filtering (guest scope)
    #[arg(long)]
    pub dhcp: Option<bool>,

    /// Enable Neighbor Discovery Protocol filtering (guest scope)
    #[arg(long)]
    pub ndp: Option<bool>,

    /// Allow Router Advertisement (guest scope)
    #[arg(long)]
    pub radv: Option<bool>,

    /// Enable MAC address filtering (guest scope)
    #[arg(long)]
    pub macfilter: Option<bool>,

    /// Enable IP filtering (guest scope)
    #[arg(long)]
    pub ipfilter: Option<bool>,

    /// Enable ebtables at cluster scope
    #[arg(long)]
    pub ebtables: Option<bool>,

    /// Comma-separated list of option keys to delete
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra `key=value` options (repeatable)
    #[arg(long = "set", value_name = "KEY=VAL")]
    pub set: Vec<String>,
}

/// Arguments for `pvectl firewall ipset`.
#[derive(Args, Debug, Clone, Default)]
pub struct FirewallIpsetArgs {
    /// Aggregate cluster-scoped IP sets across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<FirewallIpsetCommands>,
}

/// Subcommands for `pvectl firewall ipset`.
#[derive(Subcommand, Debug, Clone)]
pub enum FirewallIpsetCommands {
    /// List firewall IP sets
    Ls(FirewallReadTargetArgs),
    /// Create a firewall IP set
    Create(FirewallIpsetCreateArgs),
    /// Delete a firewall IP set
    #[command(alias = "delete", alias = "del")]
    Rm(FirewallIpsetRmArgs),
    /// List CIDR entries inside a firewall IP set
    Entries(FirewallIpsetEntriesArgs),
    /// Add a CIDR entry to a firewall IP set
    #[command(name = "add-entry")]
    AddEntry(FirewallIpsetAddEntryArgs),
    /// Remove a CIDR entry from a firewall IP set
    #[command(name = "rm-entry", alias = "del-entry")]
    RmEntry(FirewallIpsetRmEntryArgs),
}

/// Arguments for `pvectl firewall ipset create`.
#[derive(Args, Debug, Clone)]
pub struct FirewallIpsetCreateArgs {
    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// IP set name
    pub name: String,

    /// Optional comment
    #[arg(long)]
    pub comment: Option<String>,
}

/// Arguments for `pvectl firewall ipset rm`.
#[derive(Args, Debug, Clone)]
pub struct FirewallIpsetRmArgs {
    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// IP set name
    pub name: String,

    /// Confirm destructive IP set deletion (required safety guard)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,

    /// Pass `force=1` to Proxmox to remove the IP set even if non-empty or referenced by rules
    #[arg(long)]
    pub force_referenced: bool,
}

/// Arguments for `pvectl firewall ipset entries`.
#[derive(Args, Debug, Clone)]
pub struct FirewallIpsetEntriesArgs {
    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// IP set name
    pub name: String,

    /// Aggregate cluster-scoped IP set entries across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,
}

/// Arguments for `pvectl firewall ipset add-entry`.
#[derive(Args, Debug, Clone)]
pub struct FirewallIpsetAddEntryArgs {
    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// IP set name
    pub name: String,

    /// IP address, CIDR, or alias name
    pub cidr: String,

    /// Negate match (`nomatch=1`)
    #[arg(long)]
    pub nomatch: bool,

    /// Optional comment
    #[arg(long)]
    pub comment: Option<String>,
}

/// Arguments for `pvectl firewall ipset rm-entry`.
#[derive(Args, Debug, Clone)]
pub struct FirewallIpsetRmEntryArgs {
    #[command(flatten)]
    pub target: FirewallTargetArgs,

    /// IP set name
    pub name: String,

    /// IP address, CIDR, or alias name
    pub cidr: String,

    /// Confirm destructive IP set entry removal (required safety guard)
    #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
    pub force: bool,
}

/// Arguments for `pvectl access token`.
#[derive(Args, Debug, Clone)]
pub struct AccessTokenArgs {
    #[command(subcommand)]
    pub command: AccessTokenCommands,
}

/// Subcommands for `pvectl access token`.
#[derive(Subcommand, Debug, Clone)]
pub enum AccessTokenCommands {
    /// List API tokens for a user
    Ls {
        /// Proxmox user ID (e.g. `root@pam`)
        userid: String,
        /// Aggregate tokens across all independent clusters and standalone nodes
        #[arg(long)]
        all: bool,
    },
    /// Create a user API token (prints secret once)
    #[command(alias = "add")]
    Create(AccessTokenCreateArgs),
    /// Delete a user API token
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Proxmox user ID (e.g. `root@pam`)
        userid: String,
        /// Token ID
        tokenid: String,
        /// Confirm destructive API token deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl access token create`.
#[derive(Args, Debug, Clone)]
pub struct AccessTokenCreateArgs {
    /// Proxmox user ID (e.g. `root@pam`)
    pub userid: String,

    /// Token ID
    pub tokenid: String,

    /// Privilege separation (`true`/`false`)
    #[arg(long)]
    pub privsep: Option<bool>,

    /// Expiration UNIX timestamp (0 = never)
    #[arg(long)]
    pub expire: Option<i64>,

    /// Optional comment
    #[arg(long)]
    pub comment: Option<String>,
}

/// Arguments for `pvectl access groups`.
#[derive(Args, Debug, Clone)]
pub struct AccessGroupsArgs {
    /// Aggregate access groups across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<AccessGroupsCommands>,
}

/// Subcommands for `pvectl access groups`.
#[derive(Subcommand, Debug, Clone)]
pub enum AccessGroupsCommands {
    /// List RBAC groups
    Ls(AllClustersArgs),
    /// Create an RBAC group
    #[command(alias = "add")]
    Create {
        /// Group ID
        groupid: String,
        /// Optional comment
        #[arg(long)]
        comment: Option<String>,
    },
    /// Update an RBAC group
    Update {
        /// Group ID
        groupid: String,
        /// Optional comment
        #[arg(long)]
        comment: Option<String>,
    },
    /// Delete an RBAC group
    #[command(alias = "delete", alias = "del")]
    Rm {
        /// Group ID
        groupid: String,
        /// Confirm destructive group deletion (required safety guard)
        #[arg(long, short = 'f', visible_alias = "yes", visible_short_alias = 'y')]
        force: bool,
    },
}

/// Arguments for `pvectl access domains`.
#[derive(Args, Debug, Clone)]
pub struct AccessDomainsArgs {
    /// Aggregate authentication realms/domains across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<AccessDomainsCommands>,
}

/// Subcommands for `pvectl access domains`.
#[derive(Subcommand, Debug, Clone)]
pub enum AccessDomainsCommands {
    /// List authentication realms/domains
    Ls(AllClustersArgs),
    /// Sync users and groups from an authentication realm
    Sync(AccessDomainSyncArgs),
}

/// Arguments for `pvectl access domains sync`.
#[derive(Args, Debug, Clone)]
pub struct AccessDomainSyncArgs {
    /// Authentication realm name (e.g. `ldap`)
    pub realm: String,

    /// Perform dry-run sync without applying changes
    #[arg(long)]
    pub dry_run: bool,

    /// Sync scope (`users`, `groups`, or `both`)
    #[arg(long)]
    pub scope: Option<String>,

    /// Enable newly synced users
    #[arg(long = "enable-new")]
    pub enable_new: Option<bool>,

    /// Vanished entries handling (e.g. `acl;entry;properties`)
    #[arg(long = "remove-vanished")]
    pub remove_vanished: Option<String>,

    /// Full sync (deprecated Proxmox parameter; prefer --remove-vanished)
    #[arg(long)]
    pub full: Option<bool>,

    /// Extra `key=value` parameters (repeatable)
    #[arg(long = "set", value_name = "KEY=VAL")]
    pub set: Vec<String>,
}

/// Resource type filter for `pvectl cluster resources`.
#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterResourceType {
    Vm,
    Storage,
    Node,
    Sdn,
}

impl ClusterResourceType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vm => "vm",
            Self::Storage => "storage",
            Self::Node => "node",
            Self::Sdn => "sdn",
        }
    }
}

/// Arguments for `pvectl cluster resources`.
#[derive(Args, Debug, Clone, Default)]
pub struct ClusterResourcesArgs {
    /// Filter by Proxmox resource type (`vm`, `storage`, `node`, `sdn`)
    #[arg(long = "type", value_enum)]
    pub resource_type: Option<ClusterResourceType>,

    /// Aggregate resources across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,
}

/// Arguments for `pvectl cluster options`.
#[derive(Args, Debug, Clone)]
pub struct ClusterOptionsArgs {
    /// Aggregate cluster options across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterOptionsCommands>,
}

/// Subcommands for `pvectl cluster options`.
#[derive(Subcommand, Debug, Clone)]
pub enum ClusterOptionsCommands {
    /// Read cluster-wide options
    Get(AllClustersArgs),
    /// Update cluster-wide options
    Set(Box<ClusterOptionsSetArgs>),
}

/// Arguments for `pvectl cluster options set`.
#[derive(Args, Debug, Clone, Default)]
pub struct ClusterOptionsSetArgs {
    /// Default VNC keyboard layout
    #[arg(long)]
    pub keyboard: Option<String>,

    /// Default GUI language
    #[arg(long)]
    pub language: Option<String>,

    /// Default console viewer (`applet`, `vv`, `html5`, `xtermjs`)
    #[arg(long)]
    pub console: Option<String>,

    /// Default sender email address
    #[arg(long = "email-from")]
    pub email_from: Option<String>,

    /// Max parallel task workers
    #[arg(long = "max-workers")]
    pub max_workers: Option<u64>,

    /// Cluster migration settings string
    #[arg(long)]
    pub migration: Option<String>,

    /// Cluster description / notes
    #[arg(long)]
    pub description: Option<String>,

    /// Comma-separated option keys to delete
    #[arg(long)]
    pub delete: Option<String>,

    /// Extra `key=value` cluster options (repeatable)
    #[arg(long = "set", value_name = "KEY=VAL")]
    pub set: Vec<String>,
}

/// Arguments for `pvectl cluster notifications`.
#[derive(Args, Debug, Clone)]
pub struct ClusterNotificationsArgs {
    /// Aggregate notification targets or matchers across all independent clusters and standalone nodes
    #[arg(long)]
    pub all: bool,

    #[command(subcommand)]
    pub command: Option<ClusterNotificationsCommands>,
}

/// Subcommands for `pvectl cluster notifications`.
#[derive(Subcommand, Debug, Clone)]
pub enum ClusterNotificationsCommands {
    /// List configured notification targets
    Targets(AllClustersArgs),
    /// List configured notification matchers
    Matchers(AllClustersArgs),
    /// Send a test notification to a target
    Test {
        /// Notification target name
        target: String,
    },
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
                assert!(!p.force);
            }
            _ => panic!("expected templates prune"),
        }
        for flag in ["--force", "--yes", "-f", "-y"] {
            let tpl_prune_force =
                Cli::try_parse_from(["pvectl", "templates", "prune", "--keep", "1", flag]).unwrap();
            match tpl_prune_force.command {
                Commands::Templates(TemplatesArgs {
                    command: Some(TemplatesCommands::Prune(p)),
                    ..
                }) => assert!(p.force, "expected force=true for {flag}"),
                _ => panic!("expected templates prune"),
            }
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
                    command: AuthCommands::Rm { node, force: false }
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
                command: ClusterCommands::Status(AllClustersArgs { all: false })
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
                        command:
                            VmCommands::Reset {
                                target,
                                wait: true,
                                force: false,
                            },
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

    #[test]
    fn test_cli_tier2_debug_assert_and_parses() {
        use clap::CommandFactory;
        Cli::command().debug_assert();

        // #58 hardware, mappings & guest helpers
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "pci", "pve04"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Pci(NodePciArgs { node: Some(_) })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "cluster",
                "mapping",
                "pci",
                "set",
                "gpu0",
                "--map",
                "node=pve04,path=0000:01:00.0"
            ])
            .unwrap()
            .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Mapping(ClusterMappingArgs {
                    kind: ClusterMappingKind::Pci(ClusterMappingKindArgs {
                        command: Some(ClusterMappingCommands::Set(_)),
                        ..
                    }),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "ct",
                "mount",
                "add",
                "101",
                "mp0",
                "--volume",
                "local-lvm:10",
                "--mp",
                "/mnt/data",
                "--ro"
            ])
            .unwrap()
            .command,
            Commands::Ct(CtArgs {
                command: CtCommands::Mount(CtMountArgs {
                    command: CtMountCommands::Add(_)
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "vm",
                "disk",
                "add",
                "201",
                "scsi1",
                "--storage",
                "local-lvm",
                "--size",
                "32"
            ])
            .unwrap()
            .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Disk(VmDiskArgs {
                    command: VmDiskCommands::Add(_)
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "vm",
                "cloudinit",
                "set",
                "201",
                "--ciuser",
                "ubuntu",
                "--ipconfig0",
                "ip=dhcp"
            ])
            .unwrap()
            .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Cloudinit(VmCloudinitArgs {
                    command: VmCloudinitCommands::Set(_)
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "vm",
                "pci",
                "add",
                "201",
                "hostpci0",
                "--host",
                "0000:01:00.0",
                "--pcie"
            ])
            .unwrap()
            .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Pci(VmPciArgs {
                    command: VmPciCommands::Add(_)
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "vm", "usb", "add", "201", "usb0", "--spice"])
                .unwrap()
                .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Usb(VmUsbArgs {
                    command: VmUsbCommands::Add(_)
                })
            })
        ));

        // #59 node system
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "services"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Services(NodeServicesArgs { command: None })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl", "node", "services", "restart", "pveproxy", "pve04", "--wait"
            ])
            .unwrap()
            .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Services(NodeServicesArgs {
                    command: Some(NodeServicesCommands::Restart(_))
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "apt", "update", "pve04", "--notify"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Apt(NodeAptArgs {
                    command: Some(NodeAptCommands::Update { notify: true, .. })
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "node",
                "repo",
                "disable",
                "/etc/apt/sources.list.d/pve-enterprise.list",
                "0"
            ])
            .unwrap()
            .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Repo(NodeRepoArgs {
                    command: Some(NodeRepoCommands::Disable { index: 0, .. })
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "cert", "renew", "--force", "--order"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Cert(NodeCertArgs {
                    command: Some(NodeCertCommands::Renew {
                        force: true,
                        order: true,
                        ..
                    })
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "subscription", "set", "pve1c-key"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Subscription(NodeSubscriptionArgs {
                    command: Some(NodeSubscriptionCommands::Set { .. })
                })
            })
        ));

        // #60 node net
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "node",
                "net",
                "bridge",
                "vmbr1",
                "--ports",
                "eno1",
                "--cidr",
                "10.0.0.1/24",
                "--vlan-aware"
            ])
            .unwrap()
            .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Net(NodeNetArgs {
                    command: Some(NodeNetCommands::Bridge(_))
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "net", "apply", "--wait"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Net(NodeNetArgs {
                    command: Some(NodeNetCommands::Apply { wait: true, .. })
                })
            })
        ));
    }

    #[test]
    fn test_cli_tier2_cluster_parses() {
        // #61 cluster day-2
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "log", "--limit", "25"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Log(ClusterLogArgs {
                    limit: 25,
                    all: false,
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "log", "--all", "--limit", "10"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Log(ClusterLogArgs {
                    limit: 10,
                    all: true,
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "cluster",
                "backup-schedule",
                "create",
                "--schedule",
                "daily",
                "--storage",
                "pbs",
                "--all",
                "--target-node",
                "pve04"
            ])
            .unwrap()
            .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                    all: false,
                    command: Some(ClusterBackupScheduleCommands::Create(_))
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "backup-schedule", "--all"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                    all: true,
                    command: None,
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "backup-schedule", "ls", "--all"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                    all: false,
                    command: Some(ClusterBackupScheduleCommands::Ls(ClusterBackupLsArgs {
                        all: true,
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "add", "vm:201", "--state", "started"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    command: Some(ClusterHaCommands::Add(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "rules"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs {
                        all: false,
                        command: None,
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "rules", "--all"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs {
                        all: true,
                        command: None,
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "--all", "rules"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: true,
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs {
                        all: false,
                        command: None,
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "logs", "--since", "1h", "--until", "now"])
                .unwrap()
                .command,
            Commands::Logs(LogsArgs {
                since: Some(ref s),
                until: Some(ref u),
                ..
            }) if s == "1h" && u == "now"
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "journal", "--all"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Journal(NodeJournalArgs { all: true, .. })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "groups"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs {
                        all: false,
                        command: None,
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "groups", "ls"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs {
                        all: false,
                        command: Some(ClusterHaGroupsCommands::Ls(AllClustersArgs { all: false })),
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "groups", "list"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs {
                        all: false,
                        command: Some(ClusterHaGroupsCommands::Ls(AllClustersArgs { all: false })),
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "groups", "--all"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs {
                        all: true,
                        command: None,
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "groups", "ls", "--all"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs {
                        all: false,
                        command: Some(ClusterHaGroupsCommands::Ls(AllClustersArgs { all: true })),
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "groups", "--all", "ls"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs {
                        all: true,
                        command: Some(ClusterHaGroupsCommands::Ls(AllClustersArgs { all: false })),
                    })),
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "--all", "groups", "ls"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: true,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs {
                        all: false,
                        command: Some(ClusterHaGroupsCommands::Ls(AllClustersArgs { all: false })),
                    })),
                })
            })
        ));
        let mut cmd = Cli::command();
        let logs_cmd = cmd.find_subcommand_mut("logs").unwrap();
        let mut help_buf = Vec::new();
        logs_cmd.write_long_help(&mut help_buf).unwrap();
        let help = String::from_utf8(help_buf).unwrap();
        assert!(
            help.contains("full Proxmox journal"),
            "unexpected logs help: {help}"
        );
        assert!(
            help.contains("-t/--timeout"),
            "unexpected logs help: {help}"
        );
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "ha", "rules", "ls", "--all"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs {
                        command: Some(ClusterHaRulesCommands::Ls(AllClustersArgs { all: true })),
                        ..
                    })),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl", "cluster", "ha", "rules", "add", "pin-prod",
                "--type", "node-affinity", "--resources", "vm:100", "--nodes", "pve01:2"
            ])
            .unwrap()
            .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs {
                        command: Some(ClusterHaRulesCommands::Add(ref a)),
                        ..
                    })),
                    ..
                })
            }) if a.rule == "pin-prod" && a.rule_type == "node-affinity" && a.resources == "vm:100"
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl", "cluster", "ha", "rules", "update", "pin-prod",
                "--type", "node-affinity", "--comment", "updated"
            ])
            .unwrap()
            .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs {
                        command: Some(ClusterHaRulesCommands::Update(ref u)),
                        ..
                    })),
                    ..
                })
            }) if u.rule == "pin-prod" && u.comment.as_deref() == Some("updated")
        ));
        for flag in ["-f", "--force", "-y", "--yes"] {
            assert!(matches!(
                Cli::try_parse_from(["pvectl", "cluster", "ha", "rules", "rm", "pin-prod", flag])
                    .unwrap()
                    .command,
                Commands::Cluster(ClusterArgs {
                    command: ClusterCommands::Ha(ClusterHaArgs {
                        command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs {
                            command: Some(ClusterHaRulesCommands::Rm { force: true, .. }),
                            ..
                        })),
                        ..
                    })
                })
            ));
            assert!(matches!(
                Cli::try_parse_from(["pvectl", "snap", "del", "101", "pre", flag])
                    .unwrap()
                    .command,
                Commands::Snap(SnapArgs {
                    command: SnapCommands::Del { force: true, .. }
                })
            ));
            assert!(matches!(
                Cli::try_parse_from(["pvectl", "snap", "rollback", "101", "pre", flag])
                    .unwrap()
                    .command,
                Commands::Snap(SnapArgs {
                    command: SnapCommands::Rollback { force: true, .. }
                })
            ));
            assert!(matches!(
                Cli::try_parse_from(["pvectl", "vm", "reset", "201", flag])
                    .unwrap()
                    .command,
                Commands::Vm(VmArgs {
                    command: VmCommands::Reset { force: true, .. }
                })
            ));
            assert!(matches!(
                Cli::try_parse_from(["pvectl", "node", "net", "revert", "pve01", flag])
                    .unwrap()
                    .command,
                Commands::Node(NodeArgs {
                    command: NodeCommands::Net(NodeNetArgs {
                        command: Some(NodeNetCommands::Revert { force: true, .. })
                    })
                })
            ));
            assert!(matches!(
                Cli::try_parse_from(["pvectl", "auth", "rm", "pve01", flag])
                    .unwrap()
                    .command,
                Commands::Auth(AuthArgs {
                    command: AuthCommands::Rm { force: true, .. }
                })
            ));
        }
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "pool", "show", "prod"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Pool(ClusterPoolArgs {
                    command: Some(ClusterPoolCommands::Show { .. }),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "cluster",
                "replication",
                "create",
                "101-0",
                "--target",
                "pve02",
                "--rate",
                "50"
            ])
            .unwrap()
            .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Replication(ClusterReplicationArgs {
                    command: Some(ClusterReplicationCommands::Create(_)),
                    ..
                })
            })
        ));
    }

    #[test]
    fn test_cli_tier3_parses() {
        // #62 ceph
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ceph", "health", "pve04"])
                .unwrap()
                .command,
            Commands::Ceph(CephArgs {
                command: CephCommands::Health(CephNodeTargetArgs {
                    node: Some(ref n)
                })
            }) if n == "pve04"
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl", "ceph", "pools", "create", "rbd-pool", "--size", "3", "--pg-num", "128",
                "--wait"
            ])
            .unwrap()
            .command,
            Commands::Ceph(CephArgs {
                command: CephCommands::Pools(CephPoolsArgs {
                    command: Some(CephPoolsCommands::Create(_))
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ceph", "osds"])
                .unwrap()
                .command,
            Commands::Ceph(CephArgs {
                command: CephCommands::Osds(_)
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ceph", "mon"])
                .unwrap()
                .command,
            Commands::Ceph(CephArgs {
                command: CephCommands::Monitors(_)
            })
        ));

        // #63 firewall
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "fw",
                "rules",
                "add",
                "--scope",
                "cluster",
                "--direction",
                "in",
                "--action",
                "ACCEPT",
                "--proto",
                "tcp",
                "--dport",
                "22"
            ])
            .unwrap()
            .command,
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Rules(FirewallRulesArgs {
                    command: Some(FirewallRulesCommands::Add(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "firewall",
                "aliases",
                "create",
                "lan",
                "192.168.1.0/24"
            ])
            .unwrap()
            .command,
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Aliases(FirewallAliasesArgs {
                    command: Some(FirewallAliasesCommands::Create(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "firewall",
                "groups",
                "rules",
                "web-sg",
                "add",
                "--direction",
                "in",
                "--action",
                "ACCEPT"
            ])
            .unwrap()
            .command,
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Groups(FirewallGroupsArgs {
                    command: Some(FirewallGroupsCommands::Rules(ref gr_args)),
                    ..
                })
            }) if matches!(gr_args.command, Some(FirewallGroupRulesCommands::Add(_)))
        ));

        // #64 sdn
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl", "sdn", "zones", "create", "z1", "--type", "vlan", "--bridge", "vmbr0"
            ])
            .unwrap()
            .command,
            Commands::Sdn(SdnArgs {
                command: SdnCommands::Zones(SdnZonesArgs {
                    command: Some(SdnZonesCommands::Create(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "sdn", "apply", "--wait"])
                .unwrap()
                .command,
            Commands::Sdn(SdnArgs {
                command: SdnCommands::Apply { wait: true }
            })
        ));

        // #65 access
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "access",
                "users",
                "create",
                "alice@pve",
                "--password-env",
                "ALICE_PW"
            ])
            .unwrap()
            .command,
            Commands::Access(AccessArgs {
                command: AccessCommands::Users(AccessUsersArgs {
                    command: Some(AccessUsersCommands::Create(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "access",
                "roles",
                "update",
                "AuditorPlus",
                "--privs",
                "VM.Audit",
                "--append"
            ])
            .unwrap()
            .command,
            Commands::Access(AccessArgs {
                command: AccessCommands::Roles(AccessRolesArgs {
                    command: Some(AccessRolesCommands::Update(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "access",
                "acls",
                "set",
                "/",
                "--roles",
                "PVEAuditor",
                "--users",
                "alice@pve"
            ])
            .unwrap()
            .command,
            Commands::Access(AccessArgs {
                command: AccessCommands::Acls(AccessAclsArgs {
                    command: Some(AccessAclsCommands::Set(_)),
                    ..
                })
            })
        ));

        // #66 metrics, storage def, cluster lifecycle, console
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "cluster",
                "metrics",
                "create",
                "influx1",
                "--type",
                "influxdb",
                "--server",
                "10.0.0.5",
                "--port",
                "8086",
                "--server-timeout",
                "10"
            ])
            .unwrap()
            .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Metrics(ClusterMetricsArgs {
                    command: Some(ClusterMetricsCommands::Create(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "join-info"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::JoinInfo
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "storage",
                "add",
                "nfs-bak",
                "--type",
                "nfs",
                "--content",
                "backup",
                "--extra",
                "server=10.0.0.10",
                "--extra",
                "export=/bak"
            ])
            .unwrap()
            .command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Add(_)),
                ..
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "storage", "rm-def", "nfs-bak"])
                .unwrap()
                .command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::RmDef { force: false, .. }),
                ..
            })
        ));
        for flag in ["-f", "--force", "-y", "--yes"] {
            assert!(
                matches!(
                    Cli::try_parse_from(["pvectl", "storage", "rm-def", "nfs-bak", flag])
                        .unwrap()
                        .command,
                    Commands::Storage(StorageArgs {
                        command: Some(StorageCommands::RmDef { force: true, .. }),
                        ..
                    })
                ),
                "expected force=true for storage rm-def {flag}"
            );
        }
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "ct",
                "console",
                "101",
                "--console-type",
                "xtermjs"
            ])
            .unwrap()
            .command,
            Commands::Ct(CtArgs {
                command: CtCommands::Console(GuestConsoleArgs {
                    console_type: ConsoleType::Xtermjs,
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "vm", "console", "201"])
                .unwrap()
                .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Console(GuestConsoleArgs {
                    console_type: ConsoleType::Novnc,
                    ..
                })
            })
        ));
    }

    #[test]
    fn test_cli_tier4_parses() {
        Cli::command().debug_assert();

        // #67 storage, tasks stop, node subscription update
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "storage", "defs"])
                .unwrap()
                .command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Defs(StorageDefsArgs { all: false })),
                ..
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "storage", "defs", "--all"])
                .unwrap()
                .command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Defs(StorageDefsArgs { all: true })),
                ..
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "storage", "info", "local:iso/debian.iso"])
                .unwrap()
                .command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Info { .. }),
                ..
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "storage", "scan", "nfs", "--server", "10.0.0.10"])
                .unwrap()
                .command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Scan(_)),
                ..
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "storage",
                "upload",
                "local",
                "/tmp/a.iso",
                "--content",
                "iso",
                "--wait"
            ])
            .unwrap()
            .command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::Upload(_)),
                ..
            })
        ));
        let parsed_prune_dry = Cli::try_parse_from([
            "pvectl",
            "storage",
            "prune-backups",
            "local",
            "--dry-run",
            "--keep-last",
            "3",
        ])
        .unwrap();
        assert!(matches!(
            parsed_prune_dry.command,
            Commands::Storage(StorageArgs {
                command: Some(StorageCommands::PruneBackups(StoragePruneBackupsArgs {
                    dry_run: true,
                    force: false,
                    ..
                })),
                ..
            })
        ));
        for flag in ["--force", "--yes", "-f", "-y"] {
            let parsed_prune_force =
                Cli::try_parse_from(["pvectl", "storage", "prune-backups", "local", flag]).unwrap();
            assert!(matches!(
                parsed_prune_force.command,
                Commands::Storage(StorageArgs {
                    command: Some(StorageCommands::PruneBackups(StoragePruneBackupsArgs {
                        force: true,
                        ..
                    })),
                    ..
                })
            ));
        }
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "tasks",
                "stop",
                "UPID:pve04:1:2:3:backup:101:root@pam:"
            ])
            .unwrap()
            .command,
            Commands::Tasks(TasksArgs {
                command: Some(TasksCommands::Stop { .. }),
                ..
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "node",
                "subscription",
                "update",
                "pve04",
                "--force"
            ])
            .unwrap()
            .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Subscription(NodeSubscriptionArgs {
                    command: Some(NodeSubscriptionCommands::Update { force: true, .. })
                })
            })
        ));

        // #68 node disks
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "disks", "ls", "pve04"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Ls(_))
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "node",
                "disks",
                "smart",
                "/dev/sda",
                "--health-only"
            ])
            .unwrap()
            .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Smart(_))
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "node",
                "disks",
                "zfs",
                "create",
                "tank",
                "--devices",
                "/dev/sdb,/dev/sdc",
                "--raidlevel",
                "mirror",
                "--add-storage"
            ])
            .unwrap()
            .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Zfs(NodeDisksZfsArgs {
                        command: Some(NodeDisksZfsCommands::Create(_))
                    }))
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "disks", "wipe", "/dev/sdb", "--yes"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Wipe(NodeDisksWipeArgs {
                        force: true,
                        ..
                    }))
                })
            })
        ));

        // #69 node host admin & lifecycle
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "status", "pve04"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Status { .. }
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "power", "reboot", "pve04", "--yes"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Power(NodePowerArgs {
                    command: NodePowerCommands::Reboot { force: true, .. }
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "dns", "set", "--dns1", "1.1.1.1"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Dns(NodeDnsArgs {
                    command: Some(NodeDnsCommands::Set(_))
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "hosts", "get"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Hosts(NodeHostsArgs {
                    command: Some(NodeHostsCommands::Get { .. })
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "time", "set", "UTC"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Time(NodeTimeArgs {
                    command: Some(NodeTimeCommands::Set { .. })
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "node", "journal", "pve04", "--lastentries", "25"])
                .unwrap()
                .command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Journal(_)
            })
        ));
        match Cli::try_parse_from([
            "pvectl",
            "node",
            "journal",
            "pve04",
            "--since",
            "1h",
            "--until",
            "1700000000",
        ])
        .unwrap()
        .command
        {
            Commands::Node(NodeArgs {
                command: NodeCommands::Journal(j),
            }) => {
                assert_eq!(j.since.as_deref(), Some("1h"));
                assert_eq!(j.until.as_deref(), Some("1700000000"));
                assert_eq!(j.lastentries, None);
            }
            _ => panic!("expected NodeCommands::Journal"),
        }
        for flag in ["--lastentries", "--limit"] {
            match Cli::try_parse_from(["pvectl", "node", "journal", "pve04", flag, "25"])
                .unwrap()
                .command
            {
                Commands::Node(NodeArgs {
                    command: NodeCommands::Journal(j),
                }) => {
                    assert_eq!(j.lastentries, Some(25));
                }
                _ => panic!("expected NodeCommands::Journal"),
            }
            for other in [
                ["--since", "1h"],
                ["--until", "1700000000"],
                ["--startcursor", "s=abc"],
                ["--endcursor", "s=def"],
            ] {
                assert!(
                    Cli::try_parse_from([
                        "pvectl", "node", "journal", "pve04", flag, "25", other[0], other[1],
                    ])
                    .is_err(),
                    "expected conflict between {flag} and {}",
                    other[0]
                );
            }
        }
        // #86: --since/--startcursor and --until/--endcursor conflict locally; cross-pairs remain valid.
        for (a, av, b, bv) in [
            ("--since", "1h", "--startcursor", "s=abc"),
            ("--until", "1700000000", "--endcursor", "s=def"),
        ] {
            assert!(
                Cli::try_parse_from(["pvectl", "node", "journal", "pve04", a, av, b, bv]).is_err(),
                "expected conflict between {a} and {b}"
            );
        }
        for valid in [
            vec![
                "pvectl",
                "node",
                "journal",
                "pve04",
                "--since",
                "1h",
                "--endcursor",
                "s=def",
            ],
            vec![
                "pvectl",
                "node",
                "journal",
                "pve04",
                "--startcursor",
                "s=abc",
                "--until",
                "1700000000",
            ],
            vec![
                "pvectl",
                "node",
                "journal",
                "pve04",
                "--startcursor",
                "s=abc",
                "--endcursor",
                "s=def",
            ],
        ] {
            assert!(
                Cli::try_parse_from(valid.clone()).is_ok(),
                "expected valid journal args: {valid:?}"
            );
        }
        // #115: node journal --help exposes --limit alias alongside --lastentries.
        let mut cmd = Cli::command();
        let node_cmd = cmd.find_subcommand_mut("node").unwrap();
        let journal_cmd = node_cmd.find_subcommand_mut("journal").unwrap();
        let help = journal_cmd.render_help().to_string();
        assert!(help.contains("--lastentries"), "help:\n{help}");
        assert!(
            help.contains("limit") && help.contains("alias"),
            "expected visible --limit alias in node journal help:\n{help}"
        );
        // #87: wake --check-only conflicts with --force and --wait.
        for bad in [
            vec!["pvectl", "wake", "pve04", "--check-only", "--force"],
            vec!["pvectl", "wake", "pve04", "--check-only", "--wait"],
            vec![
                "pvectl",
                "wake",
                "pve04",
                "--check-only",
                "--force",
                "--wait",
            ],
        ] {
            assert!(
                Cli::try_parse_from(bad.clone()).is_err(),
                "expected conflict for {bad:?}"
            );
        }
        assert!(Cli::try_parse_from(["pvectl", "wake", "pve04", "--check-only"]).is_ok());
        assert!(Cli::try_parse_from(["pvectl", "wake", "pve04", "--force", "--wait"]).is_ok());

        // #70 guest move, pending, cloudinit dump/regen, agent
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "vm",
                "move-disk",
                "201",
                "scsi0",
                "--storage",
                "ceph",
                "--delete"
            ])
            .unwrap()
            .command,
            Commands::Vm(VmArgs {
                command: VmCommands::MoveDisk(_)
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "ct",
                "move-volume",
                "101",
                "rootfs",
                "--storage",
                "local-zfs"
            ])
            .unwrap()
            .command,
            Commands::Ct(CtArgs {
                command: CtCommands::MoveVolume(_)
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ct", "pending", "101"])
                .unwrap()
                .command,
            Commands::Ct(CtArgs {
                command: CtCommands::Pending(_)
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "vm",
                "cloudinit",
                "dump",
                "201",
                "--type",
                "network"
            ])
            .unwrap()
            .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Cloudinit(VmCloudinitArgs {
                    command: VmCloudinitCommands::Dump {
                        dump_type: CloudinitDumpType::Network,
                        ..
                    }
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "vm", "cloudinit", "regenerate", "201"])
                .unwrap()
                .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Cloudinit(VmCloudinitArgs {
                    command: VmCloudinitCommands::Regenerate { .. }
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "vm",
                "agent",
                "set-password",
                "201",
                "--username",
                "admin",
                "--password-env",
                "PW_VAR"
            ])
            .unwrap()
            .command,
            Commands::Vm(VmArgs {
                command: VmCommands::Agent(VmAgentArgs {
                    command: VmAgentCommands::SetPassword(_)
                })
            })
        ));

        // #71 firewall options & ipset
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "firewall",
                "options",
                "set",
                "--scope",
                "cluster",
                "--enable",
                "true",
                "--policy-in",
                "DROP"
            ])
            .unwrap()
            .command,
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Options(FirewallOptionsArgs {
                    command: Some(FirewallOptionsCommands::Set(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "firewall",
                "ipset",
                "add-entry",
                "--guest",
                "201",
                "allowlist",
                "10.0.0.0/24"
            ])
            .unwrap()
            .command,
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Ipset(FirewallIpsetArgs {
                    command: Some(FirewallIpsetCommands::AddEntry(_)),
                    ..
                })
            })
        ));

        for sub in ["log", "logs"] {
            assert!(matches!(
                Cli::try_parse_from(["pvectl", "firewall", sub])
                    .unwrap()
                    .command,
                Commands::Firewall(FirewallArgs {
                    command: FirewallCommands::Log(FirewallLogArgs {
                        node: None,
                        all: false,
                        limit: 50,
                        start: None,
                        since: None,
                        until: None,
                    })
                })
            ));
        }
        let fw_log = Cli::try_parse_from([
            "pvectl",
            "-n",
            "pve04",
            "firewall",
            "log",
            "--limit",
            "20",
            "--start",
            "10",
            "--since",
            "1h",
            "--until",
            "1700000000",
        ])
        .unwrap();
        assert_eq!(fw_log.node.as_deref(), Some("pve04"));
        assert!(matches!(
            fw_log.command,
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: None,
                    all: false,
                    limit: 20,
                    start: Some(10),
                    since: Some(ref s),
                    until: Some(ref u),
                })
            }) if s == "1h" && u == "1700000000"
        ));

        // #72 access & cluster
        assert!(matches!(
            Cli::try_parse_from([
                "pvectl",
                "access",
                "token",
                "create",
                "ops@pve",
                "ci-bot",
                "--privsep",
                "false"
            ])
            .unwrap()
            .command,
            Commands::Access(AccessArgs {
                command: AccessCommands::Token(AccessTokenArgs {
                    command: AccessTokenCommands::Create(_)
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "access", "groups", "create", "admins"])
                .unwrap()
                .command,
            Commands::Access(AccessArgs {
                command: AccessCommands::Groups(AccessGroupsArgs {
                    command: Some(AccessGroupsCommands::Create { .. }),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "access", "domains", "sync", "ldap", "--dry-run"])
                .unwrap()
                .command,
            Commands::Access(AccessArgs {
                command: AccessCommands::Domains(AccessDomainsArgs {
                    command: Some(AccessDomainsCommands::Sync(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "resources", "--type", "vm"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Resources(ClusterResourcesArgs {
                    resource_type: Some(ClusterResourceType::Vm),
                    all: false,
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "resources", "--all", "--type", "vm"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Resources(ClusterResourcesArgs {
                    resource_type: Some(ClusterResourceType::Vm),
                    all: true,
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "options", "set", "--keyboard", "en-us"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Options(ClusterOptionsArgs {
                    command: Some(ClusterOptionsCommands::Set(_)),
                    ..
                })
            })
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "cluster", "notifications", "test", "mail-default"])
                .unwrap()
                .command,
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Notifications(ClusterNotificationsArgs {
                    command: Some(ClusterNotificationsCommands::Test { .. }),
                    ..
                })
            })
        ));
    }

    #[test]
    fn parses_all_flag_on_cluster_access_and_sdn_reads() {
        let cases: &[&[&str]] = &[
            &["pvectl", "cluster", "status", "--all"],
            &["pvectl", "cluster", "mapping", "--all", "pci"],
            &["pvectl", "cluster", "mapping", "pci", "--all"],
            &["pvectl", "cluster", "mapping", "pci", "ls", "--all"],
            &["pvectl", "cluster", "mapping", "usb", "ls", "--all"],
            &["pvectl", "cluster", "ha", "--all"],
            &["pvectl", "cluster", "ha", "ls", "--all"],
            &["pvectl", "cluster", "ha", "groups", "--all"],
            &["pvectl", "cluster", "ha", "groups", "ls", "--all"],
            &["pvectl", "cluster", "pool", "--all"],
            &["pvectl", "cluster", "pool", "ls", "--all"],
            &["pvectl", "cluster", "pool", "show", "prod", "--all"],
            &["pvectl", "cluster", "replication", "--all"],
            &["pvectl", "cluster", "replication", "ls", "--all"],
            &["pvectl", "cluster", "metrics", "--all"],
            &["pvectl", "cluster", "metrics", "ls", "--all"],
            &["pvectl", "cluster", "metrics", "show", "influx", "--all"],
            &["pvectl", "cluster", "options", "--all"],
            &["pvectl", "cluster", "options", "get", "--all"],
            &["pvectl", "cluster", "notifications", "--all"],
            &["pvectl", "cluster", "notifications", "targets", "--all"],
            &["pvectl", "cluster", "notifications", "matchers", "--all"],
            &["pvectl", "access", "users", "--all"],
            &["pvectl", "access", "users", "ls", "--all"],
            &["pvectl", "access", "roles", "--all"],
            &["pvectl", "access", "roles", "ls", "--all"],
            &["pvectl", "access", "acls", "--all"],
            &["pvectl", "access", "acls", "ls", "--all"],
            &["pvectl", "access", "token", "ls", "root@pam", "--all"],
            &["pvectl", "access", "groups", "--all"],
            &["pvectl", "access", "groups", "ls", "--all"],
            &["pvectl", "access", "domains", "--all"],
            &["pvectl", "access", "domains", "ls", "--all"],
            &["pvectl", "sdn", "zones", "--all"],
            &["pvectl", "sdn", "zones", "ls", "--all"],
            &["pvectl", "sdn", "vnets", "--all"],
            &["pvectl", "sdn", "vnets", "ls", "--all"],
        ];
        for argv in cases {
            assert!(
                Cli::try_parse_from(*argv).is_ok(),
                "failed to parse {argv:?}"
            );
        }
    }

    #[test]
    fn test_firewall_ipset_rm_flags_parsing() {
        for flag in ["-f", "--force", "-y", "--yes"] {
            let cli = Cli::try_parse_from(["pvectl", "firewall", "ipset", "rm", "allowlist", flag])
                .unwrap();
            match cli.command {
                Commands::Firewall(FirewallArgs {
                    command:
                        FirewallCommands::Ipset(FirewallIpsetArgs {
                            command: Some(FirewallIpsetCommands::Rm(args)),
                            ..
                        }),
                }) => {
                    assert!(args.force, "expected force=true for {flag}");
                    assert!(
                        !args.force_referenced,
                        "expected force_referenced=false for {flag}"
                    );
                }
                other => panic!("unexpected command for {flag}: {other:?}"),
            }
        }

        let cli = Cli::try_parse_from([
            "pvectl",
            "firewall",
            "ipset",
            "rm",
            "allowlist",
            "--yes",
            "--force-referenced",
        ])
        .unwrap();
        match cli.command {
            Commands::Firewall(FirewallArgs {
                command:
                    FirewallCommands::Ipset(FirewallIpsetArgs {
                        command: Some(FirewallIpsetCommands::Rm(args)),
                        ..
                    }),
            }) => {
                assert!(args.force);
                assert!(args.force_referenced);
            }
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn test_firewall_all_flag_parsing() {
        let cases: &[&[&str]] = &[
            &["pvectl", "firewall", "rules", "--all"],
            &["pvectl", "firewall", "rules", "ls", "--all"],
            &["pvectl", "firewall", "aliases", "--all"],
            &["pvectl", "firewall", "aliases", "ls", "--all"],
            &["pvectl", "firewall", "groups", "--all"],
            &["pvectl", "firewall", "groups", "ls", "--all"],
            &["pvectl", "firewall", "groups", "--all", "rules", "web"],
            &["pvectl", "firewall", "groups", "rules", "web", "--all"],
            &[
                "pvectl", "firewall", "groups", "rules", "web", "ls", "--all",
            ],
            &["pvectl", "firewall", "options", "--all"],
            &["pvectl", "firewall", "options", "get", "--all"],
            &["pvectl", "firewall", "ipset", "--all"],
            &["pvectl", "firewall", "ipset", "ls", "--all"],
            &["pvectl", "firewall", "ipset", "--all", "entries", "nets"],
            &["pvectl", "firewall", "ipset", "entries", "nets", "--all"],
        ];
        for argv in cases {
            assert!(
                Cli::try_parse_from(*argv).is_ok(),
                "failed to parse {argv:?}"
            );
        }
    }

    #[test]
    fn test_destructive_rm_force_flags_parsing() {
        let base_cases: &[&[&str]] = &[
            &["node", "net", "rm", "vmbr1"],
            &["cluster", "mapping", "pci", "rm", "gpu"],
            &["cluster", "mapping", "usb", "rm", "zigbee"],
            &["cluster", "backup-schedule", "rm", "backup-1"],
            &["cluster", "ha", "rm", "vm:100"],
            &["cluster", "pool", "rm", "prod"],
            &["cluster", "replication", "rm", "100-0"],
            &["cluster", "metrics", "rm", "influx1"],
            &["ct", "mount", "rm", "101", "mp0"],
            &["ct", "net", "rm", "101", "net1"],
            &["vm", "net", "rm", "201", "net1"],
            &["vm", "disk", "rm", "201", "scsi1"],
            &["vm", "pci", "rm", "201", "hostpci0"],
            &["vm", "usb", "rm", "201", "usb0"],
            &["firewall", "rules", "rm", "0"],
            &["firewall", "aliases", "rm", "lan"],
            &["firewall", "groups", "rm", "web"],
            &["firewall", "groups", "rules", "web", "rm", "0"],
            &["firewall", "ipset", "rm-entry", "allowlist", "10.0.0.0/24"],
            &["sdn", "zones", "rm", "z1"],
            &["sdn", "vnets", "rm", "vn1"],
            &["access", "users", "rm", "alice@pve"],
            &["access", "roles", "rm", "AuditorPlus"],
            &["access", "groups", "rm", "admins"],
            &["access", "token", "rm", "alice@pve", "ci"],
        ];

        for base in base_cases {
            let mut argv = vec!["pvectl"];
            argv.extend_from_slice(base);
            let cli_default = Cli::try_parse_from(&argv).unwrap();
            assert_eq!(
                rm_force_flag(&cli_default),
                Some(false),
                "expected default force=false for {base:?}"
            );

            for flag in ["-f", "--force", "-y", "--yes"] {
                let mut argv = vec!["pvectl"];
                argv.extend_from_slice(base);
                argv.push(flag);
                let cli = Cli::try_parse_from(&argv).unwrap();
                assert_eq!(
                    rm_force_flag(&cli),
                    Some(true),
                    "expected force=true for {base:?} {flag}"
                );
            }
        }

        let cli = Cli::try_parse_from([
            "pvectl",
            "cluster",
            "replication",
            "rm",
            "100-0",
            "--yes",
            "--force-remove",
            "--keep",
        ])
        .unwrap();
        match cli.command {
            Commands::Cluster(ClusterArgs {
                command:
                    ClusterCommands::Replication(ClusterReplicationArgs {
                        command:
                            Some(ClusterReplicationCommands::Rm {
                                force,
                                force_remove,
                                keep,
                                ..
                            }),
                        ..
                    }),
            }) => {
                assert!(force);
                assert!(force_remove);
                assert!(keep);
            }
            other => panic!("unexpected command: {other:?}"),
        }
    }

    fn rm_force_flag(cli: &Cli) -> Option<bool> {
        match &cli.command {
            Commands::Node(NodeArgs {
                command:
                    NodeCommands::Net(NodeNetArgs {
                        command: Some(NodeNetCommands::Rm { force, .. }),
                    }),
            }) => Some(*force),
            Commands::Cluster(ClusterArgs {
                command:
                    ClusterCommands::Mapping(ClusterMappingArgs {
                        kind:
                            ClusterMappingKind::Pci(ClusterMappingKindArgs {
                                command: Some(ClusterMappingCommands::Rm { force, .. }),
                                ..
                            })
                            | ClusterMappingKind::Usb(ClusterMappingKindArgs {
                                command: Some(ClusterMappingCommands::Rm { force, .. }),
                                ..
                            }),
                        ..
                    })
                    | ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                        command: Some(ClusterBackupScheduleCommands::Rm { force, .. }),
                        ..
                    })
                    | ClusterCommands::Ha(ClusterHaArgs {
                        command: Some(ClusterHaCommands::Rm { force, .. }),
                        ..
                    })
                    | ClusterCommands::Pool(ClusterPoolArgs {
                        command: Some(ClusterPoolCommands::Rm { force, .. }),
                        ..
                    })
                    | ClusterCommands::Replication(ClusterReplicationArgs {
                        command: Some(ClusterReplicationCommands::Rm { force, .. }),
                        ..
                    })
                    | ClusterCommands::Metrics(ClusterMetricsArgs {
                        command: Some(ClusterMetricsCommands::Rm { force, .. }),
                        ..
                    }),
            })
            | Commands::Ct(CtArgs {
                command:
                    CtCommands::Mount(CtMountArgs {
                        command: CtMountCommands::Rm { force, .. },
                    })
                    | CtCommands::Net(GuestNetArgs {
                        command: GuestNetCommands::Rm { force, .. },
                    }),
            })
            | Commands::Vm(VmArgs {
                command:
                    VmCommands::Net(GuestNetArgs {
                        command: GuestNetCommands::Rm { force, .. },
                    })
                    | VmCommands::Disk(VmDiskArgs {
                        command: VmDiskCommands::Rm { force, .. },
                    })
                    | VmCommands::Pci(VmPciArgs {
                        command: VmPciCommands::Rm { force, .. },
                    })
                    | VmCommands::Usb(VmUsbArgs {
                        command: VmUsbCommands::Rm { force, .. },
                    }),
            })
            | Commands::Sdn(SdnArgs {
                command:
                    SdnCommands::Zones(SdnZonesArgs {
                        command: Some(SdnZonesCommands::Rm { force, .. }),
                        ..
                    })
                    | SdnCommands::Vnets(SdnVnetsArgs {
                        command: Some(SdnVnetsCommands::Rm { force, .. }),
                        ..
                    }),
            })
            | Commands::Access(AccessArgs {
                command:
                    AccessCommands::Users(AccessUsersArgs {
                        command: Some(AccessUsersCommands::Rm { force, .. }),
                        ..
                    })
                    | AccessCommands::Roles(AccessRolesArgs {
                        command: Some(AccessRolesCommands::Rm { force, .. }),
                        ..
                    })
                    | AccessCommands::Groups(AccessGroupsArgs {
                        command: Some(AccessGroupsCommands::Rm { force, .. }),
                        ..
                    })
                    | AccessCommands::Token(AccessTokenArgs {
                        command: AccessTokenCommands::Rm { force, .. },
                    }),
            }) => Some(*force),
            Commands::Firewall(FirewallArgs { command }) => match command {
                FirewallCommands::Rules(FirewallRulesArgs {
                    command: Some(FirewallRulesCommands::Rm(args)),
                    ..
                }) => Some(args.force),
                FirewallCommands::Aliases(FirewallAliasesArgs {
                    command: Some(FirewallAliasesCommands::Rm(args)),
                    ..
                }) => Some(args.force),
                FirewallCommands::Groups(FirewallGroupsArgs {
                    command: Some(FirewallGroupsCommands::Rm { force, .. }),
                    ..
                }) => Some(*force),
                FirewallCommands::Groups(FirewallGroupsArgs {
                    command: Some(FirewallGroupsCommands::Rules(gr)),
                    ..
                }) => match &gr.command {
                    Some(FirewallGroupRulesCommands::Rm { force, .. }) => Some(*force),
                    _ => None,
                },
                FirewallCommands::Ipset(FirewallIpsetArgs {
                    command: Some(FirewallIpsetCommands::RmEntry(args)),
                    ..
                }) => Some(args.force),
                _ => None,
            },
            _ => None,
        }
    }

    #[test]
    fn test_issue_118_rejects_zero_limit_and_lastentries() {
        for argv in [
            vec!["pvectl", "logs", "--limit", "0"],
            vec!["pvectl", "node", "journal", "pve04", "--limit", "0"],
            vec!["pvectl", "node", "journal", "pve04", "--lastentries", "0"],
            vec!["pvectl", "cluster", "log", "--limit", "0"],
            vec!["pvectl", "tasks", "--limit", "0"],
            vec!["pvectl", "tasks", "log", "UPID:pve04:1", "--limit", "0"],
            vec!["pvectl", "firewall", "log", "--limit", "0"],
        ] {
            let err = Cli::try_parse_from(&argv).unwrap_err().to_string();
            assert!(
                err.contains("at least 1"),
                "expected 'at least 1' error for {argv:?}, got: {err}"
            );
        }

        for argv in [
            vec!["pvectl", "logs", "--limit", "1"],
            vec!["pvectl", "node", "journal", "pve04", "--limit", "1"],
            vec!["pvectl", "node", "journal", "pve04", "--lastentries", "1"],
            vec!["pvectl", "cluster", "log", "--limit", "1"],
            vec!["pvectl", "tasks", "--limit", "1"],
            vec!["pvectl", "tasks", "log", "UPID:pve04:1", "--limit", "1"],
            vec!["pvectl", "firewall", "log", "--limit", "1"],
        ] {
            assert!(
                Cli::try_parse_from(&argv).is_ok(),
                "expected valid parse for {argv:?}"
            );
        }
    }

    #[test]
    fn test_issue_119_120_123_cli_parsing() {
        // #119: firewall log --all
        let fw_all = Cli::try_parse_from(["pvectl", "firewall", "log", "--all"]).unwrap();
        assert!(matches!(
            fw_all.command,
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: None,
                    all: true,
                    limit: 50,
                    start: None,
                    since: None,
                    until: None,
                })
            })
        ));

        // #120: tasks filter flags
        let tasks = Cli::try_parse_from([
            "pvectl", "tasks", "--since", "24h", "--until", "now", "--type", "vzdump", "--vmid",
            "101", "--user", "root@pam",
        ])
        .unwrap();
        assert!(matches!(
            tasks.command,
            Commands::Tasks(TasksArgs {
                limit: 50,
                start: None,
                status: None,
                errors: false,
                since: Some(ref s),
                until: Some(ref u),
                task_type: Some(ref ty),
                vmid: Some(101),
                guest: None,
                user: Some(ref usr),
                command: None,
            }) if s == "24h" && u == "now" && ty == "vzdump" && usr == "root@pam"
        ));

        // #123: exec --login / -l
        for argv in [
            vec!["pvectl", "exec", "--login", "136", "--", "which", "foo"],
            vec![
                "pvectl", "exec", "-l", "--type", "lxc", "136", "--", "which", "foo",
            ],
        ] {
            let cli = Cli::try_parse_from(&argv).unwrap();
            assert!(matches!(
                cli.command,
                Commands::Exec(ExecArgs { login: true, .. })
            ));
        }
    }

    #[test]
    fn test_issue_126_validates_proxmox_vmid_range() {
        fn make_argvs(v: &str) -> Vec<Vec<&str>> {
            vec![
                vec!["pvectl", "tasks", "--vmid", v],
                vec!["pvectl", "ct", "create", "web", "--vmid", v],
                vec![
                    "pvectl",
                    "ct",
                    "restore",
                    v,
                    "local:backup/vzdump-lxc-100.tar.zst",
                ],
                vec!["pvectl", "vm", "create", "web", "--vmid", v],
                vec![
                    "pvectl",
                    "vm",
                    "restore",
                    v,
                    "local:backup/vzdump-qemu-100.vma.zst",
                ],
                vec!["pvectl", "storage", "prune-backups", "local", "--vmid", v],
                vec!["pvectl", "templates", "refresh", "--vmid", v],
                vec!["pvectl", "ct", "clone", "100", "--newid", v],
                vec!["pvectl", "vm", "clone", "100", "--newid", v],
                vec![
                    "pvectl",
                    "vm",
                    "move-disk",
                    "100",
                    "scsi0",
                    "--target-vmid",
                    v,
                ],
                vec![
                    "pvectl",
                    "ct",
                    "move-volume",
                    "100",
                    "rootfs",
                    "--target-vmid",
                    v,
                ],
            ]
        }

        for bad in ["0", "99", "1000000000", "abc"] {
            for argv in make_argvs(bad) {
                let err = Cli::try_parse_from(&argv).unwrap_err().to_string();
                assert!(
                    err.contains("100..=999999999"),
                    "expected '100..=999999999' error for {argv:?}, got: {err}"
                );
            }
        }

        for good in ["100", "999999999"] {
            for argv in make_argvs(good) {
                assert!(
                    Cli::try_parse_from(&argv).is_ok(),
                    "expected valid parse for {argv:?}"
                );
            }
        }
    }

    #[test]
    fn test_issues_124_125_127_cli_parsing() {
        // #125: node exec -l / --login
        let ne_short =
            Cli::try_parse_from(["pvectl", "node", "exec", "-l", "pve01", "--", "uname"]).unwrap();
        assert!(matches!(
            ne_short.command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Exec(NodeExecArgs {
                    login: true,
                    ref path,
                    ..
                })
            }) if path.is_empty()
        ));

        // #125 & #127: node exec --login --path (repeatable) --all
        let ne_path = Cli::try_parse_from([
            "pvectl",
            "node",
            "exec",
            "--login",
            "--path",
            "/root/.cargo/bin",
            "--path",
            "/opt/bin",
            "--all",
            "--",
            "cargo",
            "--version",
        ])
        .unwrap();
        assert!(matches!(
            ne_path.command,
            Commands::Node(NodeArgs {
                command: NodeCommands::Exec(NodeExecArgs {
                    all: true,
                    login: true,
                    ref path,
                    ..
                })
            }) if path == &vec!["/root/.cargo/bin".to_string(), "/opt/bin".to_string()]
        ));

        // #127: exec -l --path
        let ex_path = Cli::try_parse_from([
            "pvectl",
            "exec",
            "-l",
            "--path",
            "/root/.cargo/bin",
            "112",
            "--",
            "cargo",
            "--version",
        ])
        .unwrap();
        assert!(matches!(
            ex_path.command,
            Commands::Exec(ExecArgs {
                login: true,
                ref path,
                ..
            }) if path == &vec!["/root/.cargo/bin".to_string()]
        ));

        // #124: tasks --start and --guest
        let t_start = Cli::try_parse_from(["pvectl", "tasks", "--start", "0"]).unwrap();
        assert!(matches!(
            t_start.command,
            Commands::Tasks(TasksArgs {
                start: Some(0),
                guest: None,
                ..
            })
        ));

        let t_guest =
            Cli::try_parse_from(["pvectl", "tasks", "--start", "50", "--guest", "web01"]).unwrap();
        assert!(matches!(
            t_guest.command,
            Commands::Tasks(TasksArgs {
                start: Some(50),
                guest: Some(ref g),
                vmid: None,
                ..
            }) if g == "web01"
        ));

        assert!(
            Cli::try_parse_from(["pvectl", "tasks", "--guest", "web01", "--vmid", "100"]).is_err()
        );
    }
}
