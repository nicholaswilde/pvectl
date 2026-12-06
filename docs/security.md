# Security

## :lock: API Token Storage

`pvectl` never requires plaintext secrets inside `.pvectl.toml` or `~/.config/pvectl/config.toml`. API tokens are resolved in the following order per node:

1. **Environment Variable (`token_env`):** Reads the named variable (e.g., `PVE04_API_TOKEN="root@pam!pvectl=<secret>"`). Both raw `user@realm!id=secret` and `PVEAPIToken=...` forms are accepted.
2. **OS Keyring:** Falls back to the system keyring under service `pvectl` and account `node.keyring_user` (or `node.name`).

## :shield: TLS Verification

Self-signed Proxmox VE certificates can be accepted per node (`insecure = true` under `[[nodes]]`), globally in `[defaults]`, or via `--insecure` / `PVECTL_INSECURE=true`.
