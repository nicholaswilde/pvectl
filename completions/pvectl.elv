
use builtin;
use str;

set edit:completion:arg-completer[pvectl] = {|@words|
    fn spaces {|n|
        builtin:repeat $n ' ' | str:join ''
    }
    fn cand {|text desc|
        edit:complex-candidate $text &display=$text' '(spaces (- 14 (wcswidth $text)))$desc
    }
    var command = 'pvectl'
    for word $words[1..-1] {
        if (str:has-prefix $word '-') {
            break
        }
        set command = $command';'$word
    }
    var completions = [
        &'pvectl'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand -V 'Print version'
            cand --version 'Print version'
            cand ls 'List nodes, LXC containers, and QEMU VMs across configured nodes'
            cand exec 'Execute a command on a single guest or fan out in parallel'
            cand push 'Copy local file(s) or directories into a guest (LXC via pct push, QEMU via SSH)'
            cand pull 'Copy a file or directory from a guest to the local machine (LXC via pct pull, QEMU via SSH)'
            cand ip 'Resolve and print a guest''s primary IP address'
            cand resolve 'Resolve a guest target (VMID or hostname) to its owning node and metadata'
            cand ct 'Create and manage LXC containers'
            cand vm 'Manage QEMU virtual machines'
            cand node 'Manage and run commands on Proxmox host nodes'
            cand cluster 'Inspect Proxmox cluster quorum, status, metrics, and day-2 operations'
            cand ceph 'Inspect Ceph health, status, pools, OSDs, and monitors'
            cand firewall 'Manage Proxmox cluster, node, and guest firewall rules, aliases, and security groups'
            cand sdn 'Manage Proxmox Software-Defined Networking (SDN) zones, vnets, and apply'
            cand access 'Manage Proxmox RBAC users, roles, and ACLs'
            cand snap 'Manage guest snapshots'
            cand logs 'Fetch and filter node syslog entries'
            cand tasks 'List recent, running, or failed node tasks'
            cand storage 'Inspect node storage pools and capacity across configured nodes'
            cand wake 'Wake an offline node via Wake-on-LAN and poll readiness'
            cand templates 'List, upload, prune, or refresh LXC OS templates across nodes and storages'
            cand init 'Write a starter .pvectl.toml configuration file'
            cand auth 'Manage Proxmox API tokens in the OS keyring'
            cand doctor 'Verify Proxmox API reachability, tokens, and SSH connectivity'
            cand completions 'Generate shell autocompletions script'
            cand man 'Generate UNIX roff man page'
            cand update 'Self-update pvectl from GitHub Releases'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ls'= {
            cand --type 'Filter by resource type'
            cand --status 'Filter by status'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;exec'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand --type 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)'
            cand --cwd 'Working directory inside the guest before running the command'
            cand --env 'Environment variable to set inside the guest (KEY=VAL, repeatable)'
            cand --script 'Local script file to execute on the guest(s)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests'
            cand --running 'Restrict target resolution or fan-out to running guests'
            cand --fuzzy 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
            cand --stream 'Stream stdout/stderr directly to the terminal (single-target only; defaults timeout to 0 unless -t/--timeout is set)'
            cand --stdin 'Forward stdin to the remote command (single-target only)'
            cand -l 'Run inside a login shell so profile PATH (e.g. /usr/local/bin, ~/.local/bin) and environment are loaded'
            cand --login 'Run inside a login shell so profile PATH (e.g. /usr/local/bin, ~/.local/bin) and environment are loaded'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;push'= {
            cand -m 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)'
            cand --mode 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)'
            cand --perms 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)'
            cand --type 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --mkdir 'Create missing remote parent directories before copying'
            cand -r 'Copy directories recursively'
            cand --recursive 'Copy directories recursively'
            cand --running 'Restrict target resolution to running guests'
            cand --fuzzy 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
            cand --agent 'Transfer directly via Proxmox QEMU guest agent API (no SSH; single-file QEMU VMs only)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;pull'= {
            cand --type 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -r 'Copy directories recursively'
            cand --recursive 'Copy directories recursively'
            cand --running 'Restrict target resolution to running guests'
            cand --fuzzy 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
            cand --agent 'Transfer directly via Proxmox QEMU guest agent API (no SSH; single-file QEMU VMs only)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ip'= {
            cand --type 'Filter or fast-path by guest type (`--type lxc` with `-n <node>` and numeric `<vmid>` resolves IP via `pct exec` without API calls)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --ipv6 'Print IPv6 address instead of IPv4'
            cand --running 'Restrict target resolution to running guests'
            cand --fuzzy 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;resolve'= {
            cand --type 'Filter resolution by guest type'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --running 'Restrict target resolution to running guests'
            cand --fuzzy 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
            cand --with-ip 'Also fetch the guest''s primary IP address (defaults to IPv4 unless --ipv6 is set)'
            cand --ipv4 'Select IPv4 address only (default for --with-ip; implies --with-ip)'
            cand --ipv6 'Select IPv6 address only (implies --with-ip)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand create 'Create an LXC container (use --dry-run to preview commands)'
            cand start 'Start an LXC container (or multiple with --all / --match)'
            cand stop 'Stop an LXC container (or multiple with --all / --match)'
            cand shutdown 'Gracefully shut down an LXC container (or multiple with --all / --match)'
            cand restart 'Restart an LXC container (or multiple with --all / --match)'
            cand status 'Inspect LXC container status'
            cand config 'Inspect LXC container configuration'
            cand set 'Update LXC container configuration keys (key=value...)'
            cand clone 'Clone an LXC container or template'
            cand export 'Export an existing LXC container as an OS template (with vzdump lock check)'
            cand backup 'Create a vzdump backup archive for an LXC container'
            cand restore 'Restore an LXC container from a vzdump backup archive'
            cand convert 'Convert an LXC container between privileged and unprivileged modes'
            cand migrate 'Migrate an LXC container to another cluster node'
            cand template 'Convert an LXC container into a template'
            cand resize 'Resize an LXC container disk (e.g. `rootfs +10G`)'
            cand tag 'Manage semicolon-delimited tags on an LXC container'
            cand mount 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)'
            cand net 'Manage LXC container network interfaces (`net0`, `net1`, ...)'
            cand stats 'Show RRD resource usage stats for an LXC container'
            cand wait 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
            cand console 'Print the Proxmox web UI console URL for an LXC container'
            cand move-volume 'Move an LXC container volume to another storage or container'
            cand pending 'Show pending configuration changes awaiting reboot'
            cand rm 'Destroy (remove) an LXC container (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;create'= {
            cand --vmid 'Explicit container VMID (auto-allocated via cluster/nextid if omitted)'
            cand --template 'Template volid or partial match (auto-resolves newest matching volid; defaults to lxc_defaults.template_match)'
            cand --storage 'Rootfs storage pool'
            cand --memory 'Memory in MiB'
            cand --cores 'CPU cores'
            cand --rootfs-gb 'Rootfs size in GiB'
            cand --bridge 'Network bridge'
            cand --nameserver 'DNS nameserver(s) (passed to `pct create --nameserver`)'
            cand --dns 'DNS nameserver(s) (passed to `pct create --nameserver`)'
            cand --ip 'Static IPv4/IPv6 CIDR (e.g. `192.168.1.50/24`) or `dhcp`'
            cand --gw 'Default gateway IP address (used with static `--ip` or `--pin-dhcp`)'
            cand --password-cmd 'Command run locally whose first stdout line sets the container root password'
            cand --ssh-public-keys 'Local SSH public keys file uploaded for container root access'
            cand --packages 'Packages to install during bootstrap (space- or comma-separated; implies `--bootstrap`)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --pin-dhcp 'Acquire a DHCP lease on start and pin it as a static IP via `pct set --net0`'
            cand --dry-run 'Print generated pct create / bootstrap commands without executing'
            cand --bootstrap 'Run idempotent post-create bootstrap (openssh-server, syncthing, purge cloud-init)'
            cand --no-rollback 'Keep the partial container instead of stopping and purging it on create/bootstrap failure'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;start'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests of this type'
            cand --wait 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;stop'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests of this type'
            cand --wait 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;shutdown'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests of this type'
            cand --wait 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;restart'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests of this type'
            cand --wait 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;status'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;config'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;set'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;clone'= {
            cand --name 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)'
            cand --hostname 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)'
            cand --newid 'VMID for the cloned guest (auto-allocated via cluster/nextid if omitted)'
            cand --target 'Target Proxmox node for the clone'
            cand --storage 'Target storage pool for a full clone'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --full 'Create a full independent copy instead of a linked clone'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;export'= {
            cand --dest 'Destination template filename (extension auto-appended if omitted)'
            cand --compress 'Compression format passed to vzdump'
            cand --dumpdir 'Target template cache directory on the Proxmox host'
            cand --storage 'Proxmox storage name to refresh after export'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --force 'Overwrite destination template if it already exists'
            cand --dry-run 'Preview commands without executing vzdump'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;backup'= {
            cand --storage 'Target backup storage pool (Proxmox default when omitted)'
            cand --compress 'Compression format passed to vzdump'
            cand --mode 'Backup mode passed to vzdump'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox backup task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;restore'= {
            cand --storage 'Target rootfs storage pool'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --privileged 'Restore as a privileged container (unprivileged=0)'
            cand --unprivileged 'Restore as an unprivileged container (unprivileged=1)'
            cand --force 'Overwrite an existing container with the same VMID'
            cand --wait 'Wait for the Proxmox restore task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;convert'= {
            cand --backup-storage 'Storage pool used for the temporary vzdump backup archive'
            cand --target-storage 'Rootfs storage pool for the restored container (defaults to lxc_defaults.storage)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --privileged 'Convert container to privileged (unprivileged=0)'
            cand --unprivileged 'Convert container to unprivileged (unprivileged=1)'
            cand --dry-run 'Preview conversion plan without mutating the container'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;migrate'= {
            cand --to 'Destination cluster node name'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --online 'Perform online/live migration (QEMU: online=1; LXC: restart=1)'
            cand --restart 'Perform online/live migration (QEMU: online=1; LXC: restart=1)'
            cand --wait 'Wait for the Proxmox migration task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;template'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;resize'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;tag'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Add one or more tags while preserving existing tags'
            cand rm 'Remove one or more tags while preserving remaining tags'
            cand set 'Replace all tags on the guest (or clear all tags with --clear)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;tag;add'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;tag;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;tag;set'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --clear 'Clear all tags from the guest'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;tag;help'= {
            cand add 'Add one or more tags while preserving existing tags'
            cand rm 'Remove one or more tags while preserving remaining tags'
            cand set 'Replace all tags on the guest (or clear all tags with --clear)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;tag;help;add'= {
        }
        &'pvectl;ct;tag;help;rm'= {
        }
        &'pvectl;ct;tag;help;set'= {
        }
        &'pvectl;ct;tag;help;help'= {
        }
        &'pvectl;ct;mount'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)'
            cand rm 'Remove an LXC container mountpoint (`mp0`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;mount;add'= {
            cand --volume 'Storage volume (e.g. ''local-lvm:10'') or host bind-mount path (e.g. ''/mnt/data'')'
            cand --mp 'Container mount path (e.g. ''/mnt/data'')'
            cand --path 'Container mount path (e.g. ''/mnt/data'')'
            cand --backup 'Include mountpoint in backups (`true` or `false`)'
            cand --extra 'Additional comma-separated mount options (e.g. ''acl=1,replicate=0'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --ro 'Mount read-only'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;mount;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive mountpoint removal (required safety guard)'
            cand -y 'Confirm destructive mountpoint removal (required safety guard)'
            cand --force 'Confirm destructive mountpoint removal (required safety guard)'
            cand --yes 'Confirm destructive mountpoint removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;mount;help'= {
            cand add 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)'
            cand rm 'Remove an LXC container mountpoint (`mp0`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;mount;help;add'= {
        }
        &'pvectl;ct;mount;help;rm'= {
        }
        &'pvectl;ct;mount;help;help'= {
        }
        &'pvectl;ct;net'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Add or update a guest network interface (`net0`, `net1`, ...)'
            cand rm 'Remove a guest network interface (`net0`, `net1`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;net;add'= {
            cand --bridge 'Host bridge name (e.g. ''vmbr0'')'
            cand --model 'NIC model for QEMU (default ''virtio'') or LXC type'
            cand --name 'LXC interface name (default `eth<idx>`)'
            cand --mac 'MAC address'
            cand --ip 'LXC IPv4 CIDR or ''dhcp'''
            cand --gw 'LXC IPv4 gateway'
            cand --tag 'VLAN tag'
            cand --extra 'Additional comma-separated interface options'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --firewall 'Enable Proxmox firewall on interface'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;net;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive network interface removal (required safety guard)'
            cand -y 'Confirm destructive network interface removal (required safety guard)'
            cand --force 'Confirm destructive network interface removal (required safety guard)'
            cand --yes 'Confirm destructive network interface removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;net;help'= {
            cand add 'Add or update a guest network interface (`net0`, `net1`, ...)'
            cand rm 'Remove a guest network interface (`net0`, `net1`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;net;help;add'= {
        }
        &'pvectl;ct;net;help;rm'= {
        }
        &'pvectl;ct;net;help;help'= {
        }
        &'pvectl;ct;stats'= {
            cand --timeframe 'RRD aggregation timeframe'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;wait'= {
            cand --status 'Target guest status to wait for'
            cand --port 'Wait until TCP port(s) on the guest are accepting connections (repeatable)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --ip 'Wait for a non-loopback primary IP address to be assigned'
            cand --ready 'Wait for guest readiness (LXC: pct exec; QEMU: guest-agent ping with SSH fallback)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;console'= {
            cand --console-type 'Proxmox web console viewer type'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;move-volume'= {
            cand --storage 'Target storage pool name'
            cand --target-vmid 'Optional target container VMID to reassign the volume to'
            cand --target-volume 'Optional target volume slot on `--target-vmid`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --delete 'Delete the original volume after moving'
            cand --wait 'Wait for the move task to complete'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;pending'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Show all config keys, not just entries with pending or deleted changes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive guest removal (required safety guard)'
            cand -y 'Confirm destructive guest removal (required safety guard)'
            cand --force 'Confirm destructive guest removal (required safety guard)'
            cand --yes 'Confirm destructive guest removal (required safety guard)'
            cand --purge 'Also remove guest from backup jobs, HA, and other configurations'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;help'= {
            cand create 'Create an LXC container (use --dry-run to preview commands)'
            cand start 'Start an LXC container (or multiple with --all / --match)'
            cand stop 'Stop an LXC container (or multiple with --all / --match)'
            cand shutdown 'Gracefully shut down an LXC container (or multiple with --all / --match)'
            cand restart 'Restart an LXC container (or multiple with --all / --match)'
            cand status 'Inspect LXC container status'
            cand config 'Inspect LXC container configuration'
            cand set 'Update LXC container configuration keys (key=value...)'
            cand clone 'Clone an LXC container or template'
            cand export 'Export an existing LXC container as an OS template (with vzdump lock check)'
            cand backup 'Create a vzdump backup archive for an LXC container'
            cand restore 'Restore an LXC container from a vzdump backup archive'
            cand convert 'Convert an LXC container between privileged and unprivileged modes'
            cand migrate 'Migrate an LXC container to another cluster node'
            cand template 'Convert an LXC container into a template'
            cand resize 'Resize an LXC container disk (e.g. `rootfs +10G`)'
            cand tag 'Manage semicolon-delimited tags on an LXC container'
            cand mount 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)'
            cand net 'Manage LXC container network interfaces (`net0`, `net1`, ...)'
            cand stats 'Show RRD resource usage stats for an LXC container'
            cand wait 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
            cand console 'Print the Proxmox web UI console URL for an LXC container'
            cand move-volume 'Move an LXC container volume to another storage or container'
            cand pending 'Show pending configuration changes awaiting reboot'
            cand rm 'Destroy (remove) an LXC container (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;help;create'= {
        }
        &'pvectl;ct;help;start'= {
        }
        &'pvectl;ct;help;stop'= {
        }
        &'pvectl;ct;help;shutdown'= {
        }
        &'pvectl;ct;help;restart'= {
        }
        &'pvectl;ct;help;status'= {
        }
        &'pvectl;ct;help;config'= {
        }
        &'pvectl;ct;help;set'= {
        }
        &'pvectl;ct;help;clone'= {
        }
        &'pvectl;ct;help;export'= {
        }
        &'pvectl;ct;help;backup'= {
        }
        &'pvectl;ct;help;restore'= {
        }
        &'pvectl;ct;help;convert'= {
        }
        &'pvectl;ct;help;migrate'= {
        }
        &'pvectl;ct;help;template'= {
        }
        &'pvectl;ct;help;resize'= {
        }
        &'pvectl;ct;help;tag'= {
            cand add 'Add one or more tags while preserving existing tags'
            cand rm 'Remove one or more tags while preserving remaining tags'
            cand set 'Replace all tags on the guest (or clear all tags with --clear)'
        }
        &'pvectl;ct;help;tag;add'= {
        }
        &'pvectl;ct;help;tag;rm'= {
        }
        &'pvectl;ct;help;tag;set'= {
        }
        &'pvectl;ct;help;mount'= {
            cand add 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)'
            cand rm 'Remove an LXC container mountpoint (`mp0`, ...)'
        }
        &'pvectl;ct;help;mount;add'= {
        }
        &'pvectl;ct;help;mount;rm'= {
        }
        &'pvectl;ct;help;net'= {
            cand add 'Add or update a guest network interface (`net0`, `net1`, ...)'
            cand rm 'Remove a guest network interface (`net0`, `net1`, ...)'
        }
        &'pvectl;ct;help;net;add'= {
        }
        &'pvectl;ct;help;net;rm'= {
        }
        &'pvectl;ct;help;stats'= {
        }
        &'pvectl;ct;help;wait'= {
        }
        &'pvectl;ct;help;console'= {
        }
        &'pvectl;ct;help;move-volume'= {
        }
        &'pvectl;ct;help;pending'= {
        }
        &'pvectl;ct;help;rm'= {
        }
        &'pvectl;ct;help;help'= {
        }
        &'pvectl;vm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand create 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)'
            cand start 'Start a QEMU VM (or multiple with --all / --match)'
            cand stop 'Force-stop a QEMU VM (or multiple with --all / --match)'
            cand shutdown 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)'
            cand restart 'Reboot a QEMU VM (or multiple with --all / --match)'
            cand suspend 'Suspend a running QEMU VM'
            cand resume 'Resume a suspended QEMU VM'
            cand reset 'Hard-reset a running QEMU VM (requires --force/--yes)'
            cand status 'Inspect QEMU VM status'
            cand config 'Inspect QEMU VM configuration'
            cand set 'Update QEMU VM configuration keys (key=value...)'
            cand clone 'Clone a QEMU VM or template'
            cand backup 'Create a vzdump backup archive for a QEMU VM'
            cand restore 'Restore a QEMU VM from a vzdump backup archive'
            cand migrate 'Migrate a QEMU VM to another cluster node'
            cand template 'Convert a QEMU VM into a template'
            cand resize 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)'
            cand tag 'Manage semicolon-delimited tags on a QEMU VM'
            cand disk 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)'
            cand net 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)'
            cand cloudinit 'Configure QEMU VM Cloud-Init settings'
            cand pci 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)'
            cand usb 'Manage QEMU VM USB passthrough devices (`usb0`, ...)'
            cand stats 'Show RRD resource usage stats for a QEMU VM'
            cand wait 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
            cand console 'Print the Proxmox web UI console URL for a QEMU VM'
            cand move-disk 'Move a QEMU VM disk to another storage or VM'
            cand pending 'Show pending configuration changes awaiting reboot'
            cand agent 'Query or control the QEMU guest agent'
            cand rm 'Destroy (remove) a QEMU VM (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;create'= {
            cand --vmid 'Explicit VMID (auto-allocated via cluster/nextid if omitted)'
            cand --memory 'Memory in MiB'
            cand --cores 'CPU cores per socket'
            cand --sockets 'CPU sockets'
            cand --ostype 'Proxmox guest OS type (e.g. ''l26'', ''win11'')'
            cand --scsihw 'SCSI controller model'
            cand --storage 'Primary disk storage pool (creates scsi0=<storage>:<disk_gb> when set)'
            cand --disk-gb 'Primary disk size in GiB when --storage is set (0 to skip disk)'
            cand --bridge 'Network bridge (creates net0=virtio,bridge=<bridge> when set)'
            cand --iso 'ISO volume ID or spec for CD-ROM drive ide2 (e.g. ''local:iso/debian.iso'')'
            cand --set 'Extra Proxmox QEMU config key=value pairs (repeatable)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --no-agent 'Disable QEMU guest agent (enabled by default)'
            cand --start 'Start VM immediately after creation'
            cand --wait 'Wait for the Proxmox create task to complete (bounded by --timeout)'
            cand --dry-run 'Print planned VM creation payload without creating the VM'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;start'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests of this type'
            cand --wait 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;stop'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests of this type'
            cand --wait 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;shutdown'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests of this type'
            cand --wait 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;restart'= {
            cand --match 'Glob pattern matching guest hostname (e.g. ''web-*'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all discovered guests of this type'
            cand --wait 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;suspend'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;resume'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;reset'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -f 'Confirm destructive hard reset (required safety guard)'
            cand -y 'Confirm destructive hard reset (required safety guard)'
            cand --force 'Confirm destructive hard reset (required safety guard)'
            cand --yes 'Confirm destructive hard reset (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;status'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;config'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;set'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;clone'= {
            cand --name 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)'
            cand --hostname 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)'
            cand --newid 'VMID for the cloned guest (auto-allocated via cluster/nextid if omitted)'
            cand --target 'Target Proxmox node for the clone'
            cand --storage 'Target storage pool for a full clone'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --full 'Create a full independent copy instead of a linked clone'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;backup'= {
            cand --storage 'Target backup storage pool (Proxmox default when omitted)'
            cand --compress 'Compression format passed to vzdump'
            cand --mode 'Backup mode passed to vzdump'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox backup task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;restore'= {
            cand --storage 'Target disk storage pool'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --force 'Overwrite an existing VM with the same VMID'
            cand --start 'Start VM immediately after restore'
            cand --wait 'Wait for the Proxmox restore task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;migrate'= {
            cand --to 'Destination cluster node name'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --online 'Perform online/live migration (QEMU: online=1; LXC: restart=1)'
            cand --restart 'Perform online/live migration (QEMU: online=1; LXC: restart=1)'
            cand --wait 'Wait for the Proxmox migration task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;template'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;resize'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;tag'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Add one or more tags while preserving existing tags'
            cand rm 'Remove one or more tags while preserving remaining tags'
            cand set 'Replace all tags on the guest (or clear all tags with --clear)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;tag;add'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;tag;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;tag;set'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --clear 'Clear all tags from the guest'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;tag;help'= {
            cand add 'Add one or more tags while preserving existing tags'
            cand rm 'Remove one or more tags while preserving remaining tags'
            cand set 'Replace all tags on the guest (or clear all tags with --clear)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;tag;help;add'= {
        }
        &'pvectl;vm;tag;help;rm'= {
        }
        &'pvectl;vm;tag;help;set'= {
        }
        &'pvectl;vm;tag;help;help'= {
        }
        &'pvectl;vm;disk'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)'
            cand rm 'Remove (detach) a virtual disk from a QEMU VM'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;disk;add'= {
            cand --storage 'Target storage pool ID (e.g. ''local-lvm'')'
            cand --size 'Disk size in GiB'
            cand --format 'Disk image format (e.g. ''raw'', ''qcow2'')'
            cand --extra 'Additional comma-separated disk options (e.g. ''discard=on,ssd=1'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;disk;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive disk removal (required safety guard)'
            cand -y 'Confirm destructive disk removal (required safety guard)'
            cand --force 'Confirm destructive disk removal (required safety guard)'
            cand --yes 'Confirm destructive disk removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;disk;help'= {
            cand add 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)'
            cand rm 'Remove (detach) a virtual disk from a QEMU VM'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;disk;help;add'= {
        }
        &'pvectl;vm;disk;help;rm'= {
        }
        &'pvectl;vm;disk;help;help'= {
        }
        &'pvectl;vm;net'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Add or update a guest network interface (`net0`, `net1`, ...)'
            cand rm 'Remove a guest network interface (`net0`, `net1`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;net;add'= {
            cand --bridge 'Host bridge name (e.g. ''vmbr0'')'
            cand --model 'NIC model for QEMU (default ''virtio'') or LXC type'
            cand --name 'LXC interface name (default `eth<idx>`)'
            cand --mac 'MAC address'
            cand --ip 'LXC IPv4 CIDR or ''dhcp'''
            cand --gw 'LXC IPv4 gateway'
            cand --tag 'VLAN tag'
            cand --extra 'Additional comma-separated interface options'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --firewall 'Enable Proxmox firewall on interface'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;net;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive network interface removal (required safety guard)'
            cand -y 'Confirm destructive network interface removal (required safety guard)'
            cand --force 'Confirm destructive network interface removal (required safety guard)'
            cand --yes 'Confirm destructive network interface removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;net;help'= {
            cand add 'Add or update a guest network interface (`net0`, `net1`, ...)'
            cand rm 'Remove a guest network interface (`net0`, `net1`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;net;help;add'= {
        }
        &'pvectl;vm;net;help;rm'= {
        }
        &'pvectl;vm;net;help;help'= {
        }
        &'pvectl;vm;cloudinit'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand set 'Configure Cloud-Init parameters on a QEMU VM'
            cand dump 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)'
            cand regenerate 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;cloudinit;set'= {
            cand --ciuser 'Cloud-Init default user'
            cand --cipassword 'Cloud-Init user password'
            cand --sshkeys 'SSH public key(s) string or path to public key file (URL-encoded automatically)'
            cand --ipconfig0 'Shortcut for `ipconfig0` (e.g. ''ip=dhcp'' or ''ip=192.0.2.50/24,gw=192.0.2.1'')'
            cand --ipconfig 'Additional `ipconfig<N>` entry (`IDX=CFG`, e.g. `1=ip=dhcp`, repeatable)'
            cand --nameserver 'DNS nameserver(s)'
            cand --searchdomain 'DNS search domain(s)'
            cand --cicustom 'Custom Cloud-Init snippets (`user=...,network=...`)'
            cand --extra 'Extra Cloud-Init config pairs (`key=value`)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;cloudinit;dump'= {
            cand --type 'Cloud-Init config type to dump'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;cloudinit;regenerate'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;cloudinit;help'= {
            cand set 'Configure Cloud-Init parameters on a QEMU VM'
            cand dump 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)'
            cand regenerate 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;cloudinit;help;set'= {
        }
        &'pvectl;vm;cloudinit;help;dump'= {
        }
        &'pvectl;vm;cloudinit;help;regenerate'= {
        }
        &'pvectl;vm;cloudinit;help;help'= {
        }
        &'pvectl;vm;pci'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Attach a PCI passthrough device (`hostpci0`, ...)'
            cand rm 'Remove a PCI passthrough device (`hostpci0`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;pci;add'= {
            cand --host 'Host PCI BDF address (e.g. ''0000:01:00.0'')'
            cand --mapping 'Cluster PCI resource mapping ID'
            cand --rombar 'Set ROM BAR (`true` or `false`)'
            cand --mdev 'Mediated device type'
            cand --extra 'Additional comma-separated PCI options'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --pcie 'Expose device as PCIe'
            cand --x-vga 'Set Primary GPU (`x-vga=1`)'
            cand --xvga 'Set Primary GPU (`x-vga=1`)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;pci;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive PCI device removal (required safety guard)'
            cand -y 'Confirm destructive PCI device removal (required safety guard)'
            cand --force 'Confirm destructive PCI device removal (required safety guard)'
            cand --yes 'Confirm destructive PCI device removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;pci;help'= {
            cand add 'Attach a PCI passthrough device (`hostpci0`, ...)'
            cand rm 'Remove a PCI passthrough device (`hostpci0`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;pci;help;add'= {
        }
        &'pvectl;vm;pci;help;rm'= {
        }
        &'pvectl;vm;pci;help;help'= {
        }
        &'pvectl;vm;usb'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Attach a USB passthrough device (`usb0`, ...)'
            cand rm 'Remove a USB passthrough device (`usb0`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;usb;add'= {
            cand --host 'Host USB ID or port (e.g. ''1d6b:0002'' or ''1-2'')'
            cand --mapping 'Cluster USB resource mapping ID'
            cand --extra 'Additional comma-separated USB options'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --spice 'Pass through via SPICE USB redirection'
            cand --usb3 'Enable USB 3.0 controller support (`usb3=1`)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;usb;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive USB device removal (required safety guard)'
            cand -y 'Confirm destructive USB device removal (required safety guard)'
            cand --force 'Confirm destructive USB device removal (required safety guard)'
            cand --yes 'Confirm destructive USB device removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;usb;help'= {
            cand add 'Attach a USB passthrough device (`usb0`, ...)'
            cand rm 'Remove a USB passthrough device (`usb0`, ...)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;usb;help;add'= {
        }
        &'pvectl;vm;usb;help;rm'= {
        }
        &'pvectl;vm;usb;help;help'= {
        }
        &'pvectl;vm;stats'= {
            cand --timeframe 'RRD aggregation timeframe'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;wait'= {
            cand --status 'Target guest status to wait for'
            cand --port 'Wait until TCP port(s) on the guest are accepting connections (repeatable)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --ip 'Wait for a non-loopback primary IP address to be assigned'
            cand --ready 'Wait for guest readiness (LXC: pct exec; QEMU: guest-agent ping with SSH fallback)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;console'= {
            cand --console-type 'Proxmox web console viewer type'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;move-disk'= {
            cand --storage 'Target storage pool name'
            cand --format 'Target disk image format (`raw`, `qcow2`, `vmdk`)'
            cand --target-vmid 'Optional target VMID to reassign the disk to'
            cand --target-disk 'Optional target disk slot on `--target-vmid`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --delete 'Delete the original disk after moving'
            cand --wait 'Wait for the move task to complete'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;pending'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Show all config keys, not just entries with pending or deleted changes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;agent'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ping 'Ping the QEMU guest agent'
            cand info 'Query supported QEMU guest agent commands and version'
            cand osinfo 'Query guest OS info via QEMU guest agent'
            cand fsinfo 'Query guest filesystem mounts via QEMU guest agent'
            cand network 'Query guest network interfaces via QEMU guest agent'
            cand shutdown 'Trigger graceful guest shutdown via QEMU guest agent'
            cand set-password 'Set a guest user''s password via QEMU guest agent'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;agent;ping'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;agent;info'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;agent;osinfo'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;agent;fsinfo'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;agent;network'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;agent;shutdown'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;agent;set-password'= {
            cand --username 'Guest username'
            cand --password 'New password (avoid shell history; prefer --password-env or --password-cmd)'
            cand --password-env 'Name of environment variable containing the new password'
            cand --password-cmd 'Command whose first stdout line provides the new password'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --crypted 'Pass password already crypted (base64 crypt hash)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;agent;help'= {
            cand ping 'Ping the QEMU guest agent'
            cand info 'Query supported QEMU guest agent commands and version'
            cand osinfo 'Query guest OS info via QEMU guest agent'
            cand fsinfo 'Query guest filesystem mounts via QEMU guest agent'
            cand network 'Query guest network interfaces via QEMU guest agent'
            cand shutdown 'Trigger graceful guest shutdown via QEMU guest agent'
            cand set-password 'Set a guest user''s password via QEMU guest agent'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;agent;help;ping'= {
        }
        &'pvectl;vm;agent;help;info'= {
        }
        &'pvectl;vm;agent;help;osinfo'= {
        }
        &'pvectl;vm;agent;help;fsinfo'= {
        }
        &'pvectl;vm;agent;help;network'= {
        }
        &'pvectl;vm;agent;help;shutdown'= {
        }
        &'pvectl;vm;agent;help;set-password'= {
        }
        &'pvectl;vm;agent;help;help'= {
        }
        &'pvectl;vm;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive guest removal (required safety guard)'
            cand -y 'Confirm destructive guest removal (required safety guard)'
            cand --force 'Confirm destructive guest removal (required safety guard)'
            cand --yes 'Confirm destructive guest removal (required safety guard)'
            cand --purge 'Also remove guest from backup jobs, HA, and other configurations'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;vm;help'= {
            cand create 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)'
            cand start 'Start a QEMU VM (or multiple with --all / --match)'
            cand stop 'Force-stop a QEMU VM (or multiple with --all / --match)'
            cand shutdown 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)'
            cand restart 'Reboot a QEMU VM (or multiple with --all / --match)'
            cand suspend 'Suspend a running QEMU VM'
            cand resume 'Resume a suspended QEMU VM'
            cand reset 'Hard-reset a running QEMU VM (requires --force/--yes)'
            cand status 'Inspect QEMU VM status'
            cand config 'Inspect QEMU VM configuration'
            cand set 'Update QEMU VM configuration keys (key=value...)'
            cand clone 'Clone a QEMU VM or template'
            cand backup 'Create a vzdump backup archive for a QEMU VM'
            cand restore 'Restore a QEMU VM from a vzdump backup archive'
            cand migrate 'Migrate a QEMU VM to another cluster node'
            cand template 'Convert a QEMU VM into a template'
            cand resize 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)'
            cand tag 'Manage semicolon-delimited tags on a QEMU VM'
            cand disk 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)'
            cand net 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)'
            cand cloudinit 'Configure QEMU VM Cloud-Init settings'
            cand pci 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)'
            cand usb 'Manage QEMU VM USB passthrough devices (`usb0`, ...)'
            cand stats 'Show RRD resource usage stats for a QEMU VM'
            cand wait 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
            cand console 'Print the Proxmox web UI console URL for a QEMU VM'
            cand move-disk 'Move a QEMU VM disk to another storage or VM'
            cand pending 'Show pending configuration changes awaiting reboot'
            cand agent 'Query or control the QEMU guest agent'
            cand rm 'Destroy (remove) a QEMU VM (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;help;create'= {
        }
        &'pvectl;vm;help;start'= {
        }
        &'pvectl;vm;help;stop'= {
        }
        &'pvectl;vm;help;shutdown'= {
        }
        &'pvectl;vm;help;restart'= {
        }
        &'pvectl;vm;help;suspend'= {
        }
        &'pvectl;vm;help;resume'= {
        }
        &'pvectl;vm;help;reset'= {
        }
        &'pvectl;vm;help;status'= {
        }
        &'pvectl;vm;help;config'= {
        }
        &'pvectl;vm;help;set'= {
        }
        &'pvectl;vm;help;clone'= {
        }
        &'pvectl;vm;help;backup'= {
        }
        &'pvectl;vm;help;restore'= {
        }
        &'pvectl;vm;help;migrate'= {
        }
        &'pvectl;vm;help;template'= {
        }
        &'pvectl;vm;help;resize'= {
        }
        &'pvectl;vm;help;tag'= {
            cand add 'Add one or more tags while preserving existing tags'
            cand rm 'Remove one or more tags while preserving remaining tags'
            cand set 'Replace all tags on the guest (or clear all tags with --clear)'
        }
        &'pvectl;vm;help;tag;add'= {
        }
        &'pvectl;vm;help;tag;rm'= {
        }
        &'pvectl;vm;help;tag;set'= {
        }
        &'pvectl;vm;help;disk'= {
            cand add 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)'
            cand rm 'Remove (detach) a virtual disk from a QEMU VM'
        }
        &'pvectl;vm;help;disk;add'= {
        }
        &'pvectl;vm;help;disk;rm'= {
        }
        &'pvectl;vm;help;net'= {
            cand add 'Add or update a guest network interface (`net0`, `net1`, ...)'
            cand rm 'Remove a guest network interface (`net0`, `net1`, ...)'
        }
        &'pvectl;vm;help;net;add'= {
        }
        &'pvectl;vm;help;net;rm'= {
        }
        &'pvectl;vm;help;cloudinit'= {
            cand set 'Configure Cloud-Init parameters on a QEMU VM'
            cand dump 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)'
            cand regenerate 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)'
        }
        &'pvectl;vm;help;cloudinit;set'= {
        }
        &'pvectl;vm;help;cloudinit;dump'= {
        }
        &'pvectl;vm;help;cloudinit;regenerate'= {
        }
        &'pvectl;vm;help;pci'= {
            cand add 'Attach a PCI passthrough device (`hostpci0`, ...)'
            cand rm 'Remove a PCI passthrough device (`hostpci0`, ...)'
        }
        &'pvectl;vm;help;pci;add'= {
        }
        &'pvectl;vm;help;pci;rm'= {
        }
        &'pvectl;vm;help;usb'= {
            cand add 'Attach a USB passthrough device (`usb0`, ...)'
            cand rm 'Remove a USB passthrough device (`usb0`, ...)'
        }
        &'pvectl;vm;help;usb;add'= {
        }
        &'pvectl;vm;help;usb;rm'= {
        }
        &'pvectl;vm;help;stats'= {
        }
        &'pvectl;vm;help;wait'= {
        }
        &'pvectl;vm;help;console'= {
        }
        &'pvectl;vm;help;move-disk'= {
        }
        &'pvectl;vm;help;pending'= {
        }
        &'pvectl;vm;help;agent'= {
            cand ping 'Ping the QEMU guest agent'
            cand info 'Query supported QEMU guest agent commands and version'
            cand osinfo 'Query guest OS info via QEMU guest agent'
            cand fsinfo 'Query guest filesystem mounts via QEMU guest agent'
            cand network 'Query guest network interfaces via QEMU guest agent'
            cand shutdown 'Trigger graceful guest shutdown via QEMU guest agent'
            cand set-password 'Set a guest user''s password via QEMU guest agent'
        }
        &'pvectl;vm;help;agent;ping'= {
        }
        &'pvectl;vm;help;agent;info'= {
        }
        &'pvectl;vm;help;agent;osinfo'= {
        }
        &'pvectl;vm;help;agent;fsinfo'= {
        }
        &'pvectl;vm;help;agent;network'= {
        }
        &'pvectl;vm;help;agent;shutdown'= {
        }
        &'pvectl;vm;help;agent;set-password'= {
        }
        &'pvectl;vm;help;rm'= {
        }
        &'pvectl;vm;help;help'= {
        }
        &'pvectl;node'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand exec 'Execute a command directly on one or all Proxmox host nodes over SSH'
            cand push 'Copy local file(s) or directories to Proxmox host node(s) over SSH'
            cand pull 'Copy a file or directory from a Proxmox host node over SSH'
            cand usb 'Inspect host USB devices via the Proxmox VE API (no SSH required)'
            cand pci 'Inspect host PCI devices via the Proxmox VE API (no SSH required)'
            cand services 'Inspect and control host systemd services via the Proxmox VE API'
            cand apt 'Inspect and refresh host APT package updates and versions via the Proxmox VE API'
            cand repo 'Inspect and configure host APT repositories via the Proxmox VE API'
            cand cert 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API'
            cand subscription 'Inspect or set host Proxmox subscription status via the Proxmox VE API'
            cand net 'Inspect and manage host network interfaces via the Proxmox VE API'
            cand stats 'Show RRD resource usage stats for Proxmox host node(s)'
            cand disks 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API'
            cand status 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API'
            cand power 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)'
            cand dns 'Inspect or update node DNS settings via the Proxmox VE API'
            cand hosts 'Inspect or update node `/etc/hosts` via the Proxmox VE API'
            cand time 'Inspect or update node timezone via the Proxmox VE API'
            cand journal 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;exec'= {
            cand --cwd 'Working directory on the Proxmox host before running the command'
            cand --env 'Environment variable to set on the Proxmox host (KEY=VAL, repeatable)'
            cand --script 'Local script file to execute on the Proxmox host(s)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Execute across all configured Proxmox nodes'
            cand --stream 'Stream stdout/stderr directly to the terminal (single-target only)'
            cand --stdin 'Forward stdin to the remote command (single-target only)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;push'= {
            cand -m 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)'
            cand --mode 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)'
            cand --perms 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Push to all configured Proxmox nodes'
            cand --mkdir 'Create missing remote parent directories before copying'
            cand -r 'Copy directories recursively'
            cand --recursive 'Copy directories recursively'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;pull'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -r 'Copy directories recursively'
            cand --recursive 'Copy directories recursively'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;usb'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;pci'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;services'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List systemd services on Proxmox node(s)'
            cand start 'Start a service on a Proxmox node'
            cand stop 'Stop a service on a Proxmox node'
            cand restart 'Restart a service on a Proxmox node'
            cand reload 'Reload a service on a Proxmox node'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;services;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;services;start'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;services;stop'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;services;restart'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;services;reload'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;services;help'= {
            cand ls 'List systemd services on Proxmox node(s)'
            cand start 'Start a service on a Proxmox node'
            cand stop 'Stop a service on a Proxmox node'
            cand restart 'Restart a service on a Proxmox node'
            cand reload 'Reload a service on a Proxmox node'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;services;help;ls'= {
        }
        &'pvectl;node;services;help;start'= {
        }
        &'pvectl;node;services;help;stop'= {
        }
        &'pvectl;node;services;help;restart'= {
        }
        &'pvectl;node;services;help;reload'= {
        }
        &'pvectl;node;services;help;help'= {
        }
        &'pvectl;node;apt'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand updates 'List pending APT package updates'
            cand update 'Refresh APT package index (`apt update`)'
            cand versions 'List installed Proxmox package versions'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;apt;updates'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;apt;update'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --notify 'Send notification email if updates are found'
            cand --wait 'Wait for the Proxmox task to complete'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;apt;versions'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;apt;help'= {
            cand updates 'List pending APT package updates'
            cand update 'Refresh APT package index (`apt update`)'
            cand versions 'List installed Proxmox package versions'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;apt;help;updates'= {
        }
        &'pvectl;node;apt;help;update'= {
        }
        &'pvectl;node;apt;help;versions'= {
        }
        &'pvectl;node;apt;help;help'= {
        }
        &'pvectl;node;repo'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List configured APT repositories and standard handles'
            cand add 'Add a standard APT repository handle (e.g. ''no-subscription'')'
            cand enable 'Enable an APT repository entry by file path and 0-based index'
            cand disable 'Disable an APT repository entry by file path and 0-based index'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;repo;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;repo;add'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;repo;enable'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;repo;disable'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;repo;help'= {
            cand ls 'List configured APT repositories and standard handles'
            cand add 'Add a standard APT repository handle (e.g. ''no-subscription'')'
            cand enable 'Enable an APT repository entry by file path and 0-based index'
            cand disable 'Disable an APT repository entry by file path and 0-based index'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;repo;help;ls'= {
        }
        &'pvectl;node;repo;help;add'= {
        }
        &'pvectl;node;repo;help;enable'= {
        }
        &'pvectl;node;repo;help;disable'= {
        }
        &'pvectl;node;repo;help;help'= {
        }
        &'pvectl;node;cert'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List node TLS certificates'
            cand renew 'Renew (or order) an ACME certificate on a node'
            cand upload 'Upload a custom PEM certificate chain and private key'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;cert;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;cert;renew'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --force 'Force renewal even if certificate is not near expiry'
            cand --order 'Order a fresh ACME certificate (POST) instead of renewing (PUT)'
            cand --wait 'Wait for the Proxmox task to complete'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;cert;upload'= {
            cand --cert 'Path to PEM certificate (or fullchain) file'
            cand --key 'Path to PEM private key file'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --force 'Overwrite existing custom certificate'
            cand --restart 'Restart pveproxy after uploading'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;cert;help'= {
            cand ls 'List node TLS certificates'
            cand renew 'Renew (or order) an ACME certificate on a node'
            cand upload 'Upload a custom PEM certificate chain and private key'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;cert;help;ls'= {
        }
        &'pvectl;node;cert;help;renew'= {
        }
        &'pvectl;node;cert;help;upload'= {
        }
        &'pvectl;node;cert;help;help'= {
        }
        &'pvectl;node;subscription'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand get 'Inspect node subscription status'
            cand set 'Set node subscription key'
            cand update 'Refresh node subscription status (`POST /nodes/{node}/subscription`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;subscription;get'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;subscription;set'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;subscription;update'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --force 'Force subscription refresh even if recently checked'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;subscription;help'= {
            cand get 'Inspect node subscription status'
            cand set 'Set node subscription key'
            cand update 'Refresh node subscription status (`POST /nodes/{node}/subscription`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;subscription;help;get'= {
        }
        &'pvectl;node;subscription;help;set'= {
        }
        &'pvectl;node;subscription;help;update'= {
        }
        &'pvectl;node;subscription;help;help'= {
        }
        &'pvectl;node;net'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List network interfaces on Proxmox node(s)'
            cand bridge 'Create a Linux bridge interface (`POST /nodes/{node}/network`)'
            cand bond 'Create a Linux bond interface (`POST /nodes/{node}/network`)'
            cand update 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)'
            cand rm 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)'
            cand apply 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)'
            cand revert 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;net;ls'= {
            cand --type 'Filter by interface type (e.g. ''bridge'', ''bond'', ''eth'', ''vlan'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;net;bridge'= {
            cand --ports 'Space-separated bridge ports (e.g. ''eno1'' or ''eno1 eno2'')'
            cand --cidr 'IPv4/IPv6 CIDR address (e.g. ''192.168.10.2/24'')'
            cand --gateway 'Default gateway IP address'
            cand --autostart 'Enable autostart on boot (`true` or `false`)'
            cand --comments 'Interface comments'
            cand --extra 'Extra Proxmox network parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --vlan-aware 'Enable VLAN-aware bridge'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;net;bond'= {
            cand --slaves 'Space-separated slave interfaces (e.g. ''eno1 eno2'')'
            cand --mode 'Bond mode (e.g. ''active-backup'', ''802.3ad'', ''balance-rr'')'
            cand --xmit-hash-policy 'Transmit hash policy (e.g. ''layer2+3'', ''layer3+4'')'
            cand --cidr 'IPv4/IPv6 CIDR address'
            cand --gateway 'Default gateway IP address'
            cand --autostart 'Enable autostart on boot (`true` or `false`)'
            cand --comments 'Interface comments'
            cand --extra 'Extra Proxmox network parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;net;update'= {
            cand --type 'Interface type required by Proxmox API (e.g. ''bridge'', ''bond'', ''eth'', ''vlan'')'
            cand --cidr 'IPv4/IPv6 CIDR address'
            cand --gateway 'Default gateway IP address'
            cand --ports 'Bridge ports'
            cand --slaves 'Bond slaves'
            cand --autostart 'Enable autostart on boot (`true` or `false`)'
            cand --comments 'Interface comments'
            cand --delete 'Comma-separated attributes to delete from the interface config'
            cand --extra 'Extra Proxmox network parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;net;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive network interface deletion (required safety guard)'
            cand -y 'Confirm destructive network interface deletion (required safety guard)'
            cand --force 'Confirm destructive network interface deletion (required safety guard)'
            cand --yes 'Confirm destructive network interface deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;net;apply'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete if a UPID is returned'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;net;revert'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm reverting pending network changes (required safety guard)'
            cand -y 'Confirm reverting pending network changes (required safety guard)'
            cand --force 'Confirm reverting pending network changes (required safety guard)'
            cand --yes 'Confirm reverting pending network changes (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;net;help'= {
            cand ls 'List network interfaces on Proxmox node(s)'
            cand bridge 'Create a Linux bridge interface (`POST /nodes/{node}/network`)'
            cand bond 'Create a Linux bond interface (`POST /nodes/{node}/network`)'
            cand update 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)'
            cand rm 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)'
            cand apply 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)'
            cand revert 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;net;help;ls'= {
        }
        &'pvectl;node;net;help;bridge'= {
        }
        &'pvectl;node;net;help;bond'= {
        }
        &'pvectl;node;net;help;update'= {
        }
        &'pvectl;node;net;help;rm'= {
        }
        &'pvectl;node;net;help;apply'= {
        }
        &'pvectl;node;net;help;revert'= {
        }
        &'pvectl;node;net;help;help'= {
        }
        &'pvectl;node;stats'= {
            cand --timeframe 'RRD aggregation timeframe'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List physical disks on Proxmox node(s)'
            cand smart 'Inspect SMART health and attributes for a physical disk'
            cand zfs 'List, inspect, or create ZFS pools'
            cand lvm 'List LVM volume groups'
            cand lvmthin 'List LVM-thin pools'
            cand dir 'List directory storage mounts'
            cand wipe 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;disks;ls'= {
            cand --type 'Filter by disk usage type (`unused` or `journal_disks`)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --include-partitions 'Include disk partitions in output'
            cand --skip-smart 'Skip querying SMART health during disk listing'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;smart'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --health-only 'Only return SMART health status without full attribute table'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;zfs'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List ZFS pools'
            cand show 'Inspect details of a single ZFS pool'
            cand create 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;disks;zfs;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;zfs;show'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;zfs;create'= {
            cand --devices 'Comma-separated device paths (e.g. `/dev/sdb,/dev/sdc`)'
            cand --raidlevel 'RAID level (`single`, `mirror`, `raid10`, `raidz`, `raidz2`, `raidz3`)'
            cand --ashift 'Pool ashift exponent (e.g. 12)'
            cand --compression 'Compression algorithm (`on`, `off`, `lz4`, `zstd`, `gzip`, `lzjb`)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --add-storage 'Register the ZFS pool as Proxmox storage'
            cand --wait 'Wait for the ZFS create task to complete'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;zfs;help'= {
            cand ls 'List ZFS pools'
            cand show 'Inspect details of a single ZFS pool'
            cand create 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;disks;zfs;help;ls'= {
        }
        &'pvectl;node;disks;zfs;help;show'= {
        }
        &'pvectl;node;disks;zfs;help;create'= {
        }
        &'pvectl;node;disks;zfs;help;help'= {
        }
        &'pvectl;node;disks;lvm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;lvmthin'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;dir'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;wipe'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive disk wipe (required safety guard)'
            cand -y 'Confirm destructive disk wipe (required safety guard)'
            cand --force 'Confirm destructive disk wipe (required safety guard)'
            cand --yes 'Confirm destructive disk wipe (required safety guard)'
            cand --wait 'Wait for the wipe task to complete'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;disks;help'= {
            cand ls 'List physical disks on Proxmox node(s)'
            cand smart 'Inspect SMART health and attributes for a physical disk'
            cand zfs 'List, inspect, or create ZFS pools'
            cand lvm 'List LVM volume groups'
            cand lvmthin 'List LVM-thin pools'
            cand dir 'List directory storage mounts'
            cand wipe 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;disks;help;ls'= {
        }
        &'pvectl;node;disks;help;smart'= {
        }
        &'pvectl;node;disks;help;zfs'= {
            cand ls 'List ZFS pools'
            cand show 'Inspect details of a single ZFS pool'
            cand create 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)'
        }
        &'pvectl;node;disks;help;zfs;ls'= {
        }
        &'pvectl;node;disks;help;zfs;show'= {
        }
        &'pvectl;node;disks;help;zfs;create'= {
        }
        &'pvectl;node;disks;help;lvm'= {
        }
        &'pvectl;node;disks;help;lvmthin'= {
        }
        &'pvectl;node;disks;help;dir'= {
        }
        &'pvectl;node;disks;help;wipe'= {
        }
        &'pvectl;node;disks;help;help'= {
        }
        &'pvectl;node;status'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;power'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand reboot 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)'
            cand shutdown 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;power;reboot'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm node reboot (required safety guard)'
            cand -y 'Confirm node reboot (required safety guard)'
            cand --force 'Confirm node reboot (required safety guard)'
            cand --yes 'Confirm node reboot (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;power;shutdown'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm node shutdown (required safety guard)'
            cand -y 'Confirm node shutdown (required safety guard)'
            cand --force 'Confirm node shutdown (required safety guard)'
            cand --yes 'Confirm node shutdown (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;power;help'= {
            cand reboot 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)'
            cand shutdown 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;power;help;reboot'= {
        }
        &'pvectl;node;power;help;shutdown'= {
        }
        &'pvectl;node;power;help;help'= {
        }
        &'pvectl;node;dns'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand get 'Inspect node DNS configuration'
            cand set 'Update node DNS configuration'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;dns;get'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;dns;set'= {
            cand --search 'Search domain'
            cand --dns1 'Primary DNS server'
            cand --dns2 'Secondary DNS server'
            cand --dns3 'Tertiary DNS server'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;dns;help'= {
            cand get 'Inspect node DNS configuration'
            cand set 'Update node DNS configuration'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;dns;help;get'= {
        }
        &'pvectl;node;dns;help;set'= {
        }
        &'pvectl;node;dns;help;help'= {
        }
        &'pvectl;node;hosts'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand get 'Read node `/etc/hosts`'
            cand set 'Write node `/etc/hosts`'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;hosts;get'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;hosts;set'= {
            cand --data 'Literal `/etc/hosts` contents'
            cand --file 'Path to file containing `/etc/hosts` contents'
            cand --digest 'Optional optimistic concurrency digest from `node hosts get`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;hosts;help'= {
            cand get 'Read node `/etc/hosts`'
            cand set 'Write node `/etc/hosts`'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;hosts;help;get'= {
        }
        &'pvectl;node;hosts;help;set'= {
        }
        &'pvectl;node;hosts;help;help'= {
        }
        &'pvectl;node;time'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand get 'Read node timezone and system time'
            cand set 'Set node timezone'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;time;get'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;time;set'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;time;help'= {
            cand get 'Read node timezone and system time'
            cand set 'Set node timezone'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;time;help;get'= {
        }
        &'pvectl;node;time;help;set'= {
        }
        &'pvectl;node;time;help;help'= {
        }
        &'pvectl;node;journal'= {
            cand --lastentries 'Limit to last N journal entries'
            cand --limit 'Limit to last N journal entries'
            cand --since 'Start time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]'
            cand --until 'End time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]'
            cand --startcursor 'Journal start cursor'
            cand --endcursor 'Journal end cursor'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Fan out across all configured nodes concurrently'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;node;help'= {
            cand exec 'Execute a command directly on one or all Proxmox host nodes over SSH'
            cand push 'Copy local file(s) or directories to Proxmox host node(s) over SSH'
            cand pull 'Copy a file or directory from a Proxmox host node over SSH'
            cand usb 'Inspect host USB devices via the Proxmox VE API (no SSH required)'
            cand pci 'Inspect host PCI devices via the Proxmox VE API (no SSH required)'
            cand services 'Inspect and control host systemd services via the Proxmox VE API'
            cand apt 'Inspect and refresh host APT package updates and versions via the Proxmox VE API'
            cand repo 'Inspect and configure host APT repositories via the Proxmox VE API'
            cand cert 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API'
            cand subscription 'Inspect or set host Proxmox subscription status via the Proxmox VE API'
            cand net 'Inspect and manage host network interfaces via the Proxmox VE API'
            cand stats 'Show RRD resource usage stats for Proxmox host node(s)'
            cand disks 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API'
            cand status 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API'
            cand power 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)'
            cand dns 'Inspect or update node DNS settings via the Proxmox VE API'
            cand hosts 'Inspect or update node `/etc/hosts` via the Proxmox VE API'
            cand time 'Inspect or update node timezone via the Proxmox VE API'
            cand journal 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;help;exec'= {
        }
        &'pvectl;node;help;push'= {
        }
        &'pvectl;node;help;pull'= {
        }
        &'pvectl;node;help;usb'= {
        }
        &'pvectl;node;help;pci'= {
        }
        &'pvectl;node;help;services'= {
            cand ls 'List systemd services on Proxmox node(s)'
            cand start 'Start a service on a Proxmox node'
            cand stop 'Stop a service on a Proxmox node'
            cand restart 'Restart a service on a Proxmox node'
            cand reload 'Reload a service on a Proxmox node'
        }
        &'pvectl;node;help;services;ls'= {
        }
        &'pvectl;node;help;services;start'= {
        }
        &'pvectl;node;help;services;stop'= {
        }
        &'pvectl;node;help;services;restart'= {
        }
        &'pvectl;node;help;services;reload'= {
        }
        &'pvectl;node;help;apt'= {
            cand updates 'List pending APT package updates'
            cand update 'Refresh APT package index (`apt update`)'
            cand versions 'List installed Proxmox package versions'
        }
        &'pvectl;node;help;apt;updates'= {
        }
        &'pvectl;node;help;apt;update'= {
        }
        &'pvectl;node;help;apt;versions'= {
        }
        &'pvectl;node;help;repo'= {
            cand ls 'List configured APT repositories and standard handles'
            cand add 'Add a standard APT repository handle (e.g. ''no-subscription'')'
            cand enable 'Enable an APT repository entry by file path and 0-based index'
            cand disable 'Disable an APT repository entry by file path and 0-based index'
        }
        &'pvectl;node;help;repo;ls'= {
        }
        &'pvectl;node;help;repo;add'= {
        }
        &'pvectl;node;help;repo;enable'= {
        }
        &'pvectl;node;help;repo;disable'= {
        }
        &'pvectl;node;help;cert'= {
            cand ls 'List node TLS certificates'
            cand renew 'Renew (or order) an ACME certificate on a node'
            cand upload 'Upload a custom PEM certificate chain and private key'
        }
        &'pvectl;node;help;cert;ls'= {
        }
        &'pvectl;node;help;cert;renew'= {
        }
        &'pvectl;node;help;cert;upload'= {
        }
        &'pvectl;node;help;subscription'= {
            cand get 'Inspect node subscription status'
            cand set 'Set node subscription key'
            cand update 'Refresh node subscription status (`POST /nodes/{node}/subscription`)'
        }
        &'pvectl;node;help;subscription;get'= {
        }
        &'pvectl;node;help;subscription;set'= {
        }
        &'pvectl;node;help;subscription;update'= {
        }
        &'pvectl;node;help;net'= {
            cand ls 'List network interfaces on Proxmox node(s)'
            cand bridge 'Create a Linux bridge interface (`POST /nodes/{node}/network`)'
            cand bond 'Create a Linux bond interface (`POST /nodes/{node}/network`)'
            cand update 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)'
            cand rm 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)'
            cand apply 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)'
            cand revert 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)'
        }
        &'pvectl;node;help;net;ls'= {
        }
        &'pvectl;node;help;net;bridge'= {
        }
        &'pvectl;node;help;net;bond'= {
        }
        &'pvectl;node;help;net;update'= {
        }
        &'pvectl;node;help;net;rm'= {
        }
        &'pvectl;node;help;net;apply'= {
        }
        &'pvectl;node;help;net;revert'= {
        }
        &'pvectl;node;help;stats'= {
        }
        &'pvectl;node;help;disks'= {
            cand ls 'List physical disks on Proxmox node(s)'
            cand smart 'Inspect SMART health and attributes for a physical disk'
            cand zfs 'List, inspect, or create ZFS pools'
            cand lvm 'List LVM volume groups'
            cand lvmthin 'List LVM-thin pools'
            cand dir 'List directory storage mounts'
            cand wipe 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)'
        }
        &'pvectl;node;help;disks;ls'= {
        }
        &'pvectl;node;help;disks;smart'= {
        }
        &'pvectl;node;help;disks;zfs'= {
            cand ls 'List ZFS pools'
            cand show 'Inspect details of a single ZFS pool'
            cand create 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)'
        }
        &'pvectl;node;help;disks;zfs;ls'= {
        }
        &'pvectl;node;help;disks;zfs;show'= {
        }
        &'pvectl;node;help;disks;zfs;create'= {
        }
        &'pvectl;node;help;disks;lvm'= {
        }
        &'pvectl;node;help;disks;lvmthin'= {
        }
        &'pvectl;node;help;disks;dir'= {
        }
        &'pvectl;node;help;disks;wipe'= {
        }
        &'pvectl;node;help;status'= {
        }
        &'pvectl;node;help;power'= {
            cand reboot 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)'
            cand shutdown 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)'
        }
        &'pvectl;node;help;power;reboot'= {
        }
        &'pvectl;node;help;power;shutdown'= {
        }
        &'pvectl;node;help;dns'= {
            cand get 'Inspect node DNS configuration'
            cand set 'Update node DNS configuration'
        }
        &'pvectl;node;help;dns;get'= {
        }
        &'pvectl;node;help;dns;set'= {
        }
        &'pvectl;node;help;hosts'= {
            cand get 'Read node `/etc/hosts`'
            cand set 'Write node `/etc/hosts`'
        }
        &'pvectl;node;help;hosts;get'= {
        }
        &'pvectl;node;help;hosts;set'= {
        }
        &'pvectl;node;help;time'= {
            cand get 'Read node timezone and system time'
            cand set 'Set node timezone'
        }
        &'pvectl;node;help;time;get'= {
        }
        &'pvectl;node;help;time;set'= {
        }
        &'pvectl;node;help;journal'= {
        }
        &'pvectl;node;help;help'= {
        }
        &'pvectl;cluster'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand status 'Show cluster quorum state and member votes'
            cand mapping 'Manage cluster PCI/USB hardware mappings'
            cand log 'Read cluster event log'
            cand backup-schedule 'Manage cluster vzdump backup schedules'
            cand ha 'Manage cluster High Availability (HA) resources and groups'
            cand pool 'Manage cluster resource pools'
            cand replication 'Manage cluster ZFS replication jobs'
            cand metrics 'Manage cluster external metric servers (InfluxDB / Graphite)'
            cand create 'Create a new Proxmox VE cluster (`POST /cluster/config`)'
            cand join-info 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)'
            cand join 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)'
            cand resources 'Query single-call cluster resource inventory (`GET /cluster/resources`)'
            cand options 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)'
            cand notifications 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;status'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;mapping'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate device mappings across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand pci 'Manage cluster PCI resource mappings'
            cand usb 'Manage cluster USB resource mappings'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;mapping;pci'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate device mappings across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;mapping;pci;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;mapping;pci;set'= {
            cand --map 'Proxmox mapping spec (`node=<node>,path=<...>,id=<vend:prod>,...`, repeatable)'
            cand --description 'Mapping description'
            cand --extra 'Extra Proxmox mapping parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;mapping;pci;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive mapping deletion (required safety guard)'
            cand -y 'Confirm destructive mapping deletion (required safety guard)'
            cand --force 'Confirm destructive mapping deletion (required safety guard)'
            cand --yes 'Confirm destructive mapping deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;mapping;pci;help'= {
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;mapping;pci;help;ls'= {
        }
        &'pvectl;cluster;mapping;pci;help;set'= {
        }
        &'pvectl;cluster;mapping;pci;help;rm'= {
        }
        &'pvectl;cluster;mapping;pci;help;help'= {
        }
        &'pvectl;cluster;mapping;usb'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate device mappings across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;mapping;usb;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;mapping;usb;set'= {
            cand --map 'Proxmox mapping spec (`node=<node>,path=<...>,id=<vend:prod>,...`, repeatable)'
            cand --description 'Mapping description'
            cand --extra 'Extra Proxmox mapping parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;mapping;usb;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive mapping deletion (required safety guard)'
            cand -y 'Confirm destructive mapping deletion (required safety guard)'
            cand --force 'Confirm destructive mapping deletion (required safety guard)'
            cand --yes 'Confirm destructive mapping deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;mapping;usb;help'= {
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;mapping;usb;help;ls'= {
        }
        &'pvectl;cluster;mapping;usb;help;set'= {
        }
        &'pvectl;cluster;mapping;usb;help;rm'= {
        }
        &'pvectl;cluster;mapping;usb;help;help'= {
        }
        &'pvectl;cluster;mapping;help'= {
            cand pci 'Manage cluster PCI resource mappings'
            cand usb 'Manage cluster USB resource mappings'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;mapping;help;pci'= {
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
        }
        &'pvectl;cluster;mapping;help;pci;ls'= {
        }
        &'pvectl;cluster;mapping;help;pci;set'= {
        }
        &'pvectl;cluster;mapping;help;pci;rm'= {
        }
        &'pvectl;cluster;mapping;help;usb'= {
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
        }
        &'pvectl;cluster;mapping;help;usb;ls'= {
        }
        &'pvectl;cluster;mapping;help;usb;set'= {
        }
        &'pvectl;cluster;mapping;help;usb;rm'= {
        }
        &'pvectl;cluster;mapping;help;help'= {
        }
        &'pvectl;cluster;log'= {
            cand --limit 'Maximum log entries to return'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster logs across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;backup-schedule'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate backup schedules across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List cluster backup schedules'
            cand create 'Create a cluster backup schedule'
            cand update 'Update an existing cluster backup schedule'
            cand rm 'Remove a cluster backup schedule'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;backup-schedule;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate backup schedules across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;backup-schedule;create'= {
            cand --schedule 'Backup schedule in systemd calendar format (e.g. ''daily'', ''02:00'', ''sun 03:00'')'
            cand --storage 'Target backup storage ID'
            cand --vmid 'Comma-separated VMIDs to back up'
            cand --target-node 'Limit backup job to a specific cluster node'
            cand --mode 'Backup mode (`snapshot`, `suspend`, `stop`)'
            cand --compress 'Compression algorithm (`zstd`, `lzo`, `gzip`, `0`)'
            cand --enabled 'Enable (`true`) or disable (`false`) schedule'
            cand --comment 'Schedule comment'
            cand --extra 'Extra Proxmox backup schedule parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Back up all guests'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;backup-schedule;update'= {
            cand --schedule 'Backup schedule in systemd calendar format'
            cand --storage 'Target backup storage ID'
            cand --vmid 'Comma-separated VMIDs to back up'
            cand --all 'Back up all guests (`true` or `false`)'
            cand --target-node 'Limit backup job to a specific cluster node'
            cand --mode 'Backup mode (`snapshot`, `suspend`, `stop`)'
            cand --compress 'Compression algorithm (`zstd`, `lzo`, `gzip`, `0`)'
            cand --enabled 'Enable (`true`) or disable (`false`) schedule'
            cand --comment 'Schedule comment'
            cand --delete 'Comma-separated option names to remove'
            cand --extra 'Extra Proxmox backup schedule parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;backup-schedule;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive backup schedule deletion (required safety guard)'
            cand -y 'Confirm destructive backup schedule deletion (required safety guard)'
            cand --force 'Confirm destructive backup schedule deletion (required safety guard)'
            cand --yes 'Confirm destructive backup schedule deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;backup-schedule;help'= {
            cand ls 'List cluster backup schedules'
            cand create 'Create a cluster backup schedule'
            cand update 'Update an existing cluster backup schedule'
            cand rm 'Remove a cluster backup schedule'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;backup-schedule;help;ls'= {
        }
        &'pvectl;cluster;backup-schedule;help;create'= {
        }
        &'pvectl;cluster;backup-schedule;help;update'= {
        }
        &'pvectl;cluster;backup-schedule;help;rm'= {
        }
        &'pvectl;cluster;backup-schedule;help;help'= {
        }
        &'pvectl;cluster;ha'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate HA resources, groups, or rules across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List HA managed resources'
            cand groups 'List HA failover groups (defaults to listing groups)'
            cand rules 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)'
            cand add 'Add a guest to HA management'
            cand update 'Update an HA managed resource'
            cand rm 'Remove a resource from HA management'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;ha;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;groups'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate HA failover groups across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List HA failover groups'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;ha;groups;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;groups;help'= {
            cand ls 'List HA failover groups'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;ha;groups;help;ls'= {
        }
        &'pvectl;cluster;ha;groups;help;help'= {
        }
        &'pvectl;cluster;ha;rules'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate HA rules across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List HA affinity rules (Proxmox VE 9+)'
            cand add 'Create an HA affinity rule (Proxmox VE 9+)'
            cand update 'Update an HA affinity rule (Proxmox VE 9+)'
            cand rm 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;ha;rules;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;rules;add'= {
            cand --type 'Rule type (`node-affinity` or `resource-affinity`)'
            cand --resources 'Comma-separated HA resource SIDs (e.g. ''vm:100,ct:101'')'
            cand --nodes 'Comma-separated target nodes with optional priority (e.g. ''pve01:2,pve02:1'')'
            cand --affinity 'Resource affinity (`positive` or `negative`)'
            cand --strict 'Enforce strict node affinity (`true` or `false`)'
            cand --disable 'Disable (`true`) or enable (`false`) rule'
            cand --comment 'Rule comment'
            cand --extra 'Extra Proxmox HA rule parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;rules;update'= {
            cand --type 'Rule type (`node-affinity` or `resource-affinity`; required by Proxmox VE 9 API)'
            cand --resources 'Comma-separated HA resource SIDs (e.g. ''vm:100,ct:101'')'
            cand --nodes 'Comma-separated target nodes with optional priority (e.g. ''pve01:2,pve02:1'')'
            cand --affinity 'Resource affinity (`positive` or `negative`)'
            cand --strict 'Enforce strict node affinity (`true` or `false`)'
            cand --disable 'Disable (`true`) or enable (`false`) rule'
            cand --comment 'Rule comment'
            cand --delete 'Comma-separated option names to remove'
            cand --extra 'Extra Proxmox HA rule parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;rules;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive HA rule deletion (required safety guard)'
            cand -y 'Confirm destructive HA rule deletion (required safety guard)'
            cand --force 'Confirm destructive HA rule deletion (required safety guard)'
            cand --yes 'Confirm destructive HA rule deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;rules;help'= {
            cand ls 'List HA affinity rules (Proxmox VE 9+)'
            cand add 'Create an HA affinity rule (Proxmox VE 9+)'
            cand update 'Update an HA affinity rule (Proxmox VE 9+)'
            cand rm 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;ha;rules;help;ls'= {
        }
        &'pvectl;cluster;ha;rules;help;add'= {
        }
        &'pvectl;cluster;ha;rules;help;update'= {
        }
        &'pvectl;cluster;ha;rules;help;rm'= {
        }
        &'pvectl;cluster;ha;rules;help;help'= {
        }
        &'pvectl;cluster;ha;add'= {
            cand --state 'Requested resource state (`started`, `stopped`, `enabled`, `disabled`, `ignored`)'
            cand --group 'HA group name (deprecated on Proxmox VE 9+; use ''cluster ha rules'')'
            cand --max-restart 'Maximum restart attempts'
            cand --max-relocate 'Maximum relocate attempts'
            cand --comment 'Resource comment'
            cand --extra 'Extra Proxmox HA parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;update'= {
            cand --state 'Requested resource state (`started`, `stopped`, `enabled`, `disabled`, `ignored`)'
            cand --group 'HA group name (deprecated on Proxmox VE 9+; use ''cluster ha rules'')'
            cand --max-restart 'Maximum restart attempts'
            cand --max-relocate 'Maximum relocate attempts'
            cand --comment 'Resource comment'
            cand --delete 'Comma-separated option names to remove'
            cand --extra 'Extra Proxmox HA parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive HA resource removal (required safety guard)'
            cand -y 'Confirm destructive HA resource removal (required safety guard)'
            cand --force 'Confirm destructive HA resource removal (required safety guard)'
            cand --yes 'Confirm destructive HA resource removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;help'= {
            cand ls 'List HA managed resources'
            cand groups 'List HA failover groups (defaults to listing groups)'
            cand rules 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)'
            cand add 'Add a guest to HA management'
            cand update 'Update an HA managed resource'
            cand rm 'Remove a resource from HA management'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;ha;help;ls'= {
        }
        &'pvectl;cluster;ha;help;groups'= {
            cand ls 'List HA failover groups'
        }
        &'pvectl;cluster;ha;help;groups;ls'= {
        }
        &'pvectl;cluster;ha;help;rules'= {
            cand ls 'List HA affinity rules (Proxmox VE 9+)'
            cand add 'Create an HA affinity rule (Proxmox VE 9+)'
            cand update 'Update an HA affinity rule (Proxmox VE 9+)'
            cand rm 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)'
        }
        &'pvectl;cluster;ha;help;rules;ls'= {
        }
        &'pvectl;cluster;ha;help;rules;add'= {
        }
        &'pvectl;cluster;ha;help;rules;update'= {
        }
        &'pvectl;cluster;ha;help;rules;rm'= {
        }
        &'pvectl;cluster;ha;help;add'= {
        }
        &'pvectl;cluster;ha;help;update'= {
        }
        &'pvectl;cluster;ha;help;rm'= {
        }
        &'pvectl;cluster;ha;help;help'= {
        }
        &'pvectl;cluster;pool'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate resource pools across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List resource pools'
            cand show 'Show details and members of a resource pool'
            cand create 'Create a resource pool'
            cand update 'Update a resource pool''s comment or members'
            cand rm 'Delete a resource pool'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;pool;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;pool;show'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Query this pool across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;pool;create'= {
            cand --comment 'Pool description/comment'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;pool;update'= {
            cand --comment 'Pool description/comment'
            cand --vms 'Comma-separated VMIDs to add (or remove with --delete)'
            cand --storage 'Comma-separated storage IDs to add (or remove with --delete)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --delete 'Remove specified --vms / --storage members instead of adding them'
            cand --allow-move 'Allow moving guests from another pool'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;pool;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive pool deletion (required safety guard)'
            cand -y 'Confirm destructive pool deletion (required safety guard)'
            cand --force 'Confirm destructive pool deletion (required safety guard)'
            cand --yes 'Confirm destructive pool deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;pool;help'= {
            cand ls 'List resource pools'
            cand show 'Show details and members of a resource pool'
            cand create 'Create a resource pool'
            cand update 'Update a resource pool''s comment or members'
            cand rm 'Delete a resource pool'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;pool;help;ls'= {
        }
        &'pvectl;cluster;pool;help;show'= {
        }
        &'pvectl;cluster;pool;help;create'= {
        }
        &'pvectl;cluster;pool;help;update'= {
        }
        &'pvectl;cluster;pool;help;rm'= {
        }
        &'pvectl;cluster;pool;help;help'= {
        }
        &'pvectl;cluster;replication'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate replication jobs across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List cluster replication jobs'
            cand create 'Create a cluster replication job'
            cand update 'Update a cluster replication job'
            cand rm 'Delete a cluster replication job'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;replication;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;replication;create'= {
            cand --target 'Target cluster node'
            cand --type 'Replication plugin type'
            cand --schedule 'Schedule in systemd calendar format (default in Proxmox is ''*/15'')'
            cand --rate 'Rate limit in MB/s'
            cand --comment 'Job comment'
            cand --extra 'Extra Proxmox replication parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --disable 'Create job in disabled state'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;replication;update'= {
            cand --schedule 'Schedule in systemd calendar format'
            cand --rate 'Rate limit in MB/s'
            cand --disable 'Disable (`true`) or enable (`false`) job'
            cand --comment 'Job comment'
            cand --delete 'Comma-separated option names to remove'
            cand --extra 'Extra Proxmox replication parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;replication;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive replication job deletion (required safety guard)'
            cand -y 'Confirm destructive replication job deletion (required safety guard)'
            cand --force 'Confirm destructive replication job deletion (required safety guard)'
            cand --yes 'Confirm destructive replication job deletion (required safety guard)'
            cand --force-remove 'Pass `force=1` to Proxmox to remove the job without waiting for target cleanup'
            cand --keep 'Keep replicated data on target node'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;replication;help'= {
            cand ls 'List cluster replication jobs'
            cand create 'Create a cluster replication job'
            cand update 'Update a cluster replication job'
            cand rm 'Delete a cluster replication job'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;replication;help;ls'= {
        }
        &'pvectl;cluster;replication;help;create'= {
        }
        &'pvectl;cluster;replication;help;update'= {
        }
        &'pvectl;cluster;replication;help;rm'= {
        }
        &'pvectl;cluster;replication;help;help'= {
        }
        &'pvectl;cluster;metrics'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate metric servers across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List external metric servers'
            cand show 'Show detailed configuration of a metric server'
            cand create 'Create an external metric server'
            cand update 'Update an external metric server'
            cand rm 'Delete an external metric server'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;metrics;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;metrics;show'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Query this metric server across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;metrics;create'= {
            cand --type 'Metric server type (`influxdb` or `graphite`)'
            cand --server 'Metric server hostname or IP'
            cand --port 'Metric server port'
            cand --proto 'Transport protocol (`udp`, `tcp`)'
            cand --disable 'Disable (`true`) or enable (`false`) this metric server'
            cand --server-timeout 'Metric server HTTP/network timeout in seconds'
            cand --mtu 'UDP MTU size'
            cand --bucket 'InfluxDB bucket'
            cand --organization 'InfluxDB organization'
            cand --token 'Direct InfluxDB API token (prefer --token-env or --token-cmd)'
            cand --token-env 'Name of environment variable containing the InfluxDB token'
            cand --token-cmd 'Command whose first stdout line provides the InfluxDB token'
            cand --influxdbproto 'InfluxDB protocol (`udp`, `http`, `https`)'
            cand --path 'Graphite root path prefix'
            cand --extra 'Extra metric server parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;metrics;update'= {
            cand --server 'Metric server hostname or IP'
            cand --port 'Metric server port'
            cand --proto 'Transport protocol (`udp`, `tcp`)'
            cand --disable 'Disable (`true`) or enable (`false`) this metric server'
            cand --server-timeout 'Metric server HTTP/network timeout in seconds'
            cand --mtu 'UDP MTU size'
            cand --bucket 'InfluxDB bucket'
            cand --organization 'InfluxDB organization'
            cand --token 'Direct InfluxDB API token (prefer --token-env or --token-cmd)'
            cand --token-env 'Name of environment variable containing the InfluxDB token'
            cand --token-cmd 'Command whose first stdout line provides the InfluxDB token'
            cand --influxdbproto 'InfluxDB protocol (`udp`, `http`, `https`)'
            cand --path 'Graphite root path prefix'
            cand --delete 'Comma-separated option keys to delete'
            cand --extra 'Extra metric server parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;metrics;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive metric server deletion (required safety guard)'
            cand -y 'Confirm destructive metric server deletion (required safety guard)'
            cand --force 'Confirm destructive metric server deletion (required safety guard)'
            cand --yes 'Confirm destructive metric server deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;metrics;help'= {
            cand ls 'List external metric servers'
            cand show 'Show detailed configuration of a metric server'
            cand create 'Create an external metric server'
            cand update 'Update an external metric server'
            cand rm 'Delete an external metric server'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;metrics;help;ls'= {
        }
        &'pvectl;cluster;metrics;help;show'= {
        }
        &'pvectl;cluster;metrics;help;create'= {
        }
        &'pvectl;cluster;metrics;help;update'= {
        }
        &'pvectl;cluster;metrics;help;rm'= {
        }
        &'pvectl;cluster;metrics;help;help'= {
        }
        &'pvectl;cluster;create'= {
            cand --link0 'Primary corosync ring0 address/IP (`link0`)'
            cand --link1 'Secondary corosync ring1 address/IP (`link1`)'
            cand --extra 'Extra cluster creation parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the cluster creation task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;join-info'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;join'= {
            cand --fingerprint 'Expected TLS certificate SHA-256 fingerprint of the peer'
            cand --password 'Direct root password for peer authentication (prefer --password-env or --password-cmd)'
            cand --password-env 'Name of environment variable containing the peer password'
            cand --password-cmd 'Command whose first stdout line provides the peer password'
            cand --link0 'Local corosync link0 address/IP (`link0`)'
            cand --extra 'Extra cluster join parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --force 'Force cluster join even if configuration warnings exist'
            cand --wait 'Wait for the cluster join task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;resources'= {
            cand --type 'Filter by Proxmox resource type (`vm`, `storage`, `node`, `sdn`)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate resources across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;options'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster options across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand get 'Read cluster-wide options'
            cand set 'Update cluster-wide options'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;options;get'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;options;set'= {
            cand --keyboard 'Default VNC keyboard layout'
            cand --language 'Default GUI language'
            cand --console 'Default console viewer (`applet`, `vv`, `html5`, `xtermjs`)'
            cand --email-from 'Default sender email address'
            cand --max-workers 'Max parallel task workers'
            cand --migration 'Cluster migration settings string'
            cand --description 'Cluster description / notes'
            cand --delete 'Comma-separated option keys to delete'
            cand --set 'Extra `key=value` cluster options (repeatable)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;options;help'= {
            cand get 'Read cluster-wide options'
            cand set 'Update cluster-wide options'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;options;help;get'= {
        }
        &'pvectl;cluster;options;help;set'= {
        }
        &'pvectl;cluster;options;help;help'= {
        }
        &'pvectl;cluster;notifications'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate notification targets or matchers across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand targets 'List configured notification targets'
            cand matchers 'List configured notification matchers'
            cand test 'Send a test notification to a target'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;notifications;targets'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;notifications;matchers'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;notifications;test'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;notifications;help'= {
            cand targets 'List configured notification targets'
            cand matchers 'List configured notification matchers'
            cand test 'Send a test notification to a target'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;notifications;help;targets'= {
        }
        &'pvectl;cluster;notifications;help;matchers'= {
        }
        &'pvectl;cluster;notifications;help;test'= {
        }
        &'pvectl;cluster;notifications;help;help'= {
        }
        &'pvectl;cluster;help'= {
            cand status 'Show cluster quorum state and member votes'
            cand mapping 'Manage cluster PCI/USB hardware mappings'
            cand log 'Read cluster event log'
            cand backup-schedule 'Manage cluster vzdump backup schedules'
            cand ha 'Manage cluster High Availability (HA) resources and groups'
            cand pool 'Manage cluster resource pools'
            cand replication 'Manage cluster ZFS replication jobs'
            cand metrics 'Manage cluster external metric servers (InfluxDB / Graphite)'
            cand create 'Create a new Proxmox VE cluster (`POST /cluster/config`)'
            cand join-info 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)'
            cand join 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)'
            cand resources 'Query single-call cluster resource inventory (`GET /cluster/resources`)'
            cand options 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)'
            cand notifications 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;help;status'= {
        }
        &'pvectl;cluster;help;mapping'= {
            cand pci 'Manage cluster PCI resource mappings'
            cand usb 'Manage cluster USB resource mappings'
        }
        &'pvectl;cluster;help;mapping;pci'= {
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
        }
        &'pvectl;cluster;help;mapping;pci;ls'= {
        }
        &'pvectl;cluster;help;mapping;pci;set'= {
        }
        &'pvectl;cluster;help;mapping;pci;rm'= {
        }
        &'pvectl;cluster;help;mapping;usb'= {
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
        }
        &'pvectl;cluster;help;mapping;usb;ls'= {
        }
        &'pvectl;cluster;help;mapping;usb;set'= {
        }
        &'pvectl;cluster;help;mapping;usb;rm'= {
        }
        &'pvectl;cluster;help;log'= {
        }
        &'pvectl;cluster;help;backup-schedule'= {
            cand ls 'List cluster backup schedules'
            cand create 'Create a cluster backup schedule'
            cand update 'Update an existing cluster backup schedule'
            cand rm 'Remove a cluster backup schedule'
        }
        &'pvectl;cluster;help;backup-schedule;ls'= {
        }
        &'pvectl;cluster;help;backup-schedule;create'= {
        }
        &'pvectl;cluster;help;backup-schedule;update'= {
        }
        &'pvectl;cluster;help;backup-schedule;rm'= {
        }
        &'pvectl;cluster;help;ha'= {
            cand ls 'List HA managed resources'
            cand groups 'List HA failover groups (defaults to listing groups)'
            cand rules 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)'
            cand add 'Add a guest to HA management'
            cand update 'Update an HA managed resource'
            cand rm 'Remove a resource from HA management'
        }
        &'pvectl;cluster;help;ha;ls'= {
        }
        &'pvectl;cluster;help;ha;groups'= {
            cand ls 'List HA failover groups'
        }
        &'pvectl;cluster;help;ha;groups;ls'= {
        }
        &'pvectl;cluster;help;ha;rules'= {
            cand ls 'List HA affinity rules (Proxmox VE 9+)'
            cand add 'Create an HA affinity rule (Proxmox VE 9+)'
            cand update 'Update an HA affinity rule (Proxmox VE 9+)'
            cand rm 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)'
        }
        &'pvectl;cluster;help;ha;rules;ls'= {
        }
        &'pvectl;cluster;help;ha;rules;add'= {
        }
        &'pvectl;cluster;help;ha;rules;update'= {
        }
        &'pvectl;cluster;help;ha;rules;rm'= {
        }
        &'pvectl;cluster;help;ha;add'= {
        }
        &'pvectl;cluster;help;ha;update'= {
        }
        &'pvectl;cluster;help;ha;rm'= {
        }
        &'pvectl;cluster;help;pool'= {
            cand ls 'List resource pools'
            cand show 'Show details and members of a resource pool'
            cand create 'Create a resource pool'
            cand update 'Update a resource pool''s comment or members'
            cand rm 'Delete a resource pool'
        }
        &'pvectl;cluster;help;pool;ls'= {
        }
        &'pvectl;cluster;help;pool;show'= {
        }
        &'pvectl;cluster;help;pool;create'= {
        }
        &'pvectl;cluster;help;pool;update'= {
        }
        &'pvectl;cluster;help;pool;rm'= {
        }
        &'pvectl;cluster;help;replication'= {
            cand ls 'List cluster replication jobs'
            cand create 'Create a cluster replication job'
            cand update 'Update a cluster replication job'
            cand rm 'Delete a cluster replication job'
        }
        &'pvectl;cluster;help;replication;ls'= {
        }
        &'pvectl;cluster;help;replication;create'= {
        }
        &'pvectl;cluster;help;replication;update'= {
        }
        &'pvectl;cluster;help;replication;rm'= {
        }
        &'pvectl;cluster;help;metrics'= {
            cand ls 'List external metric servers'
            cand show 'Show detailed configuration of a metric server'
            cand create 'Create an external metric server'
            cand update 'Update an external metric server'
            cand rm 'Delete an external metric server'
        }
        &'pvectl;cluster;help;metrics;ls'= {
        }
        &'pvectl;cluster;help;metrics;show'= {
        }
        &'pvectl;cluster;help;metrics;create'= {
        }
        &'pvectl;cluster;help;metrics;update'= {
        }
        &'pvectl;cluster;help;metrics;rm'= {
        }
        &'pvectl;cluster;help;create'= {
        }
        &'pvectl;cluster;help;join-info'= {
        }
        &'pvectl;cluster;help;join'= {
        }
        &'pvectl;cluster;help;resources'= {
        }
        &'pvectl;cluster;help;options'= {
            cand get 'Read cluster-wide options'
            cand set 'Update cluster-wide options'
        }
        &'pvectl;cluster;help;options;get'= {
        }
        &'pvectl;cluster;help;options;set'= {
        }
        &'pvectl;cluster;help;notifications'= {
            cand targets 'List configured notification targets'
            cand matchers 'List configured notification matchers'
            cand test 'Send a test notification to a target'
        }
        &'pvectl;cluster;help;notifications;targets'= {
        }
        &'pvectl;cluster;help;notifications;matchers'= {
        }
        &'pvectl;cluster;help;notifications;test'= {
        }
        &'pvectl;cluster;help;help'= {
        }
        &'pvectl;ceph'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand health 'Show a compact, agent-friendly Ceph cluster health summary'
            cand status 'Show detailed Ceph cluster status'
            cand pools 'List, create, or delete Ceph pools'
            cand osds 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)'
            cand monitors 'List Ceph monitors'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ceph;health'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ceph;status'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ceph;pools'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List Ceph pools'
            cand create 'Create a Ceph pool'
            cand rm 'Delete a Ceph pool (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ceph;pools;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ceph;pools;create'= {
            cand --size 'Replica count (`size`)'
            cand --min-size 'Minimum replica count (`min_size`)'
            cand --pg-num 'Placement group count (`pg_num`)'
            cand --crush-rule 'CRUSH rule name'
            cand --application 'Ceph pool application (`rbd`, `cephfs`, `rgw`)'
            cand --add-storages 'Automatically add Proxmox storage definitions for the pool'
            cand --extra 'Extra Ceph pool parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the pool creation task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ceph;pools;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --remove-storages 'Also remove associated Proxmox storage definitions'
            cand -f 'Confirm destructive pool deletion (required safety guard)'
            cand -y 'Confirm destructive pool deletion (required safety guard)'
            cand --force 'Confirm destructive pool deletion (required safety guard)'
            cand --yes 'Confirm destructive pool deletion (required safety guard)'
            cand --wait 'Wait for the pool deletion task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ceph;pools;help'= {
            cand ls 'List Ceph pools'
            cand create 'Create a Ceph pool'
            cand rm 'Delete a Ceph pool (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ceph;pools;help;ls'= {
        }
        &'pvectl;ceph;pools;help;create'= {
        }
        &'pvectl;ceph;pools;help;rm'= {
        }
        &'pvectl;ceph;pools;help;help'= {
        }
        &'pvectl;ceph;osds'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ceph;monitors'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ceph;help'= {
            cand health 'Show a compact, agent-friendly Ceph cluster health summary'
            cand status 'Show detailed Ceph cluster status'
            cand pools 'List, create, or delete Ceph pools'
            cand osds 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)'
            cand monitors 'List Ceph monitors'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ceph;help;health'= {
        }
        &'pvectl;ceph;help;status'= {
        }
        &'pvectl;ceph;help;pools'= {
            cand ls 'List Ceph pools'
            cand create 'Create a Ceph pool'
            cand rm 'Delete a Ceph pool (requires --force/--yes)'
        }
        &'pvectl;ceph;help;pools;ls'= {
        }
        &'pvectl;ceph;help;pools;create'= {
        }
        &'pvectl;ceph;help;pools;rm'= {
        }
        &'pvectl;ceph;help;osds'= {
        }
        &'pvectl;ceph;help;monitors'= {
        }
        &'pvectl;ceph;help;help'= {
        }
        &'pvectl;firewall'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand rules 'List, add, or delete firewall rules'
            cand aliases 'List, create, update, or delete firewall aliases'
            cand groups 'Manage cluster firewall security groups and their rules'
            cand options 'Read or update firewall options at cluster, node, or guest scope'
            cand ipset 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope'
            cand log 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;rules'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped rules across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List firewall rules'
            cand add 'Add a firewall rule'
            cand rm 'Delete a firewall rule by position'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;rules;ls'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;rules;add'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand --direction 'Rule direction/type (`in`, `out`, `forward`, or `group`)'
            cand --action 'Rule action (`ACCEPT`, `DROP`, `REJECT`, or security group name)'
            cand --enable 'Enable (`true`) or disable (`false`) the rule'
            cand --proto 'Protocol (`tcp`, `udp`, `icmp`, etc.)'
            cand --source 'Source IP/CIDR or alias'
            cand --dest 'Destination IP/CIDR or alias'
            cand --sport 'Source port or range'
            cand --dport 'Destination port or range'
            cand --iface 'Network interface name (e.g. `net0`, `vmbr0`)'
            cand --macro 'Predefined Proxmox firewall macro (e.g. `SSH`, `HTTP`)'
            cand --log 'Log level (`emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`, `nolog`)'
            cand --comment 'Rule comment'
            cand --pos 'Insert rule at explicit position index'
            cand --extra 'Extra Proxmox firewall rule parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;rules;rm'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive firewall rule deletion (required safety guard)'
            cand -y 'Confirm destructive firewall rule deletion (required safety guard)'
            cand --force 'Confirm destructive firewall rule deletion (required safety guard)'
            cand --yes 'Confirm destructive firewall rule deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;rules;help'= {
            cand ls 'List firewall rules'
            cand add 'Add a firewall rule'
            cand rm 'Delete a firewall rule by position'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;rules;help;ls'= {
        }
        &'pvectl;firewall;rules;help;add'= {
        }
        &'pvectl;firewall;rules;help;rm'= {
        }
        &'pvectl;firewall;rules;help;help'= {
        }
        &'pvectl;firewall;aliases'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped aliases across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List firewall aliases'
            cand create 'Create a firewall alias'
            cand update 'Update a firewall alias'
            cand rm 'Delete a firewall alias'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;aliases;ls'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;aliases;create'= {
            cand --comment 'Optional alias comment'
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;aliases;update'= {
            cand --comment 'Optional alias comment'
            cand --rename 'Rename the alias'
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;aliases;rm'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive firewall alias deletion (required safety guard)'
            cand -y 'Confirm destructive firewall alias deletion (required safety guard)'
            cand --force 'Confirm destructive firewall alias deletion (required safety guard)'
            cand --yes 'Confirm destructive firewall alias deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;aliases;help'= {
            cand ls 'List firewall aliases'
            cand create 'Create a firewall alias'
            cand update 'Update a firewall alias'
            cand rm 'Delete a firewall alias'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;aliases;help;ls'= {
        }
        &'pvectl;firewall;aliases;help;create'= {
        }
        &'pvectl;firewall;aliases;help;update'= {
        }
        &'pvectl;firewall;aliases;help;rm'= {
        }
        &'pvectl;firewall;aliases;help;help'= {
        }
        &'pvectl;firewall;groups'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate security groups across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List cluster firewall security groups'
            cand create 'Create a cluster firewall security group'
            cand rm 'Delete a cluster firewall security group'
            cand rules 'List, add, or delete rules inside a security group'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;groups;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;groups;create'= {
            cand --comment 'Optional comment'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;groups;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive security group deletion (required safety guard)'
            cand -y 'Confirm destructive security group deletion (required safety guard)'
            cand --force 'Confirm destructive security group deletion (required safety guard)'
            cand --yes 'Confirm destructive security group deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;groups;rules'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate security group rules across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List rules in the security group'
            cand add 'Add a rule to the security group'
            cand rm 'Delete a rule from the security group by position'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;groups;rules;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;groups;rules;add'= {
            cand --direction 'Rule direction/type (`in`, `out`, `forward`, or `group`)'
            cand --action 'Rule action (`ACCEPT`, `DROP`, `REJECT`, or security group name)'
            cand --enable 'Enable (`true`) or disable (`false`) the rule'
            cand --proto 'Protocol (`tcp`, `udp`, `icmp`, etc.)'
            cand --source 'Source IP/CIDR or alias'
            cand --dest 'Destination IP/CIDR or alias'
            cand --sport 'Source port or range'
            cand --dport 'Destination port or range'
            cand --iface 'Network interface name (e.g. `net0`, `vmbr0`)'
            cand --macro 'Predefined Proxmox firewall macro (e.g. `SSH`, `HTTP`)'
            cand --log 'Log level (`emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`, `nolog`)'
            cand --comment 'Rule comment'
            cand --pos 'Insert rule at explicit position index'
            cand --extra 'Extra Proxmox firewall rule parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;groups;rules;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive security group rule deletion (required safety guard)'
            cand -y 'Confirm destructive security group rule deletion (required safety guard)'
            cand --force 'Confirm destructive security group rule deletion (required safety guard)'
            cand --yes 'Confirm destructive security group rule deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;groups;rules;help'= {
            cand ls 'List rules in the security group'
            cand add 'Add a rule to the security group'
            cand rm 'Delete a rule from the security group by position'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;groups;rules;help;ls'= {
        }
        &'pvectl;firewall;groups;rules;help;add'= {
        }
        &'pvectl;firewall;groups;rules;help;rm'= {
        }
        &'pvectl;firewall;groups;rules;help;help'= {
        }
        &'pvectl;firewall;groups;help'= {
            cand ls 'List cluster firewall security groups'
            cand create 'Create a cluster firewall security group'
            cand rm 'Delete a cluster firewall security group'
            cand rules 'List, add, or delete rules inside a security group'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;groups;help;ls'= {
        }
        &'pvectl;firewall;groups;help;create'= {
        }
        &'pvectl;firewall;groups;help;rm'= {
        }
        &'pvectl;firewall;groups;help;rules'= {
            cand ls 'List rules in the security group'
            cand add 'Add a rule to the security group'
            cand rm 'Delete a rule from the security group by position'
        }
        &'pvectl;firewall;groups;help;rules;ls'= {
        }
        &'pvectl;firewall;groups;help;rules;add'= {
        }
        &'pvectl;firewall;groups;help;rules;rm'= {
        }
        &'pvectl;firewall;groups;help;help'= {
        }
        &'pvectl;firewall;options'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped firewall options across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand get 'Read firewall options'
            cand set 'Update firewall options'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;options;get'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;options;set'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand --enable 'Enable or disable firewall (`true`/`false`)'
            cand --policy-in 'Default inbound policy (`ACCEPT`, `DROP`, `REJECT`)'
            cand --policy-out 'Default outbound policy (`ACCEPT`, `DROP`, `REJECT`)'
            cand --policy-forward 'Default forward policy (`ACCEPT`, `DROP`, `REJECT`)'
            cand --log-ratelimit 'Log ratelimit string'
            cand --log-level-in 'Inbound log level (`emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`, `nolog`)'
            cand --log-level-out 'Outbound log level'
            cand --dhcp 'Enable DHCP filtering (guest scope)'
            cand --ndp 'Enable Neighbor Discovery Protocol filtering (guest scope)'
            cand --radv 'Allow Router Advertisement (guest scope)'
            cand --macfilter 'Enable MAC address filtering (guest scope)'
            cand --ipfilter 'Enable IP filtering (guest scope)'
            cand --ebtables 'Enable ebtables at cluster scope'
            cand --delete 'Comma-separated list of option keys to delete'
            cand --set 'Extra `key=value` options (repeatable)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;options;help'= {
            cand get 'Read firewall options'
            cand set 'Update firewall options'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;options;help;get'= {
        }
        &'pvectl;firewall;options;help;set'= {
        }
        &'pvectl;firewall;options;help;help'= {
        }
        &'pvectl;firewall;ipset'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped IP sets across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List firewall IP sets'
            cand create 'Create a firewall IP set'
            cand rm 'Delete a firewall IP set'
            cand entries 'List CIDR entries inside a firewall IP set'
            cand add-entry 'Add a CIDR entry to a firewall IP set'
            cand rm-entry 'Remove a CIDR entry from a firewall IP set'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;ipset;ls'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;ipset;create'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand --comment 'Optional comment'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;ipset;rm'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive IP set deletion (required safety guard)'
            cand -y 'Confirm destructive IP set deletion (required safety guard)'
            cand --force 'Confirm destructive IP set deletion (required safety guard)'
            cand --yes 'Confirm destructive IP set deletion (required safety guard)'
            cand --force-referenced 'Pass `force=1` to Proxmox to remove the IP set even if non-empty or referenced by rules'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;ipset;entries'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate cluster-scoped IP set entries across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;ipset;add-entry'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand --comment 'Optional comment'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --nomatch 'Negate match (`nomatch=1`)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;ipset;rm-entry'= {
            cand --scope 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)'
            cand --guest 'Guest hostname, VMID, or alias (targets guest firewall)'
            cand --guest-type 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive IP set entry removal (required safety guard)'
            cand -y 'Confirm destructive IP set entry removal (required safety guard)'
            cand --force 'Confirm destructive IP set entry removal (required safety guard)'
            cand --yes 'Confirm destructive IP set entry removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;ipset;help'= {
            cand ls 'List firewall IP sets'
            cand create 'Create a firewall IP set'
            cand rm 'Delete a firewall IP set'
            cand entries 'List CIDR entries inside a firewall IP set'
            cand add-entry 'Add a CIDR entry to a firewall IP set'
            cand rm-entry 'Remove a CIDR entry from a firewall IP set'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;ipset;help;ls'= {
        }
        &'pvectl;firewall;ipset;help;create'= {
        }
        &'pvectl;firewall;ipset;help;rm'= {
        }
        &'pvectl;firewall;ipset;help;entries'= {
        }
        &'pvectl;firewall;ipset;help;add-entry'= {
        }
        &'pvectl;firewall;ipset;help;rm-entry'= {
        }
        &'pvectl;firewall;ipset;help;help'= {
        }
        &'pvectl;firewall;log'= {
            cand --limit 'Maximum log entries to return'
            cand --start 'Starting line offset for pagination'
            cand --since 'Start time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]'
            cand --until 'End time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Fan out across all configured nodes concurrently'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;firewall;help'= {
            cand rules 'List, add, or delete firewall rules'
            cand aliases 'List, create, update, or delete firewall aliases'
            cand groups 'Manage cluster firewall security groups and their rules'
            cand options 'Read or update firewall options at cluster, node, or guest scope'
            cand ipset 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope'
            cand log 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;firewall;help;rules'= {
            cand ls 'List firewall rules'
            cand add 'Add a firewall rule'
            cand rm 'Delete a firewall rule by position'
        }
        &'pvectl;firewall;help;rules;ls'= {
        }
        &'pvectl;firewall;help;rules;add'= {
        }
        &'pvectl;firewall;help;rules;rm'= {
        }
        &'pvectl;firewall;help;aliases'= {
            cand ls 'List firewall aliases'
            cand create 'Create a firewall alias'
            cand update 'Update a firewall alias'
            cand rm 'Delete a firewall alias'
        }
        &'pvectl;firewall;help;aliases;ls'= {
        }
        &'pvectl;firewall;help;aliases;create'= {
        }
        &'pvectl;firewall;help;aliases;update'= {
        }
        &'pvectl;firewall;help;aliases;rm'= {
        }
        &'pvectl;firewall;help;groups'= {
            cand ls 'List cluster firewall security groups'
            cand create 'Create a cluster firewall security group'
            cand rm 'Delete a cluster firewall security group'
            cand rules 'List, add, or delete rules inside a security group'
        }
        &'pvectl;firewall;help;groups;ls'= {
        }
        &'pvectl;firewall;help;groups;create'= {
        }
        &'pvectl;firewall;help;groups;rm'= {
        }
        &'pvectl;firewall;help;groups;rules'= {
            cand ls 'List rules in the security group'
            cand add 'Add a rule to the security group'
            cand rm 'Delete a rule from the security group by position'
        }
        &'pvectl;firewall;help;groups;rules;ls'= {
        }
        &'pvectl;firewall;help;groups;rules;add'= {
        }
        &'pvectl;firewall;help;groups;rules;rm'= {
        }
        &'pvectl;firewall;help;options'= {
            cand get 'Read firewall options'
            cand set 'Update firewall options'
        }
        &'pvectl;firewall;help;options;get'= {
        }
        &'pvectl;firewall;help;options;set'= {
        }
        &'pvectl;firewall;help;ipset'= {
            cand ls 'List firewall IP sets'
            cand create 'Create a firewall IP set'
            cand rm 'Delete a firewall IP set'
            cand entries 'List CIDR entries inside a firewall IP set'
            cand add-entry 'Add a CIDR entry to a firewall IP set'
            cand rm-entry 'Remove a CIDR entry from a firewall IP set'
        }
        &'pvectl;firewall;help;ipset;ls'= {
        }
        &'pvectl;firewall;help;ipset;create'= {
        }
        &'pvectl;firewall;help;ipset;rm'= {
        }
        &'pvectl;firewall;help;ipset;entries'= {
        }
        &'pvectl;firewall;help;ipset;add-entry'= {
        }
        &'pvectl;firewall;help;ipset;rm-entry'= {
        }
        &'pvectl;firewall;help;log'= {
        }
        &'pvectl;firewall;help;help'= {
        }
        &'pvectl;sdn'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand zones 'List, create, or delete SDN zones'
            cand vnets 'List, create, or delete SDN virtual networks (vnets)'
            cand apply 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;sdn;zones'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate SDN zones across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List SDN zones'
            cand create 'Create an SDN zone'
            cand rm 'Delete an SDN zone'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;sdn;zones;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;sdn;zones;create'= {
            cand --type 'Zone plugin type (`simple`, `vlan`, `qinq`, `vxlan`, `evpn`)'
            cand --bridge 'Underlying bridge name (for `vlan` / `qinq` zones)'
            cand --mtu 'Zone MTU'
            cand --nodes 'Comma-separated cluster node names'
            cand --tag 'Service VLAN tag'
            cand --ipam 'IPAM plugin ID'
            cand --dns 'DNS plugin ID'
            cand --dnszone 'DNS domain name'
            cand --extra 'Extra SDN zone parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;sdn;zones;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive SDN zone deletion (required safety guard)'
            cand -y 'Confirm destructive SDN zone deletion (required safety guard)'
            cand --force 'Confirm destructive SDN zone deletion (required safety guard)'
            cand --yes 'Confirm destructive SDN zone deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;sdn;zones;help'= {
            cand ls 'List SDN zones'
            cand create 'Create an SDN zone'
            cand rm 'Delete an SDN zone'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;sdn;zones;help;ls'= {
        }
        &'pvectl;sdn;zones;help;create'= {
        }
        &'pvectl;sdn;zones;help;rm'= {
        }
        &'pvectl;sdn;zones;help;help'= {
        }
        &'pvectl;sdn;vnets'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate SDN vnets across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List SDN vnets'
            cand create 'Create an SDN vnet'
            cand rm 'Delete an SDN vnet'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;sdn;vnets;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;sdn;vnets;create'= {
            cand --zone 'Owning SDN zone ID'
            cand --alias 'Optional vnet alias/description'
            cand --tag 'VLAN/VXLAN tag'
            cand --vlanaware 'Enable (`true`) or disable (`false`) VLAN awareness'
            cand --extra 'Extra SDN vnet parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;sdn;vnets;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive SDN vnet deletion (required safety guard)'
            cand -y 'Confirm destructive SDN vnet deletion (required safety guard)'
            cand --force 'Confirm destructive SDN vnet deletion (required safety guard)'
            cand --yes 'Confirm destructive SDN vnet deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;sdn;vnets;help'= {
            cand ls 'List SDN vnets'
            cand create 'Create an SDN vnet'
            cand rm 'Delete an SDN vnet'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;sdn;vnets;help;ls'= {
        }
        &'pvectl;sdn;vnets;help;create'= {
        }
        &'pvectl;sdn;vnets;help;rm'= {
        }
        &'pvectl;sdn;vnets;help;help'= {
        }
        &'pvectl;sdn;apply'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the SDN reload task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;sdn;help'= {
            cand zones 'List, create, or delete SDN zones'
            cand vnets 'List, create, or delete SDN virtual networks (vnets)'
            cand apply 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;sdn;help;zones'= {
            cand ls 'List SDN zones'
            cand create 'Create an SDN zone'
            cand rm 'Delete an SDN zone'
        }
        &'pvectl;sdn;help;zones;ls'= {
        }
        &'pvectl;sdn;help;zones;create'= {
        }
        &'pvectl;sdn;help;zones;rm'= {
        }
        &'pvectl;sdn;help;vnets'= {
            cand ls 'List SDN vnets'
            cand create 'Create an SDN vnet'
            cand rm 'Delete an SDN vnet'
        }
        &'pvectl;sdn;help;vnets;ls'= {
        }
        &'pvectl;sdn;help;vnets;create'= {
        }
        &'pvectl;sdn;help;vnets;rm'= {
        }
        &'pvectl;sdn;help;apply'= {
        }
        &'pvectl;sdn;help;help'= {
        }
        &'pvectl;access'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand users 'List, create, or delete RBAC users'
            cand roles 'List, create, update, or delete RBAC roles'
            cand acls 'List or update RBAC ACLs'
            cand token 'List, create, or delete user API tokens'
            cand groups 'List, create, update, or delete RBAC groups'
            cand domains 'List or sync authentication realms/domains'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;users'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate users across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List RBAC users'
            cand create 'Create an RBAC user'
            cand rm 'Delete an RBAC user'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;users;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;users;create'= {
            cand --password 'Direct user password (prefer --password-env or --password-cmd)'
            cand --password-env 'Name of environment variable containing the user password'
            cand --password-cmd 'Command whose first stdout line provides the user password'
            cand --email 'Email address'
            cand --firstname 'First name'
            cand --lastname 'Last name'
            cand --expire 'Account expiration Unix timestamp (0 for never)'
            cand --enable 'Enable (`true`) or disable (`false`) the user account'
            cand --comment 'User comment'
            cand --groups 'Comma-separated group IDs'
            cand --extra 'Extra Proxmox user parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;users;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive user deletion (required safety guard)'
            cand -y 'Confirm destructive user deletion (required safety guard)'
            cand --force 'Confirm destructive user deletion (required safety guard)'
            cand --yes 'Confirm destructive user deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;users;help'= {
            cand ls 'List RBAC users'
            cand create 'Create an RBAC user'
            cand rm 'Delete an RBAC user'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;users;help;ls'= {
        }
        &'pvectl;access;users;help;create'= {
        }
        &'pvectl;access;users;help;rm'= {
        }
        &'pvectl;access;users;help;help'= {
        }
        &'pvectl;access;roles'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate roles across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List RBAC roles'
            cand create 'Create an RBAC role'
            cand update 'Update an RBAC role''s privileges'
            cand rm 'Delete an RBAC role'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;roles;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;roles;create'= {
            cand --privs 'Comma-separated privilege list (e.g. `VM.Audit,Datastore.Audit`)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;roles;update'= {
            cand --privs 'Comma-separated privilege list'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --append 'Append privileges to existing role rather than replacing'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;roles;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive role deletion (required safety guard)'
            cand -y 'Confirm destructive role deletion (required safety guard)'
            cand --force 'Confirm destructive role deletion (required safety guard)'
            cand --yes 'Confirm destructive role deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;roles;help'= {
            cand ls 'List RBAC roles'
            cand create 'Create an RBAC role'
            cand update 'Update an RBAC role''s privileges'
            cand rm 'Delete an RBAC role'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;roles;help;ls'= {
        }
        &'pvectl;access;roles;help;create'= {
        }
        &'pvectl;access;roles;help;update'= {
        }
        &'pvectl;access;roles;help;rm'= {
        }
        &'pvectl;access;roles;help;help'= {
        }
        &'pvectl;access;acls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate ACL entries across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List RBAC ACL entries'
            cand set 'Create, update, or remove an RBAC ACL entry'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;acls;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;acls;set'= {
            cand --roles 'Comma-separated role IDs'
            cand --users 'Comma-separated user IDs'
            cand --groups 'Comma-separated group IDs'
            cand --tokens 'Comma-separated API token IDs'
            cand --propagate 'Propagate ACL to child objects (`true` or `false`)'
            cand --extra 'Extra ACL parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --delete 'Remove the specified ACL entry instead of adding it'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;acls;help'= {
            cand ls 'List RBAC ACL entries'
            cand set 'Create, update, or remove an RBAC ACL entry'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;acls;help;ls'= {
        }
        &'pvectl;access;acls;help;set'= {
        }
        &'pvectl;access;acls;help;help'= {
        }
        &'pvectl;access;token'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List API tokens for a user'
            cand create 'Create a user API token (prints secret once)'
            cand rm 'Delete a user API token'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;token;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate tokens across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;token;create'= {
            cand --privsep 'Privilege separation (`true`/`false`)'
            cand --expire 'Expiration UNIX timestamp (0 = never)'
            cand --comment 'Optional comment'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;token;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive API token deletion (required safety guard)'
            cand -y 'Confirm destructive API token deletion (required safety guard)'
            cand --force 'Confirm destructive API token deletion (required safety guard)'
            cand --yes 'Confirm destructive API token deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;token;help'= {
            cand ls 'List API tokens for a user'
            cand create 'Create a user API token (prints secret once)'
            cand rm 'Delete a user API token'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;token;help;ls'= {
        }
        &'pvectl;access;token;help;create'= {
        }
        &'pvectl;access;token;help;rm'= {
        }
        &'pvectl;access;token;help;help'= {
        }
        &'pvectl;access;groups'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate access groups across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List RBAC groups'
            cand create 'Create an RBAC group'
            cand update 'Update an RBAC group'
            cand rm 'Delete an RBAC group'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;groups;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;groups;create'= {
            cand --comment 'Optional comment'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;groups;update'= {
            cand --comment 'Optional comment'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;groups;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive group deletion (required safety guard)'
            cand -y 'Confirm destructive group deletion (required safety guard)'
            cand --force 'Confirm destructive group deletion (required safety guard)'
            cand --yes 'Confirm destructive group deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;groups;help'= {
            cand ls 'List RBAC groups'
            cand create 'Create an RBAC group'
            cand update 'Update an RBAC group'
            cand rm 'Delete an RBAC group'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;groups;help;ls'= {
        }
        &'pvectl;access;groups;help;create'= {
        }
        &'pvectl;access;groups;help;update'= {
        }
        &'pvectl;access;groups;help;rm'= {
        }
        &'pvectl;access;groups;help;help'= {
        }
        &'pvectl;access;domains'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate authentication realms/domains across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List authentication realms/domains'
            cand sync 'Sync users and groups from an authentication realm'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;domains;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate results across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;domains;sync'= {
            cand --scope 'Sync scope (`users`, `groups`, or `both`)'
            cand --enable-new 'Enable newly synced users'
            cand --remove-vanished 'Vanished entries handling (e.g. `acl;entry;properties`)'
            cand --full 'Full sync (deprecated Proxmox parameter; prefer --remove-vanished)'
            cand --set 'Extra `key=value` parameters (repeatable)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --dry-run 'Perform dry-run sync without applying changes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;access;domains;help'= {
            cand ls 'List authentication realms/domains'
            cand sync 'Sync users and groups from an authentication realm'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;domains;help;ls'= {
        }
        &'pvectl;access;domains;help;sync'= {
        }
        &'pvectl;access;domains;help;help'= {
        }
        &'pvectl;access;help'= {
            cand users 'List, create, or delete RBAC users'
            cand roles 'List, create, update, or delete RBAC roles'
            cand acls 'List or update RBAC ACLs'
            cand token 'List, create, or delete user API tokens'
            cand groups 'List, create, update, or delete RBAC groups'
            cand domains 'List or sync authentication realms/domains'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;access;help;users'= {
            cand ls 'List RBAC users'
            cand create 'Create an RBAC user'
            cand rm 'Delete an RBAC user'
        }
        &'pvectl;access;help;users;ls'= {
        }
        &'pvectl;access;help;users;create'= {
        }
        &'pvectl;access;help;users;rm'= {
        }
        &'pvectl;access;help;roles'= {
            cand ls 'List RBAC roles'
            cand create 'Create an RBAC role'
            cand update 'Update an RBAC role''s privileges'
            cand rm 'Delete an RBAC role'
        }
        &'pvectl;access;help;roles;ls'= {
        }
        &'pvectl;access;help;roles;create'= {
        }
        &'pvectl;access;help;roles;update'= {
        }
        &'pvectl;access;help;roles;rm'= {
        }
        &'pvectl;access;help;acls'= {
            cand ls 'List RBAC ACL entries'
            cand set 'Create, update, or remove an RBAC ACL entry'
        }
        &'pvectl;access;help;acls;ls'= {
        }
        &'pvectl;access;help;acls;set'= {
        }
        &'pvectl;access;help;token'= {
            cand ls 'List API tokens for a user'
            cand create 'Create a user API token (prints secret once)'
            cand rm 'Delete a user API token'
        }
        &'pvectl;access;help;token;ls'= {
        }
        &'pvectl;access;help;token;create'= {
        }
        &'pvectl;access;help;token;rm'= {
        }
        &'pvectl;access;help;groups'= {
            cand ls 'List RBAC groups'
            cand create 'Create an RBAC group'
            cand update 'Update an RBAC group'
            cand rm 'Delete an RBAC group'
        }
        &'pvectl;access;help;groups;ls'= {
        }
        &'pvectl;access;help;groups;create'= {
        }
        &'pvectl;access;help;groups;update'= {
        }
        &'pvectl;access;help;groups;rm'= {
        }
        &'pvectl;access;help;domains'= {
            cand ls 'List authentication realms/domains'
            cand sync 'Sync users and groups from an authentication realm'
        }
        &'pvectl;access;help;domains;ls'= {
        }
        &'pvectl;access;help;domains;sync'= {
        }
        &'pvectl;access;help;help'= {
        }
        &'pvectl;snap'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List snapshots for a guest'
            cand create 'Create a snapshot'
            cand rollback 'Rollback a guest to a snapshot (requires --force/--yes)'
            cand del 'Delete a snapshot (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;snap;ls'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;snap;create'= {
            cand --description 'Optional snapshot description'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --vmstate 'Include RAM state (QEMU VMs only)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;snap;rollback'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -f 'Confirm destructive snapshot rollback (required safety guard)'
            cand -y 'Confirm destructive snapshot rollback (required safety guard)'
            cand --force 'Confirm destructive snapshot rollback (required safety guard)'
            cand --yes 'Confirm destructive snapshot rollback (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;snap;del'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the Proxmox task to complete (bounded by --timeout)'
            cand -f 'Confirm destructive snapshot deletion (required safety guard)'
            cand -y 'Confirm destructive snapshot deletion (required safety guard)'
            cand --force 'Confirm destructive snapshot deletion (required safety guard)'
            cand --yes 'Confirm destructive snapshot deletion (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;snap;help'= {
            cand ls 'List snapshots for a guest'
            cand create 'Create a snapshot'
            cand rollback 'Rollback a guest to a snapshot (requires --force/--yes)'
            cand del 'Delete a snapshot (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;snap;help;ls'= {
        }
        &'pvectl;snap;help;create'= {
        }
        &'pvectl;snap;help;rollback'= {
        }
        &'pvectl;snap;help;del'= {
        }
        &'pvectl;snap;help;help'= {
        }
        &'pvectl;logs'= {
            cand --level 'Minimum severity level filter'
            cand --service 'Filter syslog entries by systemd service name (forwarded to Proxmox API)'
            cand --limit 'Maximum log entries per node'
            cand --since 'Start time filter: ''now'', relative duration (e.g. ''0s'', ''30m'', ''1h'', ''2d''), ''YYYY-MM-DD[ HH:MM:SS]'', or ''all'' (defaults to config ''[defaults].logs_since'' or ''1h''; ''all'' scans the full Proxmox journal and may time out on large journals—prefer a bounded window or increase -t/--timeout)'
            cand --until 'End time filter: ''now'', relative duration (e.g. ''0s'', ''30m'', ''1h'', ''2d''), or ''YYYY-MM-DD[ HH:MM:SS]'''
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;tasks'= {
            cand --limit 'Maximum tasks to fetch per node'
            cand --status 'Filter tasks by status'
            cand --since 'Start time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]'
            cand --until 'End time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]'
            cand --type 'Filter tasks by Proxmox task type (e.g. ''vzstart'', ''vzdump''; forwarded as typefilter)'
            cand --vmid 'Filter tasks by guest VMID'
            cand --user 'Filter tasks by Proxmox user (e.g. ''root@pam''; forwarded as userfilter)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --errors 'Show only failed tasks (alias for --status error)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand status 'Inspect status of a specific task UPID'
            cand wait 'Wait for a specific task UPID to complete'
            cand log 'Read log lines for a specific task UPID'
            cand stop 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;tasks;status'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;tasks;wait'= {
            cand --timeout 'Override timeout in seconds (defaults to global --timeout)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;tasks;log'= {
            cand --limit 'Maximum log lines to fetch'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;tasks;stop'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;tasks;help'= {
            cand status 'Inspect status of a specific task UPID'
            cand wait 'Wait for a specific task UPID to complete'
            cand log 'Read log lines for a specific task UPID'
            cand stop 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;tasks;help;status'= {
        }
        &'pvectl;tasks;help;wait'= {
        }
        &'pvectl;tasks;help;log'= {
        }
        &'pvectl;tasks;help;stop'= {
        }
        &'pvectl;tasks;help;help'= {
        }
        &'pvectl;storage'= {
            cand --content 'Filter storage pools by supported content type (e.g. ''iso'', ''vztmpl'', ''images'', ''backup'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --active 'Show only active storage pools'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand defs 'List cluster-wide storage definitions (`GET /storage`)'
            cand info 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)'
            cand scan 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)'
            cand upload 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)'
            cand prune-backups 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)'
            cand content 'List volumes inside a storage pool'
            cand download 'Download a remote file URL directly to Proxmox storage'
            cand rm 'Delete a volume from Proxmox storage (requires --force/--yes)'
            cand add 'Add a cluster storage definition (`POST /storage`)'
            cand update 'Update a cluster storage definition (`PUT /storage/{storage}`)'
            cand rm-def 'Remove a cluster storage definition (`DELETE /storage/{storage}`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;storage;defs'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Aggregate storage definitions across all independent clusters and standalone nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;info'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;scan'= {
            cand --server 'Remote server address (required for nfs, cifs, iscsi, pbs)'
            cand --username 'Optional authentication username (cifs, pbs)'
            cand --password 'Optional authentication password (cifs, pbs)'
            cand --password-env 'Name of environment variable containing scan password'
            cand --password-cmd 'Command whose first stdout line provides scan password'
            cand --domain 'Optional SMB domain (cifs)'
            cand --fingerprint 'Optional PBS TLS certificate fingerprint'
            cand --port 'Optional remote port (pbs)'
            cand --vg 'Volume group name (required for lvmthin)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;upload'= {
            cand --content 'Content type (`iso` or `vztmpl`)'
            cand --filename 'Override remote filename on storage'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for upload task completion if Proxmox returns a UPID'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;prune-backups'= {
            cand --prune-backups 'Explicit Proxmox `prune-backups` retention spec (e.g. `keep-last=3,keep-daily=7`)'
            cand --keep-last 'Keep the last N backups'
            cand --keep-hourly 'Keep hourly backups for N hours'
            cand --keep-daily 'Keep daily backups for N days'
            cand --keep-weekly 'Keep weekly backups for N weeks'
            cand --keep-monthly 'Keep monthly backups for N months'
            cand --keep-yearly 'Keep yearly backups for N years'
            cand --vmid 'Restrict pruning to a specific VMID'
            cand --type 'Restrict pruning to guest type (`qemu` or `lxc`)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --dry-run 'Preview backups to keep/prune without deleting (`GET .../prunebackups`)'
            cand --keep-all 'Keep all backups'
            cand --wait 'Wait for the prune task to complete if Proxmox returns a UPID'
            cand -f 'Confirm destructive backup pruning (required unless --dry-run is set)'
            cand -y 'Confirm destructive backup pruning (required unless --dry-run is set)'
            cand --force 'Confirm destructive backup pruning (required unless --dry-run is set)'
            cand --yes 'Confirm destructive backup pruning (required unless --dry-run is set)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;content'= {
            cand --content 'Filter by content type (e.g. ''iso'', ''backup'', ''vztmpl'', ''images'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;download'= {
            cand --filename 'Target filename on storage'
            cand --content 'Content type (''iso'' or ''vztmpl'')'
            cand --checksum 'Optional expected checksum digest'
            cand --checksum-algorithm 'Checksum algorithm (e.g. ''sha256'', ''sha512'', ''md5'')'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait for the download task to complete (bounded by --timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive volume removal (required safety guard)'
            cand -y 'Confirm destructive volume removal (required safety guard)'
            cand --force 'Confirm destructive volume removal (required safety guard)'
            cand --yes 'Confirm destructive volume removal (required safety guard)'
            cand --wait 'Wait for the delete task to complete if Proxmox returns a UPID'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;add'= {
            cand --type 'Storage plugin type (e.g. `dir`, `nfs`, `cifs`, `zfspool`, `lvmthin`, `pbs`)'
            cand --content 'Allowed content types (comma-separated, e.g. `images,rootdir,iso,vztmpl,backup`)'
            cand --nodes 'Comma-separated list of cluster nodes allowed to use this storage'
            cand --enable 'Enable (`true`) or disable (`false`) the storage definition'
            cand --extra 'Extra Proxmox storage parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;update'= {
            cand --content 'Allowed content types (comma-separated)'
            cand --nodes 'Comma-separated list of cluster nodes'
            cand --enable 'Enable (`true`) or disable (`false`) the storage definition'
            cand --delete 'Comma-separated option keys to delete'
            cand --extra 'Extra Proxmox storage parameters as `key=value`'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;rm-def'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive storage definition removal (required safety guard)'
            cand -y 'Confirm destructive storage definition removal (required safety guard)'
            cand --force 'Confirm destructive storage definition removal (required safety guard)'
            cand --yes 'Confirm destructive storage definition removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;storage;help'= {
            cand defs 'List cluster-wide storage definitions (`GET /storage`)'
            cand info 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)'
            cand scan 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)'
            cand upload 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)'
            cand prune-backups 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)'
            cand content 'List volumes inside a storage pool'
            cand download 'Download a remote file URL directly to Proxmox storage'
            cand rm 'Delete a volume from Proxmox storage (requires --force/--yes)'
            cand add 'Add a cluster storage definition (`POST /storage`)'
            cand update 'Update a cluster storage definition (`PUT /storage/{storage}`)'
            cand rm-def 'Remove a cluster storage definition (`DELETE /storage/{storage}`)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;storage;help;defs'= {
        }
        &'pvectl;storage;help;info'= {
        }
        &'pvectl;storage;help;scan'= {
        }
        &'pvectl;storage;help;upload'= {
        }
        &'pvectl;storage;help;prune-backups'= {
        }
        &'pvectl;storage;help;content'= {
        }
        &'pvectl;storage;help;download'= {
        }
        &'pvectl;storage;help;rm'= {
        }
        &'pvectl;storage;help;add'= {
        }
        &'pvectl;storage;help;update'= {
        }
        &'pvectl;storage;help;rm-def'= {
        }
        &'pvectl;storage;help;help'= {
        }
        &'pvectl;wake'= {
            cand --via 'SSH relay host to dispatch WoL packet from (overrides node.wol_relay)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --wait 'Wait until TCP port 22 and Proxmox API port 8006 become reachable'
            cand --check-only 'Only check whether the node is already reachable without sending WoL'
            cand --force 'Send WoL packet even if node already appears reachable'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;templates'= {
            cand --storage 'Filter templates by storage name (when listing)'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List available LXC OS templates across nodes and storages'
            cand upload 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage'
            cand prune 'Prune older LXC templates while keeping the newest N per node/storage'
            cand refresh 'Rebuild and sanitize an updated LXC OS template using a temporary builder container'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;templates;ls'= {
            cand --storage 'Filter templates by storage name'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;templates;upload'= {
            cand --storage 'Destination Proxmox template storage name'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Upload to all configured Proxmox nodes'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;templates;prune'= {
            cand --keep 'Number of newest matching templates to keep per node and storage'
            cand --match 'Filter templates by substring or glob pattern (e.g. ''debian-13-*'')'
            cand --storage 'Restrict pruning to a specific template storage name'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --dry-run 'Preview templates that would be deleted without removing them'
            cand -f 'Confirm destructive template pruning (required unless --dry-run is set)'
            cand -y 'Confirm destructive template pruning (required unless --dry-run is set)'
            cand --force 'Confirm destructive template pruning (required unless --dry-run is set)'
            cand --yes 'Confirm destructive template pruning (required unless --dry-run is set)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;templates;refresh'= {
            cand --base 'Base template volid or partial match (defaults to lxc_defaults.template_match)'
            cand --dest 'Explicit destination template filename (auto-generated from OS metadata if omitted)'
            cand --vmid 'Explicit temporary builder VMID (auto-allocated via cluster/nextid if omitted)'
            cand --storage 'Builder container rootfs storage pool (defaults to lxc_defaults.storage)'
            cand --template-storage 'Proxmox storage name holding templates to refresh after export'
            cand --dumpdir 'Target template cache directory on the Proxmox host'
            cand --bridge 'Builder container network bridge (defaults to lxc_defaults.bridge)'
            cand --compress 'Compression format passed to vzdump'
            cand --prune-keep 'After refreshing, prune older matching templates keeping the N newest per node and storage'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --all 'Refresh templates across all configured Proxmox nodes'
            cand --force 'Overwrite destination template if --dest already exists'
            cand --dry-run 'Preview builder/update/export plan without mutating the node'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;templates;help'= {
            cand ls 'List available LXC OS templates across nodes and storages'
            cand upload 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage'
            cand prune 'Prune older LXC templates while keeping the newest N per node/storage'
            cand refresh 'Rebuild and sanitize an updated LXC OS template using a temporary builder container'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;templates;help;ls'= {
        }
        &'pvectl;templates;help;upload'= {
        }
        &'pvectl;templates;help;prune'= {
        }
        &'pvectl;templates;help;refresh'= {
        }
        &'pvectl;templates;help;help'= {
        }
        &'pvectl;init'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --force 'Overwrite existing .pvectl.toml'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;auth'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand set 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)'
            cand rm 'Remove a node API token from the OS keyring (requires --force/--yes)'
            cand status 'Show API token resolution status per configured node (env vs keyring vs missing)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;auth;set'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --stdin 'Read API token from standard input instead of interactive prompt'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;auth;rm'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -f 'Confirm destructive keyring token removal (required safety guard)'
            cand -y 'Confirm destructive keyring token removal (required safety guard)'
            cand --force 'Confirm destructive keyring token removal (required safety guard)'
            cand --yes 'Confirm destructive keyring token removal (required safety guard)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;auth;status'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;auth;help'= {
            cand set 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)'
            cand rm 'Remove a node API token from the OS keyring (requires --force/--yes)'
            cand status 'Show API token resolution status per configured node (env vs keyring vs missing)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;auth;help;set'= {
        }
        &'pvectl;auth;help;rm'= {
        }
        &'pvectl;auth;help;status'= {
        }
        &'pvectl;auth;help;help'= {
        }
        &'pvectl;doctor'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;completions'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;man'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;update'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;help'= {
            cand ls 'List nodes, LXC containers, and QEMU VMs across configured nodes'
            cand exec 'Execute a command on a single guest or fan out in parallel'
            cand push 'Copy local file(s) or directories into a guest (LXC via pct push, QEMU via SSH)'
            cand pull 'Copy a file or directory from a guest to the local machine (LXC via pct pull, QEMU via SSH)'
            cand ip 'Resolve and print a guest''s primary IP address'
            cand resolve 'Resolve a guest target (VMID or hostname) to its owning node and metadata'
            cand ct 'Create and manage LXC containers'
            cand vm 'Manage QEMU virtual machines'
            cand node 'Manage and run commands on Proxmox host nodes'
            cand cluster 'Inspect Proxmox cluster quorum, status, metrics, and day-2 operations'
            cand ceph 'Inspect Ceph health, status, pools, OSDs, and monitors'
            cand firewall 'Manage Proxmox cluster, node, and guest firewall rules, aliases, and security groups'
            cand sdn 'Manage Proxmox Software-Defined Networking (SDN) zones, vnets, and apply'
            cand access 'Manage Proxmox RBAC users, roles, and ACLs'
            cand snap 'Manage guest snapshots'
            cand logs 'Fetch and filter node syslog entries'
            cand tasks 'List recent, running, or failed node tasks'
            cand storage 'Inspect node storage pools and capacity across configured nodes'
            cand wake 'Wake an offline node via Wake-on-LAN and poll readiness'
            cand templates 'List, upload, prune, or refresh LXC OS templates across nodes and storages'
            cand init 'Write a starter .pvectl.toml configuration file'
            cand auth 'Manage Proxmox API tokens in the OS keyring'
            cand doctor 'Verify Proxmox API reachability, tokens, and SSH connectivity'
            cand completions 'Generate shell autocompletions script'
            cand man 'Generate UNIX roff man page'
            cand update 'Self-update pvectl from GitHub Releases'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;help;ls'= {
        }
        &'pvectl;help;exec'= {
        }
        &'pvectl;help;push'= {
        }
        &'pvectl;help;pull'= {
        }
        &'pvectl;help;ip'= {
        }
        &'pvectl;help;resolve'= {
        }
        &'pvectl;help;ct'= {
            cand create 'Create an LXC container (use --dry-run to preview commands)'
            cand start 'Start an LXC container (or multiple with --all / --match)'
            cand stop 'Stop an LXC container (or multiple with --all / --match)'
            cand shutdown 'Gracefully shut down an LXC container (or multiple with --all / --match)'
            cand restart 'Restart an LXC container (or multiple with --all / --match)'
            cand status 'Inspect LXC container status'
            cand config 'Inspect LXC container configuration'
            cand set 'Update LXC container configuration keys (key=value...)'
            cand clone 'Clone an LXC container or template'
            cand export 'Export an existing LXC container as an OS template (with vzdump lock check)'
            cand backup 'Create a vzdump backup archive for an LXC container'
            cand restore 'Restore an LXC container from a vzdump backup archive'
            cand convert 'Convert an LXC container between privileged and unprivileged modes'
            cand migrate 'Migrate an LXC container to another cluster node'
            cand template 'Convert an LXC container into a template'
            cand resize 'Resize an LXC container disk (e.g. `rootfs +10G`)'
            cand tag 'Manage semicolon-delimited tags on an LXC container'
            cand mount 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)'
            cand net 'Manage LXC container network interfaces (`net0`, `net1`, ...)'
            cand stats 'Show RRD resource usage stats for an LXC container'
            cand wait 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
            cand console 'Print the Proxmox web UI console URL for an LXC container'
            cand move-volume 'Move an LXC container volume to another storage or container'
            cand pending 'Show pending configuration changes awaiting reboot'
            cand rm 'Destroy (remove) an LXC container (requires --force/--yes)'
        }
        &'pvectl;help;ct;create'= {
        }
        &'pvectl;help;ct;start'= {
        }
        &'pvectl;help;ct;stop'= {
        }
        &'pvectl;help;ct;shutdown'= {
        }
        &'pvectl;help;ct;restart'= {
        }
        &'pvectl;help;ct;status'= {
        }
        &'pvectl;help;ct;config'= {
        }
        &'pvectl;help;ct;set'= {
        }
        &'pvectl;help;ct;clone'= {
        }
        &'pvectl;help;ct;export'= {
        }
        &'pvectl;help;ct;backup'= {
        }
        &'pvectl;help;ct;restore'= {
        }
        &'pvectl;help;ct;convert'= {
        }
        &'pvectl;help;ct;migrate'= {
        }
        &'pvectl;help;ct;template'= {
        }
        &'pvectl;help;ct;resize'= {
        }
        &'pvectl;help;ct;tag'= {
            cand add 'Add one or more tags while preserving existing tags'
            cand rm 'Remove one or more tags while preserving remaining tags'
            cand set 'Replace all tags on the guest (or clear all tags with --clear)'
        }
        &'pvectl;help;ct;tag;add'= {
        }
        &'pvectl;help;ct;tag;rm'= {
        }
        &'pvectl;help;ct;tag;set'= {
        }
        &'pvectl;help;ct;mount'= {
            cand add 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)'
            cand rm 'Remove an LXC container mountpoint (`mp0`, ...)'
        }
        &'pvectl;help;ct;mount;add'= {
        }
        &'pvectl;help;ct;mount;rm'= {
        }
        &'pvectl;help;ct;net'= {
            cand add 'Add or update a guest network interface (`net0`, `net1`, ...)'
            cand rm 'Remove a guest network interface (`net0`, `net1`, ...)'
        }
        &'pvectl;help;ct;net;add'= {
        }
        &'pvectl;help;ct;net;rm'= {
        }
        &'pvectl;help;ct;stats'= {
        }
        &'pvectl;help;ct;wait'= {
        }
        &'pvectl;help;ct;console'= {
        }
        &'pvectl;help;ct;move-volume'= {
        }
        &'pvectl;help;ct;pending'= {
        }
        &'pvectl;help;ct;rm'= {
        }
        &'pvectl;help;vm'= {
            cand create 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)'
            cand start 'Start a QEMU VM (or multiple with --all / --match)'
            cand stop 'Force-stop a QEMU VM (or multiple with --all / --match)'
            cand shutdown 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)'
            cand restart 'Reboot a QEMU VM (or multiple with --all / --match)'
            cand suspend 'Suspend a running QEMU VM'
            cand resume 'Resume a suspended QEMU VM'
            cand reset 'Hard-reset a running QEMU VM (requires --force/--yes)'
            cand status 'Inspect QEMU VM status'
            cand config 'Inspect QEMU VM configuration'
            cand set 'Update QEMU VM configuration keys (key=value...)'
            cand clone 'Clone a QEMU VM or template'
            cand backup 'Create a vzdump backup archive for a QEMU VM'
            cand restore 'Restore a QEMU VM from a vzdump backup archive'
            cand migrate 'Migrate a QEMU VM to another cluster node'
            cand template 'Convert a QEMU VM into a template'
            cand resize 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)'
            cand tag 'Manage semicolon-delimited tags on a QEMU VM'
            cand disk 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)'
            cand net 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)'
            cand cloudinit 'Configure QEMU VM Cloud-Init settings'
            cand pci 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)'
            cand usb 'Manage QEMU VM USB passthrough devices (`usb0`, ...)'
            cand stats 'Show RRD resource usage stats for a QEMU VM'
            cand wait 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
            cand console 'Print the Proxmox web UI console URL for a QEMU VM'
            cand move-disk 'Move a QEMU VM disk to another storage or VM'
            cand pending 'Show pending configuration changes awaiting reboot'
            cand agent 'Query or control the QEMU guest agent'
            cand rm 'Destroy (remove) a QEMU VM (requires --force/--yes)'
        }
        &'pvectl;help;vm;create'= {
        }
        &'pvectl;help;vm;start'= {
        }
        &'pvectl;help;vm;stop'= {
        }
        &'pvectl;help;vm;shutdown'= {
        }
        &'pvectl;help;vm;restart'= {
        }
        &'pvectl;help;vm;suspend'= {
        }
        &'pvectl;help;vm;resume'= {
        }
        &'pvectl;help;vm;reset'= {
        }
        &'pvectl;help;vm;status'= {
        }
        &'pvectl;help;vm;config'= {
        }
        &'pvectl;help;vm;set'= {
        }
        &'pvectl;help;vm;clone'= {
        }
        &'pvectl;help;vm;backup'= {
        }
        &'pvectl;help;vm;restore'= {
        }
        &'pvectl;help;vm;migrate'= {
        }
        &'pvectl;help;vm;template'= {
        }
        &'pvectl;help;vm;resize'= {
        }
        &'pvectl;help;vm;tag'= {
            cand add 'Add one or more tags while preserving existing tags'
            cand rm 'Remove one or more tags while preserving remaining tags'
            cand set 'Replace all tags on the guest (or clear all tags with --clear)'
        }
        &'pvectl;help;vm;tag;add'= {
        }
        &'pvectl;help;vm;tag;rm'= {
        }
        &'pvectl;help;vm;tag;set'= {
        }
        &'pvectl;help;vm;disk'= {
            cand add 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)'
            cand rm 'Remove (detach) a virtual disk from a QEMU VM'
        }
        &'pvectl;help;vm;disk;add'= {
        }
        &'pvectl;help;vm;disk;rm'= {
        }
        &'pvectl;help;vm;net'= {
            cand add 'Add or update a guest network interface (`net0`, `net1`, ...)'
            cand rm 'Remove a guest network interface (`net0`, `net1`, ...)'
        }
        &'pvectl;help;vm;net;add'= {
        }
        &'pvectl;help;vm;net;rm'= {
        }
        &'pvectl;help;vm;cloudinit'= {
            cand set 'Configure Cloud-Init parameters on a QEMU VM'
            cand dump 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)'
            cand regenerate 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)'
        }
        &'pvectl;help;vm;cloudinit;set'= {
        }
        &'pvectl;help;vm;cloudinit;dump'= {
        }
        &'pvectl;help;vm;cloudinit;regenerate'= {
        }
        &'pvectl;help;vm;pci'= {
            cand add 'Attach a PCI passthrough device (`hostpci0`, ...)'
            cand rm 'Remove a PCI passthrough device (`hostpci0`, ...)'
        }
        &'pvectl;help;vm;pci;add'= {
        }
        &'pvectl;help;vm;pci;rm'= {
        }
        &'pvectl;help;vm;usb'= {
            cand add 'Attach a USB passthrough device (`usb0`, ...)'
            cand rm 'Remove a USB passthrough device (`usb0`, ...)'
        }
        &'pvectl;help;vm;usb;add'= {
        }
        &'pvectl;help;vm;usb;rm'= {
        }
        &'pvectl;help;vm;stats'= {
        }
        &'pvectl;help;vm;wait'= {
        }
        &'pvectl;help;vm;console'= {
        }
        &'pvectl;help;vm;move-disk'= {
        }
        &'pvectl;help;vm;pending'= {
        }
        &'pvectl;help;vm;agent'= {
            cand ping 'Ping the QEMU guest agent'
            cand info 'Query supported QEMU guest agent commands and version'
            cand osinfo 'Query guest OS info via QEMU guest agent'
            cand fsinfo 'Query guest filesystem mounts via QEMU guest agent'
            cand network 'Query guest network interfaces via QEMU guest agent'
            cand shutdown 'Trigger graceful guest shutdown via QEMU guest agent'
            cand set-password 'Set a guest user''s password via QEMU guest agent'
        }
        &'pvectl;help;vm;agent;ping'= {
        }
        &'pvectl;help;vm;agent;info'= {
        }
        &'pvectl;help;vm;agent;osinfo'= {
        }
        &'pvectl;help;vm;agent;fsinfo'= {
        }
        &'pvectl;help;vm;agent;network'= {
        }
        &'pvectl;help;vm;agent;shutdown'= {
        }
        &'pvectl;help;vm;agent;set-password'= {
        }
        &'pvectl;help;vm;rm'= {
        }
        &'pvectl;help;node'= {
            cand exec 'Execute a command directly on one or all Proxmox host nodes over SSH'
            cand push 'Copy local file(s) or directories to Proxmox host node(s) over SSH'
            cand pull 'Copy a file or directory from a Proxmox host node over SSH'
            cand usb 'Inspect host USB devices via the Proxmox VE API (no SSH required)'
            cand pci 'Inspect host PCI devices via the Proxmox VE API (no SSH required)'
            cand services 'Inspect and control host systemd services via the Proxmox VE API'
            cand apt 'Inspect and refresh host APT package updates and versions via the Proxmox VE API'
            cand repo 'Inspect and configure host APT repositories via the Proxmox VE API'
            cand cert 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API'
            cand subscription 'Inspect or set host Proxmox subscription status via the Proxmox VE API'
            cand net 'Inspect and manage host network interfaces via the Proxmox VE API'
            cand stats 'Show RRD resource usage stats for Proxmox host node(s)'
            cand disks 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API'
            cand status 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API'
            cand power 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)'
            cand dns 'Inspect or update node DNS settings via the Proxmox VE API'
            cand hosts 'Inspect or update node `/etc/hosts` via the Proxmox VE API'
            cand time 'Inspect or update node timezone via the Proxmox VE API'
            cand journal 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API'
        }
        &'pvectl;help;node;exec'= {
        }
        &'pvectl;help;node;push'= {
        }
        &'pvectl;help;node;pull'= {
        }
        &'pvectl;help;node;usb'= {
        }
        &'pvectl;help;node;pci'= {
        }
        &'pvectl;help;node;services'= {
            cand ls 'List systemd services on Proxmox node(s)'
            cand start 'Start a service on a Proxmox node'
            cand stop 'Stop a service on a Proxmox node'
            cand restart 'Restart a service on a Proxmox node'
            cand reload 'Reload a service on a Proxmox node'
        }
        &'pvectl;help;node;services;ls'= {
        }
        &'pvectl;help;node;services;start'= {
        }
        &'pvectl;help;node;services;stop'= {
        }
        &'pvectl;help;node;services;restart'= {
        }
        &'pvectl;help;node;services;reload'= {
        }
        &'pvectl;help;node;apt'= {
            cand updates 'List pending APT package updates'
            cand update 'Refresh APT package index (`apt update`)'
            cand versions 'List installed Proxmox package versions'
        }
        &'pvectl;help;node;apt;updates'= {
        }
        &'pvectl;help;node;apt;update'= {
        }
        &'pvectl;help;node;apt;versions'= {
        }
        &'pvectl;help;node;repo'= {
            cand ls 'List configured APT repositories and standard handles'
            cand add 'Add a standard APT repository handle (e.g. ''no-subscription'')'
            cand enable 'Enable an APT repository entry by file path and 0-based index'
            cand disable 'Disable an APT repository entry by file path and 0-based index'
        }
        &'pvectl;help;node;repo;ls'= {
        }
        &'pvectl;help;node;repo;add'= {
        }
        &'pvectl;help;node;repo;enable'= {
        }
        &'pvectl;help;node;repo;disable'= {
        }
        &'pvectl;help;node;cert'= {
            cand ls 'List node TLS certificates'
            cand renew 'Renew (or order) an ACME certificate on a node'
            cand upload 'Upload a custom PEM certificate chain and private key'
        }
        &'pvectl;help;node;cert;ls'= {
        }
        &'pvectl;help;node;cert;renew'= {
        }
        &'pvectl;help;node;cert;upload'= {
        }
        &'pvectl;help;node;subscription'= {
            cand get 'Inspect node subscription status'
            cand set 'Set node subscription key'
            cand update 'Refresh node subscription status (`POST /nodes/{node}/subscription`)'
        }
        &'pvectl;help;node;subscription;get'= {
        }
        &'pvectl;help;node;subscription;set'= {
        }
        &'pvectl;help;node;subscription;update'= {
        }
        &'pvectl;help;node;net'= {
            cand ls 'List network interfaces on Proxmox node(s)'
            cand bridge 'Create a Linux bridge interface (`POST /nodes/{node}/network`)'
            cand bond 'Create a Linux bond interface (`POST /nodes/{node}/network`)'
            cand update 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)'
            cand rm 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)'
            cand apply 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)'
            cand revert 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)'
        }
        &'pvectl;help;node;net;ls'= {
        }
        &'pvectl;help;node;net;bridge'= {
        }
        &'pvectl;help;node;net;bond'= {
        }
        &'pvectl;help;node;net;update'= {
        }
        &'pvectl;help;node;net;rm'= {
        }
        &'pvectl;help;node;net;apply'= {
        }
        &'pvectl;help;node;net;revert'= {
        }
        &'pvectl;help;node;stats'= {
        }
        &'pvectl;help;node;disks'= {
            cand ls 'List physical disks on Proxmox node(s)'
            cand smart 'Inspect SMART health and attributes for a physical disk'
            cand zfs 'List, inspect, or create ZFS pools'
            cand lvm 'List LVM volume groups'
            cand lvmthin 'List LVM-thin pools'
            cand dir 'List directory storage mounts'
            cand wipe 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)'
        }
        &'pvectl;help;node;disks;ls'= {
        }
        &'pvectl;help;node;disks;smart'= {
        }
        &'pvectl;help;node;disks;zfs'= {
            cand ls 'List ZFS pools'
            cand show 'Inspect details of a single ZFS pool'
            cand create 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)'
        }
        &'pvectl;help;node;disks;zfs;ls'= {
        }
        &'pvectl;help;node;disks;zfs;show'= {
        }
        &'pvectl;help;node;disks;zfs;create'= {
        }
        &'pvectl;help;node;disks;lvm'= {
        }
        &'pvectl;help;node;disks;lvmthin'= {
        }
        &'pvectl;help;node;disks;dir'= {
        }
        &'pvectl;help;node;disks;wipe'= {
        }
        &'pvectl;help;node;status'= {
        }
        &'pvectl;help;node;power'= {
            cand reboot 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)'
            cand shutdown 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)'
        }
        &'pvectl;help;node;power;reboot'= {
        }
        &'pvectl;help;node;power;shutdown'= {
        }
        &'pvectl;help;node;dns'= {
            cand get 'Inspect node DNS configuration'
            cand set 'Update node DNS configuration'
        }
        &'pvectl;help;node;dns;get'= {
        }
        &'pvectl;help;node;dns;set'= {
        }
        &'pvectl;help;node;hosts'= {
            cand get 'Read node `/etc/hosts`'
            cand set 'Write node `/etc/hosts`'
        }
        &'pvectl;help;node;hosts;get'= {
        }
        &'pvectl;help;node;hosts;set'= {
        }
        &'pvectl;help;node;time'= {
            cand get 'Read node timezone and system time'
            cand set 'Set node timezone'
        }
        &'pvectl;help;node;time;get'= {
        }
        &'pvectl;help;node;time;set'= {
        }
        &'pvectl;help;node;journal'= {
        }
        &'pvectl;help;cluster'= {
            cand status 'Show cluster quorum state and member votes'
            cand mapping 'Manage cluster PCI/USB hardware mappings'
            cand log 'Read cluster event log'
            cand backup-schedule 'Manage cluster vzdump backup schedules'
            cand ha 'Manage cluster High Availability (HA) resources and groups'
            cand pool 'Manage cluster resource pools'
            cand replication 'Manage cluster ZFS replication jobs'
            cand metrics 'Manage cluster external metric servers (InfluxDB / Graphite)'
            cand create 'Create a new Proxmox VE cluster (`POST /cluster/config`)'
            cand join-info 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)'
            cand join 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)'
            cand resources 'Query single-call cluster resource inventory (`GET /cluster/resources`)'
            cand options 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)'
            cand notifications 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)'
        }
        &'pvectl;help;cluster;status'= {
        }
        &'pvectl;help;cluster;mapping'= {
            cand pci 'Manage cluster PCI resource mappings'
            cand usb 'Manage cluster USB resource mappings'
        }
        &'pvectl;help;cluster;mapping;pci'= {
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
        }
        &'pvectl;help;cluster;mapping;pci;ls'= {
        }
        &'pvectl;help;cluster;mapping;pci;set'= {
        }
        &'pvectl;help;cluster;mapping;pci;rm'= {
        }
        &'pvectl;help;cluster;mapping;usb'= {
            cand ls 'List cluster hardware mappings'
            cand set 'Create or update a cluster hardware mapping'
            cand rm 'Remove a cluster hardware mapping'
        }
        &'pvectl;help;cluster;mapping;usb;ls'= {
        }
        &'pvectl;help;cluster;mapping;usb;set'= {
        }
        &'pvectl;help;cluster;mapping;usb;rm'= {
        }
        &'pvectl;help;cluster;log'= {
        }
        &'pvectl;help;cluster;backup-schedule'= {
            cand ls 'List cluster backup schedules'
            cand create 'Create a cluster backup schedule'
            cand update 'Update an existing cluster backup schedule'
            cand rm 'Remove a cluster backup schedule'
        }
        &'pvectl;help;cluster;backup-schedule;ls'= {
        }
        &'pvectl;help;cluster;backup-schedule;create'= {
        }
        &'pvectl;help;cluster;backup-schedule;update'= {
        }
        &'pvectl;help;cluster;backup-schedule;rm'= {
        }
        &'pvectl;help;cluster;ha'= {
            cand ls 'List HA managed resources'
            cand groups 'List HA failover groups (defaults to listing groups)'
            cand rules 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)'
            cand add 'Add a guest to HA management'
            cand update 'Update an HA managed resource'
            cand rm 'Remove a resource from HA management'
        }
        &'pvectl;help;cluster;ha;ls'= {
        }
        &'pvectl;help;cluster;ha;groups'= {
            cand ls 'List HA failover groups'
        }
        &'pvectl;help;cluster;ha;groups;ls'= {
        }
        &'pvectl;help;cluster;ha;rules'= {
            cand ls 'List HA affinity rules (Proxmox VE 9+)'
            cand add 'Create an HA affinity rule (Proxmox VE 9+)'
            cand update 'Update an HA affinity rule (Proxmox VE 9+)'
            cand rm 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)'
        }
        &'pvectl;help;cluster;ha;rules;ls'= {
        }
        &'pvectl;help;cluster;ha;rules;add'= {
        }
        &'pvectl;help;cluster;ha;rules;update'= {
        }
        &'pvectl;help;cluster;ha;rules;rm'= {
        }
        &'pvectl;help;cluster;ha;add'= {
        }
        &'pvectl;help;cluster;ha;update'= {
        }
        &'pvectl;help;cluster;ha;rm'= {
        }
        &'pvectl;help;cluster;pool'= {
            cand ls 'List resource pools'
            cand show 'Show details and members of a resource pool'
            cand create 'Create a resource pool'
            cand update 'Update a resource pool''s comment or members'
            cand rm 'Delete a resource pool'
        }
        &'pvectl;help;cluster;pool;ls'= {
        }
        &'pvectl;help;cluster;pool;show'= {
        }
        &'pvectl;help;cluster;pool;create'= {
        }
        &'pvectl;help;cluster;pool;update'= {
        }
        &'pvectl;help;cluster;pool;rm'= {
        }
        &'pvectl;help;cluster;replication'= {
            cand ls 'List cluster replication jobs'
            cand create 'Create a cluster replication job'
            cand update 'Update a cluster replication job'
            cand rm 'Delete a cluster replication job'
        }
        &'pvectl;help;cluster;replication;ls'= {
        }
        &'pvectl;help;cluster;replication;create'= {
        }
        &'pvectl;help;cluster;replication;update'= {
        }
        &'pvectl;help;cluster;replication;rm'= {
        }
        &'pvectl;help;cluster;metrics'= {
            cand ls 'List external metric servers'
            cand show 'Show detailed configuration of a metric server'
            cand create 'Create an external metric server'
            cand update 'Update an external metric server'
            cand rm 'Delete an external metric server'
        }
        &'pvectl;help;cluster;metrics;ls'= {
        }
        &'pvectl;help;cluster;metrics;show'= {
        }
        &'pvectl;help;cluster;metrics;create'= {
        }
        &'pvectl;help;cluster;metrics;update'= {
        }
        &'pvectl;help;cluster;metrics;rm'= {
        }
        &'pvectl;help;cluster;create'= {
        }
        &'pvectl;help;cluster;join-info'= {
        }
        &'pvectl;help;cluster;join'= {
        }
        &'pvectl;help;cluster;resources'= {
        }
        &'pvectl;help;cluster;options'= {
            cand get 'Read cluster-wide options'
            cand set 'Update cluster-wide options'
        }
        &'pvectl;help;cluster;options;get'= {
        }
        &'pvectl;help;cluster;options;set'= {
        }
        &'pvectl;help;cluster;notifications'= {
            cand targets 'List configured notification targets'
            cand matchers 'List configured notification matchers'
            cand test 'Send a test notification to a target'
        }
        &'pvectl;help;cluster;notifications;targets'= {
        }
        &'pvectl;help;cluster;notifications;matchers'= {
        }
        &'pvectl;help;cluster;notifications;test'= {
        }
        &'pvectl;help;ceph'= {
            cand health 'Show a compact, agent-friendly Ceph cluster health summary'
            cand status 'Show detailed Ceph cluster status'
            cand pools 'List, create, or delete Ceph pools'
            cand osds 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)'
            cand monitors 'List Ceph monitors'
        }
        &'pvectl;help;ceph;health'= {
        }
        &'pvectl;help;ceph;status'= {
        }
        &'pvectl;help;ceph;pools'= {
            cand ls 'List Ceph pools'
            cand create 'Create a Ceph pool'
            cand rm 'Delete a Ceph pool (requires --force/--yes)'
        }
        &'pvectl;help;ceph;pools;ls'= {
        }
        &'pvectl;help;ceph;pools;create'= {
        }
        &'pvectl;help;ceph;pools;rm'= {
        }
        &'pvectl;help;ceph;osds'= {
        }
        &'pvectl;help;ceph;monitors'= {
        }
        &'pvectl;help;firewall'= {
            cand rules 'List, add, or delete firewall rules'
            cand aliases 'List, create, update, or delete firewall aliases'
            cand groups 'Manage cluster firewall security groups and their rules'
            cand options 'Read or update firewall options at cluster, node, or guest scope'
            cand ipset 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope'
            cand log 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)'
        }
        &'pvectl;help;firewall;rules'= {
            cand ls 'List firewall rules'
            cand add 'Add a firewall rule'
            cand rm 'Delete a firewall rule by position'
        }
        &'pvectl;help;firewall;rules;ls'= {
        }
        &'pvectl;help;firewall;rules;add'= {
        }
        &'pvectl;help;firewall;rules;rm'= {
        }
        &'pvectl;help;firewall;aliases'= {
            cand ls 'List firewall aliases'
            cand create 'Create a firewall alias'
            cand update 'Update a firewall alias'
            cand rm 'Delete a firewall alias'
        }
        &'pvectl;help;firewall;aliases;ls'= {
        }
        &'pvectl;help;firewall;aliases;create'= {
        }
        &'pvectl;help;firewall;aliases;update'= {
        }
        &'pvectl;help;firewall;aliases;rm'= {
        }
        &'pvectl;help;firewall;groups'= {
            cand ls 'List cluster firewall security groups'
            cand create 'Create a cluster firewall security group'
            cand rm 'Delete a cluster firewall security group'
            cand rules 'List, add, or delete rules inside a security group'
        }
        &'pvectl;help;firewall;groups;ls'= {
        }
        &'pvectl;help;firewall;groups;create'= {
        }
        &'pvectl;help;firewall;groups;rm'= {
        }
        &'pvectl;help;firewall;groups;rules'= {
            cand ls 'List rules in the security group'
            cand add 'Add a rule to the security group'
            cand rm 'Delete a rule from the security group by position'
        }
        &'pvectl;help;firewall;groups;rules;ls'= {
        }
        &'pvectl;help;firewall;groups;rules;add'= {
        }
        &'pvectl;help;firewall;groups;rules;rm'= {
        }
        &'pvectl;help;firewall;options'= {
            cand get 'Read firewall options'
            cand set 'Update firewall options'
        }
        &'pvectl;help;firewall;options;get'= {
        }
        &'pvectl;help;firewall;options;set'= {
        }
        &'pvectl;help;firewall;ipset'= {
            cand ls 'List firewall IP sets'
            cand create 'Create a firewall IP set'
            cand rm 'Delete a firewall IP set'
            cand entries 'List CIDR entries inside a firewall IP set'
            cand add-entry 'Add a CIDR entry to a firewall IP set'
            cand rm-entry 'Remove a CIDR entry from a firewall IP set'
        }
        &'pvectl;help;firewall;ipset;ls'= {
        }
        &'pvectl;help;firewall;ipset;create'= {
        }
        &'pvectl;help;firewall;ipset;rm'= {
        }
        &'pvectl;help;firewall;ipset;entries'= {
        }
        &'pvectl;help;firewall;ipset;add-entry'= {
        }
        &'pvectl;help;firewall;ipset;rm-entry'= {
        }
        &'pvectl;help;firewall;log'= {
        }
        &'pvectl;help;sdn'= {
            cand zones 'List, create, or delete SDN zones'
            cand vnets 'List, create, or delete SDN virtual networks (vnets)'
            cand apply 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)'
        }
        &'pvectl;help;sdn;zones'= {
            cand ls 'List SDN zones'
            cand create 'Create an SDN zone'
            cand rm 'Delete an SDN zone'
        }
        &'pvectl;help;sdn;zones;ls'= {
        }
        &'pvectl;help;sdn;zones;create'= {
        }
        &'pvectl;help;sdn;zones;rm'= {
        }
        &'pvectl;help;sdn;vnets'= {
            cand ls 'List SDN vnets'
            cand create 'Create an SDN vnet'
            cand rm 'Delete an SDN vnet'
        }
        &'pvectl;help;sdn;vnets;ls'= {
        }
        &'pvectl;help;sdn;vnets;create'= {
        }
        &'pvectl;help;sdn;vnets;rm'= {
        }
        &'pvectl;help;sdn;apply'= {
        }
        &'pvectl;help;access'= {
            cand users 'List, create, or delete RBAC users'
            cand roles 'List, create, update, or delete RBAC roles'
            cand acls 'List or update RBAC ACLs'
            cand token 'List, create, or delete user API tokens'
            cand groups 'List, create, update, or delete RBAC groups'
            cand domains 'List or sync authentication realms/domains'
        }
        &'pvectl;help;access;users'= {
            cand ls 'List RBAC users'
            cand create 'Create an RBAC user'
            cand rm 'Delete an RBAC user'
        }
        &'pvectl;help;access;users;ls'= {
        }
        &'pvectl;help;access;users;create'= {
        }
        &'pvectl;help;access;users;rm'= {
        }
        &'pvectl;help;access;roles'= {
            cand ls 'List RBAC roles'
            cand create 'Create an RBAC role'
            cand update 'Update an RBAC role''s privileges'
            cand rm 'Delete an RBAC role'
        }
        &'pvectl;help;access;roles;ls'= {
        }
        &'pvectl;help;access;roles;create'= {
        }
        &'pvectl;help;access;roles;update'= {
        }
        &'pvectl;help;access;roles;rm'= {
        }
        &'pvectl;help;access;acls'= {
            cand ls 'List RBAC ACL entries'
            cand set 'Create, update, or remove an RBAC ACL entry'
        }
        &'pvectl;help;access;acls;ls'= {
        }
        &'pvectl;help;access;acls;set'= {
        }
        &'pvectl;help;access;token'= {
            cand ls 'List API tokens for a user'
            cand create 'Create a user API token (prints secret once)'
            cand rm 'Delete a user API token'
        }
        &'pvectl;help;access;token;ls'= {
        }
        &'pvectl;help;access;token;create'= {
        }
        &'pvectl;help;access;token;rm'= {
        }
        &'pvectl;help;access;groups'= {
            cand ls 'List RBAC groups'
            cand create 'Create an RBAC group'
            cand update 'Update an RBAC group'
            cand rm 'Delete an RBAC group'
        }
        &'pvectl;help;access;groups;ls'= {
        }
        &'pvectl;help;access;groups;create'= {
        }
        &'pvectl;help;access;groups;update'= {
        }
        &'pvectl;help;access;groups;rm'= {
        }
        &'pvectl;help;access;domains'= {
            cand ls 'List authentication realms/domains'
            cand sync 'Sync users and groups from an authentication realm'
        }
        &'pvectl;help;access;domains;ls'= {
        }
        &'pvectl;help;access;domains;sync'= {
        }
        &'pvectl;help;snap'= {
            cand ls 'List snapshots for a guest'
            cand create 'Create a snapshot'
            cand rollback 'Rollback a guest to a snapshot (requires --force/--yes)'
            cand del 'Delete a snapshot (requires --force/--yes)'
        }
        &'pvectl;help;snap;ls'= {
        }
        &'pvectl;help;snap;create'= {
        }
        &'pvectl;help;snap;rollback'= {
        }
        &'pvectl;help;snap;del'= {
        }
        &'pvectl;help;logs'= {
        }
        &'pvectl;help;tasks'= {
            cand status 'Inspect status of a specific task UPID'
            cand wait 'Wait for a specific task UPID to complete'
            cand log 'Read log lines for a specific task UPID'
            cand stop 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)'
        }
        &'pvectl;help;tasks;status'= {
        }
        &'pvectl;help;tasks;wait'= {
        }
        &'pvectl;help;tasks;log'= {
        }
        &'pvectl;help;tasks;stop'= {
        }
        &'pvectl;help;storage'= {
            cand defs 'List cluster-wide storage definitions (`GET /storage`)'
            cand info 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)'
            cand scan 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)'
            cand upload 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)'
            cand prune-backups 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)'
            cand content 'List volumes inside a storage pool'
            cand download 'Download a remote file URL directly to Proxmox storage'
            cand rm 'Delete a volume from Proxmox storage (requires --force/--yes)'
            cand add 'Add a cluster storage definition (`POST /storage`)'
            cand update 'Update a cluster storage definition (`PUT /storage/{storage}`)'
            cand rm-def 'Remove a cluster storage definition (`DELETE /storage/{storage}`)'
        }
        &'pvectl;help;storage;defs'= {
        }
        &'pvectl;help;storage;info'= {
        }
        &'pvectl;help;storage;scan'= {
        }
        &'pvectl;help;storage;upload'= {
        }
        &'pvectl;help;storage;prune-backups'= {
        }
        &'pvectl;help;storage;content'= {
        }
        &'pvectl;help;storage;download'= {
        }
        &'pvectl;help;storage;rm'= {
        }
        &'pvectl;help;storage;add'= {
        }
        &'pvectl;help;storage;update'= {
        }
        &'pvectl;help;storage;rm-def'= {
        }
        &'pvectl;help;wake'= {
        }
        &'pvectl;help;templates'= {
            cand ls 'List available LXC OS templates across nodes and storages'
            cand upload 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage'
            cand prune 'Prune older LXC templates while keeping the newest N per node/storage'
            cand refresh 'Rebuild and sanitize an updated LXC OS template using a temporary builder container'
        }
        &'pvectl;help;templates;ls'= {
        }
        &'pvectl;help;templates;upload'= {
        }
        &'pvectl;help;templates;prune'= {
        }
        &'pvectl;help;templates;refresh'= {
        }
        &'pvectl;help;init'= {
        }
        &'pvectl;help;auth'= {
            cand set 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)'
            cand rm 'Remove a node API token from the OS keyring (requires --force/--yes)'
            cand status 'Show API token resolution status per configured node (env vs keyring vs missing)'
        }
        &'pvectl;help;auth;set'= {
        }
        &'pvectl;help;auth;rm'= {
        }
        &'pvectl;help;auth;status'= {
        }
        &'pvectl;help;doctor'= {
        }
        &'pvectl;help;completions'= {
        }
        &'pvectl;help;man'= {
        }
        &'pvectl;help;update'= {
        }
        &'pvectl;help;help'= {
        }
    ]
    $completions[$command]
}
