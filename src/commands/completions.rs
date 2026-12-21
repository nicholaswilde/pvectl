use std::io::Write;

use clap::CommandFactory;
use clap_complete::Shell;

use crate::cli::Cli;
use crate::error::Result;

pub fn generate_completions(shell: Shell, out: &mut dyn Write) -> Result<()> {
    let mut cmd = Cli::command();
    let mut buf = Vec::new();
    clap_complete::generate(shell, &mut cmd, "pvectl", &mut buf);
    out.write_all(&buf)?;
    Ok(())
}

pub fn generate_man(out: &mut dyn Write) -> Result<()> {
    let version = env!("CARGO_PKG_VERSION").trim_start_matches('v');
    let cmd = Cli::command().version(version);
    let man = clap_mangen::Man::new(cmd);
    man.render(out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_man_version_format() {
        let mut out = Vec::new();
        generate_man(&mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        let ver = env!("CARGO_PKG_VERSION").trim_start_matches('v');
        assert!(
            text.contains(&format!(".TH pvectl 1  \"pvectl {ver}\"")),
            "unexpected header in manpage:\n{}",
            text.lines().take(5).collect::<Vec<_>>().join("\n")
        );
        assert!(
            text.contains(&format!(".SH VERSION\nv{ver}\n")),
            "unexpected version section in manpage:\n{}",
            text.lines()
                .rev()
                .take(10)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert!(!text.contains("\nvv"), "double-v prefix found in manpage");
    }

    #[test]
    fn test_committed_manpage_in_sync() {
        let mut out = Vec::new();
        generate_man(&mut out).unwrap();
        let generated = String::from_utf8(out).unwrap().replace("\r\n", "\n");
        let committed = include_str!("../../assets/pvectl.1").replace("\r\n", "\n");
        assert_eq!(
            committed, generated,
            "assets/pvectl.1 is out of sync; run `task man` to regenerate"
        );
    }
}
