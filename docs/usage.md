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
| `-t, --timeout <SECS>` | `PVECTL_TIMEOUT` | `30` | Request/operation timeout in seconds |
| `-k, --insecure` | `PVECTL_INSECURE` | `false` | Accept self-signed Proxmox TLS certificates |

## :keyboard: Commands

| Command | Description | Example |
| :--- | :--- | :--- |
| `ls` | List nodes, LXCs, and VMs | `pvectl ls --type lxc --status running` |
| `exec` | Execute commands on one or more guests | `pvectl exec --all --running -- uptime` |
| `ip` | Resolve primary IPv4/IPv6 address | `pvectl ip caddy --ipv6` |
| `ct` | Create and manage LXC containers (`create`, `start`, `stop`, `shutdown`, `restart`, `status`) | `pvectl ct create app01 --node pve04 --dry-run` |
| `vm` | Manage QEMU virtual machines (`start`, `stop`, `shutdown`, `restart`, `status`) | `pvectl vm shutdown k3s-node1` |
| `snap` | List, create, rollback, delete snapshots | `pvectl snap create 101 pre-upgrade` |
| `logs` | View and filter node syslog entries | `pvectl logs --since 1h --level warn --service pvedaemon` |
| `wake` | Wake an offline node via WoL | `pvectl wake pve03 --via pve04 --wait` |
| `templates` | List available LXC OS templates | `pvectl templates --storage local` |
| `init` | Write starter `.pvectl.toml` | `pvectl init` |
| `doctor` | Verify API tokens, TLS, and SSH | `pvectl doctor` |
| `completions` | Generate shell completions | `pvectl completions zsh` |
| `update` | Self-update from GitHub Releases | `pvectl update` |
