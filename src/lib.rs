pub mod cli;
pub mod commands;
pub mod config;
pub mod error;
pub mod output;
pub mod pve;
pub mod ssh;
pub mod wol;

use std::io::Write;

use cli::{Cli, Commands};
use config::load_config;
use error::Result;

/// Main library entrypoint dispatching parsed CLI commands.
pub async fn run(cli: Cli, out: &mut dyn Write) -> Result<()> {
    let overrides = cli.overrides();
    match cli.command {
        Commands::Init(args) => commands::init::run(args, out),
        Commands::Completions { shell } => commands::completions::generate_completions(shell, out),
        Commands::Man => commands::completions::generate_man(out),
        Commands::Update => commands::update::run(out).await,
        other => {
            let cfg = load_config(&overrides)?;
            match other {
                Commands::Ls(args) => commands::ls::run(args, &cfg, out).await,
                Commands::Exec(args) => {
                    commands::exec::run(args, &cfg, overrides.timeout_secs, out).await
                }
                Commands::Push(args) => commands::transfer::run_push(args, &cfg, out).await,
                Commands::Pull(args) => commands::transfer::run_pull(args, &cfg, out).await,
                Commands::Ip(args) => commands::ip::run(args, &cfg, out).await,
                Commands::Resolve(args) => commands::resolve::run(args, &cfg, out).await,
                Commands::Ct(args) => commands::ct::run(args, &cfg, out).await,
                Commands::Vm(args) => commands::vm::run(args, &cfg, out).await,
                Commands::Node(args) => {
                    commands::node::run(args, &cfg, overrides.timeout_secs, out).await
                }
                Commands::Cluster(args) => commands::cluster::run(args, &cfg, out).await,
                Commands::Ceph(args) => commands::ceph::run(args, &cfg, out).await,
                Commands::Firewall(args) => commands::firewall::run(args, &cfg, out).await,
                Commands::Sdn(args) => commands::sdn::run(args, &cfg, out).await,
                Commands::Access(args) => commands::access::run(args, &cfg, out).await,
                Commands::Snap(args) => commands::snap::run(args, &cfg, out).await,
                Commands::Logs(args) => commands::logs::run(args, &cfg, out).await,
                Commands::Tasks(args) => commands::tasks::run(args, &cfg, out).await,
                Commands::Storage(args) => commands::storage::run(args, &cfg, out).await,
                Commands::Wake(args) => commands::wake::run(args, &cfg, out).await,
                Commands::Templates(args) => commands::templates::run(args, &cfg, out).await,
                Commands::Auth(args) => commands::auth::run(args, &cfg, out),
                Commands::Doctor => commands::doctor::run(&cfg, out).await,
                Commands::Init(_)
                | Commands::Completions { .. }
                | Commands::Man
                | Commands::Update => {
                    unreachable!()
                }
            }
        }
    }
}
