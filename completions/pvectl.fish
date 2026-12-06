# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_pvectl_global_optspecs
    string join \n C/config= n/node= o/output= concurrency= t/timeout= k/insecure h/help V/version
end

function __fish_pvectl_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_pvectl_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_pvectl_using_subcommand
    set -l cmd (__fish_pvectl_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c pvectl -n "__fish_pvectl_needs_command" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_needs_command" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_needs_command" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_needs_command" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_needs_command" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_needs_command" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_needs_command" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_needs_command" -s V -l version -d 'Print version'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "ls" -d 'List nodes, LXC containers, and QEMU VMs across configured nodes'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "exec" -d 'Execute a command on a single guest or fan out in parallel'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "ip" -d 'Resolve and print a guest\'s primary IP address'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "ct" -d 'Create and manage LXC containers'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "vm" -d 'Manage QEMU virtual machines'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "snap" -d 'Manage guest snapshots'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "logs" -d 'Fetch and filter node syslog entries'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "wake" -d 'Wake an offline node via Wake-on-LAN and poll readiness'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "templates" -d 'List available LXC OS templates across nodes and storages'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "init" -d 'Write a starter .pvectl.toml configuration file'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "doctor" -d 'Verify Proxmox API reachability, tokens, and SSH connectivity'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "completions" -d 'Generate shell autocompletions script'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "man" -d 'Generate UNIX roff man page'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "update" -d 'Self-update pvectl from GitHub Releases'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -l type -d 'Filter by resource type' -r -f -a "lxc\t''
vm\t''
node\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -l status -d 'Filter by status' -r -f -a "running\t''
stopped\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l all -d 'Execute across all discovered guests'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l running -d 'Restrict fan-out targets to running guests'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -l ipv6 -d 'Print IPv6 address instead of IPv4'
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -f -a "create" -d 'Create an LXC container (use --dry-run to preview commands)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -f -a "start" -d 'Start an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -f -a "stop" -d 'Stop an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -f -a "shutdown" -d 'Gracefully shut down an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -f -a "restart" -d 'Restart an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -f -a "status" -d 'Inspect LXC container status'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l vmid -d 'Explicit container VMID' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l template -d 'Template volid or partial match (defaults to lxc_defaults.template_match)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l storage -d 'Rootfs storage pool' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l memory -d 'Memory in MiB' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l cores -d 'CPU cores' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l rootfs-gb -d 'Rootfs size in GiB' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l bridge -d 'Network bridge' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l dry-run -d 'Print generated pct create / bootstrap commands without executing'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l bootstrap -d 'Run idempotent post-create bootstrap (openssh-server, syncthing, purge cloud-init)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "create" -d 'Create an LXC container (use --dry-run to preview commands)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "start" -d 'Start an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Stop an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "shutdown" -d 'Gracefully shut down an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "restart" -d 'Restart an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "status" -d 'Inspect LXC container status'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -f -a "start" -d 'Start a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -f -a "stop" -d 'Force-stop a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -f -a "shutdown" -d 'Gracefully shut down a QEMU VM (ACPI / guest agent)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -f -a "restart" -d 'Reboot a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -f -a "status" -d 'Inspect QEMU VM status'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from start stop shutdown restart status help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "start" -d 'Start a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Force-stop a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "shutdown" -d 'Gracefully shut down a QEMU VM (ACPI / guest agent)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "restart" -d 'Reboot a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "status" -d 'Inspect QEMU VM status'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "ls" -d 'List snapshots for a guest'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "create" -d 'Create a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "rollback" -d 'Rollback a guest to a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "del" -d 'Delete a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -l description -d 'Optional snapshot description' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -l vmstate -d 'Include RAM state (QEMU VMs only)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "ls" -d 'List snapshots for a guest'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "create" -d 'Create a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "rollback" -d 'Rollback a guest to a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "del" -d 'Delete a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l level -d 'Minimum severity level filter' -r -f -a "err\t''
warn\t''
info\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l service -d 'Filter syslog lines by service/tag substring' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l limit -d 'Maximum log entries per node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l since -d 'Start time filter: relative duration (e.g. \'30m\', \'1h\', \'2d\') or \'YYYY-MM-DD[ HH:MM:SS]\'' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l via -d 'SSH relay host to dispatch WoL packet from (overrides node.wol_relay)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l wait -d 'Wait until TCP port 22 and Proxmox API port 8006 become reachable'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l check-only -d 'Only check whether the node is already reachable without sending WoL'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l force -d 'Send WoL packet even if node already appears reachable'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates" -l storage -d 'Filter templates by storage name' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand templates" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand templates" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -l force -d 'Overwrite existing .pvectl.toml'
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s t -l timeout -d 'Request/operation timeout in seconds' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "ls" -d 'List nodes, LXC containers, and QEMU VMs across configured nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "exec" -d 'Execute a command on a single guest or fan out in parallel'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "ip" -d 'Resolve and print a guest\'s primary IP address'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "ct" -d 'Create and manage LXC containers'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "vm" -d 'Manage QEMU virtual machines'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "snap" -d 'Manage guest snapshots'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "logs" -d 'Fetch and filter node syslog entries'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "wake" -d 'Wake an offline node via Wake-on-LAN and poll readiness'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "templates" -d 'List available LXC OS templates across nodes and storages'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "init" -d 'Write a starter .pvectl.toml configuration file'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "doctor" -d 'Verify Proxmox API reachability, tokens, and SSH connectivity'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "completions" -d 'Generate shell autocompletions script'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "man" -d 'Generate UNIX roff man page'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "update" -d 'Self-update pvectl from GitHub Releases'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec ip ct vm snap logs wake templates init doctor completions man update help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "create" -d 'Create an LXC container (use --dry-run to preview commands)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "start" -d 'Start an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "stop" -d 'Stop an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "shutdown" -d 'Gracefully shut down an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "restart" -d 'Restart an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "status" -d 'Inspect LXC container status'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "start" -d 'Start a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "stop" -d 'Force-stop a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "shutdown" -d 'Gracefully shut down a QEMU VM (ACPI / guest agent)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "restart" -d 'Reboot a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "status" -d 'Inspect QEMU VM status'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from snap" -f -a "ls" -d 'List snapshots for a guest'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from snap" -f -a "create" -d 'Create a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from snap" -f -a "rollback" -d 'Rollback a guest to a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from snap" -f -a "del" -d 'Delete a snapshot'
