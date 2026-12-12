# Configuration

`pvectl` reads TOML configuration files. A starter template is provided in [`assets/config.example.toml`](https://github.com/nicholaswilde/pvectl/blob/main/assets/config.example.toml) or generated via `pvectl init`.

## :1234: Layered Precedence

Settings merge in order from highest to lowest priority:

1. **CLI flags** (`--output`, `--node`, `--concurrency`, `--timeout`, `--insecure`, `--config`)
2. **Environment variables** (`PVECTL_OUTPUT`, `PVECTL_NODE`, `PVECTL_CONCURRENCY`, `PVECTL_TIMEOUT`, `PVECTL_INSECURE`, `PVECTL_CONFIG`, `PVECTL_SSH_CONTROL_MASTER`, `PVECTL_SSH_CONTROL_PERSIST`, `PVECTL_GUEST_CACHE_TTL`, `PVECTL_TOKEN_ID`)
3. **Project-local file** (`.pvectl.toml` in the current directory)
4. **User global file** (`~/.config/pvectl/config.toml`)
5. **Built-in defaults** (`output = "table"`, `concurrency = 8`, `timeout_secs = 30`, `insecure = false`, `logs_since = "1h"`, `ssh_control_master = true`, `ssh_control_persist = 60`, `guest_cache_ttl = 0`)

## :page_facing_up: Example `.pvectl.toml`

```toml
[defaults]
output = "table"
concurrency = 8
timeout_secs = 30
insecure = true
logs_since = "1h"
# ssh_control_master = true
# ssh_control_persist = 60
# guest_cache_ttl = 15
# token_id = "root@pam!pvectl"

[lxc_defaults]
unprivileged = false
nesting = true
bridge = "vmbr0"
ip = "dhcp"
ip6 = "slaac"
template_match = "debian-13-standard"
# nameserver = "192.168.1.88 192.168.1.250"
# packages = ["openssh-server", "syncthing"]
# password_cmd = "pass show proxmox/lxc-default-password"
# ssh_public_keys = "~/.ssh/id_ed25519.pub"

[[nodes]]
name = "pve04"
api_url = "https://192.0.2.10:8006"
ssh_host = "pve04"
# token_id = "root@pam!pvectl"
token_env = "PVE04_API_TOKEN"
# token_cmd = "pass show proxmox/pve04-api-token"
insecure = true

[[nodes]]
name = "pve03"
api_url = "https://192.0.2.11:8006"
ssh_host = "pve03"
token_env = "PVE03_API_TOKEN"
mac = "aa:bb:cc:dd:ee:ff"
broadcast = "192.0.2.255"
wol_relay = "pve04"
insecure = true

# Optional guest target aliases (<node>/<vmid> or <node>/<name>)
# [aliases]
# homepage = "pve04/110"
# caddy = "pve04/caddy"
```

## :label: Guest Target Aliases

Map friendly target names to `<node>/<vmid>` or `<node>/<name>` in `[aliases]` to disambiguate duplicate hostnames across nodes without passing `-n` every time:

```toml
[aliases]
homepage = "pve04/110"
omv = "pve04/omv"
```

- **Supported commands**: `exec`, `push`, `pull`, `ip`, `ct`, `vm`, `snap`, and `resolve`.
- **Node override precedence**: Explicit `-n <node>` / `--node <node>` (or `PVECTL_NODE`) overrides alias node resolution when targeting a different node.
- **Validation**: `pvectl doctor` verifies `[aliases]` syntax (`<node>/<target>`) and warns when an alias references an unconfigured node.

## :electric_plug: SSH Connection Multiplexing

On Unix hosts, `pvectl` enables OpenSSH `ControlMaster=auto` socket reuse by default to avoid repeated SSH handshakes across bursty command batches:

- `ssh_control_master` (`PVECTL_SSH_CONTROL_MASTER`, default `true`): Enable or disable SSH multiplexing.
- `ssh_control_persist` (`PVECTL_SSH_CONTROL_PERSIST`, default `60`): Idle master socket lifetime in seconds (`0` disables persistence after exit).
- **Socket path**: Stored in a per-user `0700` runtime/temp directory using OpenSSH `%C` connection hashing.

## :card_index_dividers: Guest Metadata Cache

Set `guest_cache_ttl` (or `PVECTL_GUEST_CACHE_TTL`) to cache per-node LXC/QEMU guest lists across bursty target-resolution batches (default `0`, which disables caching; e.g. `15` for 15-second TTL).

- **Storage**: Per-user cache directory (`$XDG_CACHE_HOME/pvectl`, `~/.cache/pvectl`, or OS temp fallback) with `0700` permissions on Unix.
- **Invalidation & Refresh**: Lifecycle mutations (`ct`/`vm` create, start, stop, shutdown, restart, clone, restore, convert, rm) invalidate the node's cache, and a cache miss (`NotFound`) automatically refreshes once from the live API.

## :key: Node Authentication Options

Each `[[nodes]]` entry resolves its Proxmox API token without storing plaintext secrets in config in priority order (`token_env` -> OS keyring -> `token_cmd`):

- `token_id`: Optional `user@realm!tokenid` identifier combined with bare UUID secrets from `token_env`, OS keyring, or `token_cmd` (full `user@realm!tokenid=secret` and `PVEAPIToken=...` values continue to work unchanged). Can also be set globally under `[defaults]` or via `PVECTL_TOKEN_ID` as a fallback, with per-node `[[nodes]].token_id` taking precedence.
- `token_env`: Environment variable containing `user@realm!id=secret`, `PVEAPIToken=...`, or a bare secret when `token_id` is set.
- `keyring_user`: Optional OS keyring account name under service `pvectl` (defaults to the node `name`). Use `pvectl auth set <node>` to store tokens in the OS keyring and `pvectl auth status` to inspect active sources.
- `token_cmd`: Optional local shell command whose first non-empty stdout line supplies the token (useful for `pass`, `op`, or `sops` in non-interactive cron/systemd/subshell environments where env vars and unlocked keyrings are unavailable).
