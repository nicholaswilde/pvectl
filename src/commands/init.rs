use std::io::Write;
use std::path::PathBuf;

use crate::cli::InitArgs;
use crate::config::STARTER_CONFIG;
use crate::error::{PvectlError, Result};

pub fn run(args: InitArgs, out: &mut dyn Write) -> Result<()> {
    let target = PathBuf::from(".pvectl.toml");
    run_in(&target, args.force, out)
}

pub fn run_in(target: &std::path::Path, force: bool, out: &mut dyn Write) -> Result<()> {
    if target.exists() && !force {
        return Err(PvectlError::Config(format!(
            "{} already exists (pass --force to overwrite)",
            target.display()
        )));
    }
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(target, STARTER_CONFIG)?;
    writeln!(out, "Wrote starter config to {}", target.display())?;
    Ok(())
}
