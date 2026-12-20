use std::io::Write;

use chrono::Local;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::cli::{
    FirewallAliasesCommands, FirewallArgs, FirewallCommands, FirewallGroupRulesCommands,
    FirewallGroupsCommands, FirewallIpsetCommands, FirewallLogArgs, FirewallOptionsCommands,
    FirewallOptionsSetArgs, FirewallRulePayloadArgs, FirewallRulesCommands, FirewallScope,
    FirewallTargetArgs,
};
use crate::commands::node::{
    insert_extra_json_pairs, opt_text, resolve_journal_timestamp, resolve_single_node,
};
use crate::commands::{run_cluster_op, run_cluster_write_op};
use crate::config::{resolve_alias, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::client::ProxmoxClient;
use crate::pve::models::FirewallRule;
use crate::pve::{try_fast_path_guest, MultiNodeCoordinator, TargetResolveOptions};

/// Dispatch `pvectl firewall` subcommands.
pub async fn run(args: FirewallArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        FirewallCommands::Rules(rules_args) => {
            match rules_args
                .command
                .unwrap_or_else(|| FirewallRulesCommands::Ls(FirewallTargetArgs::default()))
            {
                FirewallRulesCommands::Ls(target) => run_rules_ls(target, cfg, out).await,
                FirewallRulesCommands::Add(add_args) => run_rules_add(*add_args, cfg, out).await,
                FirewallRulesCommands::Rm(rm_args) => run_rules_rm(rm_args, cfg, out).await,
            }
        }
        FirewallCommands::Aliases(alias_args) => {
            match alias_args
                .command
                .unwrap_or_else(|| FirewallAliasesCommands::Ls(FirewallTargetArgs::default()))
            {
                FirewallAliasesCommands::Ls(target) => run_aliases_ls(target, cfg, out).await,
                FirewallAliasesCommands::Create(create_args) => {
                    run_aliases_create(create_args, cfg, out).await
                }
                FirewallAliasesCommands::Update(update_args) => {
                    run_aliases_update(update_args, cfg, out).await
                }
                FirewallAliasesCommands::Rm(rm_args) => run_aliases_rm(rm_args, cfg, out).await,
            }
        }
        FirewallCommands::Groups(group_args) => {
            match group_args.command.unwrap_or(FirewallGroupsCommands::Ls) {
                FirewallGroupsCommands::Ls => run_groups_ls(cfg, out).await,
                FirewallGroupsCommands::Create { name, comment } => {
                    run_groups_create(&name, comment.as_deref(), cfg, out).await
                }
                FirewallGroupsCommands::Rm { name } => run_groups_rm(&name, cfg, out).await,
                FirewallGroupsCommands::Rules(gr_args) => {
                    let group = gr_args.group;
                    match gr_args.command.unwrap_or(FirewallGroupRulesCommands::Ls) {
                        FirewallGroupRulesCommands::Ls => {
                            run_group_rules_ls(&group, cfg, out).await
                        }
                        FirewallGroupRulesCommands::Add(rule_args) => {
                            run_group_rules_add(&group, *rule_args, cfg, out).await
                        }
                        FirewallGroupRulesCommands::Rm { pos } => {
                            run_group_rules_rm(&group, pos, cfg, out).await
                        }
                    }
                }
            }
        }
        FirewallCommands::Options(opt_args) => {
            match opt_args
                .command
                .unwrap_or_else(|| FirewallOptionsCommands::Get(FirewallTargetArgs::default()))
            {
                FirewallOptionsCommands::Get(target) => run_options_get(target, cfg, out).await,
                FirewallOptionsCommands::Set(set_args) => {
                    run_options_set(*set_args, cfg, out).await
                }
            }
        }
        FirewallCommands::Ipset(ipset_args) => {
            match ipset_args
                .command
                .unwrap_or_else(|| FirewallIpsetCommands::Ls(FirewallTargetArgs::default()))
            {
                FirewallIpsetCommands::Ls(target) => run_ipset_ls(target, cfg, out).await,
                FirewallIpsetCommands::Create(create_args) => {
                    run_ipset_create(create_args, cfg, out).await
                }
                FirewallIpsetCommands::Rm(rm_args) => run_ipset_rm(rm_args, cfg, out).await,
                FirewallIpsetCommands::Entries(ent_args) => {
                    run_ipset_entries(ent_args, cfg, out).await
                }
                FirewallIpsetCommands::AddEntry(add_args) => {
                    run_ipset_add_entry(add_args, cfg, out).await
                }
                FirewallIpsetCommands::RmEntry(rm_args) => {
                    run_ipset_rm_entry(rm_args, cfg, out).await
                }
            }
        }
        FirewallCommands::Log(log_args) => run_log(log_args, cfg, out).await,
    }
}

#[derive(Debug, Clone, Serialize)]
struct FirewallLogLine {
    node: String,
    n: u64,
    t: String,
}

async fn run_log(args: FirewallLogArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let now = Local::now();
    let since_ts = args
        .since
        .as_deref()
        .map(|s| resolve_journal_timestamp("--since", s, now))
        .transpose()?;
    let until_ts = args
        .until
        .as_deref()
        .map(|s| resolve_journal_timestamp("--until", s, now))
        .transpose()?;
    if let (Some(s), Some(u)) = (since_ts, until_ts) {
        if s > u {
            return Err(PvectlError::InvalidInput(
                "--since must not be after --until".to_string(),
            ));
        }
    }

    let mut params = vec![("limit", args.limit.to_string())];
    if let Some(start) = args.start {
        params.push(("start", start.to_string()));
    }
    if let Some(s) = since_ts {
        params.push(("since", s.to_string()));
    }
    if let Some(u) = until_ts {
        params.push(("until", u.to_string()));
    }

    let (node_cfg, client) = resolve_single_node(cfg, args.node.as_deref())?;
    let entries = client.get_firewall_log(&node_cfg.name, &params).await?;
    let lines: Vec<FirewallLogLine> = entries
        .into_iter()
        .map(|e| FirewallLogLine {
            node: node_cfg.name.clone(),
            n: e.n,
            t: e.t,
        })
        .collect();
    let rows: Vec<Vec<String>> = lines
        .iter()
        .map(|l| vec![l.node.clone(), l.n.to_string(), l.t.clone()])
        .collect();
    write_output(out, cfg.output, &["NODE", "LINE", "MESSAGE"], rows, &lines)
}

struct FirewallTarget {
    label: String,
    base_path: String,
    pinned_client: Option<ProxmoxClient>,
}

impl FirewallTarget {
    async fn run<T, F, Fut>(&self, cfg: &ResolvedConfig, mut op: F) -> Result<T>
    where
        F: FnMut(ProxmoxClient) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        match &self.pinned_client {
            Some(client) => op(client.clone()).await,
            None => run_cluster_op(cfg, op).await,
        }
    }

    async fn run_write<T, F, Fut>(&self, cfg: &ResolvedConfig, mut op: F) -> Result<T>
    where
        F: FnMut(ProxmoxClient) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        match &self.pinned_client {
            Some(client) => op(client.clone()).await,
            None => run_cluster_write_op(cfg, op).await,
        }
    }
}

async fn resolve_firewall_target(
    target: &FirewallTargetArgs,
    cfg: &ResolvedConfig,
    unsupported_node_resource: Option<&str>,
) -> Result<FirewallTarget> {
    if let Some(guest_target) = target.guest.as_deref() {
        if target.scope.is_some() {
            return Err(PvectlError::InvalidInput(
                "--guest cannot be combined with --scope".to_string(),
            ));
        }
        let coord = MultiNodeCoordinator::from_config(cfg);
        let expected_kind = target.guest_type.map(|t| t.into_guest_kind());
        let (effective_node, effective_target) =
            resolve_alias(&cfg.aliases, guest_target, cfg.default_node.as_deref())?;
        let (guest, client) = if let Some(kind) = expected_kind {
            if let Some((g, node_cfg)) =
                try_fast_path_guest(cfg, effective_node, effective_target, kind)?
            {
                (g, coord.client_for_node(node_cfg)?)
            } else {
                let (g, _, c) = coord
                    .resolve_guest_with(
                        cfg,
                        guest_target,
                        None,
                        TargetResolveOptions {
                            kind: Some(kind),
                            ..Default::default()
                        },
                    )
                    .await?;
                (g, c)
            }
        } else {
            let (g, _, c) = coord
                .resolve_guest_with(cfg, guest_target, None, TargetResolveOptions::default())
                .await?;
            (g, c)
        };
        let label = format!("guest/{}/{}", guest.node, guest.vmid);
        let base_path = format!(
            "nodes/{}/{}/{}/firewall",
            guest.node,
            guest.kind.api_segment(),
            guest.vmid
        );
        return Ok(FirewallTarget {
            label,
            base_path,
            pinned_client: Some(client),
        });
    }

    if target.guest_type.is_some() {
        return Err(PvectlError::InvalidInput(
            "--guest-type requires --guest".to_string(),
        ));
    }

    let scope = if let Some(resource) = unsupported_node_resource {
        if target.scope == Some(FirewallScope::Node) {
            return Err(PvectlError::InvalidInput(format!(
                "firewall {resource} does not support --scope node; use --scope cluster or --guest <TARGET>"
            )));
        }
        FirewallScope::Cluster
    } else {
        match target.scope {
            Some(s) => s,
            None if cfg.default_node.is_some() => FirewallScope::Node,
            None => FirewallScope::Cluster,
        }
    };

    match scope {
        FirewallScope::Cluster => Ok(FirewallTarget {
            label: "cluster".to_string(),
            base_path: "cluster/firewall".to_string(),
            pinned_client: None,
        }),
        FirewallScope::Node => {
            let (node_cfg, client) = resolve_single_node(cfg, None)?;
            let label = format!("node/{}", node_cfg.name);
            let base_path = format!("nodes/{}/firewall", node_cfg.name);
            Ok(FirewallTarget {
                label,
                base_path,
                pinned_client: Some(client),
            })
        }
    }
}

pub(crate) fn build_firewall_rule_payload(args: &FirewallRulePayloadArgs) -> Result<Value> {
    let direction = args.direction.trim();
    if direction.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--direction must not be empty".to_string(),
        ));
    }
    let action = args.action.trim();
    if action.is_empty() {
        return Err(PvectlError::InvalidInput(
            "--action must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("type".to_string(), Value::String(direction.to_string()));
    map.insert("action".to_string(), Value::String(action.to_string()));
    if let Some(enable) = args.enable {
        map.insert("enable".to_string(), Value::from(u8::from(enable)));
    }
    if let Some(v) = &args.proto {
        map.insert("proto".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.source {
        map.insert("source".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.dest {
        map.insert("dest".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.sport {
        map.insert("sport".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.dport {
        map.insert("dport".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.iface {
        map.insert("iface".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.macro_name {
        map.insert("macro".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.log {
        map.insert("log".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.comment {
        map.insert("comment".to_string(), Value::String(v.clone()));
    }
    if let Some(pos) = args.pos {
        map.insert("pos".to_string(), Value::from(pos));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

fn render_firewall_rules(
    rules: &[FirewallRule],
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    let rows: Vec<Vec<String>> = rules
        .iter()
        .map(|r| {
            let enable_str = match r.enable {
                Some(true) => {
                    if format == OutputFormat::Table {
                        style_status("ok")
                    } else {
                        "yes".to_string()
                    }
                }
                Some(false) => {
                    if format == OutputFormat::Table {
                        style_status("disabled")
                    } else {
                        "no".to_string()
                    }
                }
                None => "-".to_string(),
            };
            vec![
                r.pos
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                opt_text(r.rule_type.as_deref()),
                opt_text(r.action.as_deref()),
                enable_str,
                opt_text(r.proto.as_deref()),
                opt_text(r.source.as_deref()),
                opt_text(r.dest.as_deref()),
                opt_text(r.dport.as_deref()),
                opt_text(r.macro_name.as_deref()),
                opt_text(r.comment.as_deref()),
            ]
        })
        .collect();
    write_output(
        out,
        format,
        &[
            "POS", "TYPE", "ACTION", "ENABLE", "PROTO", "SOURCE", "DEST", "DPORT", "MACRO",
            "COMMENT",
        ],
        rows,
        &rules,
    )
}

fn render_firewall_action(
    scope: &str,
    resource: &str,
    target: &str,
    action: &str,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    #[derive(Serialize)]
    struct FirewallActionResult {
        scope: String,
        resource: String,
        target: String,
        action: String,
    }
    let res = FirewallActionResult {
        scope: scope.to_string(),
        resource: resource.to_string(),
        target: target.to_string(),
        action: action.to_string(),
    };
    let rows = vec![vec![
        res.scope.clone(),
        res.resource.clone(),
        res.target.clone(),
        res.action.clone(),
    ]];
    write_output(
        out,
        format,
        &["SCOPE", "RESOURCE", "TARGET", "ACTION"],
        rows,
        &res,
    )
}

async fn run_rules_ls(
    target: FirewallTargetArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target = resolve_firewall_target(&target, cfg, None).await?;
    let mut rules = target
        .run(cfg, |client| {
            let base_path = target.base_path.clone();
            async move { client.get_firewall_rules(&base_path).await }
        })
        .await?;
    rules.sort_by_key(|r| r.pos.unwrap_or(u64::MAX));
    render_firewall_rules(&rules, cfg.output, out)
}

async fn run_rules_add(
    args: crate::cli::FirewallRuleAddArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target = resolve_firewall_target(&args.target, cfg, None).await?;
    let payload = build_firewall_rule_payload(&args.rule)?;
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let payload = payload.clone();
            async move { client.add_firewall_rule(&base_path, &payload).await }
        })
        .await?;
    let desc = format!("{}:{}", args.rule.direction.trim(), args.rule.action.trim());
    render_firewall_action(&target.label, "rule", &desc, "added", cfg.output, out)
}

async fn run_rules_rm(
    args: crate::cli::FirewallRuleRmArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target = resolve_firewall_target(&args.target, cfg, None).await?;
    let pos = args.pos;
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            async move { client.delete_firewall_rule(&base_path, pos).await }
        })
        .await?;
    render_firewall_action(
        &target.label,
        "rule",
        &args.pos.to_string(),
        "deleted",
        cfg.output,
        out,
    )
}

async fn run_aliases_ls(
    target: FirewallTargetArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target = resolve_firewall_target(&target, cfg, Some("aliases")).await?;
    let mut aliases = target
        .run(cfg, |client| {
            let base_path = target.base_path.clone();
            async move { client.get_firewall_aliases(&base_path).await }
        })
        .await?;
    aliases.sort_by(|a, b| a.name.cmp(&b.name));
    let rows: Vec<Vec<String>> = aliases
        .iter()
        .map(|a| {
            vec![
                a.name.clone(),
                a.cidr.clone(),
                opt_text(a.comment.as_deref()),
            ]
        })
        .collect();
    write_output(
        out,
        cfg.output,
        &["NAME", "CIDR", "COMMENT"],
        rows,
        &aliases,
    )
}

async fn run_aliases_create(
    args: crate::cli::FirewallAliasCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    let cidr = args.cidr.trim();
    if name.is_empty() || cidr.is_empty() {
        return Err(PvectlError::InvalidInput(
            "alias name and CIDR must not be empty".to_string(),
        ));
    }
    let target = resolve_firewall_target(&args.target, cfg, Some("aliases")).await?;
    let mut map = Map::new();
    map.insert("name".to_string(), Value::String(name.to_string()));
    map.insert("cidr".to_string(), Value::String(cidr.to_string()));
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    let payload = Value::Object(map);
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let payload = payload.clone();
            async move { client.create_firewall_alias(&base_path, &payload).await }
        })
        .await?;
    render_firewall_action(&target.label, "alias", name, "created", cfg.output, out)
}

async fn run_aliases_update(
    args: crate::cli::FirewallAliasUpdateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    let cidr = args.cidr.trim();
    if name.is_empty() || cidr.is_empty() {
        return Err(PvectlError::InvalidInput(
            "alias name and CIDR must not be empty".to_string(),
        ));
    }
    let target = resolve_firewall_target(&args.target, cfg, Some("aliases")).await?;
    let mut map = Map::new();
    map.insert("cidr".to_string(), Value::String(cidr.to_string()));
    if let Some(c) = &args.comment {
        map.insert("comment".to_string(), Value::String(c.clone()));
    }
    if let Some(r) = &args.rename {
        map.insert("rename".to_string(), Value::String(r.trim().to_string()));
    }
    let payload = Value::Object(map);
    let name_owned = name.to_string();
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let name_owned = name_owned.clone();
            let payload = payload.clone();
            async move {
                client
                    .update_firewall_alias(&base_path, &name_owned, &payload)
                    .await
            }
        })
        .await?;
    render_firewall_action(&target.label, "alias", name, "updated", cfg.output, out)
}

async fn run_aliases_rm(
    args: crate::cli::FirewallAliasRmArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "alias name must not be empty".to_string(),
        ));
    }
    let target = resolve_firewall_target(&args.target, cfg, Some("aliases")).await?;
    let name_owned = name.to_string();
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let name_owned = name_owned.clone();
            async move { client.delete_firewall_alias(&base_path, &name_owned).await }
        })
        .await?;
    render_firewall_action(&target.label, "alias", name, "deleted", cfg.output, out)
}

async fn run_groups_ls(cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let mut groups = run_cluster_op(
        cfg,
        |client| async move { client.get_security_groups().await },
    )
    .await?;
    groups.sort_by(|a, b| a.group.cmp(&b.group));
    let rows: Vec<Vec<String>> = groups
        .iter()
        .map(|g| vec![g.group.clone(), opt_text(g.comment.as_deref())])
        .collect();
    write_output(out, cfg.output, &["GROUP", "COMMENT"], rows, &groups)
}

async fn run_groups_create(
    name: &str,
    comment: Option<&str>,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "security group name must not be empty".to_string(),
        ));
    }
    let name_owned = trimmed.to_string();
    let comment_owned = comment.map(ToString::to_string);
    run_cluster_write_op(cfg, |client| {
        let name_owned = name_owned.clone();
        let comment_owned = comment_owned.clone();
        async move {
            client
                .create_security_group(&name_owned, comment_owned.as_deref())
                .await
        }
    })
    .await?;
    render_firewall_action("cluster", "group", trimmed, "created", cfg.output, out)
}

async fn run_groups_rm(name: &str, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "security group name must not be empty".to_string(),
        ));
    }
    let name_owned = trimmed.to_string();
    run_cluster_write_op(cfg, |client| {
        let name_owned = name_owned.clone();
        async move { client.delete_security_group(&name_owned).await }
    })
    .await?;
    render_firewall_action("cluster", "group", trimmed, "deleted", cfg.output, out)
}

async fn run_group_rules_ls(group: &str, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let trimmed = group.trim().to_string();
    let mut rules = run_cluster_op(cfg, |client| {
        let trimmed = trimmed.clone();
        async move { client.get_security_group_rules(&trimmed).await }
    })
    .await?;
    rules.sort_by_key(|r| r.pos.unwrap_or(u64::MAX));
    render_firewall_rules(&rules, cfg.output, out)
}

async fn run_group_rules_add(
    group: &str,
    rule_args: FirewallRulePayloadArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = group.trim();
    let payload = build_firewall_rule_payload(&rule_args)?;
    let group_owned = trimmed.to_string();
    run_cluster_write_op(cfg, |client| {
        let group_owned = group_owned.clone();
        let payload = payload.clone();
        async move { client.add_security_group_rule(&group_owned, &payload).await }
    })
    .await?;
    let desc = format!(
        "{trimmed}/{}:{}",
        rule_args.direction.trim(),
        rule_args.action.trim()
    );
    render_firewall_action("cluster", "group-rule", &desc, "added", cfg.output, out)
}

async fn run_group_rules_rm(
    group: &str,
    pos: u64,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = group.trim();
    let group_owned = trimmed.to_string();
    run_cluster_write_op(cfg, |client| {
        let group_owned = group_owned.clone();
        async move { client.delete_security_group_rule(&group_owned, pos).await }
    })
    .await?;
    let desc = format!("{trimmed}/{pos}");
    render_firewall_action("cluster", "group-rule", &desc, "deleted", cfg.output, out)
}

async fn run_options_get(
    target: FirewallTargetArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target = resolve_firewall_target(&target, cfg, None).await?;
    let opts = target
        .run(cfg, |client| {
            let base_path = target.base_path.clone();
            async move { client.get_firewall_options(&base_path).await }
        })
        .await?;
    let mut rows = Vec::new();
    if let Some(obj) = opts.as_object() {
        let mut keys: Vec<&String> = obj.keys().collect();
        keys.sort();
        for k in keys {
            let v = match &obj[k] {
                Value::Null => "-".to_string(),
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            rows.push(vec![target.label.clone(), k.clone(), v]);
        }
    }
    write_output(out, cfg.output, &["SCOPE", "KEY", "VALUE"], rows, &opts)
}

pub(crate) fn build_firewall_options_payload(args: &FirewallOptionsSetArgs) -> Result<Value> {
    let mut map = Map::new();
    if let Some(b) = args.enable {
        map.insert("enable".to_string(), Value::from(u8::from(b)));
    }
    if let Some(v) = args
        .policy_in
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("policy_in".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .policy_out
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("policy_out".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .policy_forward
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("policy_forward".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .log_ratelimit
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("log_ratelimit".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .log_level_in
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("log_level_in".to_string(), Value::String(v.to_string()));
    }
    if let Some(v) = args
        .log_level_out
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("log_level_out".to_string(), Value::String(v.to_string()));
    }
    if let Some(b) = args.dhcp {
        map.insert("dhcp".to_string(), Value::from(u8::from(b)));
    }
    if let Some(b) = args.ndp {
        map.insert("ndp".to_string(), Value::from(u8::from(b)));
    }
    if let Some(b) = args.radv {
        map.insert("radv".to_string(), Value::from(u8::from(b)));
    }
    if let Some(b) = args.macfilter {
        map.insert("macfilter".to_string(), Value::from(u8::from(b)));
    }
    if let Some(b) = args.ipfilter {
        map.insert("ipfilter".to_string(), Value::from(u8::from(b)));
    }
    if let Some(b) = args.ebtables {
        map.insert("ebtables".to_string(), Value::from(u8::from(b)));
    }
    if let Some(v) = args
        .delete
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("delete".to_string(), Value::String(v.to_string()));
    }
    insert_extra_json_pairs(&args.set, &mut map)?;
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "firewall options set requires at least one option flag or --set KEY=VAL".to_string(),
        ));
    }
    Ok(Value::Object(map))
}

async fn run_options_set(
    args: FirewallOptionsSetArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_firewall_options_payload(&args)?;
    let target = resolve_firewall_target(&args.target, cfg, None).await?;
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let payload = payload.clone();
            async move { client.set_firewall_options(&base_path, &payload).await }
        })
        .await?;
    render_firewall_action(
        &target.label,
        "options",
        "firewall",
        "updated",
        cfg.output,
        out,
    )
}

async fn run_ipset_ls(
    target: FirewallTargetArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let target = resolve_firewall_target(&target, cfg, Some("ipset")).await?;
    let mut sets = target
        .run(cfg, |client| {
            let base_path = target.base_path.clone();
            async move { client.get_firewall_ipsets(&base_path).await }
        })
        .await?;
    sets.sort_by(|a, b| a.name.cmp(&b.name));
    let rows: Vec<Vec<String>> = sets
        .iter()
        .map(|s| {
            vec![
                s.name.clone(),
                opt_text(s.comment.as_deref()),
                opt_text(s.digest.as_deref()),
            ]
        })
        .collect();
    write_output(out, cfg.output, &["NAME", "COMMENT", "DIGEST"], rows, &sets)
}

async fn run_ipset_create(
    args: crate::cli::FirewallIpsetCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "IP set name must not be empty".to_string(),
        ));
    }
    let target = resolve_firewall_target(&args.target, cfg, Some("ipset")).await?;
    let mut map = Map::new();
    map.insert("name".to_string(), Value::String(name.to_string()));
    if let Some(c) = args.comment {
        map.insert("comment".to_string(), Value::String(c));
    }
    let payload = Value::Object(map);
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let payload = payload.clone();
            async move { client.create_firewall_ipset(&base_path, &payload).await }
        })
        .await?;
    render_firewall_action(&target.label, "ipset", name, "created", cfg.output, out)
}

async fn run_ipset_rm(
    args: crate::cli::FirewallIpsetRmArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "IP set name must not be empty".to_string(),
        ));
    }
    if !args.force {
        return Err(PvectlError::InvalidInput(
            "firewall ipset rm requires --force/--yes to confirm deletion".to_string(),
        ));
    }
    let target = resolve_firewall_target(&args.target, cfg, Some("ipset")).await?;
    let name_owned = name.to_string();
    let force_referenced = args.force_referenced;
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let name_owned = name_owned.clone();
            async move {
                client
                    .delete_firewall_ipset(&base_path, &name_owned, force_referenced)
                    .await
            }
        })
        .await?;
    render_firewall_action(&target.label, "ipset", name, "deleted", cfg.output, out)
}

async fn run_ipset_entries(
    args: crate::cli::FirewallIpsetEntriesArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "IP set name must not be empty".to_string(),
        ));
    }
    let target = resolve_firewall_target(&args.target, cfg, Some("ipset")).await?;
    let name_owned = name.to_string();
    let mut entries = target
        .run(cfg, |client| {
            let base_path = target.base_path.clone();
            let name_owned = name_owned.clone();
            async move {
                client
                    .get_firewall_ipset_entries(&base_path, &name_owned)
                    .await
            }
        })
        .await?;
    entries.sort_by(|a, b| a.cidr.cmp(&b.cidr));
    let rows: Vec<Vec<String>> = entries
        .iter()
        .map(|e| {
            vec![
                e.cidr.clone(),
                e.nomatch
                    .map(|b| if b { "yes" } else { "no" }.to_string())
                    .unwrap_or_else(|| "no".to_string()),
                opt_text(e.comment.as_deref()),
            ]
        })
        .collect();
    write_output(
        out,
        cfg.output,
        &["CIDR", "NOMATCH", "COMMENT"],
        rows,
        &entries,
    )
}

async fn run_ipset_add_entry(
    args: crate::cli::FirewallIpsetAddEntryArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    let cidr = args.cidr.trim();
    if name.is_empty() || cidr.is_empty() {
        return Err(PvectlError::InvalidInput(
            "IP set name and CIDR must not be empty".to_string(),
        ));
    }
    let target = resolve_firewall_target(&args.target, cfg, Some("ipset")).await?;
    let mut map = Map::new();
    map.insert("cidr".to_string(), Value::String(cidr.to_string()));
    if args.nomatch {
        map.insert("nomatch".to_string(), Value::from(1));
    }
    if let Some(c) = args.comment {
        map.insert("comment".to_string(), Value::String(c));
    }
    let payload = Value::Object(map);
    let name_owned = name.to_string();
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let name_owned = name_owned.clone();
            let payload = payload.clone();
            async move {
                client
                    .add_firewall_ipset_entry(&base_path, &name_owned, &payload)
                    .await
            }
        })
        .await?;
    let desc = format!("{name}/{cidr}");
    render_firewall_action(
        &target.label,
        "ipset-entry",
        &desc,
        "added",
        cfg.output,
        out,
    )
}

async fn run_ipset_rm_entry(
    args: crate::cli::FirewallIpsetRmEntryArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    let cidr = args.cidr.trim();
    if name.is_empty() || cidr.is_empty() {
        return Err(PvectlError::InvalidInput(
            "IP set name and CIDR must not be empty".to_string(),
        ));
    }
    let target = resolve_firewall_target(&args.target, cfg, Some("ipset")).await?;
    let name_owned = name.to_string();
    let cidr_owned = cidr.to_string();
    target
        .run_write(cfg, |client| {
            let base_path = target.base_path.clone();
            let name_owned = name_owned.clone();
            let cidr_owned = cidr_owned.clone();
            async move {
                client
                    .delete_firewall_ipset_entry(&base_path, &name_owned, &cidr_owned)
                    .await
            }
        })
        .await?;
    let desc = format!("{name}/{cidr}");
    render_firewall_action(
        &target.label,
        "ipset-entry",
        &desc,
        "deleted",
        cfg.output,
        out,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_firewall_rule_payload() {
        let args = FirewallRulePayloadArgs {
            direction: "in".to_string(),
            action: "ACCEPT".to_string(),
            enable: Some(true),
            proto: Some("tcp".to_string()),
            source: Some("10.0.0.0/8".to_string()),
            dest: None,
            sport: None,
            dport: Some("22".to_string()),
            iface: Some("vmbr0".to_string()),
            macro_name: None,
            log: Some("info".to_string()),
            comment: Some("allow ssh".to_string()),
            pos: Some(0),
            extra: vec![],
        };
        let payload = build_firewall_rule_payload(&args).unwrap();
        assert_eq!(payload["type"], "in");
        assert_eq!(payload["action"], "ACCEPT");
        assert_eq!(payload["enable"], 1);
        assert_eq!(payload["proto"], "tcp");
        assert_eq!(payload["dport"], "22");
        assert_eq!(payload["pos"], 0);
    }

    #[test]
    fn test_build_firewall_rule_payload_validation() {
        let bad_dir = FirewallRulePayloadArgs {
            direction: "  ".to_string(),
            action: "ACCEPT".to_string(),
            enable: None,
            proto: None,
            source: None,
            dest: None,
            sport: None,
            dport: None,
            iface: None,
            macro_name: None,
            log: None,
            comment: None,
            pos: None,
            extra: vec![],
        };
        assert!(build_firewall_rule_payload(&bad_dir).is_err());
    }

    #[test]
    fn test_build_firewall_options_payload() {
        let opts = build_firewall_options_payload(&FirewallOptionsSetArgs {
            target: FirewallTargetArgs::default(),
            enable: Some(true),
            policy_in: Some("DROP".into()),
            policy_out: Some("ACCEPT".into()),
            policy_forward: None,
            log_ratelimit: None,
            log_level_in: Some("info".into()),
            log_level_out: None,
            dhcp: None,
            ndp: None,
            radv: None,
            macfilter: Some(false),
            ipfilter: None,
            ebtables: None,
            delete: None,
            set: vec!["nf_conntrack_max=65536".into()],
        })
        .unwrap();
        assert_eq!(opts["enable"], 1);
        assert_eq!(opts["policy_in"], "DROP");
        assert_eq!(opts["policy_out"], "ACCEPT");
        assert_eq!(opts["macfilter"], 0);
        assert_eq!(opts["nf_conntrack_max"], "65536");

        assert!(build_firewall_options_payload(&FirewallOptionsSetArgs {
            target: FirewallTargetArgs::default(),
            enable: None,
            policy_in: None,
            policy_out: None,
            policy_forward: None,
            log_ratelimit: None,
            log_level_in: None,
            log_level_out: None,
            dhcp: None,
            ndp: None,
            radv: None,
            macfilter: None,
            ipfilter: None,
            ebtables: None,
            delete: None,
            set: vec![],
        })
        .is_err());
    }
}
