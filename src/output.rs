use std::io::Write;

use comfy_table::presets::UTF8_FULL_CONDENSED;
use comfy_table::{Cell, ContentArrangement, Table};
use owo_colors::{OwoColorize, Rgb, Stream};
use serde::Serialize;

use crate::config::OutputFormat;
use crate::error::Result;

// Catppuccin Mocha palette
pub const MOCHA_GREEN: Rgb = Rgb(166, 227, 161);
pub const MOCHA_RED: Rgb = Rgb(243, 139, 168);
pub const MOCHA_YELLOW: Rgb = Rgb(249, 226, 175);
pub const MOCHA_BLUE: Rgb = Rgb(137, 180, 250);
pub const MOCHA_MAUVE: Rgb = Rgb(203, 166, 247);
pub const MOCHA_SUBTEXT: Rgb = Rgb(166, 173, 200);

/// Colorize status string (`running`/`online` -> green, `stopped`/`offline` -> red, other -> yellow).
pub fn style_status(status: &str) -> String {
    let lower = status.to_ascii_lowercase();
    match lower.as_str() {
        "running" | "online" | "ok" | "active" | "env" | "keyring" | "cmd" | "quorate"
        | "ready" | "health_ok" | "up" => {
            format!(
                "{}",
                status.if_supports_color(Stream::Stdout, |t| t.color(MOCHA_GREEN))
            )
        }
        "stopped" | "offline" | "err" | "error" | "inactive" | "disabled" | "missing"
        | "invalid" | "no-quorum" | "health_err" | "down" => {
            format!(
                "{}",
                status.if_supports_color(Stream::Stdout, |t| t.color(MOCHA_RED))
            )
        }
        s if s.contains("error") || s.contains("fail") => {
            format!(
                "{}",
                status.if_supports_color(Stream::Stdout, |t| t.color(MOCHA_RED))
            )
        }
        _ => format!(
            "{}",
            status.if_supports_color(Stream::Stdout, |t| t.color(MOCHA_YELLOW))
        ),
    }
}

/// Colorize a prefix tag `[node/name]` in Catppuccin Mocha blue/mauve.
pub fn style_prefix(prefix: &str, ok: bool) -> String {
    if ok {
        format!(
            "{}",
            prefix.if_supports_color(Stream::Stdout, |t| t.color(MOCHA_BLUE))
        )
    } else {
        format!(
            "{}",
            prefix.if_supports_color(Stream::Stdout, |t| t.color(MOCHA_RED))
        )
    }
}

/// Write a unified `table`, `json`, or `plain` response.
pub fn write_output<T: Serialize>(
    out: &mut dyn Write,
    format: OutputFormat,
    headers: &[&str],
    rows: Vec<Vec<String>>,
    json_value: &T,
) -> Result<()> {
    match format {
        OutputFormat::Json => {
            serde_json::to_writer_pretty(&mut *out, json_value)?;
            writeln!(out)?;
        }
        OutputFormat::Plain => {
            for row in rows {
                writeln!(out, "{}", row.join("\t"))?;
            }
        }
        OutputFormat::Table => {
            if rows.is_empty() {
                writeln!(out, "(none)")?;
                return Ok(());
            }
            let mut table = Table::new();
            table
                .load_preset(UTF8_FULL_CONDENSED)
                .set_content_arrangement(ContentArrangement::Dynamic)
                .set_header(headers.iter().map(|h| Cell::new(*h)));
            for row in rows {
                table.add_row(row);
            }
            writeln!(out, "{table}")?;
        }
    }
    Ok(())
}

/// Format bytes as a concise human-readable TiB/GiB/MiB string.
pub fn format_bytes(bytes: u64) -> String {
    const TIB: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= TIB {
        format!("{:.1}T", bytes as f64 / TIB)
    } else if bytes as f64 >= GIB {
        format!("{:.1}G", bytes as f64 / GIB)
    } else if bytes as f64 >= MIB {
        format!("{:.0}M", bytes as f64 / MIB)
    } else {
        format!("{bytes}B")
    }
}

/// Format bytes per second as a concise human-readable rate (`12.3M/s`, `450K/s`, `0B/s`).
pub fn format_rate(bps: f64) -> String {
    if !bps.is_finite() || bps < 0.0 {
        return "-".to_string();
    }
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    if bps >= GIB {
        format!("{:.1}G/s", bps / GIB)
    } else if bps >= MIB {
        format!("{:.1}M/s", bps / MIB)
    } else if bps >= KIB {
        format!("{:.0}K/s", bps / KIB)
    } else {
        format!("{:.0}B/s", bps)
    }
}

/// Format seconds as concise uptime (`3d4h`, `2h15m`, `45s`).
pub fn format_uptime(secs: u64) -> String {
    if secs == 0 {
        return "-".to_string();
    }
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3600;
    let mins = (secs % 3600) / 60;
    if days > 0 {
        format!("{days}d{hours}h")
    } else if hours > 0 {
        format!("{hours}h{mins}m")
    } else {
        format!("{secs}s")
    }
}
