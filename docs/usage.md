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
| `exec` | Execute commands or local scripts on one or more guests (`--type lxc\|vm`, `-l`/`--login` to load `/etc/profile` & `~/.profile` `PATH`, repeatable `--path <DIR>` for `~/.bashrc`-only tool dirs, `--cwd`, `--env`, `--script`, `--running` for single-target or fan-out, `--fuzzy` for single-target, `--stream` with unbounded default timeout unless `-t`/`--timeout` is set, `--stdin`) | `pvectl exec --cwd /opt/app --env FOO=bar --stream home_assistant -- make build` |
| `push` | Copy local file(s) or directories into a guest (`--type lxc\|vm`, `--agent` for SSH-free QEMU guest-agent writes, `--mkdir`, `-r`/`--recursive`, `--mode`/`--perms` octal permissions) | `pvectl push --agent ./app.conf 201:/etc/app.conf` |
| `pull` | Copy a file or directory (`-r`/`--recursive`) from a guest to the local machine (`--type lxc\|vm`, `--agent` for SSH-free QEMU guest-agent reads) | `pvectl pull --agent 201:/etc/hostname ./hostname` |
| `ip` | Resolve primary IPv4/IPv6 address (`--type lxc\|vm`, `--running`, `--fuzzy`) | `pvectl ip caddy --ipv6` |
| `resolve` | Resolve a guest target (VMID or hostname) to its owning node and metadata (`--type lxc\|vm`, `--running`, `--fuzzy`, `--with-ip`, `--ipv4`, `--ipv6`) | `pvectl resolve --type lxc --running --fuzzy --with-ip home_assistant -o json` |
| `ct` | Create, clone, export, backup, restore, convert, migrate, template, resize, tag, move volumes (`move-volume`), inspect pending config (`pending`), mount/network helpers, inspect stats, wait for, print web console URL, and destroy LXC containers (`create`, `clone`, `export`, `backup`, `restore`, `convert`, `migrate`, `template`, `resize`, `tag`, `move-volume`, `pending`, `mount add\|rm`, `net add\|rm`, `stats`, `wait`, `console`, `rm`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `status`; `start`/`stop`/`shutdown`/`restart` support `--all` and `--match <GLOB>`; `--wait`, `--force`/`--yes`, `--purge`; `ct wait` polls `--status running\|stopped`, `--ip`, `--ready` via `pct exec`, and repeatable `--port <PORT>` TCP checks bounded by `-t`/`--timeout`; `ct create` supports auto-VMID, arch-aware template resolution, `--nameserver`/`--ip`/`--gw`/`--pin-dhcp`, `--password-cmd`/`--ssh-public-keys`, `--packages`, `--bootstrap`, `--no-rollback`; `ct export`/`backup`/`restore` check active `vzdump`/VMID tasks; `ct convert --privileged\|--unprivileged` supports `--dry-run` and preserves temp backup archive on restore failure; `ct tag add\|rm\|set` safely updates `;`-delimited tags) | `pvectl -n pve04 ct create web01 --pin-dhcp --bootstrap` |
| `vm` | Create, backup, restore, clone, migrate, template, resize, tag, move disks (`move-disk`), inspect pending config (`pending`), disk/net/cloudinit (`set\|dump\|regenerate`)/PCI/USB/QEMU agent (`agent ping\|info\|osinfo\|fsinfo\|network\|shutdown\|set-password`) helpers, inspect stats, wait for, print web console URL, destroy, configure, and power-manage QEMU virtual machines (`create`, `backup`, `restore`, `clone`, `migrate`, `template`, `resize`, `tag`, `move-disk`, `pending`, `disk add\|rm`, `net add\|rm`, `cloudinit set\|dump\|regenerate`, `pci add\|rm`, `usb add\|rm`, `agent ...`, `stats`, `wait`, `console`, `rm`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `suspend`, `resume`, `reset --force`, `status`; `start`/`stop`/`shutdown`/`restart` support `--all` and `--match <GLOB>`; `--wait`, `--force`/`--yes`, `--purge`; `vm create` supports auto-VMID, `--storage`, `--disk-gb`, `--bridge`, `--iso`, `--no-agent`, `--start`, `--set KEY=VALUE`, `--dry-run`; `vm wait` polls `--status running\|stopped`, `--ip`, `--ready` via guest-agent ping with SSH fallback, and repeatable `--port <PORT>` TCP checks bounded by `-t`/`--timeout`) | `pvectl -n pve04 vm create app-vm --storage local-lvm --bridge vmbr0 --wait` |
| `node` | Manage Proxmox host nodes (`exec` with `--all`/`-l`/`--login`/`--path`/`--cwd`/`--env`/`--script`/`--stream`/`--stdin`, `push` with `--all`/`--mkdir`/`-r`/`-m`, `pull` with `-r`, and API-backed `status`, `power reboot\|shutdown --yes`, `dns [get\|set]`, `hosts [get\|set]`, `time [get\|set]`, `journal` with optional `[NODE]` or `--all` multi-node fan-out, `--lastentries`, `--since`/`--until` accepting UNIX epoch seconds, `now`, relative durations like `0s`/`30m`/`1h`/`2d`, or `YYYY-MM-DD[ HH:MM:SS]`, and single-node `--startcursor`/`--endcursor` [cursor strings omitted from table/plain; exposed as `start_cursor`/`end_cursor` in JSON], `disks [ls\|smart\|zfs\|lvm\|lvmthin\|dir\|wipe <DISK> --force/--yes [--wait]]` [`wipedisk` requires `-f`/`--force`/`-y`/`--yes`], `usb`, `pci`, `services [ls\|start\|stop\|restart\|reload]`, `apt [updates\|update\|versions]`, `repo [ls\|add\|enable\|disable]`, `cert [ls\|renew\|upload]`, `subscription [get\|set\|update]`, `net [ls\|bridge\|bond\|update\|rm\|apply\|revert --force]`, and `stats`; conflicting global `-n`/`--node` and positional `[NODE]` are rejected) | `pvectl node services ls` |
| `cluster` | Manage Proxmox cluster operations (`status`, `resources [--all]`, `options [get\|set]`, `notifications [targets\|matchers\|test]`, `mapping pci\|usb [ls\|set\|rm]`, `log [--all]`, `backup-schedule [ls [--all]\|create\|update\|rm]`, `ha [ls\|groups [ls]\|rules [ls\|add\|update\|rm]\|add\|update\|rm]`, `pool [ls\|show\|create\|update\|rm]`, `replication [ls\|create\|update\|rm]`, `metrics [ls\|show\|create\|update\|rm]`, `create`, `join-info`, `join`); automatically fails over across configured nodes when `-n`/`--node` is not pinned | `pvectl cluster status -o json` |
| `ceph` | Inspect Ceph health summary (`health`), detailed status (`status`), pools (`pools [ls\|create\|rm]`), OSDs (`osds`), and monitors (`monitors`) | `pvectl ceph health -o json` |
| `firewall` | Manage Proxmox cluster, node, and guest firewall rules (`rules [ls\|add\|rm]`), aliases (`aliases [ls\|create\|update\|rm]`), security groups (`groups [ls\|create\|rm\|rules [ls\|add\|rm]]`), options (`options [get\|set]`), IP sets (`ipset [ls\|create\|rm\|entries\|add-entry\|rm-entry]`), and node firewall log (`log [NODE] [--all] [--limit <N>] [--start <N>] [--since <TIME>] [--until <TIME>]`) | `pvectl firewall rules ls --scope cluster` |
| `sdn` | Manage Proxmox Software-Defined Networking zones (`zones [ls\|create\|rm]`), vnets (`vnets [ls\|create\|rm]`), and apply (`apply [--wait]`) | `pvectl sdn zones ls` |
| `access` | Manage Proxmox RBAC users (`users [ls\|create\|rm]`), API tokens (`token [ls\|create\|rm]`), groups (`groups [ls\|create\|update\|rm]`), realms/domains (`domains [ls\|sync]`), roles (`roles [ls\|create\|update\|rm]`), and ACLs (`acls [ls\|set]`) | `pvectl access users ls` |
| `snap` | List, create, rollback (`--force`/`--yes`), delete (`--force`/`--yes`) snapshots (`--wait` on mutating ops) | `pvectl snap create 101 pre-upgrade --wait` |
| `logs` | View and filter node syslog entries (defaults to `--since 1h`; supports `--since`/`--until` with `now`, `0s`/relative durations, `YYYY-MM-DD[ HH:MM:SS]`; pass `--since all` for full history—may time out on large journals, prefer a bounded window or increase `-t`/`--timeout`) | `pvectl logs --since 1h --level warn --service pvedaemon` |
| `tasks` | List recent, running, or failed node tasks (`--limit`, `--start`, `--status`, `--errors`, `--since`, `--until`, `--type`, `--vmid`, `--guest <TARGET>`, `--user`), or inspect/cancel a UPID (`status <UPID>`, `wait <UPID>`, `log <UPID>`, `stop <UPID>`) | `pvectl tasks log UPID:pve04:... --limit 50` |
| `storage` | Inspect node storage pools (`--active`, `--content`), manage cluster storage definitions (`defs [--all]`, `add`, `update`, `rm-def`), list/inspect/upload/scan/prune volumes (`content <STORAGE>`, `info <VOLID>`, `scan <TYPE>`, `upload <STORAGE> <FILE>`, `prune-backups <STORAGE> (--dry-run \| --force/--yes)`, `download <STORAGE> <URL> --filename <NAME>`, `rm <VOLID> --force`; `prune-backups` requires `-f`/`--force`/`-y`/`--yes` unless `--dry-run` is set) | `pvectl storage download local https://example.com/debian.iso --filename debian.iso --content iso --wait` |
| `wake` | Wake an offline node via WoL (`--wait` also checks cluster quorum) | `pvectl wake pve03 --via pve04 --wait` |
| `templates` | List (`ls`), upload (`upload` to `-n` or `--all`), prune (`prune --keep <N> [--match <pattern>] [--dry-run\|--force]`), or rebuild/sanitize (`refresh` to `-n` or `--all`, with optional `--prune-keep <N>`) LXC OS templates with active `vzdump` lock check, guaranteed builder cleanup, and structured JSON metadata | `pvectl templates refresh --all --prune-keep 2` |
| `init` | Write starter `.pvectl.toml` | `pvectl init` |
| `auth` | Manage OS keyring API tokens (`set`, `rm --force`, `status`) | `pvectl auth status` |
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
- **Zero-discovery `ct`/`vm`/`snap` fast-path**: Passing `-n <node>` (or a `<node>/<vmid>` `[aliases]` entry) and a numeric `<vmid>` to `ct` (`status`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `clone`, `backup`, `export`, `convert`, `migrate`, `template`, `resize`, `tag`, `mount`, `net`, `stats`, `wait`, `console`, `move-volume`, `pending`, `rm`), `vm` (`status`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `suspend`, `resume`, `reset`, `clone`, `backup`, `migrate`, `template`, `resize`, `tag`, `disk`, `net`, `cloudinit`, `pci`, `usb`, `stats`, `wait`, `console`, `move-disk`, `pending`, `agent`, `rm`), or `snap` (`ls`, `create`, `rollback`, `del`) skips preflight `/lxc`/`/qemu` listing and calls the guest endpoint directly.
- **Short-TTL guest cache**: For hostname-based batches, set `guest_cache_ttl = 15` (or `PVECTL_GUEST_CACHE_TTL=15`) to reuse discovered guest lists across rapid consecutive runs.
- **Raw stdout on exit 0**: Single-target execution (`table` or `plain`) writes guest `stdout` verbatim with zero table/tag framing and forwards guest `stderr` to `stderr`.
- **Exit code propagation**: Non-zero guest exit codes (and signaled QEMU guest-agent processes as `128 + signal`) propagate directly as `pvectl`'s process exit code after flushing output.
- **Connection reuse**: SSH `ControlMaster` multiplexing (`ssh_control_master = true`, `ssh_control_persist = 60`) reuses master sockets across concurrent/bursty probe batches on Unix hosts.

## :outbox_tray: QEMU Guest-Agent File Transfers (`push`/`pull --agent`)

For QEMU VMs running `qemu-guest-agent`, `pvectl push` and `pvectl pull` support SSH-free API transfers via `--agent` (and automatically fall back to guest-agent I/O for single-file transfers when SSH is unreachable and neither `--mkdir` nor `--mode` is requested):

- **`agent/file-write` limits & encoding**: UTF-8 text files without NUL bytes are sent directly with `encode=1` up to **61,440 bytes** (60 KiB). Binary files (or NUL-containing payloads) are base64-encoded client-side with `encode=0` up to **46,080 raw bytes** (45 KiB). Larger payloads fail fast with guidance to use SSH without `--agent`.
- **`agent/file-read` limits**: Proxmox `agent/file-read` reads up to **16 MiB**. If Proxmox reports `truncated: true`, `pvectl pull` fails with an explicit error instead of silently writing a truncated local file.
- **Single-file only**: `--agent` cannot be combined with `-r`/`--recursive` or used on LXC containers.

## :computer: Login Shells & Extra PATH (`exec -l` / `node exec -l`)

`-l`/`--login` wraps commands in `bash -lc` (`sh -lc` fallback), which sources `/etc/profile` and `~/.profile` (loading entries such as `/usr/local/bin` and `~/.local/bin`). Because the shell is **non-interactive**, default Debian/Ubuntu `~/.bashrc` files exit early (`case $- in *i*) ;; *) return;; esac`) and are **not** sourced.

Tool installers that append `PATH` only to `~/.bashrc` (such as `rustup`/`cargo` in `/root/.cargo/bin`, `nvm`, or `fnm`) are therefore missed by `-l`/`--login` alone. Use either:

- Repeatable `--path <DIR>` on `exec` or `node exec`:

```bash
pvectl exec -l --path /root/.cargo/bin vaultwarden -- cargo --version
pvectl node exec -l --path /root/.cargo/bin pve01 -- cargo --version
```

- Or move/export those `PATH` entries in `~/.profile` (or `/etc/profile.d/*.sh`).

## :scroll: Syslog History & Timeouts (`logs --since all`)

Passing `--since all` (or setting `[defaults].logs_since = "all"`) omits the `since` query parameter on `GET /nodes/{node}/syslog`, causing Proxmox VE to scan the full journal history.

On nodes with large journals (for example Proxmox VE 9 hosts), scanning the full journal can exceed the default `30s` request timeout. Prefer a bounded `--since` window (such as `--since 24h` or `--since 7d`), or raise `-t`/`--timeout` when you need full history:

```bash
pvectl logs --since 24h --level err
pvectl -t 120 logs --since all
```

## :shield: Failover, Multi-Cluster Fan-Out & Destructive Guards

- **Cluster failover**: `cluster`, `access`, `firewall`, `sdn`, `ceph`, and `storage defs` automatically fail over to healthy configured nodes with stderr warnings when the primary node is unreachable, unless `-n`/`--node` is explicitly pinned.
- **Multi-cluster `--all` fan-out**: `cluster status --all`, `cluster resources --all`, `cluster backup-schedule ls --all`, `cluster log --all`, `cluster ha [ls|groups [ls]] --all`, `cluster pool [ls|show <POOLID>] --all`, `cluster mapping pci|usb [ls] --all`, `cluster replication [ls] --all`, `cluster metrics [ls|show <ID>] --all`, `cluster notifications [targets|matchers] --all`, `cluster options [get] --all`, `access users|roles|acls|groups|domains [ls] --all`, `access token ls <USERID> --all`, `sdn zones|vnets [ls] --all`, `firewall rules|aliases|groups|ipset [ls] --all`, `firewall groups rules <GROUP> ls --all`, `firewall options [get] --all`, `firewall ipset entries <NAME> --all`, and `storage defs --all` aggregate deduplicated results across independent clusters and standalone nodes (mutually exclusive with `-n`/`--node`).
- **Destructive confirmation (`--force`/`--yes`)**: `ct rm`, `vm rm`, `ct mount rm`, `ct net rm`, `vm net rm`, `vm disk rm`, `vm pci rm`, `vm usb rm`, `storage rm`, `storage rm-def`, `storage prune-backups` (when `--dry-run` is not set), `templates prune` (when `--dry-run` is not set), `node disks wipe` (`wipedisk`), `node power reboot|shutdown`, `node net rm`, `cluster mapping rm`, `cluster backup-schedule rm`, `cluster ha rm`, `cluster pool rm`, `cluster replication rm` (use `--force-remove` to send Proxmox `force=1`), `cluster metrics rm`, `ceph pools rm`, `firewall rules rm`, `firewall aliases rm`, `firewall groups rm`, `firewall groups rules rm`, `firewall ipset rm` (use `--force-referenced` to send Proxmox `force=1`), `firewall ipset rm-entry`, `sdn zones rm`, `sdn vnets rm`, `access users rm`, `access roles rm`, `access groups rm`, and `access token rm` require `-f`/`--force` or `-y`/`--yes`.
