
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
        &'pvectl;cluster;help'= {
            cand status 'Show cluster quorum state and member votes'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;cluster;help;status'= {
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
        &'pvectl;help;node;stats'= {
        }
        &'pvectl;help;cluster'= {
            cand status 'Show cluster quorum state and member votes'
        }
        &'pvectl;help;cluster;status'= {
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
