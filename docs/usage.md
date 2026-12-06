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
| `ls` | List nodes, LXCs, and VMs | `pvectl ls --type lxc --status running` |
| `exec` | Execute commands or local scripts on one or more guests (`--cwd`, `--env`, `--script`, `--running` for single-target or fan-out, `--fuzzy` for single-target, `--stream` with unbounded default timeout unless `-t`/`--timeout` is set, `--stdin`) | `pvectl exec --cwd /opt/app --env FOO=bar --stream home_assistant -- make build` |
| `push` | Copy local file(s) or directories into a guest (`--mkdir`, `-r`/`--recursive`, `--mode`/`--perms` octal permissions) | `pvectl push -r --mkdir ./conf.d/ caddy:/etc/traefik/conf.d/` |
| `pull` | Copy a file or directory (`-r`/`--recursive`) from a guest to the local machine | `pvectl pull -r caddy:/etc/traefik/conf.d ./conf.d` |
| `ip` | Resolve primary IPv4/IPv6 address (`--running`, `--fuzzy`) | `pvectl ip caddy --ipv6` |
| `resolve` | Resolve a guest target (VMID or hostname) to its owning node and metadata (`--type lxc\|vm`, `--running`, `--fuzzy`, `--with-ip`) | `pvectl resolve --type lxc --running --fuzzy --with-ip home_assistant -o json` |
| `ct` | Create, clone, export, destroy, configure, and manage LXC containers (`create`, `clone`, `export`, `rm`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `status`; `--wait`, `--force`/`--yes`, `--purge`; `ct create` supports auto-VMID, arch-aware template resolution, `--nameserver`/`--ip`/`--gw`/`--pin-dhcp`, `--password-cmd`/`--ssh-public-keys`, `--packages`, `--bootstrap`, `--no-rollback`; `ct export` checks active `vzdump` tasks and exports via `vzdump --mode stop`) | `pvectl -n pve04 ct create web01 --pin-dhcp --bootstrap` |
| `vm` | Clone, destroy, configure, and manage QEMU virtual machines (`clone`, `rm`, `config`, `set`, `start`, `stop`, `shutdown`, `restart`, `status`; `--wait`, `--force`/`--yes`, `--purge`) | `pvectl vm shutdown k3s-node1 --wait` |
| `node` | Manage Proxmox host nodes (`exec` with `--all`/`--stream`/`--stdin`, `push` with `--all`/`--mkdir`/`-r`/`-m`, `pull` with `-r`, and API-backed `usb`) | `pvectl node usb -o json` |
| `cluster` | Inspect Proxmox cluster quorum state and member votes (`status`) | `pvectl cluster status -o json` |
| `snap` | List, create, rollback, delete snapshots (`--wait` on mutating ops) | `pvectl snap create 101 pre-upgrade --wait` |
| `logs` | View and filter node syslog entries (defaults to `--since 1h`; pass `--since all` for full history) | `pvectl logs --since 1h --level warn --service pvedaemon` |
| `tasks` | List recent, running, or failed node tasks | `pvectl tasks --errors --limit 25` |
| `storage` | Inspect node storage pools and capacity | `pvectl storage --active --content images` |
| `wake` | Wake an offline node via WoL (`--wait` also checks cluster quorum) | `pvectl wake pve03 --via pve04 --wait` |
| `templates` | List (`ls`) or rebuild/sanitize (`refresh`) LXC OS templates with active `vzdump` lock check and guaranteed builder cleanup | `pvectl templates refresh --node pve04` |
| `init` | Write starter `.pvectl.toml` | `pvectl init` |
| `auth` | Manage OS keyring API tokens (`set`, `rm`, `status`) | `pvectl auth status` |
| `doctor` | Verify API tokens, TLS, and SSH | `pvectl doctor` |
| `completions` | Generate shell completions | `pvectl completions zsh` |
| `update` | Self-update from GitHub Releases | `pvectl update` |
