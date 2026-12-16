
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
            cand cluster 'Inspect Proxmox cluster quorum and membership status'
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
            cand reset 'Hard-reset a running QEMU VM'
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
        &'pvectl;vm;cloudinit;help'= {
            cand set 'Configure Cloud-Init parameters on a QEMU VM'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;cloudinit;help;set'= {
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
            cand reset 'Hard-reset a running QEMU VM'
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
        }
        &'pvectl;vm;help;cloudinit;set'= {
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
        &'pvectl;node;subscription;help'= {
            cand get 'Inspect node subscription status'
            cand set 'Set node subscription key'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;node;subscription;help;get'= {
        }
        &'pvectl;node;subscription;help;set'= {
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
            cand revert 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`)'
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
            cand revert 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`)'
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
        }
        &'pvectl;node;help;subscription;get'= {
        }
        &'pvectl;node;help;subscription;set'= {
        }
        &'pvectl;node;help;net'= {
            cand ls 'List network interfaces on Proxmox node(s)'
            cand bridge 'Create a Linux bridge interface (`POST /nodes/{node}/network`)'
            cand bond 'Create a Linux bond interface (`POST /nodes/{node}/network`)'
            cand update 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)'
            cand rm 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)'
            cand apply 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)'
            cand revert 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`)'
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
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
            cand ls 'List HA managed resources'
            cand groups 'List HA failover groups'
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
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;add'= {
            cand --state 'Requested resource state (`started`, `stopped`, `enabled`, `disabled`, `ignored`)'
            cand --group 'HA group name'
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
            cand --group 'HA group name'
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
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;cluster;ha;help'= {
            cand ls 'List HA managed resources'
            cand groups 'List HA failover groups'
            cand add 'Add a guest to HA management'
            cand update 'Update an HA managed resource'
            cand rm 'Remove a resource from HA management'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;ha;help;ls'= {
        }
        &'pvectl;cluster;ha;help;groups'= {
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
            cand --force 'Force removal without waiting for target cleanup'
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
        &'pvectl;cluster;help'= {
            cand status 'Show cluster quorum state and member votes'
            cand mapping 'Manage cluster PCI/USB hardware mappings'
            cand log 'Read cluster event log'
            cand backup-schedule 'Manage cluster vzdump backup schedules'
            cand ha 'Manage cluster High Availability (HA) resources and groups'
            cand pool 'Manage cluster resource pools'
            cand replication 'Manage cluster ZFS replication jobs'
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
            cand groups 'List HA failover groups'
            cand add 'Add a guest to HA management'
            cand update 'Update an HA managed resource'
            cand rm 'Remove a resource from HA management'
        }
        &'pvectl;cluster;help;ha;ls'= {
        }
        &'pvectl;cluster;help;ha;groups'= {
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
        &'pvectl;cluster;help;help'= {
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
            cand rollback 'Rollback a guest to a snapshot'
            cand del 'Delete a snapshot'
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
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;snap;help'= {
            cand ls 'List snapshots for a guest'
            cand create 'Create a snapshot'
            cand rollback 'Rollback a guest to a snapshot'
            cand del 'Delete a snapshot'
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
            cand --service 'Filter syslog lines by service/tag substring'
            cand --limit 'Maximum log entries per node'
            cand --since 'Start time filter: relative duration (e.g. ''30m'', ''1h'', ''2d''), ''YYYY-MM-DD[ HH:MM:SS]'', or ''all'' (defaults to config ''[defaults].logs_since'' or ''1h'')'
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
        &'pvectl;tasks;help'= {
            cand status 'Inspect status of a specific task UPID'
            cand wait 'Wait for a specific task UPID to complete'
            cand log 'Read log lines for a specific task UPID'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;tasks;help;status'= {
        }
        &'pvectl;tasks;help;wait'= {
        }
        &'pvectl;tasks;help;log'= {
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
            cand content 'List volumes inside a storage pool'
            cand download 'Download a remote file URL directly to Proxmox storage'
            cand rm 'Delete a volume from Proxmox storage (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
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
        &'pvectl;storage;help'= {
            cand content 'List volumes inside a storage pool'
            cand download 'Download a remote file URL directly to Proxmox storage'
            cand rm 'Delete a volume from Proxmox storage (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;storage;help;content'= {
        }
        &'pvectl;storage;help;download'= {
        }
        &'pvectl;storage;help;rm'= {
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
            cand rm 'Remove a node API token from the OS keyring'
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
            cand rm 'Remove a node API token from the OS keyring'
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
            cand cluster 'Inspect Proxmox cluster quorum and membership status'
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
            cand reset 'Hard-reset a running QEMU VM'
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
        }
        &'pvectl;help;vm;cloudinit;set'= {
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
        }
        &'pvectl;help;node;subscription;get'= {
        }
        &'pvectl;help;node;subscription;set'= {
        }
        &'pvectl;help;node;net'= {
            cand ls 'List network interfaces on Proxmox node(s)'
            cand bridge 'Create a Linux bridge interface (`POST /nodes/{node}/network`)'
            cand bond 'Create a Linux bond interface (`POST /nodes/{node}/network`)'
            cand update 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)'
            cand rm 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)'
            cand apply 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)'
            cand revert 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`)'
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
        &'pvectl;help;cluster'= {
            cand status 'Show cluster quorum state and member votes'
            cand mapping 'Manage cluster PCI/USB hardware mappings'
            cand log 'Read cluster event log'
            cand backup-schedule 'Manage cluster vzdump backup schedules'
            cand ha 'Manage cluster High Availability (HA) resources and groups'
            cand pool 'Manage cluster resource pools'
            cand replication 'Manage cluster ZFS replication jobs'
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
            cand groups 'List HA failover groups'
            cand add 'Add a guest to HA management'
            cand update 'Update an HA managed resource'
            cand rm 'Remove a resource from HA management'
        }
        &'pvectl;help;cluster;ha;ls'= {
        }
        &'pvectl;help;cluster;ha;groups'= {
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
        &'pvectl;help;snap'= {
            cand ls 'List snapshots for a guest'
            cand create 'Create a snapshot'
            cand rollback 'Rollback a guest to a snapshot'
            cand del 'Delete a snapshot'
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
        }
        &'pvectl;help;tasks;status'= {
        }
        &'pvectl;help;tasks;wait'= {
        }
        &'pvectl;help;tasks;log'= {
        }
        &'pvectl;help;storage'= {
            cand content 'List volumes inside a storage pool'
            cand download 'Download a remote file URL directly to Proxmox storage'
            cand rm 'Delete a volume from Proxmox storage (requires --force/--yes)'
        }
        &'pvectl;help;storage;content'= {
        }
        &'pvectl;help;storage;download'= {
        }
        &'pvectl;help;storage;rm'= {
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
            cand rm 'Remove a node API token from the OS keyring'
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
