# About

`pvectl` is a fast, single-binary Rust CLI for Proxmox VE built for operators and automation agents managing both standalone hosts and multi-node clusters.

## :sparkles: Features

- **Unified Inventory (`pvectl ls`):** Aggregates nodes, LXC containers, and QEMU VMs across independent or clustered Proxmox hosts in parallel.
- **Parallel Command Execution (`pvectl exec`):** Runs commands on a single guest or fans out with `--all`, `--match <GLOB>`, and `--running`, using `pct exec` over SSH for LXC and `/agent/exec` (with SSH fallback) for QEMU VMs.
- **Guest Lifecycle & Scaffolding (`pvectl ct`, `pvectl vm`):** Generates reproducible `pct create` commands (`--dry-run`, `--bootstrap`) and controls LXC container and QEMU VM power state (`start`, `stop`, `shutdown`, `restart`, `status`).
- **Snapshots & Logs (`pvectl snap`, `pvectl logs`):** Lists, creates, rolls back, and deletes snapshots; filters node syslog streams by severity (`err`, `warn`, `info`) and service tag.
- **Wake-on-LAN (`pvectl wake`):** Validates MACs, sends 102-byte magic packets natively or through an SSH relay, and polls TCP `22` and `8006` readiness.
- **Agent-Friendly Output:** Supports `table`, `json`, and `plain` output modes with deterministic exit codes.
