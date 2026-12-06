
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List nodes, LXC containers, and QEMU VMs across configured nodes')
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute a command on a single guest or fan out in parallel')
            [CompletionResult]::new('ip', 'ip', [CompletionResultType]::ParameterValue, 'Resolve and print a guest''s primary IP address')
            [CompletionResult]::new('ct', 'ct', [CompletionResultType]::ParameterValue, 'Create and manage LXC containers')
            [CompletionResult]::new('vm', 'vm', [CompletionResultType]::ParameterValue, 'Manage QEMU virtual machines')
            [CompletionResult]::new('snap', 'snap', [CompletionResultType]::ParameterValue, 'Manage guest snapshots')
            [CompletionResult]::new('logs', 'logs', [CompletionResultType]::ParameterValue, 'Fetch and filter node syslog entries')
            [CompletionResult]::new('wake', 'wake', [CompletionResultType]::ParameterValue, 'Wake an offline node via Wake-on-LAN and poll readiness')
            [CompletionResult]::new('templates', 'templates', [CompletionResultType]::ParameterValue, 'List available LXC OS templates across nodes and storages')
            [CompletionResult]::new('init', 'init', [CompletionResultType]::ParameterValue, 'Write a starter .pvectl.toml configuration file')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;exec' {
            [CompletionResult]::new('--match', '--match', [CompletionResultType]::ParameterName, 'Glob pattern matching guest hostname (e.g. ''web-*'')')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Execute across all discovered guests')
            [CompletionResult]::new('--running', '--running', [CompletionResultType]::ParameterName, 'Restrict fan-out targets to running guests')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ip' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--ipv6', '--ipv6', [CompletionResultType]::ParameterName, 'Print IPv6 address instead of IPv4')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an LXC container (use --dry-run to preview commands)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start an LXC container')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop an LXC container')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down an LXC container')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart an LXC container')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect LXC container status')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;ct;create' {
            [CompletionResult]::new('--vmid', '--vmid', [CompletionResultType]::ParameterName, 'Explicit container VMID')
            [CompletionResult]::new('--template', '--template', [CompletionResultType]::ParameterName, 'Template volid or partial match (defaults to lxc_defaults.template_match)')
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Rootfs storage pool')
            [CompletionResult]::new('--memory', '--memory', [CompletionResultType]::ParameterName, 'Memory in MiB')
            [CompletionResult]::new('--cores', '--cores', [CompletionResultType]::ParameterName, 'CPU cores')
            [CompletionResult]::new('--rootfs-gb', '--rootfs-gb', [CompletionResultType]::ParameterName, 'Rootfs size in GiB')
            [CompletionResult]::new('--bridge', '--bridge', [CompletionResultType]::ParameterName, 'Network bridge')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Print generated pct create / bootstrap commands without executing')
            [CompletionResult]::new('--bootstrap', '--bootstrap', [CompletionResultType]::ParameterName, 'Run idempotent post-create bootstrap (openssh-server, syncthing, purge cloud-init)')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;start' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;stop' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;shutdown' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;restart' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;ct;help' {
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an LXC container (use --dry-run to preview commands)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start an LXC container')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop an LXC container')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down an LXC container')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart an LXC container')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect LXC container status')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a QEMU VM')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Force-stop a QEMU VM')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down a QEMU VM (ACPI / guest agent)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Reboot a QEMU VM')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM status')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'pvectl;vm;start' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;stop' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;shutdown' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;restart' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;vm;help' {
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a QEMU VM')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Force-stop a QEMU VM')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down a QEMU VM (ACPI / guest agent)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Reboot a QEMU VM')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM status')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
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
        'pvectl;vm;help;status' {
            break
        }
        'pvectl;vm;help;help' {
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--vmstate', '--vmstate', [CompletionResultType]::ParameterName, 'Include RAM state (QEMU VMs only)')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('--since', '--since', [CompletionResultType]::ParameterName, 'Start time filter: relative duration (e.g. ''30m'', ''1h'', ''2d'') or ''YYYY-MM-DD[ HH:MM:SS]''')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;wake' {
            [CompletionResult]::new('--via', '--via', [CompletionResultType]::ParameterName, 'SSH relay host to dispatch WoL packet from (overrides node.wol_relay)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('--storage', '--storage', [CompletionResultType]::ParameterName, 'Filter templates by storage name')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit configuration file path')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('--node', '--node', [CompletionResultType]::ParameterName, 'Filter or target a specific Proxmox node')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format')
            [CompletionResult]::new('--concurrency', '--concurrency', [CompletionResultType]::ParameterName, 'Maximum concurrent node/guest requests')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Overwrite existing .pvectl.toml')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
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
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request/operation timeout in seconds')
            [CompletionResult]::new('-k', '-k', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('--insecure', '--insecure', [CompletionResultType]::ParameterName, 'Accept self-signed Proxmox TLS certificates')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'pvectl;help' {
            [CompletionResult]::new('ls', 'ls', [CompletionResultType]::ParameterValue, 'List nodes, LXC containers, and QEMU VMs across configured nodes')
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute a command on a single guest or fan out in parallel')
            [CompletionResult]::new('ip', 'ip', [CompletionResultType]::ParameterValue, 'Resolve and print a guest''s primary IP address')
            [CompletionResult]::new('ct', 'ct', [CompletionResultType]::ParameterValue, 'Create and manage LXC containers')
            [CompletionResult]::new('vm', 'vm', [CompletionResultType]::ParameterValue, 'Manage QEMU virtual machines')
            [CompletionResult]::new('snap', 'snap', [CompletionResultType]::ParameterValue, 'Manage guest snapshots')
            [CompletionResult]::new('logs', 'logs', [CompletionResultType]::ParameterValue, 'Fetch and filter node syslog entries')
            [CompletionResult]::new('wake', 'wake', [CompletionResultType]::ParameterValue, 'Wake an offline node via Wake-on-LAN and poll readiness')
            [CompletionResult]::new('templates', 'templates', [CompletionResultType]::ParameterValue, 'List available LXC OS templates across nodes and storages')
            [CompletionResult]::new('init', 'init', [CompletionResultType]::ParameterValue, 'Write a starter .pvectl.toml configuration file')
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
        'pvectl;help;ip' {
            break
        }
        'pvectl;help;ct' {
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create an LXC container (use --dry-run to preview commands)')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start an LXC container')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop an LXC container')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down an LXC container')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart an LXC container')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect LXC container status')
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
        'pvectl;help;vm' {
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start a QEMU VM')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Force-stop a QEMU VM')
            [CompletionResult]::new('shutdown', 'shutdown', [CompletionResultType]::ParameterValue, 'Gracefully shut down a QEMU VM (ACPI / guest agent)')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Reboot a QEMU VM')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Inspect QEMU VM status')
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
        'pvectl;help;vm;status' {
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
        'pvectl;help;wake' {
            break
        }
        'pvectl;help;templates' {
            break
        }
        'pvectl;help;init' {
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
