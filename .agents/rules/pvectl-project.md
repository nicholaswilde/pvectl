# pvectl Project Rules

- **Stack Constraints**: Use `clap` (`derive`/`env`), `tokio`, `reqwest` (`rustls-tls`), `keyring`, `comfy-table`, and `owo-colors`. Do not swap CLI, TLS, or async runtime crates without explicit approval.
- **Multi-Architecture**: Preserve cross-compilation compatibility via `cross` across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf`, `arm-unknown-linux-gnueabihf`, macOS, and Windows. Guard child-binary integration tests (`env!("CARGO_BIN_EXE_pvectl")`) with a `--version` preflight check.
- **Standard Stack Tools**:
  - Task runner: `task` (`Taskfile.yml`).
  - Secret safety: Never store or commit plaintext Proxmox API tokens or passwords. Resolve via `token_env` environment variables or OS keyring.
  - Profiles: Keep `[profile.release]` size-optimized (`opt-level = "z"`, `lto = true`, `strip = true`).
- **Configuration Synchronization**: When changing config schema in `src/config.rs`, update `assets/config.example.toml` and `docs/configuration.md`.
