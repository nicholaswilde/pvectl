# Configuration

`pvectl` reads TOML configuration files. A starter template is provided in [`assets/config.example.toml`](https://github.com/nicholaswilde/pvectl/blob/main/assets/config.example.toml) or generated via `pvectl init`.

## :1234: Layered Precedence

Settings merge in order from highest to lowest priority:

1. **CLI flags** (`--output`, `--node`, `--concurrency`, `--timeout`, `--insecure`, `--config`)
2. **Environment variables** (`PVECTL_OUTPUT`, `PVECTL_NODE`, `PVECTL_CONCURRENCY`, `PVECTL_TIMEOUT`, `PVECTL_INSECURE`, `PVECTL_CONFIG`)
3. **Project-local file** (`.pvectl.toml` in the current directory)
4. **User global file** (`~/.config/pvectl/config.toml`)
5. **Built-in defaults** (`output = "table"`, `concurrency = 8`, `timeout_secs = 30`, `insecure = false`, `logs_since = "1h"`)

## :page_facing_up: Example `.pvectl.toml`

```toml
[defaults]
output = "table"
concurrency = 8
timeout_secs = 30
insecure = true
logs_since = "1h"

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
token_env = "PVE04_API_TOKEN"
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
```

## :key: Node Authentication Options

Each `[[nodes]]` entry resolves its Proxmox API token without storing plaintext secrets in config:

- `token_env`: Environment variable containing `user@realm!id=secret` or `PVEAPIToken=...`.
- `keyring_user`: Optional OS keyring account name under service `pvectl` (defaults to the node `name`). Use `pvectl auth set <node>` to store tokens in the OS keyring and `pvectl auth status` to inspect active sources.
