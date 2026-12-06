use std::io::Write;

use crate::cli::{VmArgs, VmCommands};
use crate::commands::ct::{run_guest_power, run_guest_status};
use crate::config::ResolvedConfig;
use crate::error::Result;
use crate::pve::models::GuestKind;

/// Dispatch `pvectl vm` subcommands to shared guest lifecycle handlers.
pub async fn run(args: VmArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        VmCommands::Start { target } => {
            run_guest_power(&target, GuestKind::Qemu, "start", cfg, out).await
        }
        VmCommands::Stop { target } => {
            run_guest_power(&target, GuestKind::Qemu, "stop", cfg, out).await
        }
        VmCommands::Shutdown { target } => {
            run_guest_power(&target, GuestKind::Qemu, "shutdown", cfg, out).await
        }
        VmCommands::Restart { target } => {
            run_guest_power(&target, GuestKind::Qemu, "reboot", cfg, out).await
        }
        VmCommands::Status { target } => run_guest_status(&target, GuestKind::Qemu, cfg, out).await,
    }
}
