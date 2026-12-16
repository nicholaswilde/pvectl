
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
            [CompletionResult]::new('cluster', 'cluster', [CompletionResultType]::ParameterValue, 'Inspect Proxmox cluster quorum and membership status')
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
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for an LXC container')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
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
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for an LXC container')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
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
        'pvectl;ct;help;stats' {
            break
        }
        'pvectl;ct;help;wait' {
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
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Hard-reset a running QEMU VM')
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
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for a QEMU VM')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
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
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Hard-reset a running QEMU VM')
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
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for a QEMU VM')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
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
        'pvectl;vm;help;stats' {
            break
        }
        'pvectl;vm;help;wait' {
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
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for Proxmox host node(s)')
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
        'pvectl;node;help' {
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute a command directly on one or all Proxmox host nodes over SSH')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Copy local file(s) or directories to Proxmox host node(s) over SSH')
            [CompletionResult]::new('pull', 'pull', [CompletionResultType]::ParameterValue, 'Copy a file or directory from a Proxmox host node over SSH')
            [CompletionResult]::new('usb', 'usb', [CompletionResultType]::ParameterValue, 'Inspect host USB devices via the Proxmox VE API (no SSH required)')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for Proxmox host node(s)')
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
        'pvectl;node;help;stats' {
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
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;cluster;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show cluster quorum state and member votes')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;cluster;help;status' {
            break
        }
        'pvectl;cluster;help;help' {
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
            [CompletionResult]::new('rollback', 'rollback', [CompletionResultType]::ParameterValue, 'Rollback a guest to a snapshot')
            [CompletionResult]::new('del', 'del', [CompletionResultType]::ParameterValue, 'Delete a snapshot')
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
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;snap;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List snapshots for a guest')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a snapshot')
            [CompletionResult]::new('rollback', 'rollback', [CompletionResultType]::ParameterValue, 'Rollback a guest to a snapshot')
            [CompletionResult]::new('del', 'del', [CompletionResultType]::ParameterValue, 'Delete a snapshot')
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
            [CompletionResult]::new('--service', '--service', [CompletionResultType]::ParameterName, 'Filter syslog lines by service/tag substring')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum log entries per node')
            [CompletionResult]::new('--since', '--since', [CompletionResultType]::ParameterName, 'Start time filter: relative duration (e.g. ''30m'', ''1h'', ''2d''), ''YYYY-MM-DD[ HH:MM:SS]'', or ''all'' (defaults to config ''[defaults].logs_since'' or ''1h'')')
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
        'pvectl;tasks;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect status of a specific task UPID')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a specific task UPID to complete')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Read log lines for a specific task UPID')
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
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'List volumes inside a storage pool')
            [CompletionResult]::new('download', 'download', [CompletionResultType]::ParameterValue, 'Download a remote file URL directly to Proxmox storage')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a volume from Proxmox storage (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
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
        'pvectl;storage;help' {
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'List volumes inside a storage pool')
            [CompletionResult]::new('download', 'download', [CompletionResultType]::ParameterValue, 'Download a remote file URL directly to Proxmox storage')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a volume from Proxmox storage (requires --force/--yes)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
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
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a node API token from the OS keyring')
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
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a node API token from the OS keyring')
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
            [CompletionResult]::new('cluster', 'cluster', [CompletionResultType]::ParameterValue, 'Inspect Proxmox cluster quorum and membership status')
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
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for an LXC container')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for an LXC container to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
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
        'pvectl;help;ct;stats' {
            break
        }
        'pvectl;help;ct;wait' {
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
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Hard-reset a running QEMU VM')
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
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for a QEMU VM')
            [CompletionResult]::new('wait', 'wait', [CompletionResultType]::ParameterValue, 'Wait for a QEMU VM to reach a target status, acquire an IP, respond to readiness probes, and/or accept TCP connections')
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
        'pvectl;help;vm;stats' {
            break
        }
        'pvectl;help;vm;wait' {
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
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show RRD resource usage stats for Proxmox host node(s)')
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
        'pvectl;help;node;stats' {
            break
        }
        'pvectl;help;cluster' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show cluster quorum state and member votes')
            break
        }
        'pvectl;help;cluster;status' {
            break
        }
        'pvectl;help;snap' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List snapshots for a guest')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a snapshot')
            [CompletionResult]::new('rollback', 'rollback', [CompletionResultType]::ParameterValue, 'Rollback a guest to a snapshot')
            [CompletionResult]::new('del', 'del', [CompletionResultType]::ParameterValue, 'Delete a snapshot')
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
        'pvectl;help;storage' {
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'List volumes inside a storage pool')
            [CompletionResult]::new('download', 'download', [CompletionResultType]::ParameterValue, 'Download a remote file URL directly to Proxmox storage')
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Delete a volume from Proxmox storage (requires --force/--yes)')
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
            [CompletionResult]::new('rm', 'rm', [CompletionResultType]::ParameterValue, 'Remove a node API token from the OS keyring')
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
