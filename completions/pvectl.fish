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
complete -c pvectl -n "__fish_pvectl_needs_command" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_needs_command" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_needs_command" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_needs_command" -s V -l version -d 'Print version'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "ls" -d 'List nodes, LXC containers, and QEMU VMs across configured nodes'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "exec" -d 'Execute a command on a single guest or fan out in parallel'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "push" -d 'Copy local file(s) or directories into a guest (LXC via pct push, QEMU via SSH)'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "pull" -d 'Copy a file or directory from a guest to the local machine (LXC via pct pull, QEMU via SSH)'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "ip" -d 'Resolve and print a guest\'s primary IP address'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "resolve" -d 'Resolve a guest target (VMID or hostname) to its owning node and metadata'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "ct" -d 'Create and manage LXC containers'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "vm" -d 'Manage QEMU virtual machines'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "node" -d 'Manage and run commands on Proxmox host nodes'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "cluster" -d 'Inspect Proxmox cluster quorum, status, metrics, and day-2 operations'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "ceph" -d 'Inspect Ceph health, status, pools, OSDs, and monitors'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "firewall" -d 'Manage Proxmox cluster, node, and guest firewall rules, aliases, and security groups'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "sdn" -d 'Manage Proxmox Software-Defined Networking (SDN) zones, vnets, and apply'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "access" -d 'Manage Proxmox RBAC users, roles, and ACLs'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "snap" -d 'Manage guest snapshots'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "logs" -d 'Fetch and filter node syslog entries'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "tasks" -d 'List recent, running, or failed node tasks'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "storage" -d 'Inspect node storage pools and capacity across configured nodes'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "wake" -d 'Wake an offline node via Wake-on-LAN and poll readiness'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "templates" -d 'List, upload, prune, or refresh LXC OS templates across nodes and storages'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "init" -d 'Write a starter .pvectl.toml configuration file'
complete -c pvectl -n "__fish_pvectl_needs_command" -f -a "auth" -d 'Manage Proxmox API tokens in the OS keyring'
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
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ls" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l type -d 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)' -r -f -a "lxc\t''
vm\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l cwd -d 'Working directory inside the guest before running the command' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l env -d 'Environment variable to set inside the guest (KEY=VAL, repeatable)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l script -d 'Local script file to execute on the guest(s)' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l all -d 'Execute across all discovered guests'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l running -d 'Restrict target resolution or fan-out to running guests'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l fuzzy -d 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l stream -d 'Stream stdout/stderr directly to the terminal (single-target only; defaults timeout to 0 unless -t/--timeout is set)'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -l stdin -d 'Forward stdin to the remote command (single-target only)'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s l -l login -d 'Run inside a login shell so profile PATH (e.g. /usr/local/bin, ~/.local/bin) and environment are loaded'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand exec" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -s m -l mode -l perms -d 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -l type -d 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)' -r -f -a "lxc\t''
vm\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -l mkdir -d 'Create missing remote parent directories before copying'
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -s r -l recursive -d 'Copy directories recursively'
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -l running -d 'Restrict target resolution to running guests'
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -l fuzzy -d 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -l agent -d 'Transfer directly via Proxmox QEMU guest agent API (no SSH; single-file QEMU VMs only)'
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand push" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -l type -d 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)' -r -f -a "lxc\t''
vm\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -s r -l recursive -d 'Copy directories recursively'
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -l running -d 'Restrict target resolution to running guests'
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -l fuzzy -d 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -l agent -d 'Transfer directly via Proxmox QEMU guest agent API (no SSH; single-file QEMU VMs only)'
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand pull" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -l type -d 'Filter or fast-path by guest type (`--type lxc` with `-n <node>` and numeric `<vmid>` resolves IP via `pct exec` without API calls)' -r -f -a "lxc\t''
vm\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -l ipv6 -d 'Print IPv6 address instead of IPv4'
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -l running -d 'Restrict target resolution to running guests'
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -l fuzzy -d 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ip" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -l type -d 'Filter resolution by guest type' -r -f -a "lxc\t''
vm\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -l running -d 'Restrict target resolution to running guests'
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -l fuzzy -d 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)'
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -l with-ip -d 'Also fetch the guest\'s primary IP address (defaults to IPv4 unless --ipv6 is set)'
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -l ipv4 -d 'Select IPv4 address only (default for --with-ip; implies --with-ip)'
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -l ipv6 -d 'Select IPv6 address only (implies --with-ip)'
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand resolve" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "create" -d 'Create an LXC container (use --dry-run to preview commands)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "start" -d 'Start an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "stop" -d 'Stop an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "shutdown" -d 'Gracefully shut down an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "restart" -d 'Restart an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "status" -d 'Inspect LXC container status'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "config" -d 'Inspect LXC container configuration'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "set" -d 'Update LXC container configuration keys (key=value...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "clone" -d 'Clone an LXC container or template'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "export" -d 'Export an existing LXC container as an OS template (with vzdump lock check)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "backup" -d 'Create a vzdump backup archive for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "restore" -d 'Restore an LXC container from a vzdump backup archive'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "convert" -d 'Convert an LXC container between privileged and unprivileged modes'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "migrate" -d 'Migrate an LXC container to another cluster node'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "template" -d 'Convert an LXC container into a template'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "resize" -d 'Resize an LXC container disk (e.g. `rootfs +10G`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "tag" -d 'Manage semicolon-delimited tags on an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "mount" -d 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "net" -d 'Manage LXC container network interfaces (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "stats" -d 'Show RRD resource usage stats for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "wait" -d 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "console" -d 'Print the Proxmox web UI console URL for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "move-volume" -d 'Move an LXC container volume to another storage or container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "pending" -d 'Show pending configuration changes awaiting reboot'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "rm" -d 'Destroy (remove) an LXC container (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and not __fish_seen_subcommand_from create start stop shutdown restart status config set clone export backup restore convert migrate template resize tag mount net stats wait console move-volume pending rm help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l vmid -d 'Explicit container VMID (auto-allocated via cluster/nextid if omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l template -d 'Template volid or partial match (auto-resolves newest matching volid; defaults to lxc_defaults.template_match)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l storage -d 'Rootfs storage pool' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l memory -d 'Memory in MiB' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l cores -d 'CPU cores' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l rootfs-gb -d 'Rootfs size in GiB' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l bridge -d 'Network bridge' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l nameserver -l dns -d 'DNS nameserver(s) (passed to `pct create --nameserver`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l ip -d 'Static IPv4/IPv6 CIDR (e.g. `192.168.1.50/24`) or `dhcp`' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l gw -d 'Default gateway IP address (used with static `--ip` or `--pin-dhcp`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l password-cmd -d 'Command run locally whose first stdout line sets the container root password' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l ssh-public-keys -d 'Local SSH public keys file uploaded for container root access' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l packages -d 'Packages to install during bootstrap (space- or comma-separated; implies `--bootstrap`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l pin-dhcp -d 'Acquire a DHCP lease on start and pin it as a static IP via `pct set --net0`'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l dry-run -d 'Print generated pct create / bootstrap commands without executing'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l bootstrap -d 'Run idempotent post-create bootstrap (openssh-server, syncthing, purge cloud-init)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -l no-rollback -d 'Keep the partial container instead of stopping and purging it on create/bootstrap failure'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from create" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -l all -d 'Execute across all discovered guests of this type'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -l wait -d 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -l all -d 'Execute across all discovered guests of this type'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -l wait -d 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -l all -d 'Execute across all discovered guests of this type'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -l wait -d 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from shutdown" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -l all -d 'Execute across all discovered guests of this type'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -l wait -d 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restart" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from config" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from config" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from config" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from config" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from config" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from config" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from config" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from set" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from set" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from set" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from set" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from set" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from set" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from set" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -l name -l hostname -d 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -l newid -d 'VMID for the cloned guest (auto-allocated via cluster/nextid if omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -l target -d 'Target Proxmox node for the clone' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -l storage -d 'Target storage pool for a full clone' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -l full -d 'Create a full independent copy instead of a linked clone'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from clone" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -l dest -d 'Destination template filename (extension auto-appended if omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -l compress -d 'Compression format passed to vzdump' -r -f -a "zstd\t''
gzip\t''
lzo\t''
none\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -l dumpdir -d 'Target template cache directory on the Proxmox host' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -l storage -d 'Proxmox storage name to refresh after export' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -l force -d 'Overwrite destination template if it already exists'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -l dry-run -d 'Preview commands without executing vzdump'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from export" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -l storage -d 'Target backup storage pool (Proxmox default when omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -l compress -d 'Compression format passed to vzdump' -r -f -a "zstd\t''
gzip\t''
lzo\t''
none\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -l mode -d 'Backup mode passed to vzdump' -r -f -a "snapshot\t''
suspend\t''
stop\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -l wait -d 'Wait for the Proxmox backup task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from backup" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -l storage -d 'Target rootfs storage pool' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -l privileged -d 'Restore as a privileged container (unprivileged=0)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -l unprivileged -d 'Restore as an unprivileged container (unprivileged=1)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -l force -d 'Overwrite an existing container with the same VMID'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -l wait -d 'Wait for the Proxmox restore task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from restore" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -l backup-storage -d 'Storage pool used for the temporary vzdump backup archive' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -l target-storage -d 'Rootfs storage pool for the restored container (defaults to lxc_defaults.storage)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -l privileged -d 'Convert container to privileged (unprivileged=0)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -l unprivileged -d 'Convert container to unprivileged (unprivileged=1)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -l dry-run -d 'Preview conversion plan without mutating the container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from convert" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -l to -d 'Destination cluster node name' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -l online -l restart -d 'Perform online/live migration (QEMU: online=1; LXC: restart=1)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -l wait -d 'Wait for the Proxmox migration task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from migrate" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from template" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from template" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from template" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from template" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from template" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from template" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from template" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from resize" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from resize" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from resize" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from resize" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from resize" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from resize" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from resize" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -f -a "add" -d 'Add one or more tags while preserving existing tags'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -f -a "rm" -d 'Remove one or more tags while preserving remaining tags'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -f -a "set" -d 'Replace all tags on the guest (or clear all tags with --clear)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from tag" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -f -a "add" -d 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -f -a "rm" -d 'Remove an LXC container mountpoint (`mp0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from mount" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -f -a "add" -d 'Add or update a guest network interface (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -f -a "rm" -d 'Remove a guest network interface (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from net" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stats" -l timeframe -d 'RRD aggregation timeframe' -r -f -a "hour\t''
day\t''
week\t''
month\t''
year\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stats" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stats" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stats" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stats" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stats" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stats" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from stats" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -l status -d 'Target guest status to wait for' -r -f -a "running\t''
stopped\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -l port -d 'Wait until TCP port(s) on the guest are accepting connections (repeatable)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -l ip -d 'Wait for a non-loopback primary IP address to be assigned'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -l ready -d 'Wait for guest readiness (LXC: pct exec; QEMU: guest-agent ping with SSH fallback)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from wait" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from console" -l console-type -d 'Proxmox web console viewer type' -r -f -a "novnc\t''
xtermjs\t''
spice\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from console" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from console" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from console" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from console" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from console" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from console" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from console" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -l storage -d 'Target storage pool name' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -l target-vmid -d 'Optional target container VMID to reassign the volume to' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -l target-volume -d 'Optional target volume slot on `--target-vmid`' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -l delete -d 'Delete the original volume after moving'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -l wait -d 'Wait for the move task to complete'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from move-volume" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from pending" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from pending" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from pending" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from pending" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from pending" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from pending" -l all -d 'Show all config keys, not just entries with pending or deleted changes'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from pending" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from pending" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -s f -s y -l force -l yes -d 'Confirm destructive guest removal (required safety guard)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -l purge -d 'Also remove guest from backup jobs, HA, and other configurations'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from rm" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "create" -d 'Create an LXC container (use --dry-run to preview commands)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "start" -d 'Start an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Stop an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "shutdown" -d 'Gracefully shut down an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "restart" -d 'Restart an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "status" -d 'Inspect LXC container status'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "config" -d 'Inspect LXC container configuration'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "set" -d 'Update LXC container configuration keys (key=value...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "clone" -d 'Clone an LXC container or template'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "export" -d 'Export an existing LXC container as an OS template (with vzdump lock check)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "backup" -d 'Create a vzdump backup archive for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "restore" -d 'Restore an LXC container from a vzdump backup archive'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "convert" -d 'Convert an LXC container between privileged and unprivileged modes'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "migrate" -d 'Migrate an LXC container to another cluster node'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "template" -d 'Convert an LXC container into a template'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "resize" -d 'Resize an LXC container disk (e.g. `rootfs +10G`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "tag" -d 'Manage semicolon-delimited tags on an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "mount" -d 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "net" -d 'Manage LXC container network interfaces (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "stats" -d 'Show RRD resource usage stats for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "wait" -d 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "console" -d 'Print the Proxmox web UI console URL for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "move-volume" -d 'Move an LXC container volume to another storage or container'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "pending" -d 'Show pending configuration changes awaiting reboot'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "rm" -d 'Destroy (remove) an LXC container (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ct; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "create" -d 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "start" -d 'Start a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "stop" -d 'Force-stop a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "shutdown" -d 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "restart" -d 'Reboot a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "suspend" -d 'Suspend a running QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "resume" -d 'Resume a suspended QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "reset" -d 'Hard-reset a running QEMU VM (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "status" -d 'Inspect QEMU VM status'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "config" -d 'Inspect QEMU VM configuration'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "set" -d 'Update QEMU VM configuration keys (key=value...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "clone" -d 'Clone a QEMU VM or template'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "backup" -d 'Create a vzdump backup archive for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "restore" -d 'Restore a QEMU VM from a vzdump backup archive'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "migrate" -d 'Migrate a QEMU VM to another cluster node'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "template" -d 'Convert a QEMU VM into a template'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "resize" -d 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "tag" -d 'Manage semicolon-delimited tags on a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "disk" -d 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "net" -d 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "cloudinit" -d 'Configure QEMU VM Cloud-Init settings'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "pci" -d 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "usb" -d 'Manage QEMU VM USB passthrough devices (`usb0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "stats" -d 'Show RRD resource usage stats for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "wait" -d 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "console" -d 'Print the Proxmox web UI console URL for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "move-disk" -d 'Move a QEMU VM disk to another storage or VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "pending" -d 'Show pending configuration changes awaiting reboot'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "agent" -d 'Query or control the QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "rm" -d 'Destroy (remove) a QEMU VM (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and not __fish_seen_subcommand_from create start stop shutdown restart suspend resume reset status config set clone backup restore migrate template resize tag disk net cloudinit pci usb stats wait console move-disk pending agent rm help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l vmid -d 'Explicit VMID (auto-allocated via cluster/nextid if omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l memory -d 'Memory in MiB' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l cores -d 'CPU cores per socket' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l sockets -d 'CPU sockets' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l ostype -d 'Proxmox guest OS type (e.g. \'l26\', \'win11\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l scsihw -d 'SCSI controller model' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l storage -d 'Primary disk storage pool (creates scsi0=<storage>:<disk_gb> when set)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l disk-gb -d 'Primary disk size in GiB when --storage is set (0 to skip disk)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l bridge -d 'Network bridge (creates net0=virtio,bridge=<bridge> when set)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l iso -d 'ISO volume ID or spec for CD-ROM drive ide2 (e.g. \'local:iso/debian.iso\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l set -d 'Extra Proxmox QEMU config key=value pairs (repeatable)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l no-agent -d 'Disable QEMU guest agent (enabled by default)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l start -d 'Start VM immediately after creation'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l wait -d 'Wait for the Proxmox create task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -l dry-run -d 'Print planned VM creation payload without creating the VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from create" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -l all -d 'Execute across all discovered guests of this type'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -l wait -d 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -l all -d 'Execute across all discovered guests of this type'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -l wait -d 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -l all -d 'Execute across all discovered guests of this type'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -l wait -d 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from shutdown" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -l match -d 'Glob pattern matching guest hostname (e.g. \'web-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -l all -d 'Execute across all discovered guests of this type'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -l wait -d 'Wait for the Proxmox task(s) to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restart" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from suspend" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from suspend" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from suspend" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from suspend" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from suspend" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from suspend" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from suspend" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from suspend" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resume" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resume" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resume" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resume" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resume" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resume" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resume" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resume" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -s f -s y -l force -l yes -d 'Confirm destructive hard reset (required safety guard)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from reset" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from config" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from config" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from config" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from config" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from config" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from config" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from config" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from set" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from set" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from set" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from set" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from set" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from set" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from set" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -l name -l hostname -d 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -l newid -d 'VMID for the cloned guest (auto-allocated via cluster/nextid if omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -l target -d 'Target Proxmox node for the clone' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -l storage -d 'Target storage pool for a full clone' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -l full -d 'Create a full independent copy instead of a linked clone'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from clone" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -l storage -d 'Target backup storage pool (Proxmox default when omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -l compress -d 'Compression format passed to vzdump' -r -f -a "zstd\t''
gzip\t''
lzo\t''
none\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -l mode -d 'Backup mode passed to vzdump' -r -f -a "snapshot\t''
suspend\t''
stop\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -l wait -d 'Wait for the Proxmox backup task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from backup" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -l storage -d 'Target disk storage pool' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -l force -d 'Overwrite an existing VM with the same VMID'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -l start -d 'Start VM immediately after restore'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -l wait -d 'Wait for the Proxmox restore task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from restore" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -l to -d 'Destination cluster node name' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -l online -l restart -d 'Perform online/live migration (QEMU: online=1; LXC: restart=1)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -l wait -d 'Wait for the Proxmox migration task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from migrate" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from template" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from template" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from template" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from template" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from template" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from template" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from template" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resize" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resize" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resize" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resize" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resize" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resize" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from resize" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -f -a "add" -d 'Add one or more tags while preserving existing tags'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -f -a "rm" -d 'Remove one or more tags while preserving remaining tags'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -f -a "set" -d 'Replace all tags on the guest (or clear all tags with --clear)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from tag" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -f -a "add" -d 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -f -a "rm" -d 'Remove (detach) a virtual disk from a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from disk" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -f -a "add" -d 'Add or update a guest network interface (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -f -a "rm" -d 'Remove a guest network interface (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from net" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -f -a "set" -d 'Configure Cloud-Init parameters on a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -f -a "dump" -d 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -f -a "regenerate" -d 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from cloudinit" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -f -a "add" -d 'Attach a PCI passthrough device (`hostpci0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -f -a "rm" -d 'Remove a PCI passthrough device (`hostpci0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pci" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -f -a "add" -d 'Attach a USB passthrough device (`usb0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -f -a "rm" -d 'Remove a USB passthrough device (`usb0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from usb" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stats" -l timeframe -d 'RRD aggregation timeframe' -r -f -a "hour\t''
day\t''
week\t''
month\t''
year\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stats" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stats" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stats" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stats" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stats" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stats" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from stats" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -l status -d 'Target guest status to wait for' -r -f -a "running\t''
stopped\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -l port -d 'Wait until TCP port(s) on the guest are accepting connections (repeatable)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -l ip -d 'Wait for a non-loopback primary IP address to be assigned'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -l ready -d 'Wait for guest readiness (LXC: pct exec; QEMU: guest-agent ping with SSH fallback)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from wait" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from console" -l console-type -d 'Proxmox web console viewer type' -r -f -a "novnc\t''
xtermjs\t''
spice\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from console" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from console" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from console" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from console" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from console" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from console" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from console" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -l storage -d 'Target storage pool name' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -l format -d 'Target disk image format (`raw`, `qcow2`, `vmdk`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -l target-vmid -d 'Optional target VMID to reassign the disk to' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -l target-disk -d 'Optional target disk slot on `--target-vmid`' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -l delete -d 'Delete the original disk after moving'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -l wait -d 'Wait for the move task to complete'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from move-disk" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pending" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pending" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pending" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pending" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pending" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pending" -l all -d 'Show all config keys, not just entries with pending or deleted changes'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pending" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from pending" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -f -a "ping" -d 'Ping the QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -f -a "info" -d 'Query supported QEMU guest agent commands and version'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -f -a "osinfo" -d 'Query guest OS info via QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -f -a "fsinfo" -d 'Query guest filesystem mounts via QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -f -a "network" -d 'Query guest network interfaces via QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -f -a "shutdown" -d 'Trigger graceful guest shutdown via QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -f -a "set-password" -d 'Set a guest user\'s password via QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from agent" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -s f -s y -l force -l yes -d 'Confirm destructive guest removal (required safety guard)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -l purge -d 'Also remove guest from backup jobs, HA, and other configurations'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from rm" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "create" -d 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "start" -d 'Start a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Force-stop a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "shutdown" -d 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "restart" -d 'Reboot a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "suspend" -d 'Suspend a running QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "resume" -d 'Resume a suspended QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "reset" -d 'Hard-reset a running QEMU VM (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "status" -d 'Inspect QEMU VM status'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "config" -d 'Inspect QEMU VM configuration'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "set" -d 'Update QEMU VM configuration keys (key=value...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "clone" -d 'Clone a QEMU VM or template'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "backup" -d 'Create a vzdump backup archive for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "restore" -d 'Restore a QEMU VM from a vzdump backup archive'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "migrate" -d 'Migrate a QEMU VM to another cluster node'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "template" -d 'Convert a QEMU VM into a template'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "resize" -d 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "tag" -d 'Manage semicolon-delimited tags on a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "disk" -d 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "net" -d 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "cloudinit" -d 'Configure QEMU VM Cloud-Init settings'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "pci" -d 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "usb" -d 'Manage QEMU VM USB passthrough devices (`usb0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "stats" -d 'Show RRD resource usage stats for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "wait" -d 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "console" -d 'Print the Proxmox web UI console URL for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "move-disk" -d 'Move a QEMU VM disk to another storage or VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "pending" -d 'Show pending configuration changes awaiting reboot'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "agent" -d 'Query or control the QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "rm" -d 'Destroy (remove) a QEMU VM (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand vm; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "exec" -d 'Execute a command directly on one or all Proxmox host nodes over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "push" -d 'Copy local file(s) or directories to Proxmox host node(s) over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "pull" -d 'Copy a file or directory from a Proxmox host node over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "usb" -d 'Inspect host USB devices via the Proxmox VE API (no SSH required)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "pci" -d 'Inspect host PCI devices via the Proxmox VE API (no SSH required)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "services" -d 'Inspect and control host systemd services via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "apt" -d 'Inspect and refresh host APT package updates and versions via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "repo" -d 'Inspect and configure host APT repositories via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "cert" -d 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "subscription" -d 'Inspect or set host Proxmox subscription status via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "net" -d 'Inspect and manage host network interfaces via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "stats" -d 'Show RRD resource usage stats for Proxmox host node(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "disks" -d 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "status" -d 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "power" -d 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "dns" -d 'Inspect or update node DNS settings via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "hosts" -d 'Inspect or update node `/etc/hosts` via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "time" -d 'Inspect or update node timezone via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "journal" -d 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and not __fish_seen_subcommand_from exec push pull usb pci services apt repo cert subscription net stats disks status power dns hosts time journal help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -l cwd -d 'Working directory on the Proxmox host before running the command' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -l env -d 'Environment variable to set on the Proxmox host (KEY=VAL, repeatable)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -l script -d 'Local script file to execute on the Proxmox host(s)' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -l all -d 'Execute across all configured Proxmox nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -l stream -d 'Stream stdout/stderr directly to the terminal (single-target only)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -l stdin -d 'Forward stdin to the remote command (single-target only)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from exec" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -s m -l mode -l perms -d 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -l all -d 'Push to all configured Proxmox nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -l mkdir -d 'Create missing remote parent directories before copying'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -s r -l recursive -d 'Copy directories recursively'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from push" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pull" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pull" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pull" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pull" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pull" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pull" -s r -l recursive -d 'Copy directories recursively'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pull" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pull" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from usb" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from usb" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from usb" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from usb" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from usb" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from usb" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from usb" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pci" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pci" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pci" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pci" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pci" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pci" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from pci" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -f -a "ls" -d 'List systemd services on Proxmox node(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -f -a "start" -d 'Start a service on a Proxmox node'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -f -a "stop" -d 'Stop a service on a Proxmox node'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -f -a "restart" -d 'Restart a service on a Proxmox node'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -f -a "reload" -d 'Reload a service on a Proxmox node'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from services" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -f -a "updates" -d 'List pending APT package updates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -f -a "update" -d 'Refresh APT package index (`apt update`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -f -a "versions" -d 'List installed Proxmox package versions'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from apt" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -f -a "ls" -d 'List configured APT repositories and standard handles'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -f -a "add" -d 'Add a standard APT repository handle (e.g. \'no-subscription\')'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -f -a "enable" -d 'Enable an APT repository entry by file path and 0-based index'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -f -a "disable" -d 'Disable an APT repository entry by file path and 0-based index'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from repo" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -f -a "ls" -d 'List node TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -f -a "renew" -d 'Renew (or order) an ACME certificate on a node'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -f -a "upload" -d 'Upload a custom PEM certificate chain and private key'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from cert" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -f -a "get" -d 'Inspect node subscription status'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -f -a "set" -d 'Set node subscription key'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -f -a "update" -d 'Refresh node subscription status (`POST /nodes/{node}/subscription`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from subscription" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -f -a "ls" -d 'List network interfaces on Proxmox node(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -f -a "bridge" -d 'Create a Linux bridge interface (`POST /nodes/{node}/network`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -f -a "bond" -d 'Create a Linux bond interface (`POST /nodes/{node}/network`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -f -a "update" -d 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -f -a "rm" -d 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -f -a "apply" -d 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -f -a "revert" -d 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from net" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from stats" -l timeframe -d 'RRD aggregation timeframe' -r -f -a "hour\t''
day\t''
week\t''
month\t''
year\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from stats" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from stats" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from stats" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from stats" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from stats" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from stats" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from stats" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -f -a "ls" -d 'List physical disks on Proxmox node(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -f -a "smart" -d 'Inspect SMART health and attributes for a physical disk'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -f -a "zfs" -d 'List, inspect, or create ZFS pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -f -a "lvm" -d 'List LVM volume groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -f -a "lvmthin" -d 'List LVM-thin pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -f -a "dir" -d 'List directory storage mounts'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -f -a "wipe" -d 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from disks" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -f -a "reboot" -d 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -f -a "shutdown" -d 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from power" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -f -a "get" -d 'Inspect node DNS configuration'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -f -a "set" -d 'Update node DNS configuration'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from dns" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -f -a "get" -d 'Read node `/etc/hosts`'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -f -a "set" -d 'Write node `/etc/hosts`'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from hosts" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -f -a "get" -d 'Read node timezone and system time'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -f -a "set" -d 'Set node timezone'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from time" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -l lastentries -l limit -d 'Limit to last N journal entries' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -l since -d 'Start time as UNIX epoch seconds, \'now\', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -l until -d 'End time as UNIX epoch seconds, \'now\', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -l startcursor -d 'Journal start cursor' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -l endcursor -d 'Journal end cursor' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -l all -d 'Fan out across all configured nodes concurrently'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from journal" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "exec" -d 'Execute a command directly on one or all Proxmox host nodes over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "push" -d 'Copy local file(s) or directories to Proxmox host node(s) over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "pull" -d 'Copy a file or directory from a Proxmox host node over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "usb" -d 'Inspect host USB devices via the Proxmox VE API (no SSH required)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "pci" -d 'Inspect host PCI devices via the Proxmox VE API (no SSH required)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "services" -d 'Inspect and control host systemd services via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "apt" -d 'Inspect and refresh host APT package updates and versions via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "repo" -d 'Inspect and configure host APT repositories via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "cert" -d 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "subscription" -d 'Inspect or set host Proxmox subscription status via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "net" -d 'Inspect and manage host network interfaces via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "stats" -d 'Show RRD resource usage stats for Proxmox host node(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "disks" -d 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "status" -d 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "power" -d 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "dns" -d 'Inspect or update node DNS settings via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "hosts" -d 'Inspect or update node `/etc/hosts` via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "time" -d 'Inspect or update node timezone via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "journal" -d 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand node; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "status" -d 'Show cluster quorum state and member votes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "mapping" -d 'Manage cluster PCI/USB hardware mappings'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "log" -d 'Read cluster event log'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "backup-schedule" -d 'Manage cluster vzdump backup schedules'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "ha" -d 'Manage cluster High Availability (HA) resources and groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "pool" -d 'Manage cluster resource pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "replication" -d 'Manage cluster ZFS replication jobs'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "metrics" -d 'Manage cluster external metric servers (InfluxDB / Graphite)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "create" -d 'Create a new Proxmox VE cluster (`POST /cluster/config`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "join-info" -d 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "join" -d 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "resources" -d 'Query single-call cluster resource inventory (`GET /cluster/resources`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "options" -d 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "notifications" -d 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and not __fish_seen_subcommand_from status mapping log backup-schedule ha pool replication metrics create join-info join resources options notifications help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from status" -l all -d 'Aggregate results across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -l all -d 'Aggregate device mappings across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -f -a "pci" -d 'Manage cluster PCI resource mappings'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -f -a "usb" -d 'Manage cluster USB resource mappings'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from mapping" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -l limit -d 'Maximum log entries to return' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -l all -d 'Aggregate cluster logs across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from log" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -l all -d 'Aggregate backup schedules across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -f -a "ls" -d 'List cluster backup schedules'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -f -a "create" -d 'Create a cluster backup schedule'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -f -a "update" -d 'Update an existing cluster backup schedule'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -f -a "rm" -d 'Remove a cluster backup schedule'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from backup-schedule" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -l all -d 'Aggregate HA resources, groups, or rules across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -f -a "ls" -d 'List HA managed resources'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -f -a "groups" -d 'List HA failover groups (defaults to listing groups)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -f -a "rules" -d 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -f -a "add" -d 'Add a guest to HA management'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -f -a "update" -d 'Update an HA managed resource'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -f -a "rm" -d 'Remove a resource from HA management'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from ha" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -l all -d 'Aggregate resource pools across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -f -a "ls" -d 'List resource pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -f -a "show" -d 'Show details and members of a resource pool'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -f -a "create" -d 'Create a resource pool'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -f -a "update" -d 'Update a resource pool\'s comment or members'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -f -a "rm" -d 'Delete a resource pool'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from pool" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -l all -d 'Aggregate replication jobs across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -f -a "ls" -d 'List cluster replication jobs'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -f -a "create" -d 'Create a cluster replication job'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -f -a "update" -d 'Update a cluster replication job'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -f -a "rm" -d 'Delete a cluster replication job'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from replication" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -l all -d 'Aggregate metric servers across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -f -a "ls" -d 'List external metric servers'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -f -a "show" -d 'Show detailed configuration of a metric server'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -f -a "create" -d 'Create an external metric server'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -f -a "update" -d 'Update an external metric server'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -f -a "rm" -d 'Delete an external metric server'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from metrics" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -l link0 -d 'Primary corosync ring0 address/IP (`link0`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -l link1 -d 'Secondary corosync ring1 address/IP (`link1`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -l extra -d 'Extra cluster creation parameters as `key=value`' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -l wait -d 'Wait for the cluster creation task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from create" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join-info" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join-info" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join-info" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join-info" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join-info" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join-info" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join-info" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l fingerprint -d 'Expected TLS certificate SHA-256 fingerprint of the peer' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l password -d 'Direct root password for peer authentication (prefer --password-env or --password-cmd)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l password-env -d 'Name of environment variable containing the peer password' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l password-cmd -d 'Command whose first stdout line provides the peer password' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l link0 -d 'Local corosync link0 address/IP (`link0`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l extra -d 'Extra cluster join parameters as `key=value`' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l force -d 'Force cluster join even if configuration warnings exist'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -l wait -d 'Wait for the cluster join task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from join" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -l type -d 'Filter by Proxmox resource type (`vm`, `storage`, `node`, `sdn`)' -r -f -a "vm\t''
storage\t''
node\t''
sdn\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -l all -d 'Aggregate resources across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from resources" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -l all -d 'Aggregate cluster options across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -f -a "get" -d 'Read cluster-wide options'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -f -a "set" -d 'Update cluster-wide options'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from options" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -l all -d 'Aggregate notification targets or matchers across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -f -a "targets" -d 'List configured notification targets'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -f -a "matchers" -d 'List configured notification matchers'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -f -a "test" -d 'Send a test notification to a target'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from notifications" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "status" -d 'Show cluster quorum state and member votes'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "mapping" -d 'Manage cluster PCI/USB hardware mappings'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "log" -d 'Read cluster event log'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "backup-schedule" -d 'Manage cluster vzdump backup schedules'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "ha" -d 'Manage cluster High Availability (HA) resources and groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "pool" -d 'Manage cluster resource pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "replication" -d 'Manage cluster ZFS replication jobs'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "metrics" -d 'Manage cluster external metric servers (InfluxDB / Graphite)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "create" -d 'Create a new Proxmox VE cluster (`POST /cluster/config`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "join-info" -d 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "join" -d 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "resources" -d 'Query single-call cluster resource inventory (`GET /cluster/resources`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "options" -d 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "notifications" -d 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand cluster; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -f -a "health" -d 'Show a compact, agent-friendly Ceph cluster health summary'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -f -a "status" -d 'Show detailed Ceph cluster status'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -f -a "pools" -d 'List, create, or delete Ceph pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -f -a "osds" -d 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -f -a "monitors" -d 'List Ceph monitors'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and not __fish_seen_subcommand_from health status pools osds monitors help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from health" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from health" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from health" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from health" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from health" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from health" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from health" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -f -a "ls" -d 'List Ceph pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -f -a "create" -d 'Create a Ceph pool'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -f -a "rm" -d 'Delete a Ceph pool (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from pools" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from osds" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from osds" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from osds" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from osds" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from osds" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from osds" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from osds" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from monitors" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from monitors" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from monitors" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from monitors" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from monitors" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from monitors" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from monitors" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from help" -f -a "health" -d 'Show a compact, agent-friendly Ceph cluster health summary'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from help" -f -a "status" -d 'Show detailed Ceph cluster status'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from help" -f -a "pools" -d 'List, create, or delete Ceph pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from help" -f -a "osds" -d 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from help" -f -a "monitors" -d 'List Ceph monitors'
complete -c pvectl -n "__fish_pvectl_using_subcommand ceph; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -f -a "rules" -d 'List, add, or delete firewall rules'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -f -a "aliases" -d 'List, create, update, or delete firewall aliases'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -f -a "groups" -d 'Manage cluster firewall security groups and their rules'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -f -a "options" -d 'Read or update firewall options at cluster, node, or guest scope'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -f -a "ipset" -d 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -f -a "log" -d 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and not __fish_seen_subcommand_from rules aliases groups options ipset log help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -l all -d 'Aggregate cluster-scoped rules across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -f -a "ls" -d 'List firewall rules'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -f -a "add" -d 'Add a firewall rule'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -f -a "rm" -d 'Delete a firewall rule by position'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from rules" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -l all -d 'Aggregate cluster-scoped aliases across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -f -a "ls" -d 'List firewall aliases'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -f -a "create" -d 'Create a firewall alias'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -f -a "update" -d 'Update a firewall alias'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -f -a "rm" -d 'Delete a firewall alias'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from aliases" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -l all -d 'Aggregate security groups across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -f -a "ls" -d 'List cluster firewall security groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -f -a "create" -d 'Create a cluster firewall security group'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -f -a "rm" -d 'Delete a cluster firewall security group'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -f -a "rules" -d 'List, add, or delete rules inside a security group'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from groups" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -l all -d 'Aggregate cluster-scoped firewall options across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -f -a "get" -d 'Read firewall options'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -f -a "set" -d 'Update firewall options'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from options" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -l all -d 'Aggregate cluster-scoped IP sets across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -f -a "ls" -d 'List firewall IP sets'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -f -a "create" -d 'Create a firewall IP set'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -f -a "rm" -d 'Delete a firewall IP set'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -f -a "entries" -d 'List CIDR entries inside a firewall IP set'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -f -a "add-entry" -d 'Add a CIDR entry to a firewall IP set'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -f -a "rm-entry" -d 'Remove a CIDR entry from a firewall IP set'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from ipset" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -l limit -d 'Maximum log entries to return' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -l start -d 'Starting line offset for pagination' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -l since -d 'Start time as UNIX epoch seconds, \'now\', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -l until -d 'End time as UNIX epoch seconds, \'now\', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -l all -d 'Fan out across all configured nodes concurrently'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from log" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from help" -f -a "rules" -d 'List, add, or delete firewall rules'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from help" -f -a "aliases" -d 'List, create, update, or delete firewall aliases'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from help" -f -a "groups" -d 'Manage cluster firewall security groups and their rules'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from help" -f -a "options" -d 'Read or update firewall options at cluster, node, or guest scope'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from help" -f -a "ipset" -d 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from help" -f -a "log" -d 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand firewall; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -f -a "zones" -d 'List, create, or delete SDN zones'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -f -a "vnets" -d 'List, create, or delete SDN virtual networks (vnets)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -f -a "apply" -d 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and not __fish_seen_subcommand_from zones vnets apply help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -l all -d 'Aggregate SDN zones across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -f -a "ls" -d 'List SDN zones'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -f -a "create" -d 'Create an SDN zone'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -f -a "rm" -d 'Delete an SDN zone'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from zones" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -l all -d 'Aggregate SDN vnets across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -f -a "ls" -d 'List SDN vnets'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -f -a "create" -d 'Create an SDN vnet'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -f -a "rm" -d 'Delete an SDN vnet'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from vnets" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from apply" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from apply" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from apply" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from apply" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from apply" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from apply" -l wait -d 'Wait for the SDN reload task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from apply" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from apply" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from help" -f -a "zones" -d 'List, create, or delete SDN zones'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from help" -f -a "vnets" -d 'List, create, or delete SDN virtual networks (vnets)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from help" -f -a "apply" -d 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand sdn; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -f -a "users" -d 'List, create, or delete RBAC users'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -f -a "roles" -d 'List, create, update, or delete RBAC roles'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -f -a "acls" -d 'List or update RBAC ACLs'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -f -a "token" -d 'List, create, or delete user API tokens'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -f -a "groups" -d 'List, create, update, or delete RBAC groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -f -a "domains" -d 'List or sync authentication realms/domains'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and not __fish_seen_subcommand_from users roles acls token groups domains help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -l all -d 'Aggregate users across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -f -a "ls" -d 'List RBAC users'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -f -a "create" -d 'Create an RBAC user'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -f -a "rm" -d 'Delete an RBAC user'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from users" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -l all -d 'Aggregate roles across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -f -a "ls" -d 'List RBAC roles'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -f -a "create" -d 'Create an RBAC role'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -f -a "update" -d 'Update an RBAC role\'s privileges'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -f -a "rm" -d 'Delete an RBAC role'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from roles" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -l all -d 'Aggregate ACL entries across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -f -a "ls" -d 'List RBAC ACL entries'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -f -a "set" -d 'Create, update, or remove an RBAC ACL entry'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from acls" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -f -a "ls" -d 'List API tokens for a user'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -f -a "create" -d 'Create a user API token (prints secret once)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -f -a "rm" -d 'Delete a user API token'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from token" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -l all -d 'Aggregate access groups across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -f -a "ls" -d 'List RBAC groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -f -a "create" -d 'Create an RBAC group'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -f -a "update" -d 'Update an RBAC group'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -f -a "rm" -d 'Delete an RBAC group'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from groups" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -l all -d 'Aggregate authentication realms/domains across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -f -a "ls" -d 'List authentication realms/domains'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -f -a "sync" -d 'Sync users and groups from an authentication realm'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from domains" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from help" -f -a "users" -d 'List, create, or delete RBAC users'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from help" -f -a "roles" -d 'List, create, update, or delete RBAC roles'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from help" -f -a "acls" -d 'List or update RBAC ACLs'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from help" -f -a "token" -d 'List, create, or delete user API tokens'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from help" -f -a "groups" -d 'List, create, update, or delete RBAC groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from help" -f -a "domains" -d 'List or sync authentication realms/domains'
complete -c pvectl -n "__fish_pvectl_using_subcommand access; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "ls" -d 'List snapshots for a guest'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "create" -d 'Create a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "rollback" -d 'Rollback a guest to a snapshot (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "del" -d 'Delete a snapshot (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and not __fish_seen_subcommand_from ls create rollback del help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from ls" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -l description -d 'Optional snapshot description' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -l vmstate -d 'Include RAM state (QEMU VMs only)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from create" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s f -s y -l force -l yes -d 'Confirm destructive snapshot rollback (required safety guard)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from rollback" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -l wait -d 'Wait for the Proxmox task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s f -s y -l force -l yes -d 'Confirm destructive snapshot deletion (required safety guard)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from del" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "ls" -d 'List snapshots for a guest'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "create" -d 'Create a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "rollback" -d 'Rollback a guest to a snapshot (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "del" -d 'Delete a snapshot (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand snap; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l level -d 'Minimum severity level filter' -r -f -a "err\t''
warn\t''
info\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l service -d 'Filter syslog entries by systemd service name (forwarded to Proxmox API)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l limit -d 'Maximum log entries per node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l since -d 'Start time filter: \'now\', relative duration (e.g. \'0s\', \'30m\', \'1h\', \'2d\'), \'YYYY-MM-DD[ HH:MM:SS]\', or \'all\' (defaults to config \'[defaults].logs_since\' or \'1h\'; \'all\' scans the full Proxmox journal and may time out on large journals—prefer a bounded window or increase -t/--timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l until -d 'End time filter: \'now\', relative duration (e.g. \'0s\', \'30m\', \'1h\', \'2d\'), or \'YYYY-MM-DD[ HH:MM:SS]\'' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand logs" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l limit -d 'Maximum tasks to fetch per node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l status -d 'Filter tasks by status' -r -f -a "running\t''
ok\t''
error\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l since -d 'Start time as UNIX epoch seconds, \'now\', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l until -d 'End time as UNIX epoch seconds, \'now\', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l type -d 'Filter tasks by Proxmox task type (e.g. \'vzstart\', \'vzdump\'; forwarded as typefilter)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l vmid -d 'Filter tasks by guest VMID' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l user -d 'Filter tasks by Proxmox user (e.g. \'root@pam\'; forwarded as userfilter)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -l errors -d 'Show only failed tasks (alias for --status error)'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -f -a "status" -d 'Inspect status of a specific task UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -f -a "wait" -d 'Wait for a specific task UPID to complete'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -f -a "log" -d 'Read log lines for a specific task UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -f -a "stop" -d 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and not __fish_seen_subcommand_from status wait log stop help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from wait" -l timeout -d 'Override timeout in seconds (defaults to global --timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from wait" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from wait" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from wait" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from wait" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from wait" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from wait" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from log" -l limit -d 'Maximum log lines to fetch' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from log" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from log" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from log" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from log" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from log" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from log" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from log" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from stop" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from stop" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from stop" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from stop" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from stop" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from stop" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from help" -f -a "status" -d 'Inspect status of a specific task UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from help" -f -a "wait" -d 'Wait for a specific task UPID to complete'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from help" -f -a "log" -d 'Read log lines for a specific task UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand tasks; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -l content -d 'Filter storage pools by supported content type (e.g. \'iso\', \'vztmpl\', \'images\', \'backup\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -l active -d 'Show only active storage pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "defs" -d 'List cluster-wide storage definitions (`GET /storage`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "info" -d 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "scan" -d 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "upload" -d 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "prune-backups" -d 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "content" -d 'List volumes inside a storage pool'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "download" -d 'Download a remote file URL directly to Proxmox storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "rm" -d 'Delete a volume from Proxmox storage (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "add" -d 'Add a cluster storage definition (`POST /storage`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "update" -d 'Update a cluster storage definition (`PUT /storage/{storage}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "rm-def" -d 'Remove a cluster storage definition (`DELETE /storage/{storage}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and not __fish_seen_subcommand_from defs info scan upload prune-backups content download rm add update rm-def help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from defs" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from defs" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from defs" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from defs" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from defs" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from defs" -l all -d 'Aggregate storage definitions across all independent clusters and standalone nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from defs" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from defs" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from info" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from info" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from info" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from info" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from info" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from info" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from info" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l server -d 'Remote server address (required for nfs, cifs, iscsi, pbs)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l username -d 'Optional authentication username (cifs, pbs)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l password -d 'Optional authentication password (cifs, pbs)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l password-env -d 'Name of environment variable containing scan password' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l password-cmd -d 'Command whose first stdout line provides scan password' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l domain -d 'Optional SMB domain (cifs)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l fingerprint -d 'Optional PBS TLS certificate fingerprint' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l port -d 'Optional remote port (pbs)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l vg -d 'Volume group name (required for lvmthin)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from scan" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -l content -d 'Content type (`iso` or `vztmpl`)' -r -f -a "iso\t''
vztmpl\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -l filename -d 'Override remote filename on storage' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -l wait -d 'Wait for upload task completion if Proxmox returns a UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from upload" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l prune-backups -d 'Explicit Proxmox `prune-backups` retention spec (e.g. `keep-last=3,keep-daily=7`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l keep-last -d 'Keep the last N backups' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l keep-hourly -d 'Keep hourly backups for N hours' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l keep-daily -d 'Keep daily backups for N days' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l keep-weekly -d 'Keep weekly backups for N weeks' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l keep-monthly -d 'Keep monthly backups for N months' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l keep-yearly -d 'Keep yearly backups for N years' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l vmid -d 'Restrict pruning to a specific VMID' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l type -d 'Restrict pruning to guest type (`qemu` or `lxc`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l dry-run -d 'Preview backups to keep/prune without deleting (`GET .../prunebackups`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l keep-all -d 'Keep all backups'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -l wait -d 'Wait for the prune task to complete if Proxmox returns a UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -s f -s y -l force -l yes -d 'Confirm destructive backup pruning (required unless --dry-run is set)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from prune-backups" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from content" -l content -d 'Filter by content type (e.g. \'iso\', \'backup\', \'vztmpl\', \'images\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from content" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from content" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from content" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from content" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from content" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from content" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from content" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -l filename -d 'Target filename on storage' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -l content -d 'Content type (\'iso\' or \'vztmpl\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -l checksum -d 'Optional expected checksum digest' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -l checksum-algorithm -d 'Checksum algorithm (e.g. \'sha256\', \'sha512\', \'md5\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -l wait -d 'Wait for the download task to complete (bounded by --timeout)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from download" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -s f -s y -l force -l yes -d 'Confirm destructive volume removal (required safety guard)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -l wait -d 'Wait for the delete task to complete if Proxmox returns a UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -l type -d 'Storage plugin type (e.g. `dir`, `nfs`, `cifs`, `zfspool`, `lvmthin`, `pbs`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -l content -d 'Allowed content types (comma-separated, e.g. `images,rootdir,iso,vztmpl,backup`)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -l nodes -d 'Comma-separated list of cluster nodes allowed to use this storage' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -l enable -d 'Enable (`true`) or disable (`false`) the storage definition' -r -f -a "true\t''
false\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -l extra -d 'Extra Proxmox storage parameters as `key=value`' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from add" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -l content -d 'Allowed content types (comma-separated)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -l nodes -d 'Comma-separated list of cluster nodes' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -l enable -d 'Enable (`true`) or disable (`false`) the storage definition' -r -f -a "true\t''
false\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -l delete -d 'Comma-separated option keys to delete' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -l extra -d 'Extra Proxmox storage parameters as `key=value`' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from update" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm-def" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm-def" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm-def" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm-def" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm-def" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm-def" -s f -s y -l force -l yes -d 'Confirm destructive storage definition removal (required safety guard)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm-def" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from rm-def" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "defs" -d 'List cluster-wide storage definitions (`GET /storage`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "info" -d 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "scan" -d 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "upload" -d 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "prune-backups" -d 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "content" -d 'List volumes inside a storage pool'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "download" -d 'Download a remote file URL directly to Proxmox storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "rm" -d 'Delete a volume from Proxmox storage (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "add" -d 'Add a cluster storage definition (`POST /storage`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "update" -d 'Update a cluster storage definition (`PUT /storage/{storage}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "rm-def" -d 'Remove a cluster storage definition (`DELETE /storage/{storage}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand storage; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l via -d 'SSH relay host to dispatch WoL packet from (overrides node.wol_relay)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l wait -d 'Wait until TCP port 22 and Proxmox API port 8006 become reachable'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l check-only -d 'Only check whether the node is already reachable without sending WoL'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -l force -d 'Send WoL packet even if node already appears reachable'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand wake" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -l storage -d 'Filter templates by storage name (when listing)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -f -a "ls" -d 'List available LXC OS templates across nodes and storages'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -f -a "upload" -d 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -f -a "prune" -d 'Prune older LXC templates while keeping the newest N per node/storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -f -a "refresh" -d 'Rebuild and sanitize an updated LXC OS template using a temporary builder container'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and not __fish_seen_subcommand_from ls upload prune refresh help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from ls" -l storage -d 'Filter templates by storage name' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from ls" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from ls" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from ls" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from ls" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from ls" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from ls" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from ls" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -l storage -d 'Destination Proxmox template storage name' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -l all -d 'Upload to all configured Proxmox nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from upload" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -l keep -d 'Number of newest matching templates to keep per node and storage' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -l match -d 'Filter templates by substring or glob pattern (e.g. \'debian-13-*\')' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -l storage -d 'Restrict pruning to a specific template storage name' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -l dry-run -d 'Preview templates that would be deleted without removing them'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -s f -s y -l force -l yes -d 'Confirm destructive template pruning (required unless --dry-run is set)'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from prune" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l base -d 'Base template volid or partial match (defaults to lxc_defaults.template_match)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l dest -d 'Explicit destination template filename (auto-generated from OS metadata if omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l vmid -d 'Explicit temporary builder VMID (auto-allocated via cluster/nextid if omitted)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l storage -d 'Builder container rootfs storage pool (defaults to lxc_defaults.storage)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l template-storage -d 'Proxmox storage name holding templates to refresh after export' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l dumpdir -d 'Target template cache directory on the Proxmox host' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l bridge -d 'Builder container network bridge (defaults to lxc_defaults.bridge)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l compress -d 'Compression format passed to vzdump' -r -f -a "zstd\t''
gzip\t''
lzo\t''
none\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l prune-keep -d 'After refreshing, prune older matching templates keeping the N newest per node and storage' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l all -d 'Refresh templates across all configured Proxmox nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l force -d 'Overwrite destination template if --dest already exists'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -l dry-run -d 'Preview builder/update/export plan without mutating the node'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from refresh" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from help" -f -a "ls" -d 'List available LXC OS templates across nodes and storages'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from help" -f -a "upload" -d 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from help" -f -a "prune" -d 'Prune older LXC templates while keeping the newest N per node/storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from help" -f -a "refresh" -d 'Rebuild and sanitize an updated LXC OS template using a temporary builder container'
complete -c pvectl -n "__fish_pvectl_using_subcommand templates; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -l force -d 'Overwrite existing .pvectl.toml'
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand init" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -f -a "set" -d 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -f -a "rm" -d 'Remove a node API token from the OS keyring (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -f -a "status" -d 'Show API token resolution status per configured node (env vs keyring vs missing)'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and not __fish_seen_subcommand_from set rm status help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from set" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from set" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from set" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from set" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from set" -l stdin -d 'Read API token from standard input instead of interactive prompt'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from set" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from set" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from rm" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from rm" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from rm" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from rm" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from rm" -s f -s y -l force -l yes -d 'Confirm destructive keyring token removal (required safety guard)'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from rm" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from rm" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from status" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from status" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from status" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from status" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from status" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from status" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from help" -f -a "set" -d 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from help" -f -a "rm" -d 'Remove a node API token from the OS keyring (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from help" -f -a "status" -d 'Show API token resolution status per configured node (env vs keyring vs missing)'
complete -c pvectl -n "__fish_pvectl_using_subcommand auth; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand doctor" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand completions" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand man" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s C -l config -d 'Explicit configuration file path' -r -F
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s n -l node -d 'Filter or target a specific Proxmox node' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s o -l output -d 'Output format' -r -f -a "table\t''
json\t''
plain\t''"
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -l concurrency -d 'Maximum concurrent node/guest requests' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s t -l timeout -d 'Request/operation timeout in seconds (0 disables timeout)' -r
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s k -l insecure -d 'Accept self-signed Proxmox TLS certificates'
complete -c pvectl -n "__fish_pvectl_using_subcommand update" -s h -l help -d 'Print help'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "ls" -d 'List nodes, LXC containers, and QEMU VMs across configured nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "exec" -d 'Execute a command on a single guest or fan out in parallel'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "push" -d 'Copy local file(s) or directories into a guest (LXC via pct push, QEMU via SSH)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "pull" -d 'Copy a file or directory from a guest to the local machine (LXC via pct pull, QEMU via SSH)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "ip" -d 'Resolve and print a guest\'s primary IP address'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "resolve" -d 'Resolve a guest target (VMID or hostname) to its owning node and metadata'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "ct" -d 'Create and manage LXC containers'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "vm" -d 'Manage QEMU virtual machines'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "node" -d 'Manage and run commands on Proxmox host nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "cluster" -d 'Inspect Proxmox cluster quorum, status, metrics, and day-2 operations'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "ceph" -d 'Inspect Ceph health, status, pools, OSDs, and monitors'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "firewall" -d 'Manage Proxmox cluster, node, and guest firewall rules, aliases, and security groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "sdn" -d 'Manage Proxmox Software-Defined Networking (SDN) zones, vnets, and apply'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "access" -d 'Manage Proxmox RBAC users, roles, and ACLs'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "snap" -d 'Manage guest snapshots'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "logs" -d 'Fetch and filter node syslog entries'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "tasks" -d 'List recent, running, or failed node tasks'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "storage" -d 'Inspect node storage pools and capacity across configured nodes'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "wake" -d 'Wake an offline node via Wake-on-LAN and poll readiness'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "templates" -d 'List, upload, prune, or refresh LXC OS templates across nodes and storages'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "init" -d 'Write a starter .pvectl.toml configuration file'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "auth" -d 'Manage Proxmox API tokens in the OS keyring'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "doctor" -d 'Verify Proxmox API reachability, tokens, and SSH connectivity'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "completions" -d 'Generate shell autocompletions script'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "man" -d 'Generate UNIX roff man page'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "update" -d 'Self-update pvectl from GitHub Releases'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and not __fish_seen_subcommand_from ls exec push pull ip resolve ct vm node cluster ceph firewall sdn access snap logs tasks storage wake templates init auth doctor completions man update help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "create" -d 'Create an LXC container (use --dry-run to preview commands)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "start" -d 'Start an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "stop" -d 'Stop an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "shutdown" -d 'Gracefully shut down an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "restart" -d 'Restart an LXC container (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "status" -d 'Inspect LXC container status'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "config" -d 'Inspect LXC container configuration'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "set" -d 'Update LXC container configuration keys (key=value...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "clone" -d 'Clone an LXC container or template'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "export" -d 'Export an existing LXC container as an OS template (with vzdump lock check)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "backup" -d 'Create a vzdump backup archive for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "restore" -d 'Restore an LXC container from a vzdump backup archive'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "convert" -d 'Convert an LXC container between privileged and unprivileged modes'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "migrate" -d 'Migrate an LXC container to another cluster node'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "template" -d 'Convert an LXC container into a template'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "resize" -d 'Resize an LXC container disk (e.g. `rootfs +10G`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "tag" -d 'Manage semicolon-delimited tags on an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "mount" -d 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "net" -d 'Manage LXC container network interfaces (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "stats" -d 'Show RRD resource usage stats for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "wait" -d 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "console" -d 'Print the Proxmox web UI console URL for an LXC container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "move-volume" -d 'Move an LXC container volume to another storage or container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "pending" -d 'Show pending configuration changes awaiting reboot'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ct" -f -a "rm" -d 'Destroy (remove) an LXC container (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "create" -d 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "start" -d 'Start a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "stop" -d 'Force-stop a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "shutdown" -d 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "restart" -d 'Reboot a QEMU VM (or multiple with --all / --match)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "suspend" -d 'Suspend a running QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "resume" -d 'Resume a suspended QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "reset" -d 'Hard-reset a running QEMU VM (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "status" -d 'Inspect QEMU VM status'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "config" -d 'Inspect QEMU VM configuration'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "set" -d 'Update QEMU VM configuration keys (key=value...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "clone" -d 'Clone a QEMU VM or template'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "backup" -d 'Create a vzdump backup archive for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "restore" -d 'Restore a QEMU VM from a vzdump backup archive'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "migrate" -d 'Migrate a QEMU VM to another cluster node'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "template" -d 'Convert a QEMU VM into a template'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "resize" -d 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "tag" -d 'Manage semicolon-delimited tags on a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "disk" -d 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "net" -d 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "cloudinit" -d 'Configure QEMU VM Cloud-Init settings'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "pci" -d 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "usb" -d 'Manage QEMU VM USB passthrough devices (`usb0`, ...)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "stats" -d 'Show RRD resource usage stats for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "wait" -d 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "console" -d 'Print the Proxmox web UI console URL for a QEMU VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "move-disk" -d 'Move a QEMU VM disk to another storage or VM'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "pending" -d 'Show pending configuration changes awaiting reboot'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "agent" -d 'Query or control the QEMU guest agent'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from vm" -f -a "rm" -d 'Destroy (remove) a QEMU VM (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "exec" -d 'Execute a command directly on one or all Proxmox host nodes over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "push" -d 'Copy local file(s) or directories to Proxmox host node(s) over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "pull" -d 'Copy a file or directory from a Proxmox host node over SSH'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "usb" -d 'Inspect host USB devices via the Proxmox VE API (no SSH required)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "pci" -d 'Inspect host PCI devices via the Proxmox VE API (no SSH required)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "services" -d 'Inspect and control host systemd services via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "apt" -d 'Inspect and refresh host APT package updates and versions via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "repo" -d 'Inspect and configure host APT repositories via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "cert" -d 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "subscription" -d 'Inspect or set host Proxmox subscription status via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "net" -d 'Inspect and manage host network interfaces via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "stats" -d 'Show RRD resource usage stats for Proxmox host node(s)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "disks" -d 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "status" -d 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "power" -d 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "dns" -d 'Inspect or update node DNS settings via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "hosts" -d 'Inspect or update node `/etc/hosts` via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "time" -d 'Inspect or update node timezone via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from node" -f -a "journal" -d 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "status" -d 'Show cluster quorum state and member votes'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "mapping" -d 'Manage cluster PCI/USB hardware mappings'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "log" -d 'Read cluster event log'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "backup-schedule" -d 'Manage cluster vzdump backup schedules'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "ha" -d 'Manage cluster High Availability (HA) resources and groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "pool" -d 'Manage cluster resource pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "replication" -d 'Manage cluster ZFS replication jobs'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "metrics" -d 'Manage cluster external metric servers (InfluxDB / Graphite)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "create" -d 'Create a new Proxmox VE cluster (`POST /cluster/config`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "join-info" -d 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "join" -d 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "resources" -d 'Query single-call cluster resource inventory (`GET /cluster/resources`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "options" -d 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from cluster" -f -a "notifications" -d 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ceph" -f -a "health" -d 'Show a compact, agent-friendly Ceph cluster health summary'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ceph" -f -a "status" -d 'Show detailed Ceph cluster status'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ceph" -f -a "pools" -d 'List, create, or delete Ceph pools'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ceph" -f -a "osds" -d 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from ceph" -f -a "monitors" -d 'List Ceph monitors'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from firewall" -f -a "rules" -d 'List, add, or delete firewall rules'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from firewall" -f -a "aliases" -d 'List, create, update, or delete firewall aliases'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from firewall" -f -a "groups" -d 'Manage cluster firewall security groups and their rules'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from firewall" -f -a "options" -d 'Read or update firewall options at cluster, node, or guest scope'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from firewall" -f -a "ipset" -d 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from firewall" -f -a "log" -d 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from sdn" -f -a "zones" -d 'List, create, or delete SDN zones'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from sdn" -f -a "vnets" -d 'List, create, or delete SDN virtual networks (vnets)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from sdn" -f -a "apply" -d 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from access" -f -a "users" -d 'List, create, or delete RBAC users'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from access" -f -a "roles" -d 'List, create, update, or delete RBAC roles'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from access" -f -a "acls" -d 'List or update RBAC ACLs'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from access" -f -a "token" -d 'List, create, or delete user API tokens'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from access" -f -a "groups" -d 'List, create, update, or delete RBAC groups'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from access" -f -a "domains" -d 'List or sync authentication realms/domains'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from snap" -f -a "ls" -d 'List snapshots for a guest'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from snap" -f -a "create" -d 'Create a snapshot'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from snap" -f -a "rollback" -d 'Rollback a guest to a snapshot (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from snap" -f -a "del" -d 'Delete a snapshot (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from tasks" -f -a "status" -d 'Inspect status of a specific task UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from tasks" -f -a "wait" -d 'Wait for a specific task UPID to complete'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from tasks" -f -a "log" -d 'Read log lines for a specific task UPID'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from tasks" -f -a "stop" -d 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "defs" -d 'List cluster-wide storage definitions (`GET /storage`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "info" -d 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "scan" -d 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "upload" -d 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "prune-backups" -d 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "content" -d 'List volumes inside a storage pool'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "download" -d 'Download a remote file URL directly to Proxmox storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "rm" -d 'Delete a volume from Proxmox storage (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "add" -d 'Add a cluster storage definition (`POST /storage`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "update" -d 'Update a cluster storage definition (`PUT /storage/{storage}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from storage" -f -a "rm-def" -d 'Remove a cluster storage definition (`DELETE /storage/{storage}`)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from templates" -f -a "ls" -d 'List available LXC OS templates across nodes and storages'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from templates" -f -a "upload" -d 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from templates" -f -a "prune" -d 'Prune older LXC templates while keeping the newest N per node/storage'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from templates" -f -a "refresh" -d 'Rebuild and sanitize an updated LXC OS template using a temporary builder container'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from auth" -f -a "set" -d 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from auth" -f -a "rm" -d 'Remove a node API token from the OS keyring (requires --force/--yes)'
complete -c pvectl -n "__fish_pvectl_using_subcommand help; and __fish_seen_subcommand_from auth" -f -a "status" -d 'Show API token resolution status per configured node (env vs keyring vs missing)'
