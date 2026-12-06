# pvectl

![GitHub tag (latest SemVer)](https://img.shields.io/github/v/tag/nicholaswilde/pvectl?style=for-the-badge)
[![ci](https://img.shields.io/github/actions/workflow/status/nicholaswilde/pvectl/ci.yml?label=ci&style=for-the-badge&branch=main&logo=github-actions)](https://github.com/nicholaswilde/pvectl/actions/workflows/ci.yml)
[![Coveralls](https://img.shields.io/coveralls/github/nicholaswilde/pvectl/main?style=for-the-badge&logo=coveralls)](https://coveralls.io/github/nicholaswilde/pvectl?branch=main)
[![task](https://img.shields.io/badge/Task-Enabled-brightgreen?style=for-the-badge&logo=task&logoColor=white)](https://taskfile.dev/#/)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg?style=for-the-badge)](https://github.com/nicholaswilde/pvectl/blob/main/LICENSE)

A fast, agent-friendly Rust CLI for Proxmox VE for managing standalone and clustered Proxmox nodes, LXC containers, VMs, snapshots, logs, Wake-on-LAN, and parallel `pct exec` / SSH fan-out.

!!! warning
    This project is currently in a `v0.X.X` development stage. Features and configurations are subject to change.

## Quick Start

```bash
pvectl init
export PVE04_API_TOKEN="root@pam!pvectl=xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
pvectl doctor
pvectl ls
```
