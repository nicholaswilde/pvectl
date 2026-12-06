use std::io::Write;

use serde::Serialize;

use crate::cli::{NodeArgs, NodeCommands, NodeExecArgs};
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::ssh::{run_ssh, run_ssh_stream, SshOptions};

#[derive(Debug, Clone, Serialize)]
pub struct NodeExecResult {
    pub node: String,
    pub ssh_host: String,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Dispatch `pvectl node` subcommands.
pub async fn run(args: NodeArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        NodeCommands::Exec(exec_args) => run_exec(exec_args, cfg, out).await,
    }
}

async fn run_exec(args: NodeExecArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if args.stream && cfg.output == OutputFormat::Json {
        return Err(PvectlError::InvalidInput(
            "--stream cannot be used with --output json".to_string(),
        ));
    }

    let node_cfg = cfg
        .nodes
        .iter()
        .find(|n| n.name == args.node)
        .ok_or_else(|| PvectlError::NotFound {
            target: format!("node '{}' in config", args.node),
        })?;

    let ssh_host = node_cfg.effective_ssh_host();
    let ssh_opts = SshOptions {
        timeout_secs: cfg.timeout_secs,
        control_master: true,
        inherit_stdin: args.stdin,
    };

    if args.stream {
        let exit_code = run_ssh_stream(ssh_host, &args.cmd, &ssh_opts).await?;
        if exit_code != 0 {
            return Err(PvectlError::ExecFailed {
                exit_code,
                message: format!("{} exited with {}", node_cfg.name, exit_code),
            });
        }
        return Ok(());
    }

    let output = run_ssh(ssh_host, &args.cmd, &ssh_opts).await?;
    let result = NodeExecResult {
        node: node_cfg.name.clone(),
        ssh_host: ssh_host.to_string(),
        exit_code: output.exit_code,
        stdout: output.stdout,
        stderr: output.stderr,
    };

    render_node_exec_result(&result, cfg.output, out)?;

    if result.exit_code != 0 {
        return Err(PvectlError::ExecFailed {
            exit_code: result.exit_code,
            message: format!("{} exited with {}", result.node, result.exit_code),
        });
    }

    Ok(())
}

fn render_node_exec_result(
    result: &NodeExecResult,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    match format {
        OutputFormat::Json => {
            serde_json::to_writer_pretty(&mut *out, result)?;
            writeln!(out)?;
        }
        OutputFormat::Plain | OutputFormat::Table => {
            write!(out, "{}", result.stdout)?;
            if !result.stderr.is_empty() {
                eprint!("{}", result.stderr);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_node_exec_result() {
        let res = NodeExecResult {
            node: "pve01".to_string(),
            ssh_host: "root@pve01.lan".to_string(),
            exit_code: 0,
            stdout: "Bus 002 Device 003: ID 0bc2:ab31\n".to_string(),
            stderr: "warn line\n".to_string(),
        };

        let mut json_out = Vec::new();
        render_node_exec_result(&res, OutputFormat::Json, &mut json_out).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
        assert_eq!(parsed["node"], "pve01");
        assert_eq!(parsed["ssh_host"], "root@pve01.lan");
        assert_eq!(parsed["exit_code"], 0);
        assert_eq!(parsed["stdout"], "Bus 002 Device 003: ID 0bc2:ab31\n");
        assert_eq!(parsed["stderr"], "warn line\n");

        let mut plain_out = Vec::new();
        render_node_exec_result(&res, OutputFormat::Plain, &mut plain_out).unwrap();
        assert_eq!(
            String::from_utf8(plain_out).unwrap(),
            "Bus 002 Device 003: ID 0bc2:ab31\n"
        );

        let mut table_out = Vec::new();
        render_node_exec_result(&res, OutputFormat::Table, &mut table_out).unwrap();
        assert_eq!(
            String::from_utf8(table_out).unwrap(),
            "Bus 002 Device 003: ID 0bc2:ab31\n"
        );
    }
}
