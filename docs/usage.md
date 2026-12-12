# Usage

```bash
pvectl [GLOBAL FLAGS] <COMMAND>
```

## :globe_with_meridians: Global Flags

| Flag | Env Var | Default | Description |
| :--- | :--- | :--- | :--- |
| `-C, --config <PATH>` | `PVECTL_CONFIG` | auto | Explicit configuration file path |
| `-n, --node <NODE>` | `PVECTL_NODE` | all | Filter or target a specific Proxmox node |
| `-o, --output <FORMAT>` | `PVECTL_OUTPUT` | `table` | Output format (`table`, `json`, `plain`) |
| `--concurrency <N>` | `PVECTL_CONCURRENCY` | `8` | Max concurrent node/guest requests |
| `-t, --timeout <SECS>` | `PVECTL_TIMEOUT` | `30` | Request/operation timeout in seconds (`0` disables timeout) |
| `-k, --insecure` | `PVECTL_INSECURE` | `false` | Accept self-signed Proxmox TLS certificates |

## :keyboard: Commands

| Command | Description | Example |
| :--- | :--- | :--- |
| `ls` | List nodes, LXCs, and VMs (surfaces matching `[aliases]` when configured) | `pvectl ls --type lxc --status running` |
| `exec` | Execute commands or local scripts on one or more guests (`--type lxc\|vm`, `--cwd`, `--env`, `--script`, `--running` for single-target or fan-out, `--fuzzy` for single-target, `--stream` with unbounded default timeout unless `-t`/`--timeout` is set, `--stdin`) | `pvectl exec --cwd /opt/app --env FOO=bar --stream home_assistant -- make build` |
| `push` | Copy local file(s) or directories into a guest (`--type lxc\|vm`, `--mkdir`, `-r`/`--recursive`, `--mode`/`--perms` octal permissions) | `pvectl push -r --mkdir ./conf.d/ caddy:/etc/traefik/conf.d/` |
| `pull` | Copy a file or directory (`-r`/`--recursive`) from a guest to the local machine (`--type lxc\|vm`) | `pvectl pull -r caddy:/etc/traefik/conf.d ./conf.d` |
| `ip` | Resolve primary IPv4/IPv6 address (`--type lxc\|vm`, `--running`, `--fuzzy`) | `pvectl ip caddy --ipv6` |
| `resolve` | Resolve a guest target (VMID or hostname) to its owning node and metadata (`--type lxc\|vm`, `--running`, `--fuzzy`, `--with-ip`, `--ipv4`, `--ipv6`) | `pvectl resolve --type lxc --running --fuzzy --with-ip home_assistant -o json` |
| `ct` | Create, clone, export, backup, restore, convert, destroy, configure, wait for, and manage LXC containers (`create`, `clone`, `export`, `backup`, `restore`, `convert`, `wait`, `rm`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `status`; `--wait`, `--force`/`--yes`, `--purge`; `ct wait` polls `--status running\|stopped`, `--ip`, `--ready` via `pct exec`, and repeatable `--port <PORT>` TCP checks bounded by `-t`/`--timeout`; `ct create` supports auto-VMID, arch-aware template resolution, `--nameserver`/`--ip`/`--gw`/`--pin-dhcp`, `--password-cmd`/`--ssh-public-keys`, `--packages`, `--bootstrap`, `--no-rollback`; `ct export`/`backup`/`restore` check active `vzdump`/VMID tasks; `ct convert --privileged\|--unprivileged` supports `--dry-run` and preserves temp backup archive on restore failure) | `pvectl -n pve04 ct create web01 --pin-dhcp --bootstrap` |
| `vm` | Clone, destroy, configure, wait for, and manage QEMU virtual machines (`clone`, `wait`, `rm`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `status`; `--wait`, `--force`/`--yes`, `--purge`; `vm wait` polls `--status running\|stopped`, `--ip`, `--ready` via guest-agent ping with SSH fallback, and repeatable `--port <PORT>` TCP checks bounded by `-t`/`--timeout`) | `pvectl vm wait k3s-node1 --ip --ready` |
| `node` | Manage Proxmox host nodes (`exec` with `--all`/`--cwd`/`--env`/`--script`/`--stream`/`--stdin`, `push` with `--all`/`--mkdir`/`-r`/`-m`, `pull` with `-r`, and API-backed `usb`) | `pvectl node exec --all --script ./check.sh` |
| `cluster` | Inspect Proxmox cluster quorum state and member votes (`status`) | `pvectl cluster status -o json` |
| `snap` | List, create, rollback, delete snapshots (`--wait` on mutating ops) | `pvectl snap create 101 pre-upgrade --wait` |
| `logs` | View and filter node syslog entries (defaults to `--since 1h`; pass `--since all` for full history) | `pvectl logs --since 1h --level warn --service pvedaemon` |
| `tasks` | List recent, running, or failed node tasks | `pvectl tasks --errors --limit 25` |
| `storage` | Inspect node storage pools and capacity | `pvectl storage --active --content images` |
| `wake` | Wake an offline node via WoL (`--wait` also checks cluster quorum) | `pvectl wake pve03 --via pve04 --wait` |
| `templates` | List (`ls`), upload (`upload` to `-n` or `--all`), prune (`prune --keep <N> [--match <pattern>] [--dry-run]`), or rebuild/sanitize (`refresh` to `-n` or `--all`, with optional `--prune-keep <N>`) LXC OS templates with active `vzdump` lock check, guaranteed builder cleanup, and structured JSON metadata | `pvectl templates refresh --all --prune-keep 2` |
| `init` | Write starter `.pvectl.toml` | `pvectl init` |
| `auth` | Manage OS keyring API tokens (`set`, `rm`, `status`) | `pvectl auth status` |
| `doctor` | Verify API tokens, TLS, SSH connectivity, and `[aliases]` syntax & live guest targets | `pvectl doctor` |
| `completions` | Generate shell completions | `pvectl completions zsh` |
| `update` | Self-update from GitHub Releases | `pvectl update` |

## :mag: Batch Probing & `relwatch` Integration

Single-target `pvectl exec` provides a uniform probe contract for both LXC containers (`pct exec`) and QEMU VMs (`qemu-guest-agent` with SSH fallback), suitable as a `relwatch` `pve_exec = "pvectl"` backend:

```bash
# Zero-API LXC fast-path (skips Proxmox API discovery & token resolution)
pvectl -n pve04 -t 10 exec --type lxc 101 -- <cmd...>
# Zero-discovery QEMU VM fast-path (skips guest-list discovery)
pvectl -n pve04 -t 10 exec --type vm 201 -- <cmd...>
# Generic target lookup (API discovery or [aliases] in config.toml)
pvectl -n pve04 -t 10 exec <target> -- <cmd...>
pvectl -t 10 exec homepage -- <cmd...>
```

- **Zero-API LXC fast-path**: Passing `--type lxc` with `-n <node>` (or an `[aliases]` entry) and a numeric `<vmid>` (without `--running`) to `exec`, `push`, `pull`, or `ip` skips Proxmox API guest discovery and token resolution, invoking `ssh <node> pct exec <vmid>` directly.
- **Zero-discovery QEMU VM fast-path**: Passing `--type vm` with `-n <node>` (or an `[aliases]` entry) and a numeric `<vmid>` (without `--running`) to `exec`, `push`, or `pull` skips guest-list discovery and targets `nodes/{node}/qemu/{vmid}/agent/*` directly.
- **Zero-discovery `ct`/`vm`/`snap` fast-path**: Passing `-n <node>` (or a `<node>/<vmid>` `[aliases]` entry) and a numeric `<vmid>` to `ct` (`status`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `clone`, `backup`, `export`, `convert`, `wait`, `rm`), `vm` (`status`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `clone`, `wait`, `rm`), or `snap` (`ls`, `create`, `rollback`, `del`) skips preflight `/lxc`/`/qemu` listing and calls the guest endpoint directly.
- **Short-TTL guest cache**: For hostname-based batches, set `guest_cache_ttl = 15` (or `PVECTL_GUEST_CACHE_TTL=15`) to reuse discovered guest lists across rapid consecutive runs.
- **Raw stdout on exit 0**: Single-target execution (`table` or `plain`) writes guest `stdout` verbatim with zero table/tag framing and forwards guest `stderr` to `stderr`.
- **Exit code propagation**: Non-zero guest exit codes (and signaled QEMU guest-agent processes as `128 + signal`) propagate directly as `pvectl`'s process exit code after flushing output.
- **Connection reuse**: SSH `ControlMaster` multiplexing (`ssh_control_master = true`, `ssh_control_persist = 60`) reuses master sockets across concurrent/bursty probe batches on Unix hosts.
