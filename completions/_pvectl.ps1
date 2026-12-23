
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'pvectl' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'pvectl'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'pvectl' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List nodes, LXC containers, and QEMU VMs across configured nodes')
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute a command on a single guest or fan out in parallel')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Copy local file(s) or directories into a guest (LXC via pct push, QEMU via SSH)')
            [CompletionResult]::new('pull', 'pull', [CompletionResultType]::ParameterValue, 'Copy a file or directory from a guest to the local machine (LXC via pct pull, QEMU via SSH)')
            [CompletionResult]::new('ip', 'ip', [CompletionResultType]::ParameterValue, 'Resolve and print a guest''s primary IP address')
            [CompletionResult]::new('resolve', 'resolve', [CompletionResultType]::ParameterValue, 'Resolve a guest target (VMID or hostname) to its owning node and metadata')
            [CompletionResult]::new('ct', 'ct', [CompletionResultType]::ParameterValue, 'Create and manage LXC containers')
            [CompletionResult]::new('vm', 'vm', [CompletionResultType]::ParameterValue, 'Manage QEMU virtual machines')
            [CompletionResult]::new('node', 'node', [CompletionResultType]::ParameterValue, 'Manage and run commands on Proxmox host nodes')
            [CompletionResult]::new('cluster', 'cluster', [CompletionResultType]::ParameterValue, 'Inspect Proxmox cluster quorum, status, metrics, and day-2 operations')
            [CompletionResult]::new('ceph', 'ceph', [CompletionResultType]::ParameterValue, 'Inspect Ceph health, status, pools, OSDs, and monitors')
            [CompletionResult]::new('firewall', 'firewall', [CompletionResultType]::ParameterValue, 'Manage Proxmox cluster, node, and guest firewall rules, aliases, and security groups')
            [CompletionResult]::new('sdn', 'sdn', [CompletionResultType]::ParameterValue, 'Manage Proxmox Software-Defined Networking (SDN) zones, vnets, and apply')
            [CompletionResult]::new('access', 'access', [CompletionResultType]::ParameterValue, 'Manage Proxmox RBAC users, roles, and ACLs')
            [CompletionResult]::new('snap', 'snap', [CompletionResultType]::ParameterValue, 'Manage guest snapshots')
            [CompletionResult]::new('logs', 'logs', [CompletionResultType]::ParameterValue, 'Fetch and filter node syslog entries')
            [CompletionResult]::new('tasks', 'tasks', [CompletionResultType]::ParameterValue, 'List recent, running, or failed node tasks')
            [CompletionResult]::new('storage', 'storage', [CompletionResultType]::ParameterValue, 'Inspect node storage pools and capacity across configured nodes')
            [CompletionResult]::new('wake', 'wake', [CompletionResultType]::ParameterValue, 'Wake an offline node via Wake-on-LAN and poll readiness')
            [CompletionResult]::new('templates', 'templates', [CompletionResultType]::ParameterValue, 'List, upload, prune, or refresh LXC OS templates across nodes and storages')
            [CompletionResult]::new('init', 'init', [CompletionResultType]::ParameterValue, 'Write a starter .pvectl.toml configuration file')
            [CompletionResult]::new('auth', 'auth', [CompletionResultType]::ParameterValue, 'Manage Proxmox API tokens in the OS keyring')
            [CompletionResult]::new('doctor', 'doctor', [CompletionResultType]::ParameterValue, 'Verify Proxmox API reachability, tokens, and SSH connectivity')
            [CompletionResult]::new('completions', 'completions', [CompletionResultType]::ParameterValue, 'Generate shell autocompletions script')
            [CompletionResult]::new('man', 'man', [CompletionResultType]::ParameterValue, 'Generate UNIX roff man page')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Self-update pvectl from GitHub Releases')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ls' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter by resource type')
            [CompletionResult]::new('--status', '--status', [CompletionResultType]::ParameterName, 'Filter by status')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;exec' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)')
            [CompletionResult]::new('--cwd', '--cwd', [CompletionResultType]::ParameterName, 'Working directory inside the guest before running the command')
            [CompletionResult]::new('--env', '--env', [CompletionResultType]::ParameterName, 'Environment variable to set inside the guest (KEY=VAL, repeatable)')
            [CompletionResult]::new('--script', '--script', [CompletionResultType]::ParameterName, 'Local script file to execute on the guest(s)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests')
            [CompletionResult]::new('--running', '--running', [CompletionResultType]::ParameterName, 'Restrict target resolution or fan-out to running guests')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)')
            [CompletionResult]::new('--stream', '--stream', [CompletionResultType]::ParameterName, 'Stream stdout/stderr directly to the terminal (single-target only; defaults timeout to 0 unless -t/--timeout is set)')
            [CompletionResult]::new('--stdin', '--stdin', [CompletionResultType]::ParameterName, 'Forward stdin to the remote command (single-target only)')
            [CompletionResult]::new('-l', '-l', [CompletionResultType]::ParameterName, 'Run inside a login shell so profile PATH (e.g. /usr/local/bin, ~/.local/bin) and environment are loaded')
            [CompletionResult]::new('--login', '--login', [CompletionResultType]::ParameterName, 'Run inside a login shell so profile PATH (e.g. /usr/local/bin, ~/.local/bin) and environment are loaded')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;push' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)')
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)')
            [CompletionResult]::new('--perms', '--perms', [CompletionResultType]::ParameterName, 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)')
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--mkdir', '--mkdir', [CompletionResultType]::ParameterName, 'Create missing remote parent directories before copying')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Copy directories recursively')
            [CompletionResult]::new('--recursive', '--recursive', [CompletionResultType]::ParameterName, 'Copy directories recursively')
            [CompletionResult]::new('--running', '--running', [CompletionResultType]::ParameterName, 'Restrict target resolution to running guests')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'Transfer directly via Proxmox QEMU guest agent API (no SSH; single-file QEMU VMs only)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;pull' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter or fast-path by guest type (`--type lxc|vm` with `-n <node>` and numeric `<vmid>` skips guest-list discovery)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Copy directories recursively')
            [CompletionResult]::new('--recursive', '--recursive', [CompletionResultType]::ParameterName, 'Copy directories recursively')
            [CompletionResult]::new('--running', '--running', [CompletionResultType]::ParameterName, 'Restrict target resolution to running guests')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'Transfer directly via Proxmox QEMU guest agent API (no SSH; single-file QEMU VMs only)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ip' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter or fast-path by guest type (`--type lxc` with `-n <node>` and numeric `<vmid>` resolves IP via `pct exec` without API calls)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--ipv6', '--ipv6', [CompletionResultType]::ParameterName, 'Print IPv6 address instead of IPv4')
            [CompletionResult]::new('--running', '--running', [CompletionResultType]::ParameterName, 'Restrict target resolution to running guests')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;resolve' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter resolution by guest type')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--running', '--running', [CompletionResultType]::ParameterName, 'Restrict target resolution to running guests')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Enable fuzzy target matching (case-, hyphen-, underscore-insensitive, and substring fallback)')
            [CompletionResult]::new('--with-ip', '--with-ip', [CompletionResultType]::ParameterName, 'Also fetch the guest''s primary IP address (defaults to IPv4 unless --ipv6 is set)')
            [CompletionResult]::new('--ipv4', '--ipv4', [CompletionResultType]::ParameterName, 'Select IPv4 address only (default for --with-ip; implies --with-ip)')
            [CompletionResult]::new('--ipv6', '--ipv6', [CompletionResultType]::ParameterName, 'Select IPv6 address only (implies --with-ip)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an LXC container (use --dry-run to preview commands)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect LXC container status')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Inspect LXC container configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update LXC container configuration keys (key=value...)')
            [CompletionResult]::new('clone', 'clone', [CompletionResultType]::ParameterValue, 'Clone an LXC container or template')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export an existing LXC container as an OS template (with vzdump lock check)')
            [CompletionResult]::new('backup', 'backup', [CompletionResultType]::ParameterValue, 'Create a vzdump backup archive for an LXC container')
            [CompletionResult]::new('restore', 'restore', [CompletionResultType]::ParameterValue, 'Restore an LXC container from a vzdump backup archive')
            [CompletionResult]::new('convert', 'convert', [CompletionResultType]::ParameterValue, 'Convert an LXC container between privileged and unprivileged modes')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Migrate an LXC container to another cluster node')
            [CompletionResult]::new('template', 'template', [CompletionResultType]::ParameterValue, 'Convert an LXC container into a template')
            [CompletionResult]::new('resize', 'resize', [CompletionResultType]::ParameterValue, 'Resize an LXC container disk (e.g. `rootfs +10G`)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Manage semicolon-delimited tags on an LXC container')
            [CompletionResult]::new('mount', 'mount', [CompletionResultType]::ParameterValue, 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Manage LXC container network interfaces (`net0`, `net1`, ...)')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for an LXC container')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
            [CompletionResult]::new('console', 'console', [CompletionResultType]::ParameterValue, 'Print the Proxmox web UI console URL for an LXC container')
            [CompletionResult]::new('move-volume', 'move-volume', [CompletionResultType]::ParameterValue, 'Move an LXC container volume to another storage or container')
            [CompletionResult]::new('pending', 'pending', [CompletionResultType]::ParameterValue, 'Show pending configuration changes awaiting reboot')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Destroy (remove) an LXC container (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;create' {
            [CompletionResult]::new('--vmid', '--vmid', [CompletionResultType]::ParameterName, 'Explicit container VMID (auto-allocated via cluster/nextid if omitted)')
            [CompletionResult]::new('--template', '--template', [CompletionResultType]::ParameterName, 'Template volid or partial match (auto-resolves newest matching volid; defaults to lxc_defaults.template_match)')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Rootfs storage pool')
            [CompletionResult]::new('--memory', '--memory', [CompletionResultType]::ParameterName, 'Memory in MiB')
            [CompletionResult]::new('--cores', '--cores', [CompletionResultType]::ParameterName, 'CPU cores')
            [CompletionResult]::new('--rootfs-gb', '--rootfs-gb', [CompletionResultType]::ParameterName, 'Rootfs size in GiB')
            [CompletionResult]::new('--bridge', '--bridge', [CompletionResultType]::ParameterName, 'Network bridge')
            [CompletionResult]::new('--nameserver', '--nameserver', [CompletionResultType]::ParameterName, 'DNS nameserver(s) (passed to `pct create --nameserver`)')
            [CompletionResult]::new('--dns', '--dns', [CompletionResultType]::ParameterName, 'DNS nameserver(s) (passed to `pct create --nameserver`)')
            [CompletionResult]::new('--ip', '--ip', [CompletionResultType]::ParameterName, 'Static IPv4/IPv6 CIDR (e.g. `192.168.1.50/24`) or `dhcp`')
            [CompletionResult]::new('--gw', '--gw', [CompletionResultType]::ParameterName, 'Default gateway IP address (used with static `--ip` or `--pin-dhcp`)')
            [CompletionResult]::new('--password-cmd', '--password-cmd', [CompletionResultType]::ParameterName, 'Command run locally whose first stdout line sets the container root password')
            [CompletionResult]::new('--ssh-public-keys', '--ssh-public-keys', [CompletionResultType]::ParameterName, 'Local SSH public keys file uploaded for container root access')
            [CompletionResult]::new('--packages', '--packages', [CompletionResultType]::ParameterName, 'Packages to install during bootstrap (space- or comma-separated; implies `--bootstrap`)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--pin-dhcp', '--pin-dhcp', [CompletionResultType]::ParameterName, 'Acquire a DHCP lease on start and pin it as a static IP via `pct set --net0`')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Print generated pct create / bootstrap commands without executing')
            [CompletionResult]::new('--bootstrap', '--bootstrap', [CompletionResultType]::ParameterName, 'Run idempotent post-create bootstrap (openssh-server, syncthing, purge cloud-init)')
            [CompletionResult]::new('--no-rollback', '--no-rollback', [CompletionResultType]::ParameterName, 'Keep the partial container instead of stopping and purging it on create/bootstrap failure')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;start' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests of this type')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task(s) to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;stop' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests of this type')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task(s) to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;shutdown' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests of this type')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task(s) to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;restart' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests of this type')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task(s) to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;status' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;config' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;set' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;clone' {
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)')
            [CompletionResult]::new('--hostname', '--hostname', [CompletionResultType]::ParameterName, 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)')
            [CompletionResult]::new('--newid', '--newid', [CompletionResultType]::ParameterName, 'VMID for the cloned guest (auto-allocated via cluster/nextid if omitted)')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Target Proxmox node for the clone')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target storage pool for a full clone')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--full', '--full', [CompletionResultType]::ParameterName, 'Create a full independent copy instead of a linked clone')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;export' {
            [CompletionResult]::new('--dest', '--dest', [CompletionResultType]::ParameterName, 'Destination template filename (extension auto-appended if omitted)')
            [CompletionResult]::new('--compress', '--compress', [CompletionResultType]::ParameterName, 'Compression format passed to vzdump')
            [CompletionResult]::new('--dumpdir', '--dumpdir', [CompletionResultType]::ParameterName, 'Target template cache directory on the Proxmox host')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Proxmox storage name to refresh after export')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Overwrite destination template if it already exists')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview commands without executing vzdump')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;backup' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target backup storage pool (Proxmox default when omitted)')
            [CompletionResult]::new('--compress', '--compress', [CompletionResultType]::ParameterName, 'Compression format passed to vzdump')
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Backup mode passed to vzdump')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox backup task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;restore' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target rootfs storage pool')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--privileged', '--privileged', [CompletionResultType]::ParameterName, 'Restore as a privileged container (unprivileged=0)')
            [CompletionResult]::new('--unprivileged', '--unprivileged', [CompletionResultType]::ParameterName, 'Restore as an unprivileged container (unprivileged=1)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Overwrite an existing container with the same VMID')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox restore task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;convert' {
            [CompletionResult]::new('--backup-storage', '--backup-storage', [CompletionResultType]::ParameterName, 'Storage pool used for the temporary vzdump backup archive')
            [CompletionResult]::new('--target-storage', '--target-storage', [CompletionResultType]::ParameterName, 'Rootfs storage pool for the restored container (defaults to lxc_defaults.storage)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--privileged', '--privileged', [CompletionResultType]::ParameterName, 'Convert container to privileged (unprivileged=0)')
            [CompletionResult]::new('--unprivileged', '--unprivileged', [CompletionResultType]::ParameterName, 'Convert container to unprivileged (unprivileged=1)')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview conversion plan without mutating the container')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;migrate' {
            [CompletionResult]::new('--to', '--to', [CompletionResultType]::ParameterName, 'Destination cluster node name')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--online', '--online', [CompletionResultType]::ParameterName, 'Perform online/live migration (QEMU: online=1; LXC: restart=1)')
            [CompletionResult]::new('--restart', '--restart', [CompletionResultType]::ParameterName, 'Perform online/live migration (QEMU: online=1; LXC: restart=1)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox migration task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;template' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;resize' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;tag' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add one or more tags while preserving existing tags')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove one or more tags while preserving remaining tags')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Replace all tags on the guest (or clear all tags with --clear)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;tag;add' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;tag;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;tag;set' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--clear', '--clear', [CompletionResultType]::ParameterName, 'Clear all tags from the guest')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;tag;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add one or more tags while preserving existing tags')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove one or more tags while preserving remaining tags')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Replace all tags on the guest (or clear all tags with --clear)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;tag;help;add' {
            break
        }
        'pvectl;ct;tag;help;rm' {
            break
        }
        'pvectl;ct;tag;help;set' {
            break
        }
        'pvectl;ct;tag;help;help' {
            break
        }
        'pvectl;ct;mount' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove an LXC container mountpoint (`mp0`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;mount;add' {
            [CompletionResult]::new('--volume', '--volume', [CompletionResultType]::ParameterName, 'Storage volume (e.g. ''local-lvm:10'') or host bind-mount path (e.g. ''/mnt/data'')')
            [CompletionResult]::new('--mp', '--mp', [CompletionResultType]::ParameterName, 'Container mount path (e.g. ''/mnt/data'')')
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Container mount path (e.g. ''/mnt/data'')')
            [CompletionResult]::new('--backup', '--backup', [CompletionResultType]::ParameterName, 'Include mountpoint in backups (`true` or `false`)')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Additional comma-separated mount options (e.g. ''acl=1,replicate=0'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--ro', '--ro', [CompletionResultType]::ParameterName, 'Mount read-only')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;mount;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive mountpoint removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive mountpoint removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive mountpoint removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive mountpoint removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;mount;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove an LXC container mountpoint (`mp0`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;mount;help;add' {
            break
        }
        'pvectl;ct;mount;help;rm' {
            break
        }
        'pvectl;ct;mount;help;help' {
            break
        }
        'pvectl;ct;net' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;net;add' {
            [CompletionResult]::new('--bridge', '--bridge', [CompletionResultType]::ParameterName, 'Host bridge name (e.g. ''vmbr0'')')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'NIC model for QEMU (default ''virtio'') or LXC type')
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'LXC interface name (default `eth<idx>`)')
            [CompletionResult]::new('--mac', '--mac', [CompletionResultType]::ParameterName, 'MAC address')
            [CompletionResult]::new('--ip', '--ip', [CompletionResultType]::ParameterName, 'LXC IPv4 CIDR or ''dhcp''')
            [CompletionResult]::new('--gw', '--gw', [CompletionResultType]::ParameterName, 'LXC IPv4 gateway')
            [CompletionResult]::new('--tag', '--tag', [CompletionResultType]::ParameterName, 'VLAN tag')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Additional comma-separated interface options')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--firewall', '--firewall', [CompletionResultType]::ParameterName, 'Enable Proxmox firewall on interface')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;net;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive network interface removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive network interface removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive network interface removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive network interface removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;net;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;net;help;add' {
            break
        }
        'pvectl;ct;net;help;rm' {
            break
        }
        'pvectl;ct;net;help;help' {
            break
        }
        'pvectl;ct;stats' {
            [CompletionResult]::new('--timeframe', '--timeframe', [CompletionResultType]::ParameterName, 'RRD aggregation timeframe')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;wait' {
            [CompletionResult]::new('--status', '--status', [CompletionResultType]::ParameterName, 'Target guest status to wait for')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Wait until TCP port(s) on the guest are accepting connections (repeatable)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--ip', '--ip', [CompletionResultType]::ParameterName, 'Wait for a non-loopback primary IP address to be assigned')
            [CompletionResult]::new('--ready', '--ready', [CompletionResultType]::ParameterName, 'Wait for guest readiness (LXC: pct exec; QEMU: guest-agent ping with SSH fallback)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;console' {
            [CompletionResult]::new('--console-type', '--console-type', [CompletionResultType]::ParameterName, 'Proxmox web console viewer type')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;move-volume' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target storage pool name')
            [CompletionResult]::new('--target-vmid', '--target-vmid', [CompletionResultType]::ParameterName, 'Optional target container VMID to reassign the volume to')
            [CompletionResult]::new('--target-volume', '--target-volume', [CompletionResultType]::ParameterName, 'Optional target volume slot on `--target-vmid`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Delete the original volume after moving')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the move task to complete')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;pending' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Show all config keys, not just entries with pending or deleted changes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive guest removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive guest removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive guest removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive guest removal (required safety guard)')
            [CompletionResult]::new('--purge', '--purge', [CompletionResultType]::ParameterName, 'Also remove guest from backup jobs, HA, and other configurations')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;help' {
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an LXC container (use --dry-run to preview commands)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect LXC container status')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Inspect LXC container configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update LXC container configuration keys (key=value...)')
            [CompletionResult]::new('clone', 'clone', [CompletionResultType]::ParameterValue, 'Clone an LXC container or template')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export an existing LXC container as an OS template (with vzdump lock check)')
            [CompletionResult]::new('backup', 'backup', [CompletionResultType]::ParameterValue, 'Create a vzdump backup archive for an LXC container')
            [CompletionResult]::new('restore', 'restore', [CompletionResultType]::ParameterValue, 'Restore an LXC container from a vzdump backup archive')
            [CompletionResult]::new('convert', 'convert', [CompletionResultType]::ParameterValue, 'Convert an LXC container between privileged and unprivileged modes')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Migrate an LXC container to another cluster node')
            [CompletionResult]::new('template', 'template', [CompletionResultType]::ParameterValue, 'Convert an LXC container into a template')
            [CompletionResult]::new('resize', 'resize', [CompletionResultType]::ParameterValue, 'Resize an LXC container disk (e.g. `rootfs +10G`)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Manage semicolon-delimited tags on an LXC container')
            [CompletionResult]::new('mount', 'mount', [CompletionResultType]::ParameterValue, 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Manage LXC container network interfaces (`net0`, `net1`, ...)')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for an LXC container')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
            [CompletionResult]::new('console', 'console', [CompletionResultType]::ParameterValue, 'Print the Proxmox web UI console URL for an LXC container')
            [CompletionResult]::new('move-volume', 'move-volume', [CompletionResultType]::ParameterValue, 'Move an LXC container volume to another storage or container')
            [CompletionResult]::new('pending', 'pending', [CompletionResultType]::ParameterValue, 'Show pending configuration changes awaiting reboot')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Destroy (remove) an LXC container (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;help;create' {
            break
        }
        'pvectl;ct;help;start' {
            break
        }
        'pvectl;ct;help;stop' {
            break
        }
        'pvectl;ct;help;shutdown' {
            break
        }
        'pvectl;ct;help;restart' {
            break
        }
        'pvectl;ct;help;status' {
            break
        }
        'pvectl;ct;help;config' {
            break
        }
        'pvectl;ct;help;set' {
            break
        }
        'pvectl;ct;help;clone' {
            break
        }
        'pvectl;ct;help;export' {
            break
        }
        'pvectl;ct;help;backup' {
            break
        }
        'pvectl;ct;help;restore' {
            break
        }
        'pvectl;ct;help;convert' {
            break
        }
        'pvectl;ct;help;migrate' {
            break
        }
        'pvectl;ct;help;template' {
            break
        }
        'pvectl;ct;help;resize' {
            break
        }
        'pvectl;ct;help;tag' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add one or more tags while preserving existing tags')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove one or more tags while preserving remaining tags')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Replace all tags on the guest (or clear all tags with --clear)')
            break
        }
        'pvectl;ct;help;tag;add' {
            break
        }
        'pvectl;ct;help;tag;rm' {
            break
        }
        'pvectl;ct;help;tag;set' {
            break
        }
        'pvectl;ct;help;mount' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove an LXC container mountpoint (`mp0`, ...)')
            break
        }
        'pvectl;ct;help;mount;add' {
            break
        }
        'pvectl;ct;help;mount;rm' {
            break
        }
        'pvectl;ct;help;net' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a guest network interface (`net0`, `net1`, ...)')
            break
        }
        'pvectl;ct;help;net;add' {
            break
        }
        'pvectl;ct;help;net;rm' {
            break
        }
        'pvectl;ct;help;stats' {
            break
        }
        'pvectl;ct;help;wait' {
            break
        }
        'pvectl;ct;help;console' {
            break
        }
        'pvectl;ct;help;move-volume' {
            break
        }
        'pvectl;ct;help;pending' {
            break
        }
        'pvectl;ct;help;rm' {
            break
        }
        'pvectl;ct;help;help' {
            break
        }
        'pvectl;vm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Force-stop a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Reboot a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('suspend', 'suspend', [CompletionResultType]::ParameterValue, 'Suspend a running QEMU VM')
            [CompletionResult]::new('resume', 'resume', [CompletionResultType]::ParameterValue, 'Resume a suspended QEMU VM')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Hard-reset a running QEMU VM (requires --force/--yes)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM status')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update QEMU VM configuration keys (key=value...)')
            [CompletionResult]::new('clone', 'clone', [CompletionResultType]::ParameterValue, 'Clone a QEMU VM or template')
            [CompletionResult]::new('backup', 'backup', [CompletionResultType]::ParameterValue, 'Create a vzdump backup archive for a QEMU VM')
            [CompletionResult]::new('restore', 'restore', [CompletionResultType]::ParameterValue, 'Restore a QEMU VM from a vzdump backup archive')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Migrate a QEMU VM to another cluster node')
            [CompletionResult]::new('template', 'template', [CompletionResultType]::ParameterValue, 'Convert a QEMU VM into a template')
            [CompletionResult]::new('resize', 'resize', [CompletionResultType]::ParameterValue, 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Manage semicolon-delimited tags on a QEMU VM')
            [CompletionResult]::new('disk', 'disk', [CompletionResultType]::ParameterValue, 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)')
            [CompletionResult]::new('cloudinit', 'cloudinit', [CompletionResultType]::ParameterValue, 'Configure QEMU VM Cloud-Init settings')
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Manage QEMU VM USB passthrough devices (`usb0`, ...)')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for a QEMU VM')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
            [CompletionResult]::new('console', 'console', [CompletionResultType]::ParameterValue, 'Print the Proxmox web UI console URL for a QEMU VM')
            [CompletionResult]::new('move-disk', 'move-disk', [CompletionResultType]::ParameterValue, 'Move a QEMU VM disk to another storage or VM')
            [CompletionResult]::new('pending', 'pending', [CompletionResultType]::ParameterValue, 'Show pending configuration changes awaiting reboot')
            [CompletionResult]::new('agent', 'agent', [CompletionResultType]::ParameterValue, 'Query or control the QEMU guest agent')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Destroy (remove) a QEMU VM (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;create' {
            [CompletionResult]::new('--vmid', '--vmid', [CompletionResultType]::ParameterName, 'Explicit VMID (auto-allocated via cluster/nextid if omitted)')
            [CompletionResult]::new('--memory', '--memory', [CompletionResultType]::ParameterName, 'Memory in MiB')
            [CompletionResult]::new('--cores', '--cores', [CompletionResultType]::ParameterName, 'CPU cores per socket')
            [CompletionResult]::new('--sockets', '--sockets', [CompletionResultType]::ParameterName, 'CPU sockets')
            [CompletionResult]::new('--ostype', '--ostype', [CompletionResultType]::ParameterName, 'Proxmox guest OS type (e.g. ''l26'', ''win11'')')
            [CompletionResult]::new('--scsihw', '--scsihw', [CompletionResultType]::ParameterName, 'SCSI controller model')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Primary disk storage pool (creates scsi0=<storage>:<disk_gb> when set)')
            [CompletionResult]::new('--disk-gb', '--disk-gb', [CompletionResultType]::ParameterName, 'Primary disk size in GiB when --storage is set (0 to skip disk)')
            [CompletionResult]::new('--bridge', '--bridge', [CompletionResultType]::ParameterName, 'Network bridge (creates net0=virtio,bridge=<bridge> when set)')
            [CompletionResult]::new('--iso', '--iso', [CompletionResultType]::ParameterName, 'ISO volume ID or spec for CD-ROM drive ide2 (e.g. ''local:iso/debian.iso'')')
            [CompletionResult]::new('--set', '--set', [CompletionResultType]::ParameterName, 'Extra Proxmox QEMU config key=value pairs (repeatable)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--no-agent', '--no-agent', [CompletionResultType]::ParameterName, 'Disable QEMU guest agent (enabled by default)')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Start VM immediately after creation')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox create task to complete (bounded by --timeout)')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Print planned VM creation payload without creating the VM')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;start' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests of this type')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task(s) to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;stop' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests of this type')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task(s) to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;shutdown' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests of this type')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task(s) to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;restart' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests of this type')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task(s) to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;suspend' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;resume' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;reset' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive hard reset (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive hard reset (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive hard reset (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive hard reset (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;status' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;config' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;set' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;clone' {
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)')
            [CompletionResult]::new('--hostname', '--hostname', [CompletionResultType]::ParameterName, 'New guest name / hostname (maps to `hostname` for LXC, `name` for QEMU)')
            [CompletionResult]::new('--newid', '--newid', [CompletionResultType]::ParameterName, 'VMID for the cloned guest (auto-allocated via cluster/nextid if omitted)')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Target Proxmox node for the clone')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target storage pool for a full clone')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--full', '--full', [CompletionResultType]::ParameterName, 'Create a full independent copy instead of a linked clone')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;backup' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target backup storage pool (Proxmox default when omitted)')
            [CompletionResult]::new('--compress', '--compress', [CompletionResultType]::ParameterName, 'Compression format passed to vzdump')
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Backup mode passed to vzdump')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox backup task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;restore' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target disk storage pool')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Overwrite an existing VM with the same VMID')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Start VM immediately after restore')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox restore task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;migrate' {
            [CompletionResult]::new('--to', '--to', [CompletionResultType]::ParameterName, 'Destination cluster node name')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--online', '--online', [CompletionResultType]::ParameterName, 'Perform online/live migration (QEMU: online=1; LXC: restart=1)')
            [CompletionResult]::new('--restart', '--restart', [CompletionResultType]::ParameterName, 'Perform online/live migration (QEMU: online=1; LXC: restart=1)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox migration task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;template' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;resize' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;tag' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add one or more tags while preserving existing tags')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove one or more tags while preserving remaining tags')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Replace all tags on the guest (or clear all tags with --clear)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;tag;add' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;tag;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;tag;set' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--clear', '--clear', [CompletionResultType]::ParameterName, 'Clear all tags from the guest')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;tag;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add one or more tags while preserving existing tags')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove one or more tags while preserving remaining tags')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Replace all tags on the guest (or clear all tags with --clear)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;tag;help;add' {
            break
        }
        'pvectl;vm;tag;help;rm' {
            break
        }
        'pvectl;vm;tag;help;set' {
            break
        }
        'pvectl;vm;tag;help;help' {
            break
        }
        'pvectl;vm;disk' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove (detach) a virtual disk from a QEMU VM')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;disk;add' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target storage pool ID (e.g. ''local-lvm'')')
            [CompletionResult]::new('--size', '--size', [CompletionResultType]::ParameterName, 'Disk size in GiB')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Disk image format (e.g. ''raw'', ''qcow2'')')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Additional comma-separated disk options (e.g. ''discard=on,ssd=1'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;disk;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive disk removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive disk removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive disk removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive disk removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;disk;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove (detach) a virtual disk from a QEMU VM')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;disk;help;add' {
            break
        }
        'pvectl;vm;disk;help;rm' {
            break
        }
        'pvectl;vm;disk;help;help' {
            break
        }
        'pvectl;vm;net' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;net;add' {
            [CompletionResult]::new('--bridge', '--bridge', [CompletionResultType]::ParameterName, 'Host bridge name (e.g. ''vmbr0'')')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'NIC model for QEMU (default ''virtio'') or LXC type')
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'LXC interface name (default `eth<idx>`)')
            [CompletionResult]::new('--mac', '--mac', [CompletionResultType]::ParameterName, 'MAC address')
            [CompletionResult]::new('--ip', '--ip', [CompletionResultType]::ParameterName, 'LXC IPv4 CIDR or ''dhcp''')
            [CompletionResult]::new('--gw', '--gw', [CompletionResultType]::ParameterName, 'LXC IPv4 gateway')
            [CompletionResult]::new('--tag', '--tag', [CompletionResultType]::ParameterName, 'VLAN tag')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Additional comma-separated interface options')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--firewall', '--firewall', [CompletionResultType]::ParameterName, 'Enable Proxmox firewall on interface')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;net;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive network interface removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive network interface removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive network interface removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive network interface removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;net;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;net;help;add' {
            break
        }
        'pvectl;vm;net;help;rm' {
            break
        }
        'pvectl;vm;net;help;help' {
            break
        }
        'pvectl;vm;cloudinit' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Configure Cloud-Init parameters on a QEMU VM')
            [CompletionResult]::new('dump', 'dump', [CompletionResultType]::ParameterValue, 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)')
            [CompletionResult]::new('regenerate', 'regenerate', [CompletionResultType]::ParameterValue, 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;cloudinit;set' {
            [CompletionResult]::new('--ciuser', '--ciuser', [CompletionResultType]::ParameterName, 'Cloud-Init default user')
            [CompletionResult]::new('--cipassword', '--cipassword', [CompletionResultType]::ParameterName, 'Cloud-Init user password')
            [CompletionResult]::new('--sshkeys', '--sshkeys', [CompletionResultType]::ParameterName, 'SSH public key(s) string or path to public key file (URL-encoded automatically)')
            [CompletionResult]::new('--ipconfig0', '--ipconfig0', [CompletionResultType]::ParameterName, 'Shortcut for `ipconfig0` (e.g. ''ip=dhcp'' or ''ip=192.0.2.50/24,gw=192.0.2.1'')')
            [CompletionResult]::new('--ipconfig', '--ipconfig', [CompletionResultType]::ParameterName, 'Additional `ipconfig<N>` entry (`IDX=CFG`, e.g. `1=ip=dhcp`, repeatable)')
            [CompletionResult]::new('--nameserver', '--nameserver', [CompletionResultType]::ParameterName, 'DNS nameserver(s)')
            [CompletionResult]::new('--searchdomain', '--searchdomain', [CompletionResultType]::ParameterName, 'DNS search domain(s)')
            [CompletionResult]::new('--cicustom', '--cicustom', [CompletionResultType]::ParameterName, 'Custom Cloud-Init snippets (`user=...,network=...`)')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Cloud-Init config pairs (`key=value`)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;cloudinit;dump' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Cloud-Init config type to dump')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;cloudinit;regenerate' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;cloudinit;help' {
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Configure Cloud-Init parameters on a QEMU VM')
            [CompletionResult]::new('dump', 'dump', [CompletionResultType]::ParameterValue, 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)')
            [CompletionResult]::new('regenerate', 'regenerate', [CompletionResultType]::ParameterValue, 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;cloudinit;help;set' {
            break
        }
        'pvectl;vm;cloudinit;help;dump' {
            break
        }
        'pvectl;vm;cloudinit;help;regenerate' {
            break
        }
        'pvectl;vm;cloudinit;help;help' {
            break
        }
        'pvectl;vm;pci' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Attach a PCI passthrough device (`hostpci0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a PCI passthrough device (`hostpci0`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;pci;add' {
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'Host PCI BDF address (e.g. ''0000:01:00.0'')')
            [CompletionResult]::new('--mapping', '--mapping', [CompletionResultType]::ParameterName, 'Cluster PCI resource mapping ID')
            [CompletionResult]::new('--rombar', '--rombar', [CompletionResultType]::ParameterName, 'Set ROM BAR (`true` or `false`)')
            [CompletionResult]::new('--mdev', '--mdev', [CompletionResultType]::ParameterName, 'Mediated device type')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Additional comma-separated PCI options')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--pcie', '--pcie', [CompletionResultType]::ParameterName, 'Expose device as PCIe')
            [CompletionResult]::new('--x-vga', '--x-vga', [CompletionResultType]::ParameterName, 'Set Primary GPU (`x-vga=1`)')
            [CompletionResult]::new('--xvga', '--xvga', [CompletionResultType]::ParameterName, 'Set Primary GPU (`x-vga=1`)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;pci;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive PCI device removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive PCI device removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive PCI device removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive PCI device removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;pci;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Attach a PCI passthrough device (`hostpci0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a PCI passthrough device (`hostpci0`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;pci;help;add' {
            break
        }
        'pvectl;vm;pci;help;rm' {
            break
        }
        'pvectl;vm;pci;help;help' {
            break
        }
        'pvectl;vm;usb' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Attach a USB passthrough device (`usb0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a USB passthrough device (`usb0`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;usb;add' {
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'Host USB ID or port (e.g. ''1d6b:0002'' or ''1-2'')')
            [CompletionResult]::new('--mapping', '--mapping', [CompletionResultType]::ParameterName, 'Cluster USB resource mapping ID')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Additional comma-separated USB options')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--spice', '--spice', [CompletionResultType]::ParameterName, 'Pass through via SPICE USB redirection')
            [CompletionResult]::new('--usb3', '--usb3', [CompletionResultType]::ParameterName, 'Enable USB 3.0 controller support (`usb3=1`)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;usb;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive USB device removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive USB device removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive USB device removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive USB device removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;usb;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Attach a USB passthrough device (`usb0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a USB passthrough device (`usb0`, ...)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;usb;help;add' {
            break
        }
        'pvectl;vm;usb;help;rm' {
            break
        }
        'pvectl;vm;usb;help;help' {
            break
        }
        'pvectl;vm;stats' {
            [CompletionResult]::new('--timeframe', '--timeframe', [CompletionResultType]::ParameterName, 'RRD aggregation timeframe')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;wait' {
            [CompletionResult]::new('--status', '--status', [CompletionResultType]::ParameterName, 'Target guest status to wait for')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Wait until TCP port(s) on the guest are accepting connections (repeatable)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--ip', '--ip', [CompletionResultType]::ParameterName, 'Wait for a non-loopback primary IP address to be assigned')
            [CompletionResult]::new('--ready', '--ready', [CompletionResultType]::ParameterName, 'Wait for guest readiness (LXC: pct exec; QEMU: guest-agent ping with SSH fallback)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;console' {
            [CompletionResult]::new('--console-type', '--console-type', [CompletionResultType]::ParameterName, 'Proxmox web console viewer type')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;move-disk' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target storage pool name')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Target disk image format (`raw`, `qcow2`, `vmdk`)')
            [CompletionResult]::new('--target-vmid', '--target-vmid', [CompletionResultType]::ParameterName, 'Optional target VMID to reassign the disk to')
            [CompletionResult]::new('--target-disk', '--target-disk', [CompletionResultType]::ParameterName, 'Optional target disk slot on `--target-vmid`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Delete the original disk after moving')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the move task to complete')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;pending' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Show all config keys, not just entries with pending or deleted changes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;agent' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ping', 'ping', [CompletionResultType]::ParameterValue, 'Ping the QEMU guest agent')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Query supported QEMU guest agent commands and version')
            [CompletionResult]::new('osinfo', 'osinfo', [CompletionResultType]::ParameterValue, 'Query guest OS info via QEMU guest agent')
            [CompletionResult]::new('fsinfo', 'fsinfo', [CompletionResultType]::ParameterValue, 'Query guest filesystem mounts via QEMU guest agent')
            [CompletionResult]::new('network', 'network', [CompletionResultType]::ParameterValue, 'Query guest network interfaces via QEMU guest agent')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Trigger graceful guest shutdown via QEMU guest agent')
            [CompletionResult]::new('set-password', 'set-password', [CompletionResultType]::ParameterValue, 'Set a guest user''s password via QEMU guest agent')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;agent;ping' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;agent;info' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;agent;osinfo' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;agent;fsinfo' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;agent;network' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;agent;shutdown' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;agent;set-password' {
            [CompletionResult]::new('--username', '--username', [CompletionResultType]::ParameterName, 'Guest username')
            [CompletionResult]::new('--password', '--password', [CompletionResultType]::ParameterName, 'New password (avoid shell history; prefer --password-env or --password-cmd)')
            [CompletionResult]::new('--password-env', '--password-env', [CompletionResultType]::ParameterName, 'Name of environment variable containing the new password')
            [CompletionResult]::new('--password-cmd', '--password-cmd', [CompletionResultType]::ParameterName, 'Command whose first stdout line provides the new password')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--crypted', '--crypted', [CompletionResultType]::ParameterName, 'Pass password already crypted (base64 crypt hash)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;agent;help' {
            [CompletionResult]::new('ping', 'ping', [CompletionResultType]::ParameterValue, 'Ping the QEMU guest agent')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Query supported QEMU guest agent commands and version')
            [CompletionResult]::new('osinfo', 'osinfo', [CompletionResultType]::ParameterValue, 'Query guest OS info via QEMU guest agent')
            [CompletionResult]::new('fsinfo', 'fsinfo', [CompletionResultType]::ParameterValue, 'Query guest filesystem mounts via QEMU guest agent')
            [CompletionResult]::new('network', 'network', [CompletionResultType]::ParameterValue, 'Query guest network interfaces via QEMU guest agent')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Trigger graceful guest shutdown via QEMU guest agent')
            [CompletionResult]::new('set-password', 'set-password', [CompletionResultType]::ParameterValue, 'Set a guest user''s password via QEMU guest agent')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;agent;help;ping' {
            break
        }
        'pvectl;vm;agent;help;info' {
            break
        }
        'pvectl;vm;agent;help;osinfo' {
            break
        }
        'pvectl;vm;agent;help;fsinfo' {
            break
        }
        'pvectl;vm;agent;help;network' {
            break
        }
        'pvectl;vm;agent;help;shutdown' {
            break
        }
        'pvectl;vm;agent;help;set-password' {
            break
        }
        'pvectl;vm;agent;help;help' {
            break
        }
        'pvectl;vm;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive guest removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive guest removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive guest removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive guest removal (required safety guard)')
            [CompletionResult]::new('--purge', '--purge', [CompletionResultType]::ParameterName, 'Also remove guest from backup jobs, HA, and other configurations')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;help' {
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Force-stop a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Reboot a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('suspend', 'suspend', [CompletionResultType]::ParameterValue, 'Suspend a running QEMU VM')
            [CompletionResult]::new('resume', 'resume', [CompletionResultType]::ParameterValue, 'Resume a suspended QEMU VM')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Hard-reset a running QEMU VM (requires --force/--yes)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM status')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update QEMU VM configuration keys (key=value...)')
            [CompletionResult]::new('clone', 'clone', [CompletionResultType]::ParameterValue, 'Clone a QEMU VM or template')
            [CompletionResult]::new('backup', 'backup', [CompletionResultType]::ParameterValue, 'Create a vzdump backup archive for a QEMU VM')
            [CompletionResult]::new('restore', 'restore', [CompletionResultType]::ParameterValue, 'Restore a QEMU VM from a vzdump backup archive')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Migrate a QEMU VM to another cluster node')
            [CompletionResult]::new('template', 'template', [CompletionResultType]::ParameterValue, 'Convert a QEMU VM into a template')
            [CompletionResult]::new('resize', 'resize', [CompletionResultType]::ParameterValue, 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Manage semicolon-delimited tags on a QEMU VM')
            [CompletionResult]::new('disk', 'disk', [CompletionResultType]::ParameterValue, 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)')
            [CompletionResult]::new('cloudinit', 'cloudinit', [CompletionResultType]::ParameterValue, 'Configure QEMU VM Cloud-Init settings')
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Manage QEMU VM USB passthrough devices (`usb0`, ...)')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for a QEMU VM')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
            [CompletionResult]::new('console', 'console', [CompletionResultType]::ParameterValue, 'Print the Proxmox web UI console URL for a QEMU VM')
            [CompletionResult]::new('move-disk', 'move-disk', [CompletionResultType]::ParameterValue, 'Move a QEMU VM disk to another storage or VM')
            [CompletionResult]::new('pending', 'pending', [CompletionResultType]::ParameterValue, 'Show pending configuration changes awaiting reboot')
            [CompletionResult]::new('agent', 'agent', [CompletionResultType]::ParameterValue, 'Query or control the QEMU guest agent')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Destroy (remove) a QEMU VM (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;help;create' {
            break
        }
        'pvectl;vm;help;start' {
            break
        }
        'pvectl;vm;help;stop' {
            break
        }
        'pvectl;vm;help;shutdown' {
            break
        }
        'pvectl;vm;help;restart' {
            break
        }
        'pvectl;vm;help;suspend' {
            break
        }
        'pvectl;vm;help;resume' {
            break
        }
        'pvectl;vm;help;reset' {
            break
        }
        'pvectl;vm;help;status' {
            break
        }
        'pvectl;vm;help;config' {
            break
        }
        'pvectl;vm;help;set' {
            break
        }
        'pvectl;vm;help;clone' {
            break
        }
        'pvectl;vm;help;backup' {
            break
        }
        'pvectl;vm;help;restore' {
            break
        }
        'pvectl;vm;help;migrate' {
            break
        }
        'pvectl;vm;help;template' {
            break
        }
        'pvectl;vm;help;resize' {
            break
        }
        'pvectl;vm;help;tag' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add one or more tags while preserving existing tags')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove one or more tags while preserving remaining tags')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Replace all tags on the guest (or clear all tags with --clear)')
            break
        }
        'pvectl;vm;help;tag;add' {
            break
        }
        'pvectl;vm;help;tag;rm' {
            break
        }
        'pvectl;vm;help;tag;set' {
            break
        }
        'pvectl;vm;help;disk' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove (detach) a virtual disk from a QEMU VM')
            break
        }
        'pvectl;vm;help;disk;add' {
            break
        }
        'pvectl;vm;help;disk;rm' {
            break
        }
        'pvectl;vm;help;net' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a guest network interface (`net0`, `net1`, ...)')
            break
        }
        'pvectl;vm;help;net;add' {
            break
        }
        'pvectl;vm;help;net;rm' {
            break
        }
        'pvectl;vm;help;cloudinit' {
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Configure Cloud-Init parameters on a QEMU VM')
            [CompletionResult]::new('dump', 'dump', [CompletionResultType]::ParameterValue, 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)')
            [CompletionResult]::new('regenerate', 'regenerate', [CompletionResultType]::ParameterValue, 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)')
            break
        }
        'pvectl;vm;help;cloudinit;set' {
            break
        }
        'pvectl;vm;help;cloudinit;dump' {
            break
        }
        'pvectl;vm;help;cloudinit;regenerate' {
            break
        }
        'pvectl;vm;help;pci' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Attach a PCI passthrough device (`hostpci0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a PCI passthrough device (`hostpci0`, ...)')
            break
        }
        'pvectl;vm;help;pci;add' {
            break
        }
        'pvectl;vm;help;pci;rm' {
            break
        }
        'pvectl;vm;help;usb' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Attach a USB passthrough device (`usb0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a USB passthrough device (`usb0`, ...)')
            break
        }
        'pvectl;vm;help;usb;add' {
            break
        }
        'pvectl;vm;help;usb;rm' {
            break
        }
        'pvectl;vm;help;stats' {
            break
        }
        'pvectl;vm;help;wait' {
            break
        }
        'pvectl;vm;help;console' {
            break
        }
        'pvectl;vm;help;move-disk' {
            break
        }
        'pvectl;vm;help;pending' {
            break
        }
        'pvectl;vm;help;agent' {
            [CompletionResult]::new('ping', 'ping', [CompletionResultType]::ParameterValue, 'Ping the QEMU guest agent')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Query supported QEMU guest agent commands and version')
            [CompletionResult]::new('osinfo', 'osinfo', [CompletionResultType]::ParameterValue, 'Query guest OS info via QEMU guest agent')
            [CompletionResult]::new('fsinfo', 'fsinfo', [CompletionResultType]::ParameterValue, 'Query guest filesystem mounts via QEMU guest agent')
            [CompletionResult]::new('network', 'network', [CompletionResultType]::ParameterValue, 'Query guest network interfaces via QEMU guest agent')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Trigger graceful guest shutdown via QEMU guest agent')
            [CompletionResult]::new('set-password', 'set-password', [CompletionResultType]::ParameterValue, 'Set a guest user''s password via QEMU guest agent')
            break
        }
        'pvectl;vm;help;agent;ping' {
            break
        }
        'pvectl;vm;help;agent;info' {
            break
        }
        'pvectl;vm;help;agent;osinfo' {
            break
        }
        'pvectl;vm;help;agent;fsinfo' {
            break
        }
        'pvectl;vm;help;agent;network' {
            break
        }
        'pvectl;vm;help;agent;shutdown' {
            break
        }
        'pvectl;vm;help;agent;set-password' {
            break
        }
        'pvectl;vm;help;rm' {
            break
        }
        'pvectl;vm;help;help' {
            break
        }
        'pvectl;node' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute a command directly on one or all Proxmox host nodes over SSH')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Copy local file(s) or directories to Proxmox host node(s) over SSH')
            [CompletionResult]::new('pull', 'pull', [CompletionResultType]::ParameterValue, 'Copy a file or directory from a Proxmox host node over SSH')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Inspect host USB devices via the Proxmox VE API (no SSH required)')
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Inspect host PCI devices via the Proxmox VE API (no SSH required)')
            [CompletionResult]::new('services', 'services', [CompletionResultType]::ParameterValue, 'Inspect and control host systemd services via the Proxmox VE API')
            [CompletionResult]::new('apt', 'apt', [CompletionResultType]::ParameterValue, 'Inspect and refresh host APT package updates and versions via the Proxmox VE API')
            [CompletionResult]::new('repo', 'repo', [CompletionResultType]::ParameterValue, 'Inspect and configure host APT repositories via the Proxmox VE API')
            [CompletionResult]::new('cert', 'cert', [CompletionResultType]::ParameterValue, 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API')
            [CompletionResult]::new('subscription', 'subscription', [CompletionResultType]::ParameterValue, 'Inspect or set host Proxmox subscription status via the Proxmox VE API')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Inspect and manage host network interfaces via the Proxmox VE API')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for Proxmox host node(s)')
            [CompletionResult]::new('disks', 'disks', [CompletionResultType]::ParameterValue, 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API')
            [CompletionResult]::new('power', 'power', [CompletionResultType]::ParameterValue, 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)')
            [CompletionResult]::new('dns', 'dns', [CompletionResultType]::ParameterValue, 'Inspect or update node DNS settings via the Proxmox VE API')
            [CompletionResult]::new('hosts', 'hosts', [CompletionResultType]::ParameterValue, 'Inspect or update node `/etc/hosts` via the Proxmox VE API')
            [CompletionResult]::new('time', 'time', [CompletionResultType]::ParameterValue, 'Inspect or update node timezone via the Proxmox VE API')
            [CompletionResult]::new('journal', 'journal', [CompletionResultType]::ParameterValue, 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;exec' {
            [CompletionResult]::new('--cwd', '--cwd', [CompletionResultType]::ParameterName, 'Working directory on the Proxmox host before running the command')
            [CompletionResult]::new('--env', '--env', [CompletionResultType]::ParameterName, 'Environment variable to set on the Proxmox host (KEY=VAL, repeatable)')
            [CompletionResult]::new('--script', '--script', [CompletionResultType]::ParameterName, 'Local script file to execute on the Proxmox host(s)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all configured Proxmox nodes')
            [CompletionResult]::new('--stream', '--stream', [CompletionResultType]::ParameterName, 'Stream stdout/stderr directly to the terminal (single-target only)')
            [CompletionResult]::new('--stdin', '--stdin', [CompletionResultType]::ParameterName, 'Forward stdin to the remote command (single-target only)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;push' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)')
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)')
            [CompletionResult]::new('--perms', '--perms', [CompletionResultType]::ParameterName, 'File mode in octal (defaults to local file permissions on Unix; e.g. 0755)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Push to all configured Proxmox nodes')
            [CompletionResult]::new('--mkdir', '--mkdir', [CompletionResultType]::ParameterName, 'Create missing remote parent directories before copying')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Copy directories recursively')
            [CompletionResult]::new('--recursive', '--recursive', [CompletionResultType]::ParameterName, 'Copy directories recursively')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;pull' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Copy directories recursively')
            [CompletionResult]::new('--recursive', '--recursive', [CompletionResultType]::ParameterName, 'Copy directories recursively')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;usb' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;pci' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;services' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List systemd services on Proxmox node(s)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a service on a Proxmox node')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop a service on a Proxmox node')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart a service on a Proxmox node')
            [CompletionResult]::new('reload', 'reload', [CompletionResultType]::ParameterValue, 'Reload a service on a Proxmox node')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;services;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;services;start' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;services;stop' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;services;restart' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;services;reload' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;services;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List systemd services on Proxmox node(s)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a service on a Proxmox node')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop a service on a Proxmox node')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart a service on a Proxmox node')
            [CompletionResult]::new('reload', 'reload', [CompletionResultType]::ParameterValue, 'Reload a service on a Proxmox node')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;services;help;ls' {
            break
        }
        'pvectl;node;services;help;start' {
            break
        }
        'pvectl;node;services;help;stop' {
            break
        }
        'pvectl;node;services;help;restart' {
            break
        }
        'pvectl;node;services;help;reload' {
            break
        }
        'pvectl;node;services;help;help' {
            break
        }
        'pvectl;node;apt' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('updates', 'updates', [CompletionResultType]::ParameterValue, 'List pending APT package updates')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Refresh APT package index (`apt update`)')
            [CompletionResult]::new('versions', 'versions', [CompletionResultType]::ParameterValue, 'List installed Proxmox package versions')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;apt;updates' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;apt;update' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--notify', '--notify', [CompletionResultType]::ParameterName, 'Send notification email if updates are found')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;apt;versions' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;apt;help' {
            [CompletionResult]::new('updates', 'updates', [CompletionResultType]::ParameterValue, 'List pending APT package updates')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Refresh APT package index (`apt update`)')
            [CompletionResult]::new('versions', 'versions', [CompletionResultType]::ParameterValue, 'List installed Proxmox package versions')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;apt;help;updates' {
            break
        }
        'pvectl;node;apt;help;update' {
            break
        }
        'pvectl;node;apt;help;versions' {
            break
        }
        'pvectl;node;apt;help;help' {
            break
        }
        'pvectl;node;repo' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List configured APT repositories and standard handles')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a standard APT repository handle (e.g. ''no-subscription'')')
            [CompletionResult]::new('enable', 'enable', [CompletionResultType]::ParameterValue, 'Enable an APT repository entry by file path and 0-based index')
            [CompletionResult]::new('disable', 'disable', [CompletionResultType]::ParameterValue, 'Disable an APT repository entry by file path and 0-based index')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;repo;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;repo;add' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;repo;enable' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;repo;disable' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;repo;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List configured APT repositories and standard handles')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a standard APT repository handle (e.g. ''no-subscription'')')
            [CompletionResult]::new('enable', 'enable', [CompletionResultType]::ParameterValue, 'Enable an APT repository entry by file path and 0-based index')
            [CompletionResult]::new('disable', 'disable', [CompletionResultType]::ParameterValue, 'Disable an APT repository entry by file path and 0-based index')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;repo;help;ls' {
            break
        }
        'pvectl;node;repo;help;add' {
            break
        }
        'pvectl;node;repo;help;enable' {
            break
        }
        'pvectl;node;repo;help;disable' {
            break
        }
        'pvectl;node;repo;help;help' {
            break
        }
        'pvectl;node;cert' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List node TLS certificates')
            [CompletionResult]::new('renew', 'renew', [CompletionResultType]::ParameterValue, 'Renew (or order) an ACME certificate on a node')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a custom PEM certificate chain and private key')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;cert;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;cert;renew' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Force renewal even if certificate is not near expiry')
            [CompletionResult]::new('--order', '--order', [CompletionResultType]::ParameterName, 'Order a fresh ACME certificate (POST) instead of renewing (PUT)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;cert;upload' {
            [CompletionResult]::new('--cert', '--cert', [CompletionResultType]::ParameterName, 'Path to PEM certificate (or fullchain) file')
            [CompletionResult]::new('--key', '--key', [CompletionResultType]::ParameterName, 'Path to PEM private key file')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Overwrite existing custom certificate')
            [CompletionResult]::new('--restart', '--restart', [CompletionResultType]::ParameterName, 'Restart pveproxy after uploading')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;cert;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List node TLS certificates')
            [CompletionResult]::new('renew', 'renew', [CompletionResultType]::ParameterValue, 'Renew (or order) an ACME certificate on a node')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a custom PEM certificate chain and private key')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;cert;help;ls' {
            break
        }
        'pvectl;node;cert;help;renew' {
            break
        }
        'pvectl;node;cert;help;upload' {
            break
        }
        'pvectl;node;cert;help;help' {
            break
        }
        'pvectl;node;subscription' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Inspect node subscription status')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set node subscription key')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Refresh node subscription status (`POST /nodes/{node}/subscription`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;subscription;get' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;subscription;set' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;subscription;update' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Force subscription refresh even if recently checked')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;subscription;help' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Inspect node subscription status')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set node subscription key')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Refresh node subscription status (`POST /nodes/{node}/subscription`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;subscription;help;get' {
            break
        }
        'pvectl;node;subscription;help;set' {
            break
        }
        'pvectl;node;subscription;help;update' {
            break
        }
        'pvectl;node;subscription;help;help' {
            break
        }
        'pvectl;node;net' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List network interfaces on Proxmox node(s)')
            [CompletionResult]::new('bridge', 'bridge', [CompletionResultType]::ParameterValue, 'Create a Linux bridge interface (`POST /nodes/{node}/network`)')
            [CompletionResult]::new('bond', 'bond', [CompletionResultType]::ParameterValue, 'Create a Linux bond interface (`POST /nodes/{node}/network`)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)')
            [CompletionResult]::new('revert', 'revert', [CompletionResultType]::ParameterValue, 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;net;ls' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter by interface type (e.g. ''bridge'', ''bond'', ''eth'', ''vlan'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;net;bridge' {
            [CompletionResult]::new('--ports', '--ports', [CompletionResultType]::ParameterName, 'Space-separated bridge ports (e.g. ''eno1'' or ''eno1 eno2'')')
            [CompletionResult]::new('--cidr', '--cidr', [CompletionResultType]::ParameterName, 'IPv4/IPv6 CIDR address (e.g. ''192.168.10.2/24'')')
            [CompletionResult]::new('--gateway', '--gateway', [CompletionResultType]::ParameterName, 'Default gateway IP address')
            [CompletionResult]::new('--autostart', '--autostart', [CompletionResultType]::ParameterName, 'Enable autostart on boot (`true` or `false`)')
            [CompletionResult]::new('--comments', '--comments', [CompletionResultType]::ParameterName, 'Interface comments')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox network parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--vlan-aware', '--vlan-aware', [CompletionResultType]::ParameterName, 'Enable VLAN-aware bridge')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;net;bond' {
            [CompletionResult]::new('--slaves', '--slaves', [CompletionResultType]::ParameterName, 'Space-separated slave interfaces (e.g. ''eno1 eno2'')')
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Bond mode (e.g. ''active-backup'', ''802.3ad'', ''balance-rr'')')
            [CompletionResult]::new('--xmit-hash-policy', '--xmit-hash-policy', [CompletionResultType]::ParameterName, 'Transmit hash policy (e.g. ''layer2+3'', ''layer3+4'')')
            [CompletionResult]::new('--cidr', '--cidr', [CompletionResultType]::ParameterName, 'IPv4/IPv6 CIDR address')
            [CompletionResult]::new('--gateway', '--gateway', [CompletionResultType]::ParameterName, 'Default gateway IP address')
            [CompletionResult]::new('--autostart', '--autostart', [CompletionResultType]::ParameterName, 'Enable autostart on boot (`true` or `false`)')
            [CompletionResult]::new('--comments', '--comments', [CompletionResultType]::ParameterName, 'Interface comments')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox network parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;net;update' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Interface type required by Proxmox API (e.g. ''bridge'', ''bond'', ''eth'', ''vlan'')')
            [CompletionResult]::new('--cidr', '--cidr', [CompletionResultType]::ParameterName, 'IPv4/IPv6 CIDR address')
            [CompletionResult]::new('--gateway', '--gateway', [CompletionResultType]::ParameterName, 'Default gateway IP address')
            [CompletionResult]::new('--ports', '--ports', [CompletionResultType]::ParameterName, 'Bridge ports')
            [CompletionResult]::new('--slaves', '--slaves', [CompletionResultType]::ParameterName, 'Bond slaves')
            [CompletionResult]::new('--autostart', '--autostart', [CompletionResultType]::ParameterName, 'Enable autostart on boot (`true` or `false`)')
            [CompletionResult]::new('--comments', '--comments', [CompletionResultType]::ParameterName, 'Interface comments')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated attributes to delete from the interface config')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox network parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;net;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive network interface deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive network interface deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive network interface deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive network interface deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;net;apply' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete if a UPID is returned')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;net;revert' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm reverting pending network changes (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm reverting pending network changes (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm reverting pending network changes (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm reverting pending network changes (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;net;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List network interfaces on Proxmox node(s)')
            [CompletionResult]::new('bridge', 'bridge', [CompletionResultType]::ParameterValue, 'Create a Linux bridge interface (`POST /nodes/{node}/network`)')
            [CompletionResult]::new('bond', 'bond', [CompletionResultType]::ParameterValue, 'Create a Linux bond interface (`POST /nodes/{node}/network`)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)')
            [CompletionResult]::new('revert', 'revert', [CompletionResultType]::ParameterValue, 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;net;help;ls' {
            break
        }
        'pvectl;node;net;help;bridge' {
            break
        }
        'pvectl;node;net;help;bond' {
            break
        }
        'pvectl;node;net;help;update' {
            break
        }
        'pvectl;node;net;help;rm' {
            break
        }
        'pvectl;node;net;help;apply' {
            break
        }
        'pvectl;node;net;help;revert' {
            break
        }
        'pvectl;node;net;help;help' {
            break
        }
        'pvectl;node;stats' {
            [CompletionResult]::new('--timeframe', '--timeframe', [CompletionResultType]::ParameterName, 'RRD aggregation timeframe')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List physical disks on Proxmox node(s)')
            [CompletionResult]::new('smart', 'smart', [CompletionResultType]::ParameterValue, 'Inspect SMART health and attributes for a physical disk')
            [CompletionResult]::new('zfs', 'zfs', [CompletionResultType]::ParameterValue, 'List, inspect, or create ZFS pools')
            [CompletionResult]::new('lvm', 'lvm', [CompletionResultType]::ParameterValue, 'List LVM volume groups')
            [CompletionResult]::new('lvmthin', 'lvmthin', [CompletionResultType]::ParameterValue, 'List LVM-thin pools')
            [CompletionResult]::new('dir', 'dir', [CompletionResultType]::ParameterValue, 'List directory storage mounts')
            [CompletionResult]::new('wipe', 'wipe', [CompletionResultType]::ParameterValue, 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;disks;ls' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter by disk usage type (`unused` or `journal_disks`)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--include-partitions', '--include-partitions', [CompletionResultType]::ParameterName, 'Include disk partitions in output')
            [CompletionResult]::new('--skip-smart', '--skip-smart', [CompletionResultType]::ParameterName, 'Skip querying SMART health during disk listing')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;smart' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--health-only', '--health-only', [CompletionResultType]::ParameterName, 'Only return SMART health status without full attribute table')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;zfs' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List ZFS pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Inspect details of a single ZFS pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;disks;zfs;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;zfs;show' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;zfs;create' {
            [CompletionResult]::new('--devices', '--devices', [CompletionResultType]::ParameterName, 'Comma-separated device paths (e.g. `/dev/sdb,/dev/sdc`)')
            [CompletionResult]::new('--raidlevel', '--raidlevel', [CompletionResultType]::ParameterName, 'RAID level (`single`, `mirror`, `raid10`, `raidz`, `raidz2`, `raidz3`)')
            [CompletionResult]::new('--ashift', '--ashift', [CompletionResultType]::ParameterName, 'Pool ashift exponent (e.g. 12)')
            [CompletionResult]::new('--compression', '--compression', [CompletionResultType]::ParameterName, 'Compression algorithm (`on`, `off`, `lz4`, `zstd`, `gzip`, `lzjb`)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--add-storage', '--add-storage', [CompletionResultType]::ParameterName, 'Register the ZFS pool as Proxmox storage')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the ZFS create task to complete')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;zfs;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List ZFS pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Inspect details of a single ZFS pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;disks;zfs;help;ls' {
            break
        }
        'pvectl;node;disks;zfs;help;show' {
            break
        }
        'pvectl;node;disks;zfs;help;create' {
            break
        }
        'pvectl;node;disks;zfs;help;help' {
            break
        }
        'pvectl;node;disks;lvm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;lvmthin' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;dir' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;wipe' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive disk wipe (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive disk wipe (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive disk wipe (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive disk wipe (required safety guard)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the wipe task to complete')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;disks;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List physical disks on Proxmox node(s)')
            [CompletionResult]::new('smart', 'smart', [CompletionResultType]::ParameterValue, 'Inspect SMART health and attributes for a physical disk')
            [CompletionResult]::new('zfs', 'zfs', [CompletionResultType]::ParameterValue, 'List, inspect, or create ZFS pools')
            [CompletionResult]::new('lvm', 'lvm', [CompletionResultType]::ParameterValue, 'List LVM volume groups')
            [CompletionResult]::new('lvmthin', 'lvmthin', [CompletionResultType]::ParameterValue, 'List LVM-thin pools')
            [CompletionResult]::new('dir', 'dir', [CompletionResultType]::ParameterValue, 'List directory storage mounts')
            [CompletionResult]::new('wipe', 'wipe', [CompletionResultType]::ParameterValue, 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;disks;help;ls' {
            break
        }
        'pvectl;node;disks;help;smart' {
            break
        }
        'pvectl;node;disks;help;zfs' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List ZFS pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Inspect details of a single ZFS pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)')
            break
        }
        'pvectl;node;disks;help;zfs;ls' {
            break
        }
        'pvectl;node;disks;help;zfs;show' {
            break
        }
        'pvectl;node;disks;help;zfs;create' {
            break
        }
        'pvectl;node;disks;help;lvm' {
            break
        }
        'pvectl;node;disks;help;lvmthin' {
            break
        }
        'pvectl;node;disks;help;dir' {
            break
        }
        'pvectl;node;disks;help;wipe' {
            break
        }
        'pvectl;node;disks;help;help' {
            break
        }
        'pvectl;node;status' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;power' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('reboot', 'reboot', [CompletionResultType]::ParameterValue, 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;power;reboot' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm node reboot (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm node reboot (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm node reboot (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm node reboot (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;power;shutdown' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm node shutdown (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm node shutdown (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm node shutdown (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm node shutdown (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;power;help' {
            [CompletionResult]::new('reboot', 'reboot', [CompletionResultType]::ParameterValue, 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;power;help;reboot' {
            break
        }
        'pvectl;node;power;help;shutdown' {
            break
        }
        'pvectl;node;power;help;help' {
            break
        }
        'pvectl;node;dns' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Inspect node DNS configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update node DNS configuration')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;dns;get' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;dns;set' {
            [CompletionResult]::new('--search', '--search', [CompletionResultType]::ParameterName, 'Search domain')
            [CompletionResult]::new('--dns1', '--dns1', [CompletionResultType]::ParameterName, 'Primary DNS server')
            [CompletionResult]::new('--dns2', '--dns2', [CompletionResultType]::ParameterName, 'Secondary DNS server')
            [CompletionResult]::new('--dns3', '--dns3', [CompletionResultType]::ParameterName, 'Tertiary DNS server')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;dns;help' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Inspect node DNS configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update node DNS configuration')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;dns;help;get' {
            break
        }
        'pvectl;node;dns;help;set' {
            break
        }
        'pvectl;node;dns;help;help' {
            break
        }
        'pvectl;node;hosts' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read node `/etc/hosts`')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Write node `/etc/hosts`')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;hosts;get' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;hosts;set' {
            [CompletionResult]::new('--data', '--data', [CompletionResultType]::ParameterName, 'Literal `/etc/hosts` contents')
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Path to file containing `/etc/hosts` contents')
            [CompletionResult]::new('--digest', '--digest', [CompletionResultType]::ParameterName, 'Optional optimistic concurrency digest from `node hosts get`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;hosts;help' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read node `/etc/hosts`')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Write node `/etc/hosts`')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;hosts;help;get' {
            break
        }
        'pvectl;node;hosts;help;set' {
            break
        }
        'pvectl;node;hosts;help;help' {
            break
        }
        'pvectl;node;time' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read node timezone and system time')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set node timezone')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;time;get' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;time;set' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;time;help' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read node timezone and system time')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set node timezone')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;time;help;get' {
            break
        }
        'pvectl;node;time;help;set' {
            break
        }
        'pvectl;node;time;help;help' {
            break
        }
        'pvectl;node;journal' {
            [CompletionResult]::new('--lastentries', '--lastentries', [CompletionResultType]::ParameterName, 'Limit to last N journal entries')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Limit to last N journal entries')
            [CompletionResult]::new('--since', '--since', [CompletionResultType]::ParameterName, 'Start time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]')
            [CompletionResult]::new('--until', '--until', [CompletionResultType]::ParameterName, 'End time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]')
            [CompletionResult]::new('--startcursor', '--startcursor', [CompletionResultType]::ParameterName, 'Journal start cursor')
            [CompletionResult]::new('--endcursor', '--endcursor', [CompletionResultType]::ParameterName, 'Journal end cursor')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Fan out across all configured nodes concurrently')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;node;help' {
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute a command directly on one or all Proxmox host nodes over SSH')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Copy local file(s) or directories to Proxmox host node(s) over SSH')
            [CompletionResult]::new('pull', 'pull', [CompletionResultType]::ParameterValue, 'Copy a file or directory from a Proxmox host node over SSH')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Inspect host USB devices via the Proxmox VE API (no SSH required)')
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Inspect host PCI devices via the Proxmox VE API (no SSH required)')
            [CompletionResult]::new('services', 'services', [CompletionResultType]::ParameterValue, 'Inspect and control host systemd services via the Proxmox VE API')
            [CompletionResult]::new('apt', 'apt', [CompletionResultType]::ParameterValue, 'Inspect and refresh host APT package updates and versions via the Proxmox VE API')
            [CompletionResult]::new('repo', 'repo', [CompletionResultType]::ParameterValue, 'Inspect and configure host APT repositories via the Proxmox VE API')
            [CompletionResult]::new('cert', 'cert', [CompletionResultType]::ParameterValue, 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API')
            [CompletionResult]::new('subscription', 'subscription', [CompletionResultType]::ParameterValue, 'Inspect or set host Proxmox subscription status via the Proxmox VE API')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Inspect and manage host network interfaces via the Proxmox VE API')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for Proxmox host node(s)')
            [CompletionResult]::new('disks', 'disks', [CompletionResultType]::ParameterValue, 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API')
            [CompletionResult]::new('power', 'power', [CompletionResultType]::ParameterValue, 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)')
            [CompletionResult]::new('dns', 'dns', [CompletionResultType]::ParameterValue, 'Inspect or update node DNS settings via the Proxmox VE API')
            [CompletionResult]::new('hosts', 'hosts', [CompletionResultType]::ParameterValue, 'Inspect or update node `/etc/hosts` via the Proxmox VE API')
            [CompletionResult]::new('time', 'time', [CompletionResultType]::ParameterValue, 'Inspect or update node timezone via the Proxmox VE API')
            [CompletionResult]::new('journal', 'journal', [CompletionResultType]::ParameterValue, 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;node;help;exec' {
            break
        }
        'pvectl;node;help;push' {
            break
        }
        'pvectl;node;help;pull' {
            break
        }
        'pvectl;node;help;usb' {
            break
        }
        'pvectl;node;help;pci' {
            break
        }
        'pvectl;node;help;services' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List systemd services on Proxmox node(s)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a service on a Proxmox node')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop a service on a Proxmox node')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart a service on a Proxmox node')
            [CompletionResult]::new('reload', 'reload', [CompletionResultType]::ParameterValue, 'Reload a service on a Proxmox node')
            break
        }
        'pvectl;node;help;services;ls' {
            break
        }
        'pvectl;node;help;services;start' {
            break
        }
        'pvectl;node;help;services;stop' {
            break
        }
        'pvectl;node;help;services;restart' {
            break
        }
        'pvectl;node;help;services;reload' {
            break
        }
        'pvectl;node;help;apt' {
            [CompletionResult]::new('updates', 'updates', [CompletionResultType]::ParameterValue, 'List pending APT package updates')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Refresh APT package index (`apt update`)')
            [CompletionResult]::new('versions', 'versions', [CompletionResultType]::ParameterValue, 'List installed Proxmox package versions')
            break
        }
        'pvectl;node;help;apt;updates' {
            break
        }
        'pvectl;node;help;apt;update' {
            break
        }
        'pvectl;node;help;apt;versions' {
            break
        }
        'pvectl;node;help;repo' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List configured APT repositories and standard handles')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a standard APT repository handle (e.g. ''no-subscription'')')
            [CompletionResult]::new('enable', 'enable', [CompletionResultType]::ParameterValue, 'Enable an APT repository entry by file path and 0-based index')
            [CompletionResult]::new('disable', 'disable', [CompletionResultType]::ParameterValue, 'Disable an APT repository entry by file path and 0-based index')
            break
        }
        'pvectl;node;help;repo;ls' {
            break
        }
        'pvectl;node;help;repo;add' {
            break
        }
        'pvectl;node;help;repo;enable' {
            break
        }
        'pvectl;node;help;repo;disable' {
            break
        }
        'pvectl;node;help;cert' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List node TLS certificates')
            [CompletionResult]::new('renew', 'renew', [CompletionResultType]::ParameterValue, 'Renew (or order) an ACME certificate on a node')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a custom PEM certificate chain and private key')
            break
        }
        'pvectl;node;help;cert;ls' {
            break
        }
        'pvectl;node;help;cert;renew' {
            break
        }
        'pvectl;node;help;cert;upload' {
            break
        }
        'pvectl;node;help;subscription' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Inspect node subscription status')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set node subscription key')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Refresh node subscription status (`POST /nodes/{node}/subscription`)')
            break
        }
        'pvectl;node;help;subscription;get' {
            break
        }
        'pvectl;node;help;subscription;set' {
            break
        }
        'pvectl;node;help;subscription;update' {
            break
        }
        'pvectl;node;help;net' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List network interfaces on Proxmox node(s)')
            [CompletionResult]::new('bridge', 'bridge', [CompletionResultType]::ParameterValue, 'Create a Linux bridge interface (`POST /nodes/{node}/network`)')
            [CompletionResult]::new('bond', 'bond', [CompletionResultType]::ParameterValue, 'Create a Linux bond interface (`POST /nodes/{node}/network`)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)')
            [CompletionResult]::new('revert', 'revert', [CompletionResultType]::ParameterValue, 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)')
            break
        }
        'pvectl;node;help;net;ls' {
            break
        }
        'pvectl;node;help;net;bridge' {
            break
        }
        'pvectl;node;help;net;bond' {
            break
        }
        'pvectl;node;help;net;update' {
            break
        }
        'pvectl;node;help;net;rm' {
            break
        }
        'pvectl;node;help;net;apply' {
            break
        }
        'pvectl;node;help;net;revert' {
            break
        }
        'pvectl;node;help;stats' {
            break
        }
        'pvectl;node;help;disks' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List physical disks on Proxmox node(s)')
            [CompletionResult]::new('smart', 'smart', [CompletionResultType]::ParameterValue, 'Inspect SMART health and attributes for a physical disk')
            [CompletionResult]::new('zfs', 'zfs', [CompletionResultType]::ParameterValue, 'List, inspect, or create ZFS pools')
            [CompletionResult]::new('lvm', 'lvm', [CompletionResultType]::ParameterValue, 'List LVM volume groups')
            [CompletionResult]::new('lvmthin', 'lvmthin', [CompletionResultType]::ParameterValue, 'List LVM-thin pools')
            [CompletionResult]::new('dir', 'dir', [CompletionResultType]::ParameterValue, 'List directory storage mounts')
            [CompletionResult]::new('wipe', 'wipe', [CompletionResultType]::ParameterValue, 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)')
            break
        }
        'pvectl;node;help;disks;ls' {
            break
        }
        'pvectl;node;help;disks;smart' {
            break
        }
        'pvectl;node;help;disks;zfs' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List ZFS pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Inspect details of a single ZFS pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)')
            break
        }
        'pvectl;node;help;disks;zfs;ls' {
            break
        }
        'pvectl;node;help;disks;zfs;show' {
            break
        }
        'pvectl;node;help;disks;zfs;create' {
            break
        }
        'pvectl;node;help;disks;lvm' {
            break
        }
        'pvectl;node;help;disks;lvmthin' {
            break
        }
        'pvectl;node;help;disks;dir' {
            break
        }
        'pvectl;node;help;disks;wipe' {
            break
        }
        'pvectl;node;help;status' {
            break
        }
        'pvectl;node;help;power' {
            [CompletionResult]::new('reboot', 'reboot', [CompletionResultType]::ParameterValue, 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)')
            break
        }
        'pvectl;node;help;power;reboot' {
            break
        }
        'pvectl;node;help;power;shutdown' {
            break
        }
        'pvectl;node;help;dns' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Inspect node DNS configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update node DNS configuration')
            break
        }
        'pvectl;node;help;dns;get' {
            break
        }
        'pvectl;node;help;dns;set' {
            break
        }
        'pvectl;node;help;hosts' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read node `/etc/hosts`')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Write node `/etc/hosts`')
            break
        }
        'pvectl;node;help;hosts;get' {
            break
        }
        'pvectl;node;help;hosts;set' {
            break
        }
        'pvectl;node;help;time' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read node timezone and system time')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set node timezone')
            break
        }
        'pvectl;node;help;time;get' {
            break
        }
        'pvectl;node;help;time;set' {
            break
        }
        'pvectl;node;help;journal' {
            break
        }
        'pvectl;node;help;help' {
            break
        }
        'pvectl;cluster' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show cluster quorum state and member votes')
            [CompletionResult]::new('mapping', 'mapping', [CompletionResultType]::ParameterValue, 'Manage cluster PCI/USB hardware mappings')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read cluster event log')
            [CompletionResult]::new('backup-schedule', 'backup-schedule', [CompletionResultType]::ParameterValue, 'Manage cluster vzdump backup schedules')
            [CompletionResult]::new('ha', 'ha', [CompletionResultType]::ParameterValue, 'Manage cluster High Availability (HA) resources and groups')
            [CompletionResult]::new('pool', 'pool', [CompletionResultType]::ParameterValue, 'Manage cluster resource pools')
            [CompletionResult]::new('replication', 'replication', [CompletionResultType]::ParameterValue, 'Manage cluster ZFS replication jobs')
            [CompletionResult]::new('metrics', 'metrics', [CompletionResultType]::ParameterValue, 'Manage cluster external metric servers (InfluxDB / Graphite)')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a new Proxmox VE cluster (`POST /cluster/config`)')
            [CompletionResult]::new('join-info', 'join-info', [CompletionResultType]::ParameterValue, 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)')
            [CompletionResult]::new('join', 'join', [CompletionResultType]::ParameterValue, 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)')
            [CompletionResult]::new('resources', 'resources', [CompletionResultType]::ParameterValue, 'Query single-call cluster resource inventory (`GET /cluster/resources`)')
            [CompletionResult]::new('options', 'options', [CompletionResultType]::ParameterValue, 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)')
            [CompletionResult]::new('notifications', 'notifications', [CompletionResultType]::ParameterValue, 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;status' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;mapping' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate device mappings across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Manage cluster PCI resource mappings')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Manage cluster USB resource mappings')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;mapping;pci' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate device mappings across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;mapping;pci;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;mapping;pci;set' {
            [CompletionResult]::new('--map', '--map', [CompletionResultType]::ParameterName, 'Proxmox mapping spec (`node=<node>,path=<...>,id=<vend:prod>,...`, repeatable)')
            [CompletionResult]::new('--description', '--description', [CompletionResultType]::ParameterName, 'Mapping description')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox mapping parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;mapping;pci;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive mapping deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive mapping deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive mapping deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive mapping deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;mapping;pci;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;mapping;pci;help;ls' {
            break
        }
        'pvectl;cluster;mapping;pci;help;set' {
            break
        }
        'pvectl;cluster;mapping;pci;help;rm' {
            break
        }
        'pvectl;cluster;mapping;pci;help;help' {
            break
        }
        'pvectl;cluster;mapping;usb' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate device mappings across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;mapping;usb;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;mapping;usb;set' {
            [CompletionResult]::new('--map', '--map', [CompletionResultType]::ParameterName, 'Proxmox mapping spec (`node=<node>,path=<...>,id=<vend:prod>,...`, repeatable)')
            [CompletionResult]::new('--description', '--description', [CompletionResultType]::ParameterName, 'Mapping description')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox mapping parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;mapping;usb;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive mapping deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive mapping deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive mapping deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive mapping deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;mapping;usb;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;mapping;usb;help;ls' {
            break
        }
        'pvectl;cluster;mapping;usb;help;set' {
            break
        }
        'pvectl;cluster;mapping;usb;help;rm' {
            break
        }
        'pvectl;cluster;mapping;usb;help;help' {
            break
        }
        'pvectl;cluster;mapping;help' {
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Manage cluster PCI resource mappings')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Manage cluster USB resource mappings')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;mapping;help;pci' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            break
        }
        'pvectl;cluster;mapping;help;pci;ls' {
            break
        }
        'pvectl;cluster;mapping;help;pci;set' {
            break
        }
        'pvectl;cluster;mapping;help;pci;rm' {
            break
        }
        'pvectl;cluster;mapping;help;usb' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            break
        }
        'pvectl;cluster;mapping;help;usb;ls' {
            break
        }
        'pvectl;cluster;mapping;help;usb;set' {
            break
        }
        'pvectl;cluster;mapping;help;usb;rm' {
            break
        }
        'pvectl;cluster;mapping;help;help' {
            break
        }
        'pvectl;cluster;log' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum log entries to return')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster logs across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;backup-schedule' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate backup schedules across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster backup schedules')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster backup schedule')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an existing cluster backup schedule')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster backup schedule')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;backup-schedule;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate backup schedules across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;backup-schedule;create' {
            [CompletionResult]::new('--schedule', '--schedule', [CompletionResultType]::ParameterName, 'Backup schedule in systemd calendar format (e.g. ''daily'', ''02:00'', ''sun 03:00'')')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target backup storage ID')
            [CompletionResult]::new('--vmid', '--vmid', [CompletionResultType]::ParameterName, 'Comma-separated VMIDs to back up')
            [CompletionResult]::new('--target-node', '--target-node', [CompletionResultType]::ParameterName, 'Limit backup job to a specific cluster node')
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Backup mode (`snapshot`, `suspend`, `stop`)')
            [CompletionResult]::new('--compress', '--compress', [CompletionResultType]::ParameterName, 'Compression algorithm (`zstd`, `lzo`, `gzip`, `0`)')
            [CompletionResult]::new('--enabled', '--enabled', [CompletionResultType]::ParameterName, 'Enable (`true`) or disable (`false`) schedule')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Schedule comment')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox backup schedule parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Back up all guests')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;backup-schedule;update' {
            [CompletionResult]::new('--schedule', '--schedule', [CompletionResultType]::ParameterName, 'Backup schedule in systemd calendar format')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Target backup storage ID')
            [CompletionResult]::new('--vmid', '--vmid', [CompletionResultType]::ParameterName, 'Comma-separated VMIDs to back up')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Back up all guests (`true` or `false`)')
            [CompletionResult]::new('--target-node', '--target-node', [CompletionResultType]::ParameterName, 'Limit backup job to a specific cluster node')
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Backup mode (`snapshot`, `suspend`, `stop`)')
            [CompletionResult]::new('--compress', '--compress', [CompletionResultType]::ParameterName, 'Compression algorithm (`zstd`, `lzo`, `gzip`, `0`)')
            [CompletionResult]::new('--enabled', '--enabled', [CompletionResultType]::ParameterName, 'Enable (`true`) or disable (`false`) schedule')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Schedule comment')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated option names to remove')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox backup schedule parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;backup-schedule;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive backup schedule deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive backup schedule deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive backup schedule deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive backup schedule deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;backup-schedule;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster backup schedules')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster backup schedule')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an existing cluster backup schedule')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster backup schedule')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;backup-schedule;help;ls' {
            break
        }
        'pvectl;cluster;backup-schedule;help;create' {
            break
        }
        'pvectl;cluster;backup-schedule;help;update' {
            break
        }
        'pvectl;cluster;backup-schedule;help;rm' {
            break
        }
        'pvectl;cluster;backup-schedule;help;help' {
            break
        }
        'pvectl;cluster;ha' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate HA resources, groups, or rules across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA managed resources')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'List HA failover groups (defaults to listing groups)')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a guest to HA management')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA managed resource')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a resource from HA management')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;ha;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;groups' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate HA failover groups across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA failover groups')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;ha;groups;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;groups;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA failover groups')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;ha;groups;help;ls' {
            break
        }
        'pvectl;cluster;ha;groups;help;help' {
            break
        }
        'pvectl;cluster;ha;rules' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate HA rules across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA affinity rules (Proxmox VE 9+)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Create an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;ha;rules;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;rules;add' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Rule type (`node-affinity` or `resource-affinity`)')
            [CompletionResult]::new('--resources', '--resources', [CompletionResultType]::ParameterName, 'Comma-separated HA resource SIDs (e.g. ''vm:100,ct:101'')')
            [CompletionResult]::new('--nodes', '--nodes', [CompletionResultType]::ParameterName, 'Comma-separated target nodes with optional priority (e.g. ''pve01:2,pve02:1'')')
            [CompletionResult]::new('--affinity', '--affinity', [CompletionResultType]::ParameterName, 'Resource affinity (`positive` or `negative`)')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Enforce strict node affinity (`true` or `false`)')
            [CompletionResult]::new('--disable', '--disable', [CompletionResultType]::ParameterName, 'Disable (`true`) or enable (`false`) rule')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Rule comment')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox HA rule parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;rules;update' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Rule type (`node-affinity` or `resource-affinity`; required by Proxmox VE 9 API)')
            [CompletionResult]::new('--resources', '--resources', [CompletionResultType]::ParameterName, 'Comma-separated HA resource SIDs (e.g. ''vm:100,ct:101'')')
            [CompletionResult]::new('--nodes', '--nodes', [CompletionResultType]::ParameterName, 'Comma-separated target nodes with optional priority (e.g. ''pve01:2,pve02:1'')')
            [CompletionResult]::new('--affinity', '--affinity', [CompletionResultType]::ParameterName, 'Resource affinity (`positive` or `negative`)')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Enforce strict node affinity (`true` or `false`)')
            [CompletionResult]::new('--disable', '--disable', [CompletionResultType]::ParameterName, 'Disable (`true`) or enable (`false`) rule')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Rule comment')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated option names to remove')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox HA rule parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;rules;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive HA rule deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive HA rule deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive HA rule deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive HA rule deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;rules;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA affinity rules (Proxmox VE 9+)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Create an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;ha;rules;help;ls' {
            break
        }
        'pvectl;cluster;ha;rules;help;add' {
            break
        }
        'pvectl;cluster;ha;rules;help;update' {
            break
        }
        'pvectl;cluster;ha;rules;help;rm' {
            break
        }
        'pvectl;cluster;ha;rules;help;help' {
            break
        }
        'pvectl;cluster;ha;add' {
            [CompletionResult]::new('--state', '--state', [CompletionResultType]::ParameterName, 'Requested resource state (`started`, `stopped`, `enabled`, `disabled`, `ignored`)')
            [CompletionResult]::new('--group', '--group', [CompletionResultType]::ParameterName, 'HA group name (deprecated on Proxmox VE 9+; use ''cluster ha rules'')')
            [CompletionResult]::new('--max-restart', '--max-restart', [CompletionResultType]::ParameterName, 'Maximum restart attempts')
            [CompletionResult]::new('--max-relocate', '--max-relocate', [CompletionResultType]::ParameterName, 'Maximum relocate attempts')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Resource comment')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox HA parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;update' {
            [CompletionResult]::new('--state', '--state', [CompletionResultType]::ParameterName, 'Requested resource state (`started`, `stopped`, `enabled`, `disabled`, `ignored`)')
            [CompletionResult]::new('--group', '--group', [CompletionResultType]::ParameterName, 'HA group name (deprecated on Proxmox VE 9+; use ''cluster ha rules'')')
            [CompletionResult]::new('--max-restart', '--max-restart', [CompletionResultType]::ParameterName, 'Maximum restart attempts')
            [CompletionResult]::new('--max-relocate', '--max-relocate', [CompletionResultType]::ParameterName, 'Maximum relocate attempts')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Resource comment')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated option names to remove')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox HA parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive HA resource removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive HA resource removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive HA resource removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive HA resource removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;ha;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA managed resources')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'List HA failover groups (defaults to listing groups)')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a guest to HA management')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA managed resource')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a resource from HA management')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;ha;help;ls' {
            break
        }
        'pvectl;cluster;ha;help;groups' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA failover groups')
            break
        }
        'pvectl;cluster;ha;help;groups;ls' {
            break
        }
        'pvectl;cluster;ha;help;rules' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA affinity rules (Proxmox VE 9+)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Create an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)')
            break
        }
        'pvectl;cluster;ha;help;rules;ls' {
            break
        }
        'pvectl;cluster;ha;help;rules;add' {
            break
        }
        'pvectl;cluster;ha;help;rules;update' {
            break
        }
        'pvectl;cluster;ha;help;rules;rm' {
            break
        }
        'pvectl;cluster;ha;help;add' {
            break
        }
        'pvectl;cluster;ha;help;update' {
            break
        }
        'pvectl;cluster;ha;help;rm' {
            break
        }
        'pvectl;cluster;ha;help;help' {
            break
        }
        'pvectl;cluster;pool' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate resource pools across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List resource pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show details and members of a resource pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a resource pool')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a resource pool''s comment or members')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a resource pool')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;pool;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;pool;show' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Query this pool across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;pool;create' {
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Pool description/comment')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;pool;update' {
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Pool description/comment')
            [CompletionResult]::new('--vms', '--vms', [CompletionResultType]::ParameterName, 'Comma-separated VMIDs to add (or remove with --delete)')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Comma-separated storage IDs to add (or remove with --delete)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Remove specified --vms / --storage members instead of adding them')
            [CompletionResult]::new('--allow-move', '--allow-move', [CompletionResultType]::ParameterName, 'Allow moving guests from another pool')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;pool;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive pool deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive pool deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive pool deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive pool deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;pool;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List resource pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show details and members of a resource pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a resource pool')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a resource pool''s comment or members')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a resource pool')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;pool;help;ls' {
            break
        }
        'pvectl;cluster;pool;help;show' {
            break
        }
        'pvectl;cluster;pool;help;create' {
            break
        }
        'pvectl;cluster;pool;help;update' {
            break
        }
        'pvectl;cluster;pool;help;rm' {
            break
        }
        'pvectl;cluster;pool;help;help' {
            break
        }
        'pvectl;cluster;replication' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate replication jobs across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster replication jobs')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster replication job')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a cluster replication job')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a cluster replication job')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;replication;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;replication;create' {
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Target cluster node')
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Replication plugin type')
            [CompletionResult]::new('--schedule', '--schedule', [CompletionResultType]::ParameterName, 'Schedule in systemd calendar format (default in Proxmox is ''*/15'')')
            [CompletionResult]::new('--rate', '--rate', [CompletionResultType]::ParameterName, 'Rate limit in MB/s')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Job comment')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox replication parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--disable', '--disable', [CompletionResultType]::ParameterName, 'Create job in disabled state')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;replication;update' {
            [CompletionResult]::new('--schedule', '--schedule', [CompletionResultType]::ParameterName, 'Schedule in systemd calendar format')
            [CompletionResult]::new('--rate', '--rate', [CompletionResultType]::ParameterName, 'Rate limit in MB/s')
            [CompletionResult]::new('--disable', '--disable', [CompletionResultType]::ParameterName, 'Disable (`true`) or enable (`false`) job')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Job comment')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated option names to remove')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox replication parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;replication;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive replication job deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive replication job deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive replication job deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive replication job deletion (required safety guard)')
            [CompletionResult]::new('--force-remove', '--force-remove', [CompletionResultType]::ParameterName, 'Pass `force=1` to Proxmox to remove the job without waiting for target cleanup')
            [CompletionResult]::new('--keep', '--keep', [CompletionResultType]::ParameterName, 'Keep replicated data on target node')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;replication;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster replication jobs')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster replication job')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a cluster replication job')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a cluster replication job')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;replication;help;ls' {
            break
        }
        'pvectl;cluster;replication;help;create' {
            break
        }
        'pvectl;cluster;replication;help;update' {
            break
        }
        'pvectl;cluster;replication;help;rm' {
            break
        }
        'pvectl;cluster;replication;help;help' {
            break
        }
        'pvectl;cluster;metrics' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate metric servers across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List external metric servers')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show detailed configuration of a metric server')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an external metric server')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an external metric server')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an external metric server')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;metrics;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;metrics;show' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Query this metric server across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;metrics;create' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Metric server type (`influxdb` or `graphite`)')
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Metric server hostname or IP')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Metric server port')
            [CompletionResult]::new('--proto', '--proto', [CompletionResultType]::ParameterName, 'Transport protocol (`udp`, `tcp`)')
            [CompletionResult]::new('--disable', '--disable', [CompletionResultType]::ParameterName, 'Disable (`true`) or enable (`false`) this metric server')
            [CompletionResult]::new('--server-timeout', '--server-timeout', [CompletionResultType]::ParameterName, 'Metric server HTTP/network timeout in seconds')
            [CompletionResult]::new('--mtu', '--mtu', [CompletionResultType]::ParameterName, 'UDP MTU size')
            [CompletionResult]::new('--bucket', '--bucket', [CompletionResultType]::ParameterName, 'InfluxDB bucket')
            [CompletionResult]::new('--organization', '--organization', [CompletionResultType]::ParameterName, 'InfluxDB organization')
            [CompletionResult]::new('--token', '--token', [CompletionResultType]::ParameterName, 'Direct InfluxDB API token (prefer --token-env or --token-cmd)')
            [CompletionResult]::new('--token-env', '--token-env', [CompletionResultType]::ParameterName, 'Name of environment variable containing the InfluxDB token')
            [CompletionResult]::new('--token-cmd', '--token-cmd', [CompletionResultType]::ParameterName, 'Command whose first stdout line provides the InfluxDB token')
            [CompletionResult]::new('--influxdbproto', '--influxdbproto', [CompletionResultType]::ParameterName, 'InfluxDB protocol (`udp`, `http`, `https`)')
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Graphite root path prefix')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra metric server parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;metrics;update' {
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Metric server hostname or IP')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Metric server port')
            [CompletionResult]::new('--proto', '--proto', [CompletionResultType]::ParameterName, 'Transport protocol (`udp`, `tcp`)')
            [CompletionResult]::new('--disable', '--disable', [CompletionResultType]::ParameterName, 'Disable (`true`) or enable (`false`) this metric server')
            [CompletionResult]::new('--server-timeout', '--server-timeout', [CompletionResultType]::ParameterName, 'Metric server HTTP/network timeout in seconds')
            [CompletionResult]::new('--mtu', '--mtu', [CompletionResultType]::ParameterName, 'UDP MTU size')
            [CompletionResult]::new('--bucket', '--bucket', [CompletionResultType]::ParameterName, 'InfluxDB bucket')
            [CompletionResult]::new('--organization', '--organization', [CompletionResultType]::ParameterName, 'InfluxDB organization')
            [CompletionResult]::new('--token', '--token', [CompletionResultType]::ParameterName, 'Direct InfluxDB API token (prefer --token-env or --token-cmd)')
            [CompletionResult]::new('--token-env', '--token-env', [CompletionResultType]::ParameterName, 'Name of environment variable containing the InfluxDB token')
            [CompletionResult]::new('--token-cmd', '--token-cmd', [CompletionResultType]::ParameterName, 'Command whose first stdout line provides the InfluxDB token')
            [CompletionResult]::new('--influxdbproto', '--influxdbproto', [CompletionResultType]::ParameterName, 'InfluxDB protocol (`udp`, `http`, `https`)')
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Graphite root path prefix')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated option keys to delete')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra metric server parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;metrics;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive metric server deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive metric server deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive metric server deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive metric server deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;metrics;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List external metric servers')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show detailed configuration of a metric server')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an external metric server')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an external metric server')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an external metric server')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;metrics;help;ls' {
            break
        }
        'pvectl;cluster;metrics;help;show' {
            break
        }
        'pvectl;cluster;metrics;help;create' {
            break
        }
        'pvectl;cluster;metrics;help;update' {
            break
        }
        'pvectl;cluster;metrics;help;rm' {
            break
        }
        'pvectl;cluster;metrics;help;help' {
            break
        }
        'pvectl;cluster;create' {
            [CompletionResult]::new('--link0', '--link0', [CompletionResultType]::ParameterName, 'Primary corosync ring0 address/IP (`link0`)')
            [CompletionResult]::new('--link1', '--link1', [CompletionResultType]::ParameterName, 'Secondary corosync ring1 address/IP (`link1`)')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra cluster creation parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the cluster creation task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;join-info' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;join' {
            [CompletionResult]::new('--fingerprint', '--fingerprint', [CompletionResultType]::ParameterName, 'Expected TLS certificate SHA-256 fingerprint of the peer')
            [CompletionResult]::new('--password', '--password', [CompletionResultType]::ParameterName, 'Direct root password for peer authentication (prefer --password-env or --password-cmd)')
            [CompletionResult]::new('--password-env', '--password-env', [CompletionResultType]::ParameterName, 'Name of environment variable containing the peer password')
            [CompletionResult]::new('--password-cmd', '--password-cmd', [CompletionResultType]::ParameterName, 'Command whose first stdout line provides the peer password')
            [CompletionResult]::new('--link0', '--link0', [CompletionResultType]::ParameterName, 'Local corosync link0 address/IP (`link0`)')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra cluster join parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Force cluster join even if configuration warnings exist')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the cluster join task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;resources' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter by Proxmox resource type (`vm`, `storage`, `node`, `sdn`)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate resources across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;options' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster options across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read cluster-wide options')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update cluster-wide options')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;options;get' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;options;set' {
            [CompletionResult]::new('--keyboard', '--keyboard', [CompletionResultType]::ParameterName, 'Default VNC keyboard layout')
            [CompletionResult]::new('--language', '--language', [CompletionResultType]::ParameterName, 'Default GUI language')
            [CompletionResult]::new('--console', '--console', [CompletionResultType]::ParameterName, 'Default console viewer (`applet`, `vv`, `html5`, `xtermjs`)')
            [CompletionResult]::new('--email-from', '--email-from', [CompletionResultType]::ParameterName, 'Default sender email address')
            [CompletionResult]::new('--max-workers', '--max-workers', [CompletionResultType]::ParameterName, 'Max parallel task workers')
            [CompletionResult]::new('--migration', '--migration', [CompletionResultType]::ParameterName, 'Cluster migration settings string')
            [CompletionResult]::new('--description', '--description', [CompletionResultType]::ParameterName, 'Cluster description / notes')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated option keys to delete')
            [CompletionResult]::new('--set', '--set', [CompletionResultType]::ParameterName, 'Extra `key=value` cluster options (repeatable)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;options;help' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read cluster-wide options')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update cluster-wide options')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;options;help;get' {
            break
        }
        'pvectl;cluster;options;help;set' {
            break
        }
        'pvectl;cluster;options;help;help' {
            break
        }
        'pvectl;cluster;notifications' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate notification targets or matchers across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('targets', 'targets', [CompletionResultType]::ParameterValue, 'List configured notification targets')
            [CompletionResult]::new('matchers', 'matchers', [CompletionResultType]::ParameterValue, 'List configured notification matchers')
            [CompletionResult]::new('test', 'test', [CompletionResultType]::ParameterValue, 'Send a test notification to a target')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;notifications;targets' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;notifications;matchers' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;notifications;test' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;notifications;help' {
            [CompletionResult]::new('targets', 'targets', [CompletionResultType]::ParameterValue, 'List configured notification targets')
            [CompletionResult]::new('matchers', 'matchers', [CompletionResultType]::ParameterValue, 'List configured notification matchers')
            [CompletionResult]::new('test', 'test', [CompletionResultType]::ParameterValue, 'Send a test notification to a target')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;notifications;help;targets' {
            break
        }
        'pvectl;cluster;notifications;help;matchers' {
            break
        }
        'pvectl;cluster;notifications;help;test' {
            break
        }
        'pvectl;cluster;notifications;help;help' {
            break
        }
        'pvectl;cluster;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show cluster quorum state and member votes')
            [CompletionResult]::new('mapping', 'mapping', [CompletionResultType]::ParameterValue, 'Manage cluster PCI/USB hardware mappings')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read cluster event log')
            [CompletionResult]::new('backup-schedule', 'backup-schedule', [CompletionResultType]::ParameterValue, 'Manage cluster vzdump backup schedules')
            [CompletionResult]::new('ha', 'ha', [CompletionResultType]::ParameterValue, 'Manage cluster High Availability (HA) resources and groups')
            [CompletionResult]::new('pool', 'pool', [CompletionResultType]::ParameterValue, 'Manage cluster resource pools')
            [CompletionResult]::new('replication', 'replication', [CompletionResultType]::ParameterValue, 'Manage cluster ZFS replication jobs')
            [CompletionResult]::new('metrics', 'metrics', [CompletionResultType]::ParameterValue, 'Manage cluster external metric servers (InfluxDB / Graphite)')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a new Proxmox VE cluster (`POST /cluster/config`)')
            [CompletionResult]::new('join-info', 'join-info', [CompletionResultType]::ParameterValue, 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)')
            [CompletionResult]::new('join', 'join', [CompletionResultType]::ParameterValue, 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)')
            [CompletionResult]::new('resources', 'resources', [CompletionResultType]::ParameterValue, 'Query single-call cluster resource inventory (`GET /cluster/resources`)')
            [CompletionResult]::new('options', 'options', [CompletionResultType]::ParameterValue, 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)')
            [CompletionResult]::new('notifications', 'notifications', [CompletionResultType]::ParameterValue, 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;help;status' {
            break
        }
        'pvectl;cluster;help;mapping' {
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Manage cluster PCI resource mappings')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Manage cluster USB resource mappings')
            break
        }
        'pvectl;cluster;help;mapping;pci' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            break
        }
        'pvectl;cluster;help;mapping;pci;ls' {
            break
        }
        'pvectl;cluster;help;mapping;pci;set' {
            break
        }
        'pvectl;cluster;help;mapping;pci;rm' {
            break
        }
        'pvectl;cluster;help;mapping;usb' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            break
        }
        'pvectl;cluster;help;mapping;usb;ls' {
            break
        }
        'pvectl;cluster;help;mapping;usb;set' {
            break
        }
        'pvectl;cluster;help;mapping;usb;rm' {
            break
        }
        'pvectl;cluster;help;log' {
            break
        }
        'pvectl;cluster;help;backup-schedule' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster backup schedules')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster backup schedule')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an existing cluster backup schedule')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster backup schedule')
            break
        }
        'pvectl;cluster;help;backup-schedule;ls' {
            break
        }
        'pvectl;cluster;help;backup-schedule;create' {
            break
        }
        'pvectl;cluster;help;backup-schedule;update' {
            break
        }
        'pvectl;cluster;help;backup-schedule;rm' {
            break
        }
        'pvectl;cluster;help;ha' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA managed resources')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'List HA failover groups (defaults to listing groups)')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a guest to HA management')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA managed resource')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a resource from HA management')
            break
        }
        'pvectl;cluster;help;ha;ls' {
            break
        }
        'pvectl;cluster;help;ha;groups' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA failover groups')
            break
        }
        'pvectl;cluster;help;ha;groups;ls' {
            break
        }
        'pvectl;cluster;help;ha;rules' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA affinity rules (Proxmox VE 9+)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Create an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)')
            break
        }
        'pvectl;cluster;help;ha;rules;ls' {
            break
        }
        'pvectl;cluster;help;ha;rules;add' {
            break
        }
        'pvectl;cluster;help;ha;rules;update' {
            break
        }
        'pvectl;cluster;help;ha;rules;rm' {
            break
        }
        'pvectl;cluster;help;ha;add' {
            break
        }
        'pvectl;cluster;help;ha;update' {
            break
        }
        'pvectl;cluster;help;ha;rm' {
            break
        }
        'pvectl;cluster;help;pool' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List resource pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show details and members of a resource pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a resource pool')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a resource pool''s comment or members')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a resource pool')
            break
        }
        'pvectl;cluster;help;pool;ls' {
            break
        }
        'pvectl;cluster;help;pool;show' {
            break
        }
        'pvectl;cluster;help;pool;create' {
            break
        }
        'pvectl;cluster;help;pool;update' {
            break
        }
        'pvectl;cluster;help;pool;rm' {
            break
        }
        'pvectl;cluster;help;replication' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster replication jobs')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster replication job')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a cluster replication job')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a cluster replication job')
            break
        }
        'pvectl;cluster;help;replication;ls' {
            break
        }
        'pvectl;cluster;help;replication;create' {
            break
        }
        'pvectl;cluster;help;replication;update' {
            break
        }
        'pvectl;cluster;help;replication;rm' {
            break
        }
        'pvectl;cluster;help;metrics' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List external metric servers')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show detailed configuration of a metric server')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an external metric server')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an external metric server')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an external metric server')
            break
        }
        'pvectl;cluster;help;metrics;ls' {
            break
        }
        'pvectl;cluster;help;metrics;show' {
            break
        }
        'pvectl;cluster;help;metrics;create' {
            break
        }
        'pvectl;cluster;help;metrics;update' {
            break
        }
        'pvectl;cluster;help;metrics;rm' {
            break
        }
        'pvectl;cluster;help;create' {
            break
        }
        'pvectl;cluster;help;join-info' {
            break
        }
        'pvectl;cluster;help;join' {
            break
        }
        'pvectl;cluster;help;resources' {
            break
        }
        'pvectl;cluster;help;options' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read cluster-wide options')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update cluster-wide options')
            break
        }
        'pvectl;cluster;help;options;get' {
            break
        }
        'pvectl;cluster;help;options;set' {
            break
        }
        'pvectl;cluster;help;notifications' {
            [CompletionResult]::new('targets', 'targets', [CompletionResultType]::ParameterValue, 'List configured notification targets')
            [CompletionResult]::new('matchers', 'matchers', [CompletionResultType]::ParameterValue, 'List configured notification matchers')
            [CompletionResult]::new('test', 'test', [CompletionResultType]::ParameterValue, 'Send a test notification to a target')
            break
        }
        'pvectl;cluster;help;notifications;targets' {
            break
        }
        'pvectl;cluster;help;notifications;matchers' {
            break
        }
        'pvectl;cluster;help;notifications;test' {
            break
        }
        'pvectl;cluster;help;help' {
            break
        }
        'pvectl;ceph' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('health', 'health', [CompletionResultType]::ParameterValue, 'Show a compact, agent-friendly Ceph cluster health summary')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show detailed Ceph cluster status')
            [CompletionResult]::new('pools', 'pools', [CompletionResultType]::ParameterValue, 'List, create, or delete Ceph pools')
            [CompletionResult]::new('osds', 'osds', [CompletionResultType]::ParameterValue, 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)')
            [CompletionResult]::new('monitors', 'monitors', [CompletionResultType]::ParameterValue, 'List Ceph monitors')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ceph;health' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ceph;status' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ceph;pools' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List Ceph pools')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a Ceph pool')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a Ceph pool (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ceph;pools;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ceph;pools;create' {
            [CompletionResult]::new('--size', '--size', [CompletionResultType]::ParameterName, 'Replica count (`size`)')
            [CompletionResult]::new('--min-size', '--min-size', [CompletionResultType]::ParameterName, 'Minimum replica count (`min_size`)')
            [CompletionResult]::new('--pg-num', '--pg-num', [CompletionResultType]::ParameterName, 'Placement group count (`pg_num`)')
            [CompletionResult]::new('--crush-rule', '--crush-rule', [CompletionResultType]::ParameterName, 'CRUSH rule name')
            [CompletionResult]::new('--application', '--application', [CompletionResultType]::ParameterName, 'Ceph pool application (`rbd`, `cephfs`, `rgw`)')
            [CompletionResult]::new('--add-storages', '--add-storages', [CompletionResultType]::ParameterName, 'Automatically add Proxmox storage definitions for the pool')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Ceph pool parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the pool creation task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ceph;pools;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--remove-storages', '--remove-storages', [CompletionResultType]::ParameterName, 'Also remove associated Proxmox storage definitions')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive pool deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive pool deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive pool deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive pool deletion (required safety guard)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the pool deletion task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ceph;pools;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List Ceph pools')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a Ceph pool')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a Ceph pool (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ceph;pools;help;ls' {
            break
        }
        'pvectl;ceph;pools;help;create' {
            break
        }
        'pvectl;ceph;pools;help;rm' {
            break
        }
        'pvectl;ceph;pools;help;help' {
            break
        }
        'pvectl;ceph;osds' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ceph;monitors' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ceph;help' {
            [CompletionResult]::new('health', 'health', [CompletionResultType]::ParameterValue, 'Show a compact, agent-friendly Ceph cluster health summary')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show detailed Ceph cluster status')
            [CompletionResult]::new('pools', 'pools', [CompletionResultType]::ParameterValue, 'List, create, or delete Ceph pools')
            [CompletionResult]::new('osds', 'osds', [CompletionResultType]::ParameterValue, 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)')
            [CompletionResult]::new('monitors', 'monitors', [CompletionResultType]::ParameterValue, 'List Ceph monitors')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ceph;help;health' {
            break
        }
        'pvectl;ceph;help;status' {
            break
        }
        'pvectl;ceph;help;pools' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List Ceph pools')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a Ceph pool')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a Ceph pool (requires --force/--yes)')
            break
        }
        'pvectl;ceph;help;pools;ls' {
            break
        }
        'pvectl;ceph;help;pools;create' {
            break
        }
        'pvectl;ceph;help;pools;rm' {
            break
        }
        'pvectl;ceph;help;osds' {
            break
        }
        'pvectl;ceph;help;monitors' {
            break
        }
        'pvectl;ceph;help;help' {
            break
        }
        'pvectl;firewall' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'List, add, or delete firewall rules')
            [CompletionResult]::new('aliases', 'aliases', [CompletionResultType]::ParameterValue, 'List, create, update, or delete firewall aliases')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'Manage cluster firewall security groups and their rules')
            [CompletionResult]::new('options', 'options', [CompletionResultType]::ParameterValue, 'Read or update firewall options at cluster, node, or guest scope')
            [CompletionResult]::new('ipset', 'ipset', [CompletionResultType]::ParameterValue, 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;rules' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped rules across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall rules')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a firewall rule')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall rule by position')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;rules;ls' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;rules;add' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('--direction', '--direction', [CompletionResultType]::ParameterName, 'Rule direction/type (`in`, `out`, `forward`, or `group`)')
            [CompletionResult]::new('--action', '--action', [CompletionResultType]::ParameterName, 'Rule action (`ACCEPT`, `DROP`, `REJECT`, or security group name)')
            [CompletionResult]::new('--enable', '--enable', [CompletionResultType]::ParameterName, 'Enable (`true`) or disable (`false`) the rule')
            [CompletionResult]::new('--proto', '--proto', [CompletionResultType]::ParameterName, 'Protocol (`tcp`, `udp`, `icmp`, etc.)')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Source IP/CIDR or alias')
            [CompletionResult]::new('--dest', '--dest', [CompletionResultType]::ParameterName, 'Destination IP/CIDR or alias')
            [CompletionResult]::new('--sport', '--sport', [CompletionResultType]::ParameterName, 'Source port or range')
            [CompletionResult]::new('--dport', '--dport', [CompletionResultType]::ParameterName, 'Destination port or range')
            [CompletionResult]::new('--iface', '--iface', [CompletionResultType]::ParameterName, 'Network interface name (e.g. `net0`, `vmbr0`)')
            [CompletionResult]::new('--macro', '--macro', [CompletionResultType]::ParameterName, 'Predefined Proxmox firewall macro (e.g. `SSH`, `HTTP`)')
            [CompletionResult]::new('--log', '--log', [CompletionResultType]::ParameterName, 'Log level (`emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`, `nolog`)')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Rule comment')
            [CompletionResult]::new('--pos', '--pos', [CompletionResultType]::ParameterName, 'Insert rule at explicit position index')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox firewall rule parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;rules;rm' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive firewall rule deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive firewall rule deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive firewall rule deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive firewall rule deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;rules;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall rules')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a firewall rule')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall rule by position')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;rules;help;ls' {
            break
        }
        'pvectl;firewall;rules;help;add' {
            break
        }
        'pvectl;firewall;rules;help;rm' {
            break
        }
        'pvectl;firewall;rules;help;help' {
            break
        }
        'pvectl;firewall;aliases' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped aliases across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall aliases')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a firewall alias')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a firewall alias')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall alias')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;aliases;ls' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;aliases;create' {
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Optional alias comment')
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;aliases;update' {
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Optional alias comment')
            [CompletionResult]::new('--rename', '--rename', [CompletionResultType]::ParameterName, 'Rename the alias')
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;aliases;rm' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive firewall alias deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive firewall alias deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive firewall alias deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive firewall alias deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;aliases;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall aliases')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a firewall alias')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a firewall alias')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall alias')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;aliases;help;ls' {
            break
        }
        'pvectl;firewall;aliases;help;create' {
            break
        }
        'pvectl;firewall;aliases;help;update' {
            break
        }
        'pvectl;firewall;aliases;help;rm' {
            break
        }
        'pvectl;firewall;aliases;help;help' {
            break
        }
        'pvectl;firewall;groups' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate security groups across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster firewall security groups')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster firewall security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a cluster firewall security group')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'List, add, or delete rules inside a security group')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;groups;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;groups;create' {
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Optional comment')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;groups;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive security group deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive security group deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive security group deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive security group deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;groups;rules' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate security group rules across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List rules in the security group')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a rule to the security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a rule from the security group by position')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;groups;rules;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;groups;rules;add' {
            [CompletionResult]::new('--direction', '--direction', [CompletionResultType]::ParameterName, 'Rule direction/type (`in`, `out`, `forward`, or `group`)')
            [CompletionResult]::new('--action', '--action', [CompletionResultType]::ParameterName, 'Rule action (`ACCEPT`, `DROP`, `REJECT`, or security group name)')
            [CompletionResult]::new('--enable', '--enable', [CompletionResultType]::ParameterName, 'Enable (`true`) or disable (`false`) the rule')
            [CompletionResult]::new('--proto', '--proto', [CompletionResultType]::ParameterName, 'Protocol (`tcp`, `udp`, `icmp`, etc.)')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Source IP/CIDR or alias')
            [CompletionResult]::new('--dest', '--dest', [CompletionResultType]::ParameterName, 'Destination IP/CIDR or alias')
            [CompletionResult]::new('--sport', '--sport', [CompletionResultType]::ParameterName, 'Source port or range')
            [CompletionResult]::new('--dport', '--dport', [CompletionResultType]::ParameterName, 'Destination port or range')
            [CompletionResult]::new('--iface', '--iface', [CompletionResultType]::ParameterName, 'Network interface name (e.g. `net0`, `vmbr0`)')
            [CompletionResult]::new('--macro', '--macro', [CompletionResultType]::ParameterName, 'Predefined Proxmox firewall macro (e.g. `SSH`, `HTTP`)')
            [CompletionResult]::new('--log', '--log', [CompletionResultType]::ParameterName, 'Log level (`emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`, `nolog`)')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Rule comment')
            [CompletionResult]::new('--pos', '--pos', [CompletionResultType]::ParameterName, 'Insert rule at explicit position index')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox firewall rule parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;groups;rules;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive security group rule deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive security group rule deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive security group rule deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive security group rule deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;groups;rules;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List rules in the security group')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a rule to the security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a rule from the security group by position')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;groups;rules;help;ls' {
            break
        }
        'pvectl;firewall;groups;rules;help;add' {
            break
        }
        'pvectl;firewall;groups;rules;help;rm' {
            break
        }
        'pvectl;firewall;groups;rules;help;help' {
            break
        }
        'pvectl;firewall;groups;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster firewall security groups')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster firewall security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a cluster firewall security group')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'List, add, or delete rules inside a security group')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;groups;help;ls' {
            break
        }
        'pvectl;firewall;groups;help;create' {
            break
        }
        'pvectl;firewall;groups;help;rm' {
            break
        }
        'pvectl;firewall;groups;help;rules' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List rules in the security group')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a rule to the security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a rule from the security group by position')
            break
        }
        'pvectl;firewall;groups;help;rules;ls' {
            break
        }
        'pvectl;firewall;groups;help;rules;add' {
            break
        }
        'pvectl;firewall;groups;help;rules;rm' {
            break
        }
        'pvectl;firewall;groups;help;help' {
            break
        }
        'pvectl;firewall;options' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped firewall options across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read firewall options')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update firewall options')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;options;get' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;options;set' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('--enable', '--enable', [CompletionResultType]::ParameterName, 'Enable or disable firewall (`true`/`false`)')
            [CompletionResult]::new('--policy-in', '--policy-in', [CompletionResultType]::ParameterName, 'Default inbound policy (`ACCEPT`, `DROP`, `REJECT`)')
            [CompletionResult]::new('--policy-out', '--policy-out', [CompletionResultType]::ParameterName, 'Default outbound policy (`ACCEPT`, `DROP`, `REJECT`)')
            [CompletionResult]::new('--policy-forward', '--policy-forward', [CompletionResultType]::ParameterName, 'Default forward policy (`ACCEPT`, `DROP`, `REJECT`)')
            [CompletionResult]::new('--log-ratelimit', '--log-ratelimit', [CompletionResultType]::ParameterName, 'Log ratelimit string')
            [CompletionResult]::new('--log-level-in', '--log-level-in', [CompletionResultType]::ParameterName, 'Inbound log level (`emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`, `nolog`)')
            [CompletionResult]::new('--log-level-out', '--log-level-out', [CompletionResultType]::ParameterName, 'Outbound log level')
            [CompletionResult]::new('--dhcp', '--dhcp', [CompletionResultType]::ParameterName, 'Enable DHCP filtering (guest scope)')
            [CompletionResult]::new('--ndp', '--ndp', [CompletionResultType]::ParameterName, 'Enable Neighbor Discovery Protocol filtering (guest scope)')
            [CompletionResult]::new('--radv', '--radv', [CompletionResultType]::ParameterName, 'Allow Router Advertisement (guest scope)')
            [CompletionResult]::new('--macfilter', '--macfilter', [CompletionResultType]::ParameterName, 'Enable MAC address filtering (guest scope)')
            [CompletionResult]::new('--ipfilter', '--ipfilter', [CompletionResultType]::ParameterName, 'Enable IP filtering (guest scope)')
            [CompletionResult]::new('--ebtables', '--ebtables', [CompletionResultType]::ParameterName, 'Enable ebtables at cluster scope')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated list of option keys to delete')
            [CompletionResult]::new('--set', '--set', [CompletionResultType]::ParameterName, 'Extra `key=value` options (repeatable)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;options;help' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read firewall options')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update firewall options')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;options;help;get' {
            break
        }
        'pvectl;firewall;options;help;set' {
            break
        }
        'pvectl;firewall;options;help;help' {
            break
        }
        'pvectl;firewall;ipset' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped IP sets across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall IP sets')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a firewall IP set')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall IP set')
            [CompletionResult]::new('entries', 'entries', [CompletionResultType]::ParameterValue, 'List CIDR entries inside a firewall IP set')
            [CompletionResult]::new('add-entry', 'add-entry', [CompletionResultType]::ParameterValue, 'Add a CIDR entry to a firewall IP set')
            [CompletionResult]::new('rm-entry', 'rm-entry', [CompletionResultType]::ParameterValue, 'Remove a CIDR entry from a firewall IP set')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;ipset;ls' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;ipset;create' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Optional comment')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;ipset;rm' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive IP set deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive IP set deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive IP set deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive IP set deletion (required safety guard)')
            [CompletionResult]::new('--force-referenced', '--force-referenced', [CompletionResultType]::ParameterName, 'Pass `force=1` to Proxmox to remove the IP set even if non-empty or referenced by rules')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;ipset;entries' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate cluster-scoped IP set entries across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;ipset;add-entry' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Optional comment')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--nomatch', '--nomatch', [CompletionResultType]::ParameterName, 'Negate match (`nomatch=1`)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;ipset;rm-entry' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Firewall scope (`cluster` or `node`; `rules`/`options` default to `node` when -n/--node is set, `aliases`/`ipset` default to `cluster` and only support `cluster` or `--guest`)')
            [CompletionResult]::new('--guest', '--guest', [CompletionResultType]::ParameterName, 'Guest hostname, VMID, or alias (targets guest firewall)')
            [CompletionResult]::new('--guest-type', '--guest-type', [CompletionResultType]::ParameterName, 'Guest type hint (`lxc` or `vm`) for zero-discovery fast-path with --guest')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive IP set entry removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive IP set entry removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive IP set entry removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive IP set entry removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;ipset;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall IP sets')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a firewall IP set')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall IP set')
            [CompletionResult]::new('entries', 'entries', [CompletionResultType]::ParameterValue, 'List CIDR entries inside a firewall IP set')
            [CompletionResult]::new('add-entry', 'add-entry', [CompletionResultType]::ParameterValue, 'Add a CIDR entry to a firewall IP set')
            [CompletionResult]::new('rm-entry', 'rm-entry', [CompletionResultType]::ParameterValue, 'Remove a CIDR entry from a firewall IP set')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;ipset;help;ls' {
            break
        }
        'pvectl;firewall;ipset;help;create' {
            break
        }
        'pvectl;firewall;ipset;help;rm' {
            break
        }
        'pvectl;firewall;ipset;help;entries' {
            break
        }
        'pvectl;firewall;ipset;help;add-entry' {
            break
        }
        'pvectl;firewall;ipset;help;rm-entry' {
            break
        }
        'pvectl;firewall;ipset;help;help' {
            break
        }
        'pvectl;firewall;log' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum log entries to return')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Starting line offset for pagination')
            [CompletionResult]::new('--since', '--since', [CompletionResultType]::ParameterName, 'Start time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]')
            [CompletionResult]::new('--until', '--until', [CompletionResultType]::ParameterName, 'End time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Fan out across all configured nodes concurrently')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;firewall;help' {
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'List, add, or delete firewall rules')
            [CompletionResult]::new('aliases', 'aliases', [CompletionResultType]::ParameterValue, 'List, create, update, or delete firewall aliases')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'Manage cluster firewall security groups and their rules')
            [CompletionResult]::new('options', 'options', [CompletionResultType]::ParameterValue, 'Read or update firewall options at cluster, node, or guest scope')
            [CompletionResult]::new('ipset', 'ipset', [CompletionResultType]::ParameterValue, 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;firewall;help;rules' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall rules')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a firewall rule')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall rule by position')
            break
        }
        'pvectl;firewall;help;rules;ls' {
            break
        }
        'pvectl;firewall;help;rules;add' {
            break
        }
        'pvectl;firewall;help;rules;rm' {
            break
        }
        'pvectl;firewall;help;aliases' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall aliases')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a firewall alias')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a firewall alias')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall alias')
            break
        }
        'pvectl;firewall;help;aliases;ls' {
            break
        }
        'pvectl;firewall;help;aliases;create' {
            break
        }
        'pvectl;firewall;help;aliases;update' {
            break
        }
        'pvectl;firewall;help;aliases;rm' {
            break
        }
        'pvectl;firewall;help;groups' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster firewall security groups')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster firewall security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a cluster firewall security group')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'List, add, or delete rules inside a security group')
            break
        }
        'pvectl;firewall;help;groups;ls' {
            break
        }
        'pvectl;firewall;help;groups;create' {
            break
        }
        'pvectl;firewall;help;groups;rm' {
            break
        }
        'pvectl;firewall;help;groups;rules' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List rules in the security group')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a rule to the security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a rule from the security group by position')
            break
        }
        'pvectl;firewall;help;groups;rules;ls' {
            break
        }
        'pvectl;firewall;help;groups;rules;add' {
            break
        }
        'pvectl;firewall;help;groups;rules;rm' {
            break
        }
        'pvectl;firewall;help;options' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read firewall options')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update firewall options')
            break
        }
        'pvectl;firewall;help;options;get' {
            break
        }
        'pvectl;firewall;help;options;set' {
            break
        }
        'pvectl;firewall;help;ipset' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall IP sets')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a firewall IP set')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall IP set')
            [CompletionResult]::new('entries', 'entries', [CompletionResultType]::ParameterValue, 'List CIDR entries inside a firewall IP set')
            [CompletionResult]::new('add-entry', 'add-entry', [CompletionResultType]::ParameterValue, 'Add a CIDR entry to a firewall IP set')
            [CompletionResult]::new('rm-entry', 'rm-entry', [CompletionResultType]::ParameterValue, 'Remove a CIDR entry from a firewall IP set')
            break
        }
        'pvectl;firewall;help;ipset;ls' {
            break
        }
        'pvectl;firewall;help;ipset;create' {
            break
        }
        'pvectl;firewall;help;ipset;rm' {
            break
        }
        'pvectl;firewall;help;ipset;entries' {
            break
        }
        'pvectl;firewall;help;ipset;add-entry' {
            break
        }
        'pvectl;firewall;help;ipset;rm-entry' {
            break
        }
        'pvectl;firewall;help;log' {
            break
        }
        'pvectl;firewall;help;help' {
            break
        }
        'pvectl;sdn' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('zones', 'zones', [CompletionResultType]::ParameterValue, 'List, create, or delete SDN zones')
            [CompletionResult]::new('vnets', 'vnets', [CompletionResultType]::ParameterValue, 'List, create, or delete SDN virtual networks (vnets)')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;sdn;zones' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate SDN zones across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List SDN zones')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an SDN zone')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an SDN zone')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;sdn;zones;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;sdn;zones;create' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Zone plugin type (`simple`, `vlan`, `qinq`, `vxlan`, `evpn`)')
            [CompletionResult]::new('--bridge', '--bridge', [CompletionResultType]::ParameterName, 'Underlying bridge name (for `vlan` / `qinq` zones)')
            [CompletionResult]::new('--mtu', '--mtu', [CompletionResultType]::ParameterName, 'Zone MTU')
            [CompletionResult]::new('--nodes', '--nodes', [CompletionResultType]::ParameterName, 'Comma-separated cluster node names')
            [CompletionResult]::new('--tag', '--tag', [CompletionResultType]::ParameterName, 'Service VLAN tag')
            [CompletionResult]::new('--ipam', '--ipam', [CompletionResultType]::ParameterName, 'IPAM plugin ID')
            [CompletionResult]::new('--dns', '--dns', [CompletionResultType]::ParameterName, 'DNS plugin ID')
            [CompletionResult]::new('--dnszone', '--dnszone', [CompletionResultType]::ParameterName, 'DNS domain name')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra SDN zone parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;sdn;zones;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive SDN zone deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive SDN zone deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive SDN zone deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive SDN zone deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;sdn;zones;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List SDN zones')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an SDN zone')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an SDN zone')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;sdn;zones;help;ls' {
            break
        }
        'pvectl;sdn;zones;help;create' {
            break
        }
        'pvectl;sdn;zones;help;rm' {
            break
        }
        'pvectl;sdn;zones;help;help' {
            break
        }
        'pvectl;sdn;vnets' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate SDN vnets across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List SDN vnets')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an SDN vnet')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an SDN vnet')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;sdn;vnets;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;sdn;vnets;create' {
            [CompletionResult]::new('--zone', '--zone', [CompletionResultType]::ParameterName, 'Owning SDN zone ID')
            [CompletionResult]::new('--alias', '--alias', [CompletionResultType]::ParameterName, 'Optional vnet alias/description')
            [CompletionResult]::new('--tag', '--tag', [CompletionResultType]::ParameterName, 'VLAN/VXLAN tag')
            [CompletionResult]::new('--vlanaware', '--vlanaware', [CompletionResultType]::ParameterName, 'Enable (`true`) or disable (`false`) VLAN awareness')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra SDN vnet parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;sdn;vnets;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive SDN vnet deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive SDN vnet deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive SDN vnet deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive SDN vnet deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;sdn;vnets;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List SDN vnets')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an SDN vnet')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an SDN vnet')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;sdn;vnets;help;ls' {
            break
        }
        'pvectl;sdn;vnets;help;create' {
            break
        }
        'pvectl;sdn;vnets;help;rm' {
            break
        }
        'pvectl;sdn;vnets;help;help' {
            break
        }
        'pvectl;sdn;apply' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the SDN reload task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;sdn;help' {
            [CompletionResult]::new('zones', 'zones', [CompletionResultType]::ParameterValue, 'List, create, or delete SDN zones')
            [CompletionResult]::new('vnets', 'vnets', [CompletionResultType]::ParameterValue, 'List, create, or delete SDN virtual networks (vnets)')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;sdn;help;zones' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List SDN zones')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an SDN zone')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an SDN zone')
            break
        }
        'pvectl;sdn;help;zones;ls' {
            break
        }
        'pvectl;sdn;help;zones;create' {
            break
        }
        'pvectl;sdn;help;zones;rm' {
            break
        }
        'pvectl;sdn;help;vnets' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List SDN vnets')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an SDN vnet')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an SDN vnet')
            break
        }
        'pvectl;sdn;help;vnets;ls' {
            break
        }
        'pvectl;sdn;help;vnets;create' {
            break
        }
        'pvectl;sdn;help;vnets;rm' {
            break
        }
        'pvectl;sdn;help;apply' {
            break
        }
        'pvectl;sdn;help;help' {
            break
        }
        'pvectl;access' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('users', 'users', [CompletionResultType]::ParameterValue, 'List, create, or delete RBAC users')
            [CompletionResult]::new('roles', 'roles', [CompletionResultType]::ParameterValue, 'List, create, update, or delete RBAC roles')
            [CompletionResult]::new('acls', 'acls', [CompletionResultType]::ParameterValue, 'List or update RBAC ACLs')
            [CompletionResult]::new('token', 'token', [CompletionResultType]::ParameterValue, 'List, create, or delete user API tokens')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'List, create, update, or delete RBAC groups')
            [CompletionResult]::new('domains', 'domains', [CompletionResultType]::ParameterValue, 'List or sync authentication realms/domains')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;users' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate users across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC users')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC user')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC user')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;users;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;users;create' {
            [CompletionResult]::new('--password', '--password', [CompletionResultType]::ParameterName, 'Direct user password (prefer --password-env or --password-cmd)')
            [CompletionResult]::new('--password-env', '--password-env', [CompletionResultType]::ParameterName, 'Name of environment variable containing the user password')
            [CompletionResult]::new('--password-cmd', '--password-cmd', [CompletionResultType]::ParameterName, 'Command whose first stdout line provides the user password')
            [CompletionResult]::new('--email', '--email', [CompletionResultType]::ParameterName, 'Email address')
            [CompletionResult]::new('--firstname', '--firstname', [CompletionResultType]::ParameterName, 'First name')
            [CompletionResult]::new('--lastname', '--lastname', [CompletionResultType]::ParameterName, 'Last name')
            [CompletionResult]::new('--expire', '--expire', [CompletionResultType]::ParameterName, 'Account expiration Unix timestamp (0 for never)')
            [CompletionResult]::new('--enable', '--enable', [CompletionResultType]::ParameterName, 'Enable (`true`) or disable (`false`) the user account')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'User comment')
            [CompletionResult]::new('--groups', '--groups', [CompletionResultType]::ParameterName, 'Comma-separated group IDs')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox user parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;users;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive user deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive user deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive user deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive user deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;users;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC users')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC user')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC user')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;users;help;ls' {
            break
        }
        'pvectl;access;users;help;create' {
            break
        }
        'pvectl;access;users;help;rm' {
            break
        }
        'pvectl;access;users;help;help' {
            break
        }
        'pvectl;access;roles' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate roles across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC roles')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC role')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an RBAC role''s privileges')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC role')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;roles;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;roles;create' {
            [CompletionResult]::new('--privs', '--privs', [CompletionResultType]::ParameterName, 'Comma-separated privilege list (e.g. `VM.Audit,Datastore.Audit`)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;roles;update' {
            [CompletionResult]::new('--privs', '--privs', [CompletionResultType]::ParameterName, 'Comma-separated privilege list')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--append', '--append', [CompletionResultType]::ParameterName, 'Append privileges to existing role rather than replacing')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;roles;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive role deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive role deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive role deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive role deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;roles;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC roles')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC role')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an RBAC role''s privileges')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC role')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;roles;help;ls' {
            break
        }
        'pvectl;access;roles;help;create' {
            break
        }
        'pvectl;access;roles;help;update' {
            break
        }
        'pvectl;access;roles;help;rm' {
            break
        }
        'pvectl;access;roles;help;help' {
            break
        }
        'pvectl;access;acls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate ACL entries across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC ACL entries')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create, update, or remove an RBAC ACL entry')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;acls;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;acls;set' {
            [CompletionResult]::new('--roles', '--roles', [CompletionResultType]::ParameterName, 'Comma-separated role IDs')
            [CompletionResult]::new('--users', '--users', [CompletionResultType]::ParameterName, 'Comma-separated user IDs')
            [CompletionResult]::new('--groups', '--groups', [CompletionResultType]::ParameterName, 'Comma-separated group IDs')
            [CompletionResult]::new('--tokens', '--tokens', [CompletionResultType]::ParameterName, 'Comma-separated API token IDs')
            [CompletionResult]::new('--propagate', '--propagate', [CompletionResultType]::ParameterName, 'Propagate ACL to child objects (`true` or `false`)')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra ACL parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Remove the specified ACL entry instead of adding it')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;acls;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC ACL entries')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create, update, or remove an RBAC ACL entry')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;acls;help;ls' {
            break
        }
        'pvectl;access;acls;help;set' {
            break
        }
        'pvectl;access;acls;help;help' {
            break
        }
        'pvectl;access;token' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List API tokens for a user')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a user API token (prints secret once)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a user API token')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;token;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate tokens across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;token;create' {
            [CompletionResult]::new('--privsep', '--privsep', [CompletionResultType]::ParameterName, 'Privilege separation (`true`/`false`)')
            [CompletionResult]::new('--expire', '--expire', [CompletionResultType]::ParameterName, 'Expiration UNIX timestamp (0 = never)')
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Optional comment')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;token;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive API token deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive API token deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive API token deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive API token deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;token;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List API tokens for a user')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a user API token (prints secret once)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a user API token')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;token;help;ls' {
            break
        }
        'pvectl;access;token;help;create' {
            break
        }
        'pvectl;access;token;help;rm' {
            break
        }
        'pvectl;access;token;help;help' {
            break
        }
        'pvectl;access;groups' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate access groups across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC groups')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC group')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an RBAC group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC group')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;groups;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;groups;create' {
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Optional comment')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;groups;update' {
            [CompletionResult]::new('--comment', '--comment', [CompletionResultType]::ParameterName, 'Optional comment')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;groups;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive group deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive group deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive group deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive group deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;groups;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC groups')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC group')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an RBAC group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC group')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;groups;help;ls' {
            break
        }
        'pvectl;access;groups;help;create' {
            break
        }
        'pvectl;access;groups;help;update' {
            break
        }
        'pvectl;access;groups;help;rm' {
            break
        }
        'pvectl;access;groups;help;help' {
            break
        }
        'pvectl;access;domains' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate authentication realms/domains across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List authentication realms/domains')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Sync users and groups from an authentication realm')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;domains;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate results across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;domains;sync' {
            [CompletionResult]::new('--scope', '--scope', [CompletionResultType]::ParameterName, 'Sync scope (`users`, `groups`, or `both`)')
            [CompletionResult]::new('--enable-new', '--enable-new', [CompletionResultType]::ParameterName, 'Enable newly synced users')
            [CompletionResult]::new('--remove-vanished', '--remove-vanished', [CompletionResultType]::ParameterName, 'Vanished entries handling (e.g. `acl;entry;properties`)')
            [CompletionResult]::new('--full', '--full', [CompletionResultType]::ParameterName, 'Full sync (deprecated Proxmox parameter; prefer --remove-vanished)')
            [CompletionResult]::new('--set', '--set', [CompletionResultType]::ParameterName, 'Extra `key=value` parameters (repeatable)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Perform dry-run sync without applying changes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;access;domains;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List authentication realms/domains')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Sync users and groups from an authentication realm')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;domains;help;ls' {
            break
        }
        'pvectl;access;domains;help;sync' {
            break
        }
        'pvectl;access;domains;help;help' {
            break
        }
        'pvectl;access;help' {
            [CompletionResult]::new('users', 'users', [CompletionResultType]::ParameterValue, 'List, create, or delete RBAC users')
            [CompletionResult]::new('roles', 'roles', [CompletionResultType]::ParameterValue, 'List, create, update, or delete RBAC roles')
            [CompletionResult]::new('acls', 'acls', [CompletionResultType]::ParameterValue, 'List or update RBAC ACLs')
            [CompletionResult]::new('token', 'token', [CompletionResultType]::ParameterValue, 'List, create, or delete user API tokens')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'List, create, update, or delete RBAC groups')
            [CompletionResult]::new('domains', 'domains', [CompletionResultType]::ParameterValue, 'List or sync authentication realms/domains')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;access;help;users' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC users')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC user')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC user')
            break
        }
        'pvectl;access;help;users;ls' {
            break
        }
        'pvectl;access;help;users;create' {
            break
        }
        'pvectl;access;help;users;rm' {
            break
        }
        'pvectl;access;help;roles' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC roles')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC role')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an RBAC role''s privileges')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC role')
            break
        }
        'pvectl;access;help;roles;ls' {
            break
        }
        'pvectl;access;help;roles;create' {
            break
        }
        'pvectl;access;help;roles;update' {
            break
        }
        'pvectl;access;help;roles;rm' {
            break
        }
        'pvectl;access;help;acls' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC ACL entries')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create, update, or remove an RBAC ACL entry')
            break
        }
        'pvectl;access;help;acls;ls' {
            break
        }
        'pvectl;access;help;acls;set' {
            break
        }
        'pvectl;access;help;token' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List API tokens for a user')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a user API token (prints secret once)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a user API token')
            break
        }
        'pvectl;access;help;token;ls' {
            break
        }
        'pvectl;access;help;token;create' {
            break
        }
        'pvectl;access;help;token;rm' {
            break
        }
        'pvectl;access;help;groups' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC groups')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC group')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an RBAC group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC group')
            break
        }
        'pvectl;access;help;groups;ls' {
            break
        }
        'pvectl;access;help;groups;create' {
            break
        }
        'pvectl;access;help;groups;update' {
            break
        }
        'pvectl;access;help;groups;rm' {
            break
        }
        'pvectl;access;help;domains' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List authentication realms/domains')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Sync users and groups from an authentication realm')
            break
        }
        'pvectl;access;help;domains;ls' {
            break
        }
        'pvectl;access;help;domains;sync' {
            break
        }
        'pvectl;access;help;help' {
            break
        }
        'pvectl;snap' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List snapshots for a guest')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a snapshot')
            [CompletionResult]::new('rollback', 'rollback', [CompletionResultType]::ParameterValue, 'Rollback a guest to a snapshot (requires --force/--yes)')
            [CompletionResult]::new('del', 'del', [CompletionResultType]::ParameterValue, 'Delete a snapshot (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;snap;ls' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;snap;create' {
            [CompletionResult]::new('--description', '--description', [CompletionResultType]::ParameterName, 'Optional snapshot description')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--vmstate', '--vmstate', [CompletionResultType]::ParameterName, 'Include RAM state (QEMU VMs only)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;snap;rollback' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive snapshot rollback (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive snapshot rollback (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive snapshot rollback (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive snapshot rollback (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;snap;del' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the Proxmox task to complete (bounded by --timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive snapshot deletion (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive snapshot deletion (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive snapshot deletion (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive snapshot deletion (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;snap;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List snapshots for a guest')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a snapshot')
            [CompletionResult]::new('rollback', 'rollback', [CompletionResultType]::ParameterValue, 'Rollback a guest to a snapshot (requires --force/--yes)')
            [CompletionResult]::new('del', 'del', [CompletionResultType]::ParameterValue, 'Delete a snapshot (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;snap;help;ls' {
            break
        }
        'pvectl;snap;help;create' {
            break
        }
        'pvectl;snap;help;rollback' {
            break
        }
        'pvectl;snap;help;del' {
            break
        }
        'pvectl;snap;help;help' {
            break
        }
        'pvectl;logs' {
            [CompletionResult]::new('--level', '--level', [CompletionResultType]::ParameterName, 'Minimum severity level filter')
            [CompletionResult]::new('--service', '--service', [CompletionResultType]::ParameterName, 'Filter syslog entries by systemd service name (forwarded to Proxmox API)')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum log entries per node')
            [CompletionResult]::new('--since', '--since', [CompletionResultType]::ParameterName, 'Start time filter: ''now'', relative duration (e.g. ''0s'', ''30m'', ''1h'', ''2d''), ''YYYY-MM-DD[ HH:MM:SS]'', or ''all'' (defaults to config ''[defaults].logs_since'' or ''1h''; ''all'' scans the full Proxmox journal and may time out on large journals—prefer a bounded window or increase -t/--timeout)')
            [CompletionResult]::new('--until', '--until', [CompletionResultType]::ParameterName, 'End time filter: ''now'', relative duration (e.g. ''0s'', ''30m'', ''1h'', ''2d''), or ''YYYY-MM-DD[ HH:MM:SS]''')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;tasks' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum tasks to fetch per node')
            [CompletionResult]::new('--status', '--status', [CompletionResultType]::ParameterName, 'Filter tasks by status')
            [CompletionResult]::new('--since', '--since', [CompletionResultType]::ParameterName, 'Start time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]')
            [CompletionResult]::new('--until', '--until', [CompletionResultType]::ParameterName, 'End time as UNIX epoch seconds, ''now'', relative duration (e.g. 0s, 30m, 1h, 2d), or YYYY-MM-DD[ HH:MM:SS]')
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter tasks by Proxmox task type (e.g. ''vzstart'', ''vzdump''; forwarded as typefilter)')
            [CompletionResult]::new('--vmid', '--vmid', [CompletionResultType]::ParameterName, 'Filter tasks by guest VMID')
            [CompletionResult]::new('--user', '--user', [CompletionResultType]::ParameterName, 'Filter tasks by Proxmox user (e.g. ''root@pam''; forwarded as userfilter)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--errors', '--errors', [CompletionResultType]::ParameterName, 'Show only failed tasks (alias for --status error)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect status of a specific task UPID')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a specific task UPID to complete')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read log lines for a specific task UPID')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;tasks;status' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;tasks;wait' {
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Override timeout in seconds (defaults to global --timeout)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;tasks;log' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum log lines to fetch')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;tasks;stop' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;tasks;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect status of a specific task UPID')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a specific task UPID to complete')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read log lines for a specific task UPID')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;tasks;help;status' {
            break
        }
        'pvectl;tasks;help;wait' {
            break
        }
        'pvectl;tasks;help;log' {
            break
        }
        'pvectl;tasks;help;stop' {
            break
        }
        'pvectl;tasks;help;help' {
            break
        }
        'pvectl;storage' {
            [CompletionResult]::new('--content', '--content', [CompletionResultType]::ParameterName, 'Filter storage pools by supported content type (e.g. ''iso'', ''vztmpl'', ''images'', ''backup'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--active', '--active', [CompletionResultType]::ParameterName, 'Show only active storage pools')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('defs', 'defs', [CompletionResultType]::ParameterValue, 'List cluster-wide storage definitions (`GET /storage`)')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)')
            [CompletionResult]::new('scan', 'scan', [CompletionResultType]::ParameterValue, 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)')
            [CompletionResult]::new('prune-backups', 'prune-backups', [CompletionResultType]::ParameterValue, 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)')
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'List volumes inside a storage pool')
            [CompletionResult]::new('download', 'download', [CompletionResultType]::ParameterValue, 'Download a remote file URL directly to Proxmox storage')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a volume from Proxmox storage (requires --force/--yes)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a cluster storage definition (`POST /storage`)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a cluster storage definition (`PUT /storage/{storage}`)')
            [CompletionResult]::new('rm-def', 'rm-def', [CompletionResultType]::ParameterValue, 'Remove a cluster storage definition (`DELETE /storage/{storage}`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;storage;defs' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Aggregate storage definitions across all independent clusters and standalone nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;info' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;scan' {
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Remote server address (required for nfs, cifs, iscsi, pbs)')
            [CompletionResult]::new('--username', '--username', [CompletionResultType]::ParameterName, 'Optional authentication username (cifs, pbs)')
            [CompletionResult]::new('--password', '--password', [CompletionResultType]::ParameterName, 'Optional authentication password (cifs, pbs)')
            [CompletionResult]::new('--password-env', '--password-env', [CompletionResultType]::ParameterName, 'Name of environment variable containing scan password')
            [CompletionResult]::new('--password-cmd', '--password-cmd', [CompletionResultType]::ParameterName, 'Command whose first stdout line provides scan password')
            [CompletionResult]::new('--domain', '--domain', [CompletionResultType]::ParameterName, 'Optional SMB domain (cifs)')
            [CompletionResult]::new('--fingerprint', '--fingerprint', [CompletionResultType]::ParameterName, 'Optional PBS TLS certificate fingerprint')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Optional remote port (pbs)')
            [CompletionResult]::new('--vg', '--vg', [CompletionResultType]::ParameterName, 'Volume group name (required for lvmthin)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;upload' {
            [CompletionResult]::new('--content', '--content', [CompletionResultType]::ParameterName, 'Content type (`iso` or `vztmpl`)')
            [CompletionResult]::new('--filename', '--filename', [CompletionResultType]::ParameterName, 'Override remote filename on storage')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for upload task completion if Proxmox returns a UPID')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;prune-backups' {
            [CompletionResult]::new('--prune-backups', '--prune-backups', [CompletionResultType]::ParameterName, 'Explicit Proxmox `prune-backups` retention spec (e.g. `keep-last=3,keep-daily=7`)')
            [CompletionResult]::new('--keep-last', '--keep-last', [CompletionResultType]::ParameterName, 'Keep the last N backups')
            [CompletionResult]::new('--keep-hourly', '--keep-hourly', [CompletionResultType]::ParameterName, 'Keep hourly backups for N hours')
            [CompletionResult]::new('--keep-daily', '--keep-daily', [CompletionResultType]::ParameterName, 'Keep daily backups for N days')
            [CompletionResult]::new('--keep-weekly', '--keep-weekly', [CompletionResultType]::ParameterName, 'Keep weekly backups for N weeks')
            [CompletionResult]::new('--keep-monthly', '--keep-monthly', [CompletionResultType]::ParameterName, 'Keep monthly backups for N months')
            [CompletionResult]::new('--keep-yearly', '--keep-yearly', [CompletionResultType]::ParameterName, 'Keep yearly backups for N years')
            [CompletionResult]::new('--vmid', '--vmid', [CompletionResultType]::ParameterName, 'Restrict pruning to a specific VMID')
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Restrict pruning to guest type (`qemu` or `lxc`)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview backups to keep/prune without deleting (`GET .../prunebackups`)')
            [CompletionResult]::new('--keep-all', '--keep-all', [CompletionResultType]::ParameterName, 'Keep all backups')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the prune task to complete if Proxmox returns a UPID')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive backup pruning (required unless --dry-run is set)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive backup pruning (required unless --dry-run is set)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive backup pruning (required unless --dry-run is set)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive backup pruning (required unless --dry-run is set)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;content' {
            [CompletionResult]::new('--content', '--content', [CompletionResultType]::ParameterName, 'Filter by content type (e.g. ''iso'', ''backup'', ''vztmpl'', ''images'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;download' {
            [CompletionResult]::new('--filename', '--filename', [CompletionResultType]::ParameterName, 'Target filename on storage')
            [CompletionResult]::new('--content', '--content', [CompletionResultType]::ParameterName, 'Content type (''iso'' or ''vztmpl'')')
            [CompletionResult]::new('--checksum', '--checksum', [CompletionResultType]::ParameterName, 'Optional expected checksum digest')
            [CompletionResult]::new('--checksum-algorithm', '--checksum-algorithm', [CompletionResultType]::ParameterName, 'Checksum algorithm (e.g. ''sha256'', ''sha512'', ''md5'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the download task to complete (bounded by --timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive volume removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive volume removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive volume removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive volume removal (required safety guard)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait for the delete task to complete if Proxmox returns a UPID')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;add' {
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Storage plugin type (e.g. `dir`, `nfs`, `cifs`, `zfspool`, `lvmthin`, `pbs`)')
            [CompletionResult]::new('--content', '--content', [CompletionResultType]::ParameterName, 'Allowed content types (comma-separated, e.g. `images,rootdir,iso,vztmpl,backup`)')
            [CompletionResult]::new('--nodes', '--nodes', [CompletionResultType]::ParameterName, 'Comma-separated list of cluster nodes allowed to use this storage')
            [CompletionResult]::new('--enable', '--enable', [CompletionResultType]::ParameterName, 'Enable (`true`) or disable (`false`) the storage definition')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox storage parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;update' {
            [CompletionResult]::new('--content', '--content', [CompletionResultType]::ParameterName, 'Allowed content types (comma-separated)')
            [CompletionResult]::new('--nodes', '--nodes', [CompletionResultType]::ParameterName, 'Comma-separated list of cluster nodes')
            [CompletionResult]::new('--enable', '--enable', [CompletionResultType]::ParameterName, 'Enable (`true`) or disable (`false`) the storage definition')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Comma-separated option keys to delete')
            [CompletionResult]::new('--extra', '--extra', [CompletionResultType]::ParameterName, 'Extra Proxmox storage parameters as `key=value`')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;rm-def' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive storage definition removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive storage definition removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive storage definition removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive storage definition removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;storage;help' {
            [CompletionResult]::new('defs', 'defs', [CompletionResultType]::ParameterValue, 'List cluster-wide storage definitions (`GET /storage`)')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)')
            [CompletionResult]::new('scan', 'scan', [CompletionResultType]::ParameterValue, 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)')
            [CompletionResult]::new('prune-backups', 'prune-backups', [CompletionResultType]::ParameterValue, 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)')
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'List volumes inside a storage pool')
            [CompletionResult]::new('download', 'download', [CompletionResultType]::ParameterValue, 'Download a remote file URL directly to Proxmox storage')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a volume from Proxmox storage (requires --force/--yes)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a cluster storage definition (`POST /storage`)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a cluster storage definition (`PUT /storage/{storage}`)')
            [CompletionResult]::new('rm-def', 'rm-def', [CompletionResultType]::ParameterValue, 'Remove a cluster storage definition (`DELETE /storage/{storage}`)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;storage;help;defs' {
            break
        }
        'pvectl;storage;help;info' {
            break
        }
        'pvectl;storage;help;scan' {
            break
        }
        'pvectl;storage;help;upload' {
            break
        }
        'pvectl;storage;help;prune-backups' {
            break
        }
        'pvectl;storage;help;content' {
            break
        }
        'pvectl;storage;help;download' {
            break
        }
        'pvectl;storage;help;rm' {
            break
        }
        'pvectl;storage;help;add' {
            break
        }
        'pvectl;storage;help;update' {
            break
        }
        'pvectl;storage;help;rm-def' {
            break
        }
        'pvectl;storage;help;help' {
            break
        }
        'pvectl;wake' {
            [CompletionResult]::new('--via', '--via', [CompletionResultType]::ParameterName, 'SSH relay host to dispatch WoL packet from (overrides node.wol_relay)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--wait', '--wait', [CompletionResultType]::ParameterName, 'Wait until TCP port 22 and Proxmox API port 8006 become reachable')
            [CompletionResult]::new('--check-only', '--check-only', [CompletionResultType]::ParameterName, 'Only check whether the node is already reachable without sending WoL')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Send WoL packet even if node already appears reachable')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;templates' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Filter templates by storage name (when listing)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List available LXC OS templates across nodes and storages')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage')
            [CompletionResult]::new('prune', 'prune', [CompletionResultType]::ParameterValue, 'Prune older LXC templates while keeping the newest N per node/storage')
            [CompletionResult]::new('refresh', 'refresh', [CompletionResultType]::ParameterValue, 'Rebuild and sanitize an updated LXC OS template using a temporary builder container')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;templates;ls' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Filter templates by storage name')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;templates;upload' {
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Destination Proxmox template storage name')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Upload to all configured Proxmox nodes')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;templates;prune' {
            [CompletionResult]::new('--keep', '--keep', [CompletionResultType]::ParameterName, 'Number of newest matching templates to keep per node and storage')
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Filter templates by substring or glob pattern (e.g. ''debian-13-*'')')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Restrict pruning to a specific template storage name')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview templates that would be deleted without removing them')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive template pruning (required unless --dry-run is set)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive template pruning (required unless --dry-run is set)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive template pruning (required unless --dry-run is set)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive template pruning (required unless --dry-run is set)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;templates;refresh' {
            [CompletionResult]::new('--base', '--base', [CompletionResultType]::ParameterName, 'Base template volid or partial match (defaults to lxc_defaults.template_match)')
            [CompletionResult]::new('--dest', '--dest', [CompletionResultType]::ParameterName, 'Explicit destination template filename (auto-generated from OS metadata if omitted)')
            [CompletionResult]::new('--vmid', '--vmid', [CompletionResultType]::ParameterName, 'Explicit temporary builder VMID (auto-allocated via cluster/nextid if omitted)')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Builder container rootfs storage pool (defaults to lxc_defaults.storage)')
            [CompletionResult]::new('--template-storage', '--template-storage', [CompletionResultType]::ParameterName, 'Proxmox storage name holding templates to refresh after export')
            [CompletionResult]::new('--dumpdir', '--dumpdir', [CompletionResultType]::ParameterName, 'Target template cache directory on the Proxmox host')
            [CompletionResult]::new('--bridge', '--bridge', [CompletionResultType]::ParameterName, 'Builder container network bridge (defaults to lxc_defaults.bridge)')
            [CompletionResult]::new('--compress', '--compress', [CompletionResultType]::ParameterName, 'Compression format passed to vzdump')
            [CompletionResult]::new('--prune-keep', '--prune-keep', [CompletionResultType]::ParameterName, 'After refreshing, prune older matching templates keeping the N newest per node and storage')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Refresh templates across all configured Proxmox nodes')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Overwrite destination template if --dest already exists')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview builder/update/export plan without mutating the node')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;templates;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List available LXC OS templates across nodes and storages')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage')
            [CompletionResult]::new('prune', 'prune', [CompletionResultType]::ParameterValue, 'Prune older LXC templates while keeping the newest N per node/storage')
            [CompletionResult]::new('refresh', 'refresh', [CompletionResultType]::ParameterValue, 'Rebuild and sanitize an updated LXC OS template using a temporary builder container')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;templates;help;ls' {
            break
        }
        'pvectl;templates;help;upload' {
            break
        }
        'pvectl;templates;help;prune' {
            break
        }
        'pvectl;templates;help;refresh' {
            break
        }
        'pvectl;templates;help;help' {
            break
        }
        'pvectl;init' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Overwrite existing .pvectl.toml')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;auth' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a node API token from the OS keyring (requires --force/--yes)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show API token resolution status per configured node (env vs keyring vs missing)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;auth;set' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--stdin', '--stdin', [CompletionResultType]::ParameterName, 'Read API token from standard input instead of interactive prompt')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;auth;rm' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Confirm destructive keyring token removal (required safety guard)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Confirm destructive keyring token removal (required safety guard)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive keyring token removal (required safety guard)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive keyring token removal (required safety guard)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;auth;status' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;auth;help' {
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a node API token from the OS keyring (requires --force/--yes)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show API token resolution status per configured node (env vs keyring vs missing)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;auth;help;set' {
            break
        }
        'pvectl;auth;help;rm' {
            break
        }
        'pvectl;auth;help;status' {
            break
        }
        'pvectl;auth;help;help' {
            break
        }
        'pvectl;doctor' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;completions' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;man' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;update' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds (0 disables timeout)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List nodes, LXC containers, and QEMU VMs across configured nodes')
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute a command on a single guest or fan out in parallel')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Copy local file(s) or directories into a guest (LXC via pct push, QEMU via SSH)')
            [CompletionResult]::new('pull', 'pull', [CompletionResultType]::ParameterValue, 'Copy a file or directory from a guest to the local machine (LXC via pct pull, QEMU via SSH)')
            [CompletionResult]::new('ip', 'ip', [CompletionResultType]::ParameterValue, 'Resolve and print a guest''s primary IP address')
            [CompletionResult]::new('resolve', 'resolve', [CompletionResultType]::ParameterValue, 'Resolve a guest target (VMID or hostname) to its owning node and metadata')
            [CompletionResult]::new('ct', 'ct', [CompletionResultType]::ParameterValue, 'Create and manage LXC containers')
            [CompletionResult]::new('vm', 'vm', [CompletionResultType]::ParameterValue, 'Manage QEMU virtual machines')
            [CompletionResult]::new('node', 'node', [CompletionResultType]::ParameterValue, 'Manage and run commands on Proxmox host nodes')
            [CompletionResult]::new('cluster', 'cluster', [CompletionResultType]::ParameterValue, 'Inspect Proxmox cluster quorum, status, metrics, and day-2 operations')
            [CompletionResult]::new('ceph', 'ceph', [CompletionResultType]::ParameterValue, 'Inspect Ceph health, status, pools, OSDs, and monitors')
            [CompletionResult]::new('firewall', 'firewall', [CompletionResultType]::ParameterValue, 'Manage Proxmox cluster, node, and guest firewall rules, aliases, and security groups')
            [CompletionResult]::new('sdn', 'sdn', [CompletionResultType]::ParameterValue, 'Manage Proxmox Software-Defined Networking (SDN) zones, vnets, and apply')
            [CompletionResult]::new('access', 'access', [CompletionResultType]::ParameterValue, 'Manage Proxmox RBAC users, roles, and ACLs')
            [CompletionResult]::new('snap', 'snap', [CompletionResultType]::ParameterValue, 'Manage guest snapshots')
            [CompletionResult]::new('logs', 'logs', [CompletionResultType]::ParameterValue, 'Fetch and filter node syslog entries')
            [CompletionResult]::new('tasks', 'tasks', [CompletionResultType]::ParameterValue, 'List recent, running, or failed node tasks')
            [CompletionResult]::new('storage', 'storage', [CompletionResultType]::ParameterValue, 'Inspect node storage pools and capacity across configured nodes')
            [CompletionResult]::new('wake', 'wake', [CompletionResultType]::ParameterValue, 'Wake an offline node via Wake-on-LAN and poll readiness')
            [CompletionResult]::new('templates', 'templates', [CompletionResultType]::ParameterValue, 'List, upload, prune, or refresh LXC OS templates across nodes and storages')
            [CompletionResult]::new('init', 'init', [CompletionResultType]::ParameterValue, 'Write a starter .pvectl.toml configuration file')
            [CompletionResult]::new('auth', 'auth', [CompletionResultType]::ParameterValue, 'Manage Proxmox API tokens in the OS keyring')
            [CompletionResult]::new('doctor', 'doctor', [CompletionResultType]::ParameterValue, 'Verify Proxmox API reachability, tokens, and SSH connectivity')
            [CompletionResult]::new('completions', 'completions', [CompletionResultType]::ParameterValue, 'Generate shell autocompletions script')
            [CompletionResult]::new('man', 'man', [CompletionResultType]::ParameterValue, 'Generate UNIX roff man page')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Self-update pvectl from GitHub Releases')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;help;ls' {
            break
        }
        'pvectl;help;exec' {
            break
        }
        'pvectl;help;push' {
            break
        }
        'pvectl;help;pull' {
            break
        }
        'pvectl;help;ip' {
            break
        }
        'pvectl;help;resolve' {
            break
        }
        'pvectl;help;ct' {
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an LXC container (use --dry-run to preview commands)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart an LXC container (or multiple with --all / --match)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect LXC container status')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Inspect LXC container configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update LXC container configuration keys (key=value...)')
            [CompletionResult]::new('clone', 'clone', [CompletionResultType]::ParameterValue, 'Clone an LXC container or template')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export an existing LXC container as an OS template (with vzdump lock check)')
            [CompletionResult]::new('backup', 'backup', [CompletionResultType]::ParameterValue, 'Create a vzdump backup archive for an LXC container')
            [CompletionResult]::new('restore', 'restore', [CompletionResultType]::ParameterValue, 'Restore an LXC container from a vzdump backup archive')
            [CompletionResult]::new('convert', 'convert', [CompletionResultType]::ParameterValue, 'Convert an LXC container between privileged and unprivileged modes')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Migrate an LXC container to another cluster node')
            [CompletionResult]::new('template', 'template', [CompletionResultType]::ParameterValue, 'Convert an LXC container into a template')
            [CompletionResult]::new('resize', 'resize', [CompletionResultType]::ParameterValue, 'Resize an LXC container disk (e.g. `rootfs +10G`)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Manage semicolon-delimited tags on an LXC container')
            [CompletionResult]::new('mount', 'mount', [CompletionResultType]::ParameterValue, 'Manage LXC container mountpoints (`mp0`, volume or bind mounts)')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Manage LXC container network interfaces (`net0`, `net1`, ...)')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for an LXC container')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
            [CompletionResult]::new('console', 'console', [CompletionResultType]::ParameterValue, 'Print the Proxmox web UI console URL for an LXC container')
            [CompletionResult]::new('move-volume', 'move-volume', [CompletionResultType]::ParameterValue, 'Move an LXC container volume to another storage or container')
            [CompletionResult]::new('pending', 'pending', [CompletionResultType]::ParameterValue, 'Show pending configuration changes awaiting reboot')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Destroy (remove) an LXC container (requires --force/--yes)')
            break
        }
        'pvectl;help;ct;create' {
            break
        }
        'pvectl;help;ct;start' {
            break
        }
        'pvectl;help;ct;stop' {
            break
        }
        'pvectl;help;ct;shutdown' {
            break
        }
        'pvectl;help;ct;restart' {
            break
        }
        'pvectl;help;ct;status' {
            break
        }
        'pvectl;help;ct;config' {
            break
        }
        'pvectl;help;ct;set' {
            break
        }
        'pvectl;help;ct;clone' {
            break
        }
        'pvectl;help;ct;export' {
            break
        }
        'pvectl;help;ct;backup' {
            break
        }
        'pvectl;help;ct;restore' {
            break
        }
        'pvectl;help;ct;convert' {
            break
        }
        'pvectl;help;ct;migrate' {
            break
        }
        'pvectl;help;ct;template' {
            break
        }
        'pvectl;help;ct;resize' {
            break
        }
        'pvectl;help;ct;tag' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add one or more tags while preserving existing tags')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove one or more tags while preserving remaining tags')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Replace all tags on the guest (or clear all tags with --clear)')
            break
        }
        'pvectl;help;ct;tag;add' {
            break
        }
        'pvectl;help;ct;tag;rm' {
            break
        }
        'pvectl;help;ct;tag;set' {
            break
        }
        'pvectl;help;ct;mount' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update an LXC container mountpoint (`mp0`, volume or bind mount)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove an LXC container mountpoint (`mp0`, ...)')
            break
        }
        'pvectl;help;ct;mount;add' {
            break
        }
        'pvectl;help;ct;mount;rm' {
            break
        }
        'pvectl;help;ct;net' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a guest network interface (`net0`, `net1`, ...)')
            break
        }
        'pvectl;help;ct;net;add' {
            break
        }
        'pvectl;help;ct;net;rm' {
            break
        }
        'pvectl;help;ct;stats' {
            break
        }
        'pvectl;help;ct;wait' {
            break
        }
        'pvectl;help;ct;console' {
            break
        }
        'pvectl;help;ct;move-volume' {
            break
        }
        'pvectl;help;ct;pending' {
            break
        }
        'pvectl;help;ct;rm' {
            break
        }
        'pvectl;help;vm' {
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a QEMU VM via the Proxmox API (use --dry-run to preview payload)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Force-stop a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down a QEMU VM (ACPI / guest agent; or multiple with --all / --match)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Reboot a QEMU VM (or multiple with --all / --match)')
            [CompletionResult]::new('suspend', 'suspend', [CompletionResultType]::ParameterValue, 'Suspend a running QEMU VM')
            [CompletionResult]::new('resume', 'resume', [CompletionResultType]::ParameterValue, 'Resume a suspended QEMU VM')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Hard-reset a running QEMU VM (requires --force/--yes)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM status')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update QEMU VM configuration keys (key=value...)')
            [CompletionResult]::new('clone', 'clone', [CompletionResultType]::ParameterValue, 'Clone a QEMU VM or template')
            [CompletionResult]::new('backup', 'backup', [CompletionResultType]::ParameterValue, 'Create a vzdump backup archive for a QEMU VM')
            [CompletionResult]::new('restore', 'restore', [CompletionResultType]::ParameterValue, 'Restore a QEMU VM from a vzdump backup archive')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Migrate a QEMU VM to another cluster node')
            [CompletionResult]::new('template', 'template', [CompletionResultType]::ParameterValue, 'Convert a QEMU VM into a template')
            [CompletionResult]::new('resize', 'resize', [CompletionResultType]::ParameterValue, 'Resize a QEMU VM disk (e.g. `scsi0 +10G`)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Manage semicolon-delimited tags on a QEMU VM')
            [CompletionResult]::new('disk', 'disk', [CompletionResultType]::ParameterValue, 'Manage QEMU VM virtual disks (`scsi0`, `virtio0`, ...)')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Manage QEMU VM network interfaces (`net0`, `net1`, ...)')
            [CompletionResult]::new('cloudinit', 'cloudinit', [CompletionResultType]::ParameterValue, 'Configure QEMU VM Cloud-Init settings')
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Manage QEMU VM PCI passthrough devices (`hostpci0`, ...)')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Manage QEMU VM USB passthrough devices (`usb0`, ...)')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for a QEMU VM')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
            [CompletionResult]::new('console', 'console', [CompletionResultType]::ParameterValue, 'Print the Proxmox web UI console URL for a QEMU VM')
            [CompletionResult]::new('move-disk', 'move-disk', [CompletionResultType]::ParameterValue, 'Move a QEMU VM disk to another storage or VM')
            [CompletionResult]::new('pending', 'pending', [CompletionResultType]::ParameterValue, 'Show pending configuration changes awaiting reboot')
            [CompletionResult]::new('agent', 'agent', [CompletionResultType]::ParameterValue, 'Query or control the QEMU guest agent')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Destroy (remove) a QEMU VM (requires --force/--yes)')
            break
        }
        'pvectl;help;vm;create' {
            break
        }
        'pvectl;help;vm;start' {
            break
        }
        'pvectl;help;vm;stop' {
            break
        }
        'pvectl;help;vm;shutdown' {
            break
        }
        'pvectl;help;vm;restart' {
            break
        }
        'pvectl;help;vm;suspend' {
            break
        }
        'pvectl;help;vm;resume' {
            break
        }
        'pvectl;help;vm;reset' {
            break
        }
        'pvectl;help;vm;status' {
            break
        }
        'pvectl;help;vm;config' {
            break
        }
        'pvectl;help;vm;set' {
            break
        }
        'pvectl;help;vm;clone' {
            break
        }
        'pvectl;help;vm;backup' {
            break
        }
        'pvectl;help;vm;restore' {
            break
        }
        'pvectl;help;vm;migrate' {
            break
        }
        'pvectl;help;vm;template' {
            break
        }
        'pvectl;help;vm;resize' {
            break
        }
        'pvectl;help;vm;tag' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add one or more tags while preserving existing tags')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove one or more tags while preserving remaining tags')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Replace all tags on the guest (or clear all tags with --clear)')
            break
        }
        'pvectl;help;vm;tag;add' {
            break
        }
        'pvectl;help;vm;tag;rm' {
            break
        }
        'pvectl;help;vm;tag;set' {
            break
        }
        'pvectl;help;vm;disk' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a virtual disk to a QEMU VM (`scsi1`, `virtio0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove (detach) a virtual disk from a QEMU VM')
            break
        }
        'pvectl;help;vm;disk;add' {
            break
        }
        'pvectl;help;vm;disk;rm' {
            break
        }
        'pvectl;help;vm;net' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add or update a guest network interface (`net0`, `net1`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a guest network interface (`net0`, `net1`, ...)')
            break
        }
        'pvectl;help;vm;net;add' {
            break
        }
        'pvectl;help;vm;net;rm' {
            break
        }
        'pvectl;help;vm;cloudinit' {
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Configure Cloud-Init parameters on a QEMU VM')
            [CompletionResult]::new('dump', 'dump', [CompletionResultType]::ParameterValue, 'Dump generated Cloud-Init user/network/meta data (`GET .../cloudinit/dump`)')
            [CompletionResult]::new('regenerate', 'regenerate', [CompletionResultType]::ParameterValue, 'Regenerate the Cloud-Init ISO image (`PUT .../cloudinit`)')
            break
        }
        'pvectl;help;vm;cloudinit;set' {
            break
        }
        'pvectl;help;vm;cloudinit;dump' {
            break
        }
        'pvectl;help;vm;cloudinit;regenerate' {
            break
        }
        'pvectl;help;vm;pci' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Attach a PCI passthrough device (`hostpci0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a PCI passthrough device (`hostpci0`, ...)')
            break
        }
        'pvectl;help;vm;pci;add' {
            break
        }
        'pvectl;help;vm;pci;rm' {
            break
        }
        'pvectl;help;vm;usb' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Attach a USB passthrough device (`usb0`, ...)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a USB passthrough device (`usb0`, ...)')
            break
        }
        'pvectl;help;vm;usb;add' {
            break
        }
        'pvectl;help;vm;usb;rm' {
            break
        }
        'pvectl;help;vm;stats' {
            break
        }
        'pvectl;help;vm;wait' {
            break
        }
        'pvectl;help;vm;console' {
            break
        }
        'pvectl;help;vm;move-disk' {
            break
        }
        'pvectl;help;vm;pending' {
            break
        }
        'pvectl;help;vm;agent' {
            [CompletionResult]::new('ping', 'ping', [CompletionResultType]::ParameterValue, 'Ping the QEMU guest agent')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Query supported QEMU guest agent commands and version')
            [CompletionResult]::new('osinfo', 'osinfo', [CompletionResultType]::ParameterValue, 'Query guest OS info via QEMU guest agent')
            [CompletionResult]::new('fsinfo', 'fsinfo', [CompletionResultType]::ParameterValue, 'Query guest filesystem mounts via QEMU guest agent')
            [CompletionResult]::new('network', 'network', [CompletionResultType]::ParameterValue, 'Query guest network interfaces via QEMU guest agent')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Trigger graceful guest shutdown via QEMU guest agent')
            [CompletionResult]::new('set-password', 'set-password', [CompletionResultType]::ParameterValue, 'Set a guest user''s password via QEMU guest agent')
            break
        }
        'pvectl;help;vm;agent;ping' {
            break
        }
        'pvectl;help;vm;agent;info' {
            break
        }
        'pvectl;help;vm;agent;osinfo' {
            break
        }
        'pvectl;help;vm;agent;fsinfo' {
            break
        }
        'pvectl;help;vm;agent;network' {
            break
        }
        'pvectl;help;vm;agent;shutdown' {
            break
        }
        'pvectl;help;vm;agent;set-password' {
            break
        }
        'pvectl;help;vm;rm' {
            break
        }
        'pvectl;help;node' {
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute a command directly on one or all Proxmox host nodes over SSH')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Copy local file(s) or directories to Proxmox host node(s) over SSH')
            [CompletionResult]::new('pull', 'pull', [CompletionResultType]::ParameterValue, 'Copy a file or directory from a Proxmox host node over SSH')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Inspect host USB devices via the Proxmox VE API (no SSH required)')
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Inspect host PCI devices via the Proxmox VE API (no SSH required)')
            [CompletionResult]::new('services', 'services', [CompletionResultType]::ParameterValue, 'Inspect and control host systemd services via the Proxmox VE API')
            [CompletionResult]::new('apt', 'apt', [CompletionResultType]::ParameterValue, 'Inspect and refresh host APT package updates and versions via the Proxmox VE API')
            [CompletionResult]::new('repo', 'repo', [CompletionResultType]::ParameterValue, 'Inspect and configure host APT repositories via the Proxmox VE API')
            [CompletionResult]::new('cert', 'cert', [CompletionResultType]::ParameterValue, 'Inspect, renew (ACME), or upload host TLS certificates via the Proxmox VE API')
            [CompletionResult]::new('subscription', 'subscription', [CompletionResultType]::ParameterValue, 'Inspect or set host Proxmox subscription status via the Proxmox VE API')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Inspect and manage host network interfaces via the Proxmox VE API')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for Proxmox host node(s)')
            [CompletionResult]::new('disks', 'disks', [CompletionResultType]::ParameterValue, 'Inspect physical disks, SMART health, ZFS, LVM, and directory storage via the Proxmox VE API')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show node CPU, memory, kernel, and uptime status via the Proxmox VE API')
            [CompletionResult]::new('power', 'power', [CompletionResultType]::ParameterValue, 'Reboot or shut down a Proxmox node via the Proxmox VE API (requires --yes/--force)')
            [CompletionResult]::new('dns', 'dns', [CompletionResultType]::ParameterValue, 'Inspect or update node DNS settings via the Proxmox VE API')
            [CompletionResult]::new('hosts', 'hosts', [CompletionResultType]::ParameterValue, 'Inspect or update node `/etc/hosts` via the Proxmox VE API')
            [CompletionResult]::new('time', 'time', [CompletionResultType]::ParameterValue, 'Inspect or update node timezone via the Proxmox VE API')
            [CompletionResult]::new('journal', 'journal', [CompletionResultType]::ParameterValue, 'Read structured systemd journal lines from a Proxmox node via the Proxmox VE API')
            break
        }
        'pvectl;help;node;exec' {
            break
        }
        'pvectl;help;node;push' {
            break
        }
        'pvectl;help;node;pull' {
            break
        }
        'pvectl;help;node;usb' {
            break
        }
        'pvectl;help;node;pci' {
            break
        }
        'pvectl;help;node;services' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List systemd services on Proxmox node(s)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a service on a Proxmox node')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop a service on a Proxmox node')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart a service on a Proxmox node')
            [CompletionResult]::new('reload', 'reload', [CompletionResultType]::ParameterValue, 'Reload a service on a Proxmox node')
            break
        }
        'pvectl;help;node;services;ls' {
            break
        }
        'pvectl;help;node;services;start' {
            break
        }
        'pvectl;help;node;services;stop' {
            break
        }
        'pvectl;help;node;services;restart' {
            break
        }
        'pvectl;help;node;services;reload' {
            break
        }
        'pvectl;help;node;apt' {
            [CompletionResult]::new('updates', 'updates', [CompletionResultType]::ParameterValue, 'List pending APT package updates')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Refresh APT package index (`apt update`)')
            [CompletionResult]::new('versions', 'versions', [CompletionResultType]::ParameterValue, 'List installed Proxmox package versions')
            break
        }
        'pvectl;help;node;apt;updates' {
            break
        }
        'pvectl;help;node;apt;update' {
            break
        }
        'pvectl;help;node;apt;versions' {
            break
        }
        'pvectl;help;node;repo' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List configured APT repositories and standard handles')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a standard APT repository handle (e.g. ''no-subscription'')')
            [CompletionResult]::new('enable', 'enable', [CompletionResultType]::ParameterValue, 'Enable an APT repository entry by file path and 0-based index')
            [CompletionResult]::new('disable', 'disable', [CompletionResultType]::ParameterValue, 'Disable an APT repository entry by file path and 0-based index')
            break
        }
        'pvectl;help;node;repo;ls' {
            break
        }
        'pvectl;help;node;repo;add' {
            break
        }
        'pvectl;help;node;repo;enable' {
            break
        }
        'pvectl;help;node;repo;disable' {
            break
        }
        'pvectl;help;node;cert' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List node TLS certificates')
            [CompletionResult]::new('renew', 'renew', [CompletionResultType]::ParameterValue, 'Renew (or order) an ACME certificate on a node')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a custom PEM certificate chain and private key')
            break
        }
        'pvectl;help;node;cert;ls' {
            break
        }
        'pvectl;help;node;cert;renew' {
            break
        }
        'pvectl;help;node;cert;upload' {
            break
        }
        'pvectl;help;node;subscription' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Inspect node subscription status')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set node subscription key')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Refresh node subscription status (`POST /nodes/{node}/subscription`)')
            break
        }
        'pvectl;help;node;subscription;get' {
            break
        }
        'pvectl;help;node;subscription;set' {
            break
        }
        'pvectl;help;node;subscription;update' {
            break
        }
        'pvectl;help;node;net' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List network interfaces on Proxmox node(s)')
            [CompletionResult]::new('bridge', 'bridge', [CompletionResultType]::ParameterValue, 'Create a Linux bridge interface (`POST /nodes/{node}/network`)')
            [CompletionResult]::new('bond', 'bond', [CompletionResultType]::ParameterValue, 'Create a Linux bond interface (`POST /nodes/{node}/network`)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an existing network interface (`PUT /nodes/{node}/network/{iface}`)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a network interface (`DELETE /nodes/{node}/network/{iface}`)')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply pending network configuration changes (`PUT /nodes/{node}/network`)')
            [CompletionResult]::new('revert', 'revert', [CompletionResultType]::ParameterValue, 'Revert pending network configuration changes (`DELETE /nodes/{node}/network`, requires --force/--yes)')
            break
        }
        'pvectl;help;node;net;ls' {
            break
        }
        'pvectl;help;node;net;bridge' {
            break
        }
        'pvectl;help;node;net;bond' {
            break
        }
        'pvectl;help;node;net;update' {
            break
        }
        'pvectl;help;node;net;rm' {
            break
        }
        'pvectl;help;node;net;apply' {
            break
        }
        'pvectl;help;node;net;revert' {
            break
        }
        'pvectl;help;node;stats' {
            break
        }
        'pvectl;help;node;disks' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List physical disks on Proxmox node(s)')
            [CompletionResult]::new('smart', 'smart', [CompletionResultType]::ParameterValue, 'Inspect SMART health and attributes for a physical disk')
            [CompletionResult]::new('zfs', 'zfs', [CompletionResultType]::ParameterValue, 'List, inspect, or create ZFS pools')
            [CompletionResult]::new('lvm', 'lvm', [CompletionResultType]::ParameterValue, 'List LVM volume groups')
            [CompletionResult]::new('lvmthin', 'lvmthin', [CompletionResultType]::ParameterValue, 'List LVM-thin pools')
            [CompletionResult]::new('dir', 'dir', [CompletionResultType]::ParameterValue, 'List directory storage mounts')
            [CompletionResult]::new('wipe', 'wipe', [CompletionResultType]::ParameterValue, 'Wipe a disk partition table/data (`PUT .../disks/wipedisk`, requires --yes/--force)')
            break
        }
        'pvectl;help;node;disks;ls' {
            break
        }
        'pvectl;help;node;disks;smart' {
            break
        }
        'pvectl;help;node;disks;zfs' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List ZFS pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Inspect details of a single ZFS pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a new ZFS pool (`POST /nodes/{node}/disks/zfs`)')
            break
        }
        'pvectl;help;node;disks;zfs;ls' {
            break
        }
        'pvectl;help;node;disks;zfs;show' {
            break
        }
        'pvectl;help;node;disks;zfs;create' {
            break
        }
        'pvectl;help;node;disks;lvm' {
            break
        }
        'pvectl;help;node;disks;lvmthin' {
            break
        }
        'pvectl;help;node;disks;dir' {
            break
        }
        'pvectl;help;node;disks;wipe' {
            break
        }
        'pvectl;help;node;status' {
            break
        }
        'pvectl;help;node;power' {
            [CompletionResult]::new('reboot', 'reboot', [CompletionResultType]::ParameterValue, 'Reboot a Proxmox node (`POST /nodes/{node}/status` with `command=reboot`)')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Shut down a Proxmox node (`POST /nodes/{node}/status` with `command=shutdown`)')
            break
        }
        'pvectl;help;node;power;reboot' {
            break
        }
        'pvectl;help;node;power;shutdown' {
            break
        }
        'pvectl;help;node;dns' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Inspect node DNS configuration')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update node DNS configuration')
            break
        }
        'pvectl;help;node;dns;get' {
            break
        }
        'pvectl;help;node;dns;set' {
            break
        }
        'pvectl;help;node;hosts' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read node `/etc/hosts`')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Write node `/etc/hosts`')
            break
        }
        'pvectl;help;node;hosts;get' {
            break
        }
        'pvectl;help;node;hosts;set' {
            break
        }
        'pvectl;help;node;time' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read node timezone and system time')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set node timezone')
            break
        }
        'pvectl;help;node;time;get' {
            break
        }
        'pvectl;help;node;time;set' {
            break
        }
        'pvectl;help;node;journal' {
            break
        }
        'pvectl;help;cluster' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show cluster quorum state and member votes')
            [CompletionResult]::new('mapping', 'mapping', [CompletionResultType]::ParameterValue, 'Manage cluster PCI/USB hardware mappings')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read cluster event log')
            [CompletionResult]::new('backup-schedule', 'backup-schedule', [CompletionResultType]::ParameterValue, 'Manage cluster vzdump backup schedules')
            [CompletionResult]::new('ha', 'ha', [CompletionResultType]::ParameterValue, 'Manage cluster High Availability (HA) resources and groups')
            [CompletionResult]::new('pool', 'pool', [CompletionResultType]::ParameterValue, 'Manage cluster resource pools')
            [CompletionResult]::new('replication', 'replication', [CompletionResultType]::ParameterValue, 'Manage cluster ZFS replication jobs')
            [CompletionResult]::new('metrics', 'metrics', [CompletionResultType]::ParameterValue, 'Manage cluster external metric servers (InfluxDB / Graphite)')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a new Proxmox VE cluster (`POST /cluster/config`)')
            [CompletionResult]::new('join-info', 'join-info', [CompletionResultType]::ParameterValue, 'Fetch cluster join information and fingerprint (`GET /cluster/config/join`)')
            [CompletionResult]::new('join', 'join', [CompletionResultType]::ParameterValue, 'Join an existing Proxmox VE cluster (`POST /cluster/config/join`)')
            [CompletionResult]::new('resources', 'resources', [CompletionResultType]::ParameterValue, 'Query single-call cluster resource inventory (`GET /cluster/resources`)')
            [CompletionResult]::new('options', 'options', [CompletionResultType]::ParameterValue, 'Read or update cluster-wide options (`GET`/`PUT /cluster/options`)')
            [CompletionResult]::new('notifications', 'notifications', [CompletionResultType]::ParameterValue, 'Inspect and test cluster notification targets and matchers (`/cluster/notifications/...`)')
            break
        }
        'pvectl;help;cluster;status' {
            break
        }
        'pvectl;help;cluster;mapping' {
            [CompletionResult]::new('pci', 'pci', [CompletionResultType]::ParameterValue, 'Manage cluster PCI resource mappings')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Manage cluster USB resource mappings')
            break
        }
        'pvectl;help;cluster;mapping;pci' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            break
        }
        'pvectl;help;cluster;mapping;pci;ls' {
            break
        }
        'pvectl;help;cluster;mapping;pci;set' {
            break
        }
        'pvectl;help;cluster;mapping;pci;rm' {
            break
        }
        'pvectl;help;cluster;mapping;usb' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster hardware mappings')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create or update a cluster hardware mapping')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster hardware mapping')
            break
        }
        'pvectl;help;cluster;mapping;usb;ls' {
            break
        }
        'pvectl;help;cluster;mapping;usb;set' {
            break
        }
        'pvectl;help;cluster;mapping;usb;rm' {
            break
        }
        'pvectl;help;cluster;log' {
            break
        }
        'pvectl;help;cluster;backup-schedule' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster backup schedules')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster backup schedule')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an existing cluster backup schedule')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a cluster backup schedule')
            break
        }
        'pvectl;help;cluster;backup-schedule;ls' {
            break
        }
        'pvectl;help;cluster;backup-schedule;create' {
            break
        }
        'pvectl;help;cluster;backup-schedule;update' {
            break
        }
        'pvectl;help;cluster;backup-schedule;rm' {
            break
        }
        'pvectl;help;cluster;ha' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA managed resources')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'List HA failover groups (defaults to listing groups)')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'Manage HA affinity rules (Proxmox VE 9+; defaults to listing rules)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a guest to HA management')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA managed resource')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a resource from HA management')
            break
        }
        'pvectl;help;cluster;ha;ls' {
            break
        }
        'pvectl;help;cluster;ha;groups' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA failover groups')
            break
        }
        'pvectl;help;cluster;ha;groups;ls' {
            break
        }
        'pvectl;help;cluster;ha;rules' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List HA affinity rules (Proxmox VE 9+)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Create an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an HA affinity rule (Proxmox VE 9+)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an HA affinity rule (Proxmox VE 9+; requires --force/--yes)')
            break
        }
        'pvectl;help;cluster;ha;rules;ls' {
            break
        }
        'pvectl;help;cluster;ha;rules;add' {
            break
        }
        'pvectl;help;cluster;ha;rules;update' {
            break
        }
        'pvectl;help;cluster;ha;rules;rm' {
            break
        }
        'pvectl;help;cluster;ha;add' {
            break
        }
        'pvectl;help;cluster;ha;update' {
            break
        }
        'pvectl;help;cluster;ha;rm' {
            break
        }
        'pvectl;help;cluster;pool' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List resource pools')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show details and members of a resource pool')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a resource pool')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a resource pool''s comment or members')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a resource pool')
            break
        }
        'pvectl;help;cluster;pool;ls' {
            break
        }
        'pvectl;help;cluster;pool;show' {
            break
        }
        'pvectl;help;cluster;pool;create' {
            break
        }
        'pvectl;help;cluster;pool;update' {
            break
        }
        'pvectl;help;cluster;pool;rm' {
            break
        }
        'pvectl;help;cluster;replication' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster replication jobs')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster replication job')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a cluster replication job')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a cluster replication job')
            break
        }
        'pvectl;help;cluster;replication;ls' {
            break
        }
        'pvectl;help;cluster;replication;create' {
            break
        }
        'pvectl;help;cluster;replication;update' {
            break
        }
        'pvectl;help;cluster;replication;rm' {
            break
        }
        'pvectl;help;cluster;metrics' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List external metric servers')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show detailed configuration of a metric server')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an external metric server')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an external metric server')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an external metric server')
            break
        }
        'pvectl;help;cluster;metrics;ls' {
            break
        }
        'pvectl;help;cluster;metrics;show' {
            break
        }
        'pvectl;help;cluster;metrics;create' {
            break
        }
        'pvectl;help;cluster;metrics;update' {
            break
        }
        'pvectl;help;cluster;metrics;rm' {
            break
        }
        'pvectl;help;cluster;create' {
            break
        }
        'pvectl;help;cluster;join-info' {
            break
        }
        'pvectl;help;cluster;join' {
            break
        }
        'pvectl;help;cluster;resources' {
            break
        }
        'pvectl;help;cluster;options' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read cluster-wide options')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update cluster-wide options')
            break
        }
        'pvectl;help;cluster;options;get' {
            break
        }
        'pvectl;help;cluster;options;set' {
            break
        }
        'pvectl;help;cluster;notifications' {
            [CompletionResult]::new('targets', 'targets', [CompletionResultType]::ParameterValue, 'List configured notification targets')
            [CompletionResult]::new('matchers', 'matchers', [CompletionResultType]::ParameterValue, 'List configured notification matchers')
            [CompletionResult]::new('test', 'test', [CompletionResultType]::ParameterValue, 'Send a test notification to a target')
            break
        }
        'pvectl;help;cluster;notifications;targets' {
            break
        }
        'pvectl;help;cluster;notifications;matchers' {
            break
        }
        'pvectl;help;cluster;notifications;test' {
            break
        }
        'pvectl;help;ceph' {
            [CompletionResult]::new('health', 'health', [CompletionResultType]::ParameterValue, 'Show a compact, agent-friendly Ceph cluster health summary')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show detailed Ceph cluster status')
            [CompletionResult]::new('pools', 'pools', [CompletionResultType]::ParameterValue, 'List, create, or delete Ceph pools')
            [CompletionResult]::new('osds', 'osds', [CompletionResultType]::ParameterValue, 'List Ceph OSDs (flattens Proxmox 9 CRUSH tree and legacy arrays)')
            [CompletionResult]::new('monitors', 'monitors', [CompletionResultType]::ParameterValue, 'List Ceph monitors')
            break
        }
        'pvectl;help;ceph;health' {
            break
        }
        'pvectl;help;ceph;status' {
            break
        }
        'pvectl;help;ceph;pools' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List Ceph pools')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a Ceph pool')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a Ceph pool (requires --force/--yes)')
            break
        }
        'pvectl;help;ceph;pools;ls' {
            break
        }
        'pvectl;help;ceph;pools;create' {
            break
        }
        'pvectl;help;ceph;pools;rm' {
            break
        }
        'pvectl;help;ceph;osds' {
            break
        }
        'pvectl;help;ceph;monitors' {
            break
        }
        'pvectl;help;firewall' {
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'List, add, or delete firewall rules')
            [CompletionResult]::new('aliases', 'aliases', [CompletionResultType]::ParameterValue, 'List, create, update, or delete firewall aliases')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'Manage cluster firewall security groups and their rules')
            [CompletionResult]::new('options', 'options', [CompletionResultType]::ParameterValue, 'Read or update firewall options at cluster, node, or guest scope')
            [CompletionResult]::new('ipset', 'ipset', [CompletionResultType]::ParameterValue, 'Manage firewall IP sets and CIDR entries across cluster, node, or guest scope')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read node firewall log entries (`GET /nodes/{node}/firewall/log`)')
            break
        }
        'pvectl;help;firewall;rules' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall rules')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a firewall rule')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall rule by position')
            break
        }
        'pvectl;help;firewall;rules;ls' {
            break
        }
        'pvectl;help;firewall;rules;add' {
            break
        }
        'pvectl;help;firewall;rules;rm' {
            break
        }
        'pvectl;help;firewall;aliases' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall aliases')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a firewall alias')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a firewall alias')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall alias')
            break
        }
        'pvectl;help;firewall;aliases;ls' {
            break
        }
        'pvectl;help;firewall;aliases;create' {
            break
        }
        'pvectl;help;firewall;aliases;update' {
            break
        }
        'pvectl;help;firewall;aliases;rm' {
            break
        }
        'pvectl;help;firewall;groups' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List cluster firewall security groups')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a cluster firewall security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a cluster firewall security group')
            [CompletionResult]::new('rules', 'rules', [CompletionResultType]::ParameterValue, 'List, add, or delete rules inside a security group')
            break
        }
        'pvectl;help;firewall;groups;ls' {
            break
        }
        'pvectl;help;firewall;groups;create' {
            break
        }
        'pvectl;help;firewall;groups;rm' {
            break
        }
        'pvectl;help;firewall;groups;rules' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List rules in the security group')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a rule to the security group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a rule from the security group by position')
            break
        }
        'pvectl;help;firewall;groups;rules;ls' {
            break
        }
        'pvectl;help;firewall;groups;rules;add' {
            break
        }
        'pvectl;help;firewall;groups;rules;rm' {
            break
        }
        'pvectl;help;firewall;options' {
            [CompletionResult]::new('get', 'get', [CompletionResultType]::ParameterValue, 'Read firewall options')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update firewall options')
            break
        }
        'pvectl;help;firewall;options;get' {
            break
        }
        'pvectl;help;firewall;options;set' {
            break
        }
        'pvectl;help;firewall;ipset' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List firewall IP sets')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a firewall IP set')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a firewall IP set')
            [CompletionResult]::new('entries', 'entries', [CompletionResultType]::ParameterValue, 'List CIDR entries inside a firewall IP set')
            [CompletionResult]::new('add-entry', 'add-entry', [CompletionResultType]::ParameterValue, 'Add a CIDR entry to a firewall IP set')
            [CompletionResult]::new('rm-entry', 'rm-entry', [CompletionResultType]::ParameterValue, 'Remove a CIDR entry from a firewall IP set')
            break
        }
        'pvectl;help;firewall;ipset;ls' {
            break
        }
        'pvectl;help;firewall;ipset;create' {
            break
        }
        'pvectl;help;firewall;ipset;rm' {
            break
        }
        'pvectl;help;firewall;ipset;entries' {
            break
        }
        'pvectl;help;firewall;ipset;add-entry' {
            break
        }
        'pvectl;help;firewall;ipset;rm-entry' {
            break
        }
        'pvectl;help;firewall;log' {
            break
        }
        'pvectl;help;sdn' {
            [CompletionResult]::new('zones', 'zones', [CompletionResultType]::ParameterValue, 'List, create, or delete SDN zones')
            [CompletionResult]::new('vnets', 'vnets', [CompletionResultType]::ParameterValue, 'List, create, or delete SDN virtual networks (vnets)')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply pending SDN configuration across the cluster (`PUT /cluster/sdn`)')
            break
        }
        'pvectl;help;sdn;zones' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List SDN zones')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an SDN zone')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an SDN zone')
            break
        }
        'pvectl;help;sdn;zones;ls' {
            break
        }
        'pvectl;help;sdn;zones;create' {
            break
        }
        'pvectl;help;sdn;zones;rm' {
            break
        }
        'pvectl;help;sdn;vnets' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List SDN vnets')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an SDN vnet')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an SDN vnet')
            break
        }
        'pvectl;help;sdn;vnets;ls' {
            break
        }
        'pvectl;help;sdn;vnets;create' {
            break
        }
        'pvectl;help;sdn;vnets;rm' {
            break
        }
        'pvectl;help;sdn;apply' {
            break
        }
        'pvectl;help;access' {
            [CompletionResult]::new('users', 'users', [CompletionResultType]::ParameterValue, 'List, create, or delete RBAC users')
            [CompletionResult]::new('roles', 'roles', [CompletionResultType]::ParameterValue, 'List, create, update, or delete RBAC roles')
            [CompletionResult]::new('acls', 'acls', [CompletionResultType]::ParameterValue, 'List or update RBAC ACLs')
            [CompletionResult]::new('token', 'token', [CompletionResultType]::ParameterValue, 'List, create, or delete user API tokens')
            [CompletionResult]::new('groups', 'groups', [CompletionResultType]::ParameterValue, 'List, create, update, or delete RBAC groups')
            [CompletionResult]::new('domains', 'domains', [CompletionResultType]::ParameterValue, 'List or sync authentication realms/domains')
            break
        }
        'pvectl;help;access;users' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC users')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC user')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC user')
            break
        }
        'pvectl;help;access;users;ls' {
            break
        }
        'pvectl;help;access;users;create' {
            break
        }
        'pvectl;help;access;users;rm' {
            break
        }
        'pvectl;help;access;roles' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC roles')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC role')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an RBAC role''s privileges')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC role')
            break
        }
        'pvectl;help;access;roles;ls' {
            break
        }
        'pvectl;help;access;roles;create' {
            break
        }
        'pvectl;help;access;roles;update' {
            break
        }
        'pvectl;help;access;roles;rm' {
            break
        }
        'pvectl;help;access;acls' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC ACL entries')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Create, update, or remove an RBAC ACL entry')
            break
        }
        'pvectl;help;access;acls;ls' {
            break
        }
        'pvectl;help;access;acls;set' {
            break
        }
        'pvectl;help;access;token' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List API tokens for a user')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a user API token (prints secret once)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a user API token')
            break
        }
        'pvectl;help;access;token;ls' {
            break
        }
        'pvectl;help;access;token;create' {
            break
        }
        'pvectl;help;access;token;rm' {
            break
        }
        'pvectl;help;access;groups' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List RBAC groups')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an RBAC group')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update an RBAC group')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete an RBAC group')
            break
        }
        'pvectl;help;access;groups;ls' {
            break
        }
        'pvectl;help;access;groups;create' {
            break
        }
        'pvectl;help;access;groups;update' {
            break
        }
        'pvectl;help;access;groups;rm' {
            break
        }
        'pvectl;help;access;domains' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List authentication realms/domains')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Sync users and groups from an authentication realm')
            break
        }
        'pvectl;help;access;domains;ls' {
            break
        }
        'pvectl;help;access;domains;sync' {
            break
        }
        'pvectl;help;snap' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List snapshots for a guest')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a snapshot')
            [CompletionResult]::new('rollback', 'rollback', [CompletionResultType]::ParameterValue, 'Rollback a guest to a snapshot (requires --force/--yes)')
            [CompletionResult]::new('del', 'del', [CompletionResultType]::ParameterValue, 'Delete a snapshot (requires --force/--yes)')
            break
        }
        'pvectl;help;snap;ls' {
            break
        }
        'pvectl;help;snap;create' {
            break
        }
        'pvectl;help;snap;rollback' {
            break
        }
        'pvectl;help;snap;del' {
            break
        }
        'pvectl;help;logs' {
            break
        }
        'pvectl;help;tasks' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect status of a specific task UPID')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a specific task UPID to complete')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read log lines for a specific task UPID')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Cancel/stop a running task UPID (`DELETE /nodes/{node}/tasks/{upid}`)')
            break
        }
        'pvectl;help;tasks;status' {
            break
        }
        'pvectl;help;tasks;wait' {
            break
        }
        'pvectl;help;tasks;log' {
            break
        }
        'pvectl;help;tasks;stop' {
            break
        }
        'pvectl;help;storage' {
            [CompletionResult]::new('defs', 'defs', [CompletionResultType]::ParameterValue, 'List cluster-wide storage definitions (`GET /storage`)')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Inspect metadata for a single volume (`GET /nodes/{node}/storage/{storage}/content/{volid}`)')
            [CompletionResult]::new('scan', 'scan', [CompletionResultType]::ParameterValue, 'Scan remote or local storage targets (`GET /nodes/{node}/scan/{type}`)')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a local ISO or template archive (`POST /nodes/{node}/storage/{storage}/upload`)')
            [CompletionResult]::new('prune-backups', 'prune-backups', [CompletionResultType]::ParameterValue, 'Prune or dry-run backup retention (`GET`/`DELETE /nodes/{node}/storage/{storage}/prunebackups`)')
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'List volumes inside a storage pool')
            [CompletionResult]::new('download', 'download', [CompletionResultType]::ParameterValue, 'Download a remote file URL directly to Proxmox storage')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a volume from Proxmox storage (requires --force/--yes)')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a cluster storage definition (`POST /storage`)')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Update a cluster storage definition (`PUT /storage/{storage}`)')
            [CompletionResult]::new('rm-def', 'rm-def', [CompletionResultType]::ParameterValue, 'Remove a cluster storage definition (`DELETE /storage/{storage}`)')
            break
        }
        'pvectl;help;storage;defs' {
            break
        }
        'pvectl;help;storage;info' {
            break
        }
        'pvectl;help;storage;scan' {
            break
        }
        'pvectl;help;storage;upload' {
            break
        }
        'pvectl;help;storage;prune-backups' {
            break
        }
        'pvectl;help;storage;content' {
            break
        }
        'pvectl;help;storage;download' {
            break
        }
        'pvectl;help;storage;rm' {
            break
        }
        'pvectl;help;storage;add' {
            break
        }
        'pvectl;help;storage;update' {
            break
        }
        'pvectl;help;storage;rm-def' {
            break
        }
        'pvectl;help;wake' {
            break
        }
        'pvectl;help;templates' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List available LXC OS templates across nodes and storages')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload a local LXC template archive (.tar.zst/.tar.xz/...) to node storage')
            [CompletionResult]::new('prune', 'prune', [CompletionResultType]::ParameterValue, 'Prune older LXC templates while keeping the newest N per node/storage')
            [CompletionResult]::new('refresh', 'refresh', [CompletionResultType]::ParameterValue, 'Rebuild and sanitize an updated LXC OS template using a temporary builder container')
            break
        }
        'pvectl;help;templates;ls' {
            break
        }
        'pvectl;help;templates;upload' {
            break
        }
        'pvectl;help;templates;prune' {
            break
        }
        'pvectl;help;templates;refresh' {
            break
        }
        'pvectl;help;init' {
            break
        }
        'pvectl;help;auth' {
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Store a node API token in the OS keyring (reads from --stdin or hidden prompt)')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a node API token from the OS keyring (requires --force/--yes)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show API token resolution status per configured node (env vs keyring vs missing)')
            break
        }
        'pvectl;help;auth;set' {
            break
        }
        'pvectl;help;auth;rm' {
            break
        }
        'pvectl;help;auth;status' {
            break
        }
        'pvectl;help;doctor' {
            break
        }
        'pvectl;help;completions' {
            break
        }
        'pvectl;help;man' {
            break
        }
        'pvectl;help;update' {
            break
        }
        'pvectl;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
