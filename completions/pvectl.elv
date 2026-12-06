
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
            cand push 'Copy a local file into a guest (LXC via pct push, QEMU via SSH)'
            cand pull 'Copy a file from a guest to the local machine (LXC via pct pull, QEMU via SSH)'
            cand ip 'Resolve and print a guest''s primary IP address'
            cand ct 'Create and manage LXC containers'
            cand vm 'Manage QEMU virtual machines'
            cand snap 'Manage guest snapshots'
            cand logs 'Fetch and filter node syslog entries'
            cand tasks 'List recent, running, or failed node tasks'
            cand storage 'Inspect node storage pools and capacity across configured nodes'
            cand wake 'Wake an offline node via Wake-on-LAN and poll readiness'
            cand templates 'List available LXC OS templates across nodes and storages'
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
            cand --running 'Restrict fan-out targets to running guests'
            cand --stream 'Stream stdout/stderr directly to the terminal (single-target only)'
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
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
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
        &'pvectl;pull'= {
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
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
        &'pvectl;ip'= {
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
            cand start 'Start an LXC container'
            cand stop 'Stop an LXC container'
            cand shutdown 'Gracefully shut down an LXC container'
            cand restart 'Restart an LXC container'
            cand status 'Inspect LXC container status'
            cand clone 'Clone an LXC container or template'
            cand rm 'Destroy (remove) an LXC container (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;ct;create'= {
            cand --vmid 'Explicit container VMID'
            cand --template 'Template volid or partial match (defaults to lxc_defaults.template_match)'
            cand --storage 'Rootfs storage pool'
            cand --memory 'Memory in MiB'
            cand --cores 'CPU cores'
            cand --rootfs-gb 'Rootfs size in GiB'
            cand --bridge 'Network bridge'
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
            cand -o 'Output format'
            cand --output 'Output format'
            cand --concurrency 'Maximum concurrent node/guest requests'
            cand -t 'Request/operation timeout in seconds (0 disables timeout)'
            cand --timeout 'Request/operation timeout in seconds (0 disables timeout)'
            cand --dry-run 'Print generated pct create / bootstrap commands without executing'
            cand --bootstrap 'Run idempotent post-create bootstrap (openssh-server, syncthing, purge cloud-init)'
            cand -k 'Accept self-signed Proxmox TLS certificates'
            cand --insecure 'Accept self-signed Proxmox TLS certificates'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'pvectl;ct;start'= {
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
        &'pvectl;ct;stop'= {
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
        &'pvectl;ct;shutdown'= {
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
        &'pvectl;ct;restart'= {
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
            cand start 'Start an LXC container'
            cand stop 'Stop an LXC container'
            cand shutdown 'Gracefully shut down an LXC container'
            cand restart 'Restart an LXC container'
            cand status 'Inspect LXC container status'
            cand clone 'Clone an LXC container or template'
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
        &'pvectl;ct;help;clone'= {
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
            cand start 'Start a QEMU VM'
            cand stop 'Force-stop a QEMU VM'
            cand shutdown 'Gracefully shut down a QEMU VM (ACPI / guest agent)'
            cand restart 'Reboot a QEMU VM'
            cand status 'Inspect QEMU VM status'
            cand clone 'Clone a QEMU VM or template'
            cand rm 'Destroy (remove) a QEMU VM (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;start'= {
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
        &'pvectl;vm;stop'= {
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
        &'pvectl;vm;shutdown'= {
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
        &'pvectl;vm;restart'= {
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
            cand start 'Start a QEMU VM'
            cand stop 'Force-stop a QEMU VM'
            cand shutdown 'Gracefully shut down a QEMU VM (ACPI / guest agent)'
            cand restart 'Reboot a QEMU VM'
            cand status 'Inspect QEMU VM status'
            cand clone 'Clone a QEMU VM or template'
            cand rm 'Destroy (remove) a QEMU VM (requires --force/--yes)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'pvectl;vm;help;start'= {
        }
        &'pvectl;vm;help;stop'= {
        }
        &'pvectl;vm;help;shutdown'= {
        }
        &'pvectl;vm;help;restart'= {
        }
        &'pvectl;vm;help;status'= {
        }
        &'pvectl;vm;help;clone'= {
        }
        &'pvectl;vm;help;rm'= {
        }
        &'pvectl;vm;help;help'= {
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
            cand --since 'Start time filter: relative duration (e.g. ''30m'', ''1h'', ''2d'') or ''YYYY-MM-DD[ HH:MM:SS]'''
            cand -C 'Explicit configuration file path'
            cand --config 'Explicit configuration file path'
            cand -n 'Filter or target a specific Proxmox node'
            cand --node 'Filter or target a specific Proxmox node'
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
            cand push 'Copy a local file into a guest (LXC via pct push, QEMU via SSH)'
            cand pull 'Copy a file from a guest to the local machine (LXC via pct pull, QEMU via SSH)'
            cand ip 'Resolve and print a guest''s primary IP address'
            cand ct 'Create and manage LXC containers'
            cand vm 'Manage QEMU virtual machines'
            cand snap 'Manage guest snapshots'
            cand logs 'Fetch and filter node syslog entries'
            cand tasks 'List recent, running, or failed node tasks'
            cand storage 'Inspect node storage pools and capacity across configured nodes'
            cand wake 'Wake an offline node via Wake-on-LAN and poll readiness'
            cand templates 'List available LXC OS templates across nodes and storages'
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
        &'pvectl;help;ct'= {
            cand create 'Create an LXC container (use --dry-run to preview commands)'
            cand start 'Start an LXC container'
            cand stop 'Stop an LXC container'
            cand shutdown 'Gracefully shut down an LXC container'
            cand restart 'Restart an LXC container'
            cand status 'Inspect LXC container status'
            cand clone 'Clone an LXC container or template'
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
        &'pvectl;help;ct;clone'= {
        }
        &'pvectl;help;ct;rm'= {
        }
        &'pvectl;help;vm'= {
            cand start 'Start a QEMU VM'
            cand stop 'Force-stop a QEMU VM'
            cand shutdown 'Gracefully shut down a QEMU VM (ACPI / guest agent)'
            cand restart 'Reboot a QEMU VM'
            cand status 'Inspect QEMU VM status'
            cand clone 'Clone a QEMU VM or template'
            cand rm 'Destroy (remove) a QEMU VM (requires --force/--yes)'
        }
        &'pvectl;help;vm;start'= {
        }
        &'pvectl;help;vm;stop'= {
        }
        &'pvectl;help;vm;shutdown'= {
        }
        &'pvectl;help;vm;restart'= {
        }
        &'pvectl;help;vm;status'= {
        }
        &'pvectl;help;vm;clone'= {
        }
        &'pvectl;help;vm;rm'= {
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
        }
        &'pvectl;help;storage'= {
        }
        &'pvectl;help;wake'= {
        }
        &'pvectl;help;templates'= {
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
