use std::io::Write;

use self_update::cargo_crate_version;

use crate::error::{PvectlError, Result};

pub async fn run(out: &mut dyn Write) -> Result<()> {
    let status = tokio::task::spawn_blocking(|| {
        self_update::backends::github::Update::configure()
            .repo_owner("nicholaswilde")
            .repo_name("pvectl")
            .bin_name("pvectl")
            .show_download_progress(true)
            .current_version(cargo_crate_version!())
            .build()
            .map_err(|e| PvectlError::Other(format!("failed to configure updater: {e}")))?
            .update()
            .map_err(|e| PvectlError::Other(format!("update failed: {e}")))
    })
    .await
    .map_err(|e| PvectlError::Other(format!("update task panicked: {e}")))??;

    writeln!(out, "Updated pvectl to version {}!", status.version())?;
    Ok(())
}
