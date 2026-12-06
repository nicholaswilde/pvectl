use std::io;
use std::process;

use clap::Parser;
use pvectl::cli::Cli;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let mut stdout = io::stdout().lock();

    if let Err(err) = pvectl::run(cli, &mut stdout).await {
        if err.is_broken_pipe() {
            return;
        }
        eprintln!("error: {err}");
        process::exit(err.exit_code());
    }
}
