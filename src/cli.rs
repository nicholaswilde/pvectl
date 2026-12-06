use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;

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

    /// Request/operation timeout in seconds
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
        }
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// List nodes, LXC containers, and QEMU VMs across configured nodes
    Ls(LsArgs),

    /// Execute a command on a single guest or fan out in parallel
    Exec(ExecArgs),

    /// Resolve and print a guest's primary IP address
    Ip(IpArgs),

    /// Create and manage LXC containers
    Ct(CtArgs),

    /// Manage QEMU virtual machines
    Vm(VmArgs),

    /// Manage guest snapshots
    Snap(SnapArgs),

    /// Fetch and filter node syslog entries
    Logs(LogsArgs),

    /// Wake an offline node via Wake-on-LAN and poll readiness
    Wake(WakeArgs),

    /// List available LXC OS templates across nodes and storages
    Templates(TemplatesArgs),

    /// Write a starter .pvectl.toml configuration file
    Init(InitArgs),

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
pub enum ResourceTypeFilter {
    Lxc,
    Vm,
    Node,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StatusFilter {
    Running,
    Stopped,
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

    /// Restrict fan-out targets to running guests
    #[arg(long)]
    pub running: bool,

    /// Command and arguments to execute inside guest(s)
    #[arg(last = true, required = true)]
    pub cmd: Vec<String>,
}

#[derive(Args, Debug, Clone)]
pub struct IpArgs {
    /// Guest hostname or VMID
    pub target: String,

    /// Print IPv6 address instead of IPv4
    #[arg(long)]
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
    /// Start an LXC container
    Start {
        /// Container hostname or VMID
        target: String,
    },
    /// Stop an LXC container
    Stop {
        /// Container hostname or VMID
        target: String,
    },
    /// Gracefully shut down an LXC container
    Shutdown {
        /// Container hostname or VMID
        target: String,
    },
    /// Restart an LXC container
    #[command(alias = "reboot")]
    Restart {
        /// Container hostname or VMID
        target: String,
    },
    /// Inspect LXC container status
    Status {
        /// Container hostname or VMID
        target: String,
    },
}

#[derive(Args, Debug, Clone)]
pub struct VmArgs {
    #[command(subcommand)]
    pub command: VmCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum VmCommands {
    /// Start a QEMU VM
    Start {
        /// VM hostname or VMID
        target: String,
    },
    /// Force-stop a QEMU VM
    Stop {
        /// VM hostname or VMID
        target: String,
    },
    /// Gracefully shut down a QEMU VM (ACPI / guest agent)
    Shutdown {
        /// VM hostname or VMID
        target: String,
    },
    /// Reboot a QEMU VM
    #[command(alias = "reboot")]
    Restart {
        /// VM hostname or VMID
        target: String,
    },
    /// Inspect QEMU VM status
    Status {
        /// VM hostname or VMID
        target: String,
    },
}

#[derive(Args, Debug, Clone)]
pub struct CtCreateArgs {
    /// Container hostname
    pub hostname: String,

    /// Explicit container VMID
    #[arg(long)]
    pub vmid: Option<u64>,

    /// Template volid or partial match (defaults to lxc_defaults.template_match)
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

    /// Print generated pct create / bootstrap commands without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Run idempotent post-create bootstrap (openssh-server, syncthing, purge cloud-init)
    #[arg(long)]
    pub bootstrap: bool,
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
    },
    /// Rollback a guest to a snapshot
    Rollback {
        /// Guest hostname or VMID
        target: String,
        /// Snapshot name
        name: String,
    },
    /// Delete a snapshot
    #[command(alias = "delete", alias = "rm")]
    Del {
        /// Guest hostname or VMID
        target: String,
        /// Snapshot name
        name: String,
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

    /// Start time filter: relative duration (e.g. '30m', '1h', '2d') or 'YYYY-MM-DD[ HH:MM:SS]'
    #[arg(long)]
    pub since: Option<String>,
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
pub struct TemplatesArgs {
    /// Filter templates by storage name
    #[arg(long)]
    pub storage: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub struct InitArgs {
    /// Overwrite existing .pvectl.toml
    #[arg(long)]
    pub force: bool,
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
                assert_eq!(args.cmd, vec!["uname", "-a"]);
            }
            _ => panic!("expected exec"),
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
        assert!(matches!(tpl.command, Commands::Templates(_)));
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
                command: CtCommands::Shutdown { target }
            }) if target == "101"
        ));
        assert!(matches!(
            Cli::try_parse_from(["pvectl", "ct", "reboot", "101"])
                .unwrap()
                .command,
            Commands::Ct(CtArgs {
                command: CtCommands::Restart { target }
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
                        command: VmCommands::Start { target },
                    }),
                    "start",
                )
                | (
                    Commands::Vm(VmArgs {
                        command: VmCommands::Stop { target },
                    }),
                    "stop",
                )
                | (
                    Commands::Vm(VmArgs {
                        command: VmCommands::Shutdown { target },
                    }),
                    "shutdown",
                )
                | (
                    Commands::Vm(VmArgs {
                        command: VmCommands::Restart { target },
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
}
