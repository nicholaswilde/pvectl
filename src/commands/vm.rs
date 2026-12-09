use std::io::Write;

use crate::cli::{VmArgs, VmCommands};
use crate::commands::ct::{
    run_guest_clone, run_guest_config, run_guest_power, run_guest_rm, run_guest_set,
    run_guest_status, run_guest_wait,
};
use crate::config::ResolvedConfig;
use crate::error::Result;
use crate::pve::models::GuestKind;

/// Dispatch `pvectl vm` subcommands to shared guest lifecycle handlers.
pub async fn run(args: VmArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        VmCommands::Start { target, wait } => {
            run_guest_power(&target, GuestKind::Qemu, "start", wait, cfg, out).await
        }
        VmCommands::Stop { target, wait } => {
            run_guest_power(&target, GuestKind::Qemu, "stop", wait, cfg, out).await
        }
        VmCommands::Shutdown { target, wait } => {
            run_guest_power(&target, GuestKind::Qemu, "shutdown", wait, cfg, out).await
        }
        VmCommands::Restart { target, wait } => {
            run_guest_power(&target, GuestKind::Qemu, "reboot", wait, cfg, out).await
        }
        VmCommands::Status { target } => run_guest_status(&target, GuestKind::Qemu, cfg, out).await,
        VmCommands::Config { target } => run_guest_config(&target, GuestKind::Qemu, cfg, out).await,
        VmCommands::Set(set_args) => run_guest_set(set_args, GuestKind::Qemu, cfg, out).await,
        VmCommands::Clone(clone_args) => {
            run_guest_clone(clone_args, GuestKind::Qemu, cfg, out).await
        }
        VmCommands::Wait(wait_args) => run_guest_wait(wait_args, GuestKind::Qemu, cfg, out).await,
        VmCommands::Rm(rm_args) => run_guest_rm(rm_args, GuestKind::Qemu, cfg, out).await,
    }
}
