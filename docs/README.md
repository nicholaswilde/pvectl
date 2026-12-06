# :computer: pvectl

![GitHub tag (latest SemVer)](https://img.shields.io/github/v/tag/nicholaswilde/pvectl?style=for-the-badge)
[![ci](https://img.shields.io/github/actions/workflow/status/nicholaswilde/pvectl/ci.yml?label=ci&style=for-the-badge&branch=main&logo=github-actions)](https://github.com/nicholaswilde/pvectl/actions/workflows/ci.yml)
[![Coveralls](https://img.shields.io/coveralls/github/nicholaswilde/pvectl/main?style=for-the-badge&logo=coveralls)](https://coveralls.io/github/nicholaswilde/pvectl?branch=main)
[![task](https://img.shields.io/badge/Task-Enabled-brightgreen?style=for-the-badge&logo=task&logoColor=white)](https://taskfile.dev/#/)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg?style=for-the-badge)](../LICENSE)

A fast, agent-friendly Rust CLI for Proxmox VE—like `kubectl` or `hbctl`—for managing standalone and clustered Proxmox nodes, LXC containers, VMs, snapshots, logs, Wake-on-LAN, and parallel `pct exec` / SSH fan-out.

> [!WARNING]
> This project is currently in a `v0.X.X` development stage. Features and configurations are subject to change.

---

## :rocket:&nbsp; TL;DR

### :floppy_disk:&nbsp; Installation

```bash
# Homebrew
brew install nicholaswilde/homebrew-tap/pvectl
```

```powershell
# Scoop (Windows)
scoop bucket add nicholaswilde https://github.com/nicholaswilde/scoop-bucket
scoop install nicholaswilde/pvectl
```

```bash
# Cargo (from source)
cargo install --git https://github.com/nicholaswilde/pvectl
```

Debian/Ubuntu `.deb` packages are also published via [`nicholaswilde/apt`](https://nicholaswilde.io/apt) — see [Installation](https://nicholaswilde.io/pvectl/installation/).

### :wrench:&nbsp; Quick Start

```bash
pvectl init
export PVE04_API_TOKEN="root@pam!pvectl=xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
pvectl ls
pvectl exec --all --running -- uname -a
```

---

## :sparkles:&nbsp; Features

- **Multi-Node Aggregation:** Query standalone or clustered Proxmox VE nodes concurrently (`tokio::sync::Semaphore`).
- **Parallel Execution:** Fan out commands across LXC containers (`ssh ... pct exec`) and QEMU VMs (`/agent/exec` with SSH fallback).
- **LXC & VM Lifecycle:** Create LXC containers with `--dry-run` and idempotent `--bootstrap`, clone LXC/QEMU templates (`clone`), safely destroy guests (`rm --force/--yes`, `--purge`), and manage power state (`start`, `stop`, `shutdown`, `restart`, `status`) with optional `--wait` task polling.
- **Snapshots, Logs, Tasks & Storage:** Manage guest snapshots (`--wait`), filter node syslogs by severity/service, list node tasks (`--status`, `--errors`, `--limit`), inspect storage pools (`pvectl storage`), and list OS templates.
- **Wake-on-LAN:** Send native 102-byte UDP magic packets (or SSH relay fallback) and poll TCP `22` + `8006` readiness.
- **Secret Safety:** Resolve `PVEAPIToken` secrets from environment variables or OS keyring—never plaintext in config files.

---

## :books:&nbsp; Documentation

See the [documentation site](https://nicholaswilde.io/pvectl/) or browse [`docs/`](./):

- [About](about.md)
- [Installation](installation.md)
- [Usage](usage.md)
- [Configuration](configuration.md)
- [Security](security.md)
- [Contributing](CONTRIBUTING.md)

---

## :star:&nbsp; Contributing

See [Contributing](CONTRIBUTING.md).

---

## :sparkles:&nbsp; Code of Conduct

See [Code of Conduct](CODE_OF_CONDUCT.md).

---

## :balance_scale:&nbsp; License

[Apache License 2.0](../LICENSE)

---

## :pencil:&nbsp; Author

This project was started in 2026 by [Nicholas Wilde](https://github.com/nicholaswilde/).
