# Security

## :lock: API Token Storage

`pvectl` never requires plaintext secrets inside `.pvectl.toml` or `~/.config/pvectl/config.toml`. API tokens are resolved in the following order per node:

1. **Environment Variable (`token_env`):** Reads the named variable (e.g., `PVE04_API_TOKEN="root@pam!pvectl=<secret>"`). Both raw `user@realm!id=secret` and `PVEAPIToken=...` forms are accepted, or a bare UUID secret when `token_id = "user@realm!tokenid"` is configured in `[defaults]`, via `PVECTL_TOKEN_ID`, or per node on `[[nodes]]` (with per-node `token_id` taking precedence).
2. **OS Keyring:** Falls back to the system keyring under service `pvectl` and account `node.keyring_user` (or `node.name`).
3. **Command (`token_cmd`):** Optional local shell command whose first non-empty stdout line supplies the token (or bare UUID secret when `token_id` is set).

### :key: Managing OS Keyring Tokens (`pvectl auth`)

Use `pvectl auth` to store, inspect, and remove OS keyring tokens without passing secrets on the command line:

- **`pvectl auth set <node>`**: Reads the API token via a hidden interactive terminal prompt (or `--stdin` for scripted pipes—never accepted as a CLI argument), validates it, and stores it under service `pvectl`.
- **`pvectl auth status`**: Reports token resolution status per configured node (`env`, `keyring`, `invalid`, or `missing`) without printing or logging secret values.
- **`pvectl auth rm <node>`** (aliases `delete`, `del`): Removes the node's entry from the OS keyring.

## :shield: TLS Verification

Self-signed Proxmox VE certificates can be accepted per node (`insecure = true` under `[[nodes]]`), globally in `[defaults]`, or via `--insecure` / `PVECTL_INSECURE=true`.
