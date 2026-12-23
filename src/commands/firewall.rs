use std::io::Write;
use std::sync::Arc;

use chrono::Local;
use futures::future::join_all;
use serde::Serialize;
use serde_json::{Map, Value};
use tokio::sync::Semaphore;

use crate::cli::{
    AllClustersArgs, FirewallAliasesCommands, FirewallArgs, FirewallCommands,
    FirewallGroupRulesCommands, FirewallGroupsCommands, FirewallIpsetCommands, FirewallLogArgs,
    FirewallOptionsCommands, FirewallOptionsSetArgs, FirewallReadTargetArgs,
    FirewallRulePayloadArgs, FirewallRulesCommands, FirewallScope, FirewallTargetArgs,
};
use crate::commands::node::{
    insert_extra_json_pairs, opt_text, resolve_journal_timestamp, resolve_node_filter,
    resolve_single_node,
};
use crate::commands::{
    emit_warnings, ensure_all_compatible, require_force, run_cluster_list_op, run_cluster_write_op,
};
use crate::config::{resolve_alias, select_nodes, OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};
use crate::pve::client::ProxmoxClient;
use crate::pve::models::{FirewallRule, LogEntry};
use crate::pve::{try_fast_path_guest, MultiNodeCoordinator, TargetResolveOptions};

/// Dispatch `pvectl firewall` subcommands.
pub async fn run(args: FirewallArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        FirewallCommands::Rules(rules_args) => {
            match rules_args
                .command
                .unwrap_or_else(|| FirewallRulesCommands::Ls(FirewallReadTargetArgs::default()))
            {
                FirewallRulesCommands::Ls(read_args) => {
                    run_rules_ls(read_args.target, rules_args.all || read_args.all, cfg, out).await
                }
                FirewallRulesCommands::Add(add_args) => {
                    if rules_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall rules ls`".to_string(),
                        ));
                    }
                    run_rules_add(*add_args, cfg, out).await
                }
                FirewallRulesCommands::Rm(rm_args) => {
                    if rules_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall rules ls`".to_string(),
                        ));
                    }
                    run_rules_rm(rm_args, cfg, out).await
                }
            }
        }
        FirewallCommands::Aliases(alias_args) => {
            match alias_args
                .command
                .unwrap_or_else(|| FirewallAliasesCommands::Ls(FirewallReadTargetArgs::default()))
            {
                FirewallAliasesCommands::Ls(read_args) => {
                    run_aliases_ls(read_args.target, alias_args.all || read_args.all, cfg, out)
                        .await
                }
                FirewallAliasesCommands::Create(create_args) => {
                    if alias_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall aliases ls`".to_string(),
                        ));
                    }
                    run_aliases_create(create_args, cfg, out).await
                }
                FirewallAliasesCommands::Update(update_args) => {
                    if alias_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall aliases ls`".to_string(),
                        ));
                    }
                    run_aliases_update(update_args, cfg, out).await
                }
                FirewallAliasesCommands::Rm(rm_args) => {
                    if alias_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall aliases ls`".to_string(),
                        ));
                    }
                    run_aliases_rm(rm_args, cfg, out).await
                }
            }
        }
        FirewallCommands::Groups(group_args) => {
            match group_args
                .command
                .unwrap_or_else(|| FirewallGroupsCommands::Ls(AllClustersArgs::default()))
            {
                FirewallGroupsCommands::Ls(ls_args) => {
                    run_groups_ls(group_args.all || ls_args.all, cfg, out).await
                }
                FirewallGroupsCommands::Create { name, comment } => {
                    if group_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall groups ls` and `firewall groups rules ls`"
                                .to_string(),
                        ));
                    }
                    run_groups_create(&name, comment.as_deref(), cfg, out).await
                }
                FirewallGroupsCommands::Rm { name, force } => {
                    if group_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall groups ls` and `firewall groups rules ls`"
                                .to_string(),
                        ));
                    }
                    run_groups_rm(&name, force, cfg, out).await
                }
                FirewallGroupsCommands::Rules(gr_args) => {
                    let group = gr_args.group;
                    match gr_args.command.unwrap_or_else(|| {
                        FirewallGroupRulesCommands::Ls(AllClustersArgs::default())
                    }) {
                        FirewallGroupRulesCommands::Ls(ls_args) => {
                            run_group_rules_ls(
                                &group,
                                group_args.all || gr_args.all || ls_args.all,
                                cfg,
                                out,
                            )
                            .await
                        }
                        FirewallGroupRulesCommands::Add(rule_args) => {
                            if group_args.all || gr_args.all {
                                return Err(PvectlError::InvalidInput(
                                    "--all is only supported for `firewall groups ls` and `firewall groups rules ls`"
                                        .to_string(),
                                ));
                            }
                            run_group_rules_add(&group, *rule_args, cfg, out).await
                        }
                        FirewallGroupRulesCommands::Rm { pos, force } => {
                            if group_args.all || gr_args.all {
                                return Err(PvectlError::InvalidInput(
                                    "--all is only supported for `firewall groups ls` and `firewall groups rules ls`"
                                        .to_string(),
                                ));
                            }
                            run_group_rules_rm(&group, pos, force, cfg, out).await
                        }
                    }
                }
            }
        }
        FirewallCommands::Options(opt_args) => {
            match opt_args
                .command
                .unwrap_or_else(|| FirewallOptionsCommands::Get(FirewallReadTargetArgs::default()))
            {
                FirewallOptionsCommands::Get(read_args) => {
                    run_options_get(read_args.target, opt_args.all || read_args.all, cfg, out).await
                }
                FirewallOptionsCommands::Set(set_args) => {
                    if opt_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall options get`".to_string(),
                        ));
                    }
                    run_options_set(*set_args, cfg, out).await
                }
            }
        }
        FirewallCommands::Ipset(ipset_args) => {
            match ipset_args
                .command
                .unwrap_or_else(|| FirewallIpsetCommands::Ls(FirewallReadTargetArgs::default()))
            {
                FirewallIpsetCommands::Ls(read_args) => {
                    run_ipset_ls(read_args.target, ipset_args.all || read_args.all, cfg, out).await
                }
                FirewallIpsetCommands::Create(create_args) => {
                    if ipset_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall ipset ls` and `firewall ipset entries`"
                                .to_string(),
                        ));
                    }
                    run_ipset_create(create_args, cfg, out).await
                }
                FirewallIpsetCommands::Rm(rm_args) => {
                    if ipset_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall ipset ls` and `firewall ipset entries`"
                                .to_string(),
                        ));
                    }
                    run_ipset_rm(rm_args, cfg, out).await
                }
                FirewallIpsetCommands::Entries(ent_args) => {
                    run_ipset_entries(ent_args, ipset_args.all, cfg, out).await
                }
                FirewallIpsetCommands::AddEntry(add_args) => {
                    if ipset_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall ipset ls` and `firewall ipset entries`"
                                .to_string(),
                        ));
                    }
                    run_ipset_add_entry(add_args, cfg, out).await
                }
                FirewallIpsetCommands::RmEntry(rm_args) => {
                    if ipset_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `firewall ipset ls` and `firewall ipset entries`"
                                .to_string(),
                        ));
                    }
                    run_ipset_rm_entry(rm_args, cfg, out).await
                }
            }
        }
        FirewallCommands::Log(log_args) => run_log(log_args, cfg, out).await,
    }
}

fn validate_firewall_all(
    all: bool,
    target: &FirewallTargetArgs,
    cfg: &ResolvedConfig,
) -> Result<()> {
    ensure_all_compatible(all, cfg)?;
    if all && target.scope == Some(FirewallScope::Node) {
        return Err(PvectlError::InvalidInput(
            "--all is only supported for cluster-scoped firewall reads (cannot combine with --scope node)"
                .to_string(),
        ));
    }
    if all && (target.guest.is_some() || target.guest_type.is_some()) {
        return Err(PvectlError::InvalidInput(
            "--all is only supported for cluster-scoped firewall reads (cannot combine with --guest)"
                .to_string(),
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
struct FirewallLogLine {
    node: String,
    n: u64,
    t: String,
}

async fn run_log(args: FirewallLogArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    if args.all {
        ensure_all_compatible(true, cfg)?;
        if args.node.is_some() {
            return Err(PvectlError::InvalidInput(
                "cannot specify both node and --all".to_string(),
            ));
        }
    }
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

    let node_filter = resolve_node_filter(cfg, args.node.as_deref())?;
    let nodes = select_nodes(cfg, node_filter)?;
    let coord = MultiNodeCoordinator::from_config(cfg);
    let sem = Arc::new(Semaphore::new(cfg.concurrency.max(1)));
    let params_ref = &params;

    let tasks = nodes.into_iter().map(|node_cfg| {
        let sem = Arc::clone(&sem);
        let node_cfg = node_cfg.clone();
        let coord = &coord;
        async move {
            let _permit = sem.acquire().await.ok();
            let client = coord.client_for_node(&node_cfg)?;
            let entries = client.get_firewall_log(&node_cfg.name, params_ref).await?;
            Ok::<(String, Vec<LogEntry>), PvectlError>((node_cfg.name, entries))
        }
    });

    let results = join_all(tasks).await;
    let mut succeeded = 0usize;
    let mut lines: Vec<FirewallLogLine> = Vec::new();
    let mut errors: Vec<PvectlError> = Vec::new();
    for res in results {
        match res {
            Ok((node, entries)) => {
                succeeded += 1;
                for e in entries {
                    lines.push(FirewallLogLine {
                        node: node.clone(),
                        n: e.n,
                        t: e.t,
                    });
                }
            }
            Err(e) => errors.push(e),
        }
    }
    if succeeded == 0 && !errors.is_empty() {
        return Err(errors.remove(0));
    }
    for err in errors {
        eprintln!("warning: {err}");
    }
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
            None => crate::commands::run_cluster_op(cfg, op).await,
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
    show_cluster: bool,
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
            let mut row = vec![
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
            ];
            if show_cluster {
                row.insert(0, opt_text(r.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if show_cluster {
        &[
            "CLUSTER", "POS", "TYPE", "ACTION", "ENABLE", "PROTO", "SOURCE", "DEST", "DPORT",
            "MACRO", "COMMENT",
        ]
    } else {
        &[
            "POS", "TYPE", "ACTION", "ENABLE", "PROTO", "SOURCE", "DEST", "DPORT", "MACRO",
            "COMMENT",
        ]
    };
    write_output(out, format, headers, rows, &rules)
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
    all: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if all {
        validate_firewall_all(true, &target, cfg)?;
        let mut rules = run_cluster_list_op(
            true,
            cfg,
            |client| async move { client.get_firewall_rules("cluster/firewall").await },
            |r| {
                (
                    r.pos,
                    r.rule_type.clone(),
                    r.action.clone(),
                    r.comment.clone(),
                )
            },
            |r, label| r.cluster = Some(label),
        )
        .await?;
        rules.sort_by(|a, b| {
            a.cluster
                .cmp(&b.cluster)
                .then_with(|| a.pos.unwrap_or(u64::MAX).cmp(&b.pos.unwrap_or(u64::MAX)))
        });
        return render_firewall_rules(&rules, true, cfg.output, out);
    }
    let target = resolve_firewall_target(&target, cfg, None).await?;
    let mut rules = target
        .run(cfg, |client| {
            let base_path = target.base_path.clone();
            async move { client.get_firewall_rules(&base_path).await }
        })
        .await?;
    rules.sort_by_key(|r| r.pos.unwrap_or(u64::MAX));
    render_firewall_rules(&rules, false, cfg.output, out)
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
    require_force(args.force, "firewall rules rm")?;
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
    all: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if all {
        validate_firewall_all(true, &target, cfg)?;
        let mut aliases = run_cluster_list_op(
            true,
            cfg,
            |client| async move { client.get_firewall_aliases("cluster/firewall").await },
            |a| a.name.clone(),
            |a, label| a.cluster = Some(label),
        )
        .await?;
        aliases.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.name.cmp(&b.name)));
        let rows: Vec<Vec<String>> = aliases
            .iter()
            .map(|a| {
                vec![
                    opt_text(a.cluster.as_deref()),
                    a.name.clone(),
                    a.cidr.clone(),
                    opt_text(a.comment.as_deref()),
                ]
            })
            .collect();
        return write_output(
            out,
            cfg.output,
            &["CLUSTER", "NAME", "CIDR", "COMMENT"],
            rows,
            &aliases,
        );
    }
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
    require_force(args.force, "firewall aliases rm")?;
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

async fn run_groups_ls(all: bool, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let mut groups = run_cluster_list_op(
        all,
        cfg,
        |client| async move { client.get_security_groups().await },
        |g| g.group.clone(),
        |g, label| g.cluster = Some(label),
    )
    .await?;
    groups.sort_by(|a, b| {
        a.cluster
            .cmp(&b.cluster)
            .then_with(|| a.group.cmp(&b.group))
    });
    let rows: Vec<Vec<String>> = groups
        .iter()
        .map(|g| {
            let mut row = vec![g.group.clone(), opt_text(g.comment.as_deref())];
            if all {
                row.insert(0, opt_text(g.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if all {
        &["CLUSTER", "GROUP", "COMMENT"]
    } else {
        &["GROUP", "COMMENT"]
    };
    write_output(out, cfg.output, headers, rows, &groups)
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

async fn run_groups_rm(
    name: &str,
    force: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "security group name must not be empty".to_string(),
        ));
    }
    require_force(force, "firewall groups rm")?;
    let name_owned = trimmed.to_string();
    run_cluster_write_op(cfg, |client| {
        let name_owned = name_owned.clone();
        async move { client.delete_security_group(&name_owned).await }
    })
    .await?;
    render_firewall_action("cluster", "group", trimmed, "deleted", cfg.output, out)
}

async fn run_group_rules_ls(
    group: &str,
    all: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = group.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "security group name must not be empty".to_string(),
        ));
    }
    let group_owned = trimmed.to_string();
    let mut rules = run_cluster_list_op(
        all,
        cfg,
        |client| {
            let group_owned = group_owned.clone();
            async move { client.get_security_group_rules(&group_owned).await }
        },
        |r| {
            (
                r.pos,
                r.rule_type.clone(),
                r.action.clone(),
                r.comment.clone(),
            )
        },
        |r, label| r.cluster = Some(label),
    )
    .await?;
    rules.sort_by(|a, b| {
        a.cluster
            .cmp(&b.cluster)
            .then_with(|| a.pos.unwrap_or(u64::MAX).cmp(&b.pos.unwrap_or(u64::MAX)))
    });
    render_firewall_rules(&rules, all, cfg.output, out)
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
    force: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    require_force(force, "firewall groups rules rm")?;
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
    all: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if all {
        validate_firewall_all(true, &target, cfg)?;
        let coord = MultiNodeCoordinator::from_config(cfg);
        let (batches, warnings) = coord
            .fanout_clusters(cfg, |client, _| async move {
                client.get_firewall_options("cluster/firewall").await
            })
            .await?;
        emit_warnings(&warnings);
        let mut items: Vec<_> = batches.into_iter().collect();
        items.sort_by(|a, b| a.0.label.cmp(&b.0.label));
        let mut rows = Vec::new();
        let mut json_items = Vec::new();
        for (target, opts) in items {
            if let Some(obj) = opts.as_object() {
                let mut keys: Vec<&String> = obj.keys().collect();
                keys.sort();
                for k in keys {
                    let v = match &obj[k] {
                        Value::Null => "-".to_string(),
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    rows.push(vec![
                        target.label.clone(),
                        "cluster".to_string(),
                        k.clone(),
                        v,
                    ]);
                }
            }
            let attached = match opts {
                Value::Object(mut map) => {
                    map.insert("cluster".to_string(), Value::String(target.label));
                    Value::Object(map)
                }
                other => serde_json::json!({ "cluster": target.label, "value": other }),
            };
            json_items.push(attached);
        }
        return write_output(
            out,
            cfg.output,
            &["CLUSTER", "SCOPE", "KEY", "VALUE"],
            rows,
            &json_items,
        );
    }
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
    all: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    if all {
        validate_firewall_all(true, &target, cfg)?;
        let mut sets = run_cluster_list_op(
            true,
            cfg,
            |client| async move { client.get_firewall_ipsets("cluster/firewall").await },
            |s| s.name.clone(),
            |s, label| s.cluster = Some(label),
        )
        .await?;
        sets.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.name.cmp(&b.name)));
        let rows: Vec<Vec<String>> = sets
            .iter()
            .map(|s| {
                vec![
                    opt_text(s.cluster.as_deref()),
                    s.name.clone(),
                    opt_text(s.comment.as_deref()),
                    opt_text(s.digest.as_deref()),
                ]
            })
            .collect();
        return write_output(
            out,
            cfg.output,
            &["CLUSTER", "NAME", "COMMENT", "DIGEST"],
            rows,
            &sets,
        );
    }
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
    parent_all: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(PvectlError::InvalidInput(
            "IP set name must not be empty".to_string(),
        ));
    }
    let all = parent_all || args.all;
    if all {
        validate_firewall_all(true, &args.target, cfg)?;
        let name_owned = name.to_string();
        let mut entries = run_cluster_list_op(
            true,
            cfg,
            |client| {
                let name_owned = name_owned.clone();
                async move {
                    client
                        .get_firewall_ipset_entries("cluster/firewall", &name_owned)
                        .await
                }
            },
            |e| (e.cidr.clone(), e.nomatch),
            |e, label| e.cluster = Some(label),
        )
        .await?;
        entries.sort_by(|a, b| a.cluster.cmp(&b.cluster).then_with(|| a.cidr.cmp(&b.cidr)));
        let rows: Vec<Vec<String>> = entries
            .iter()
            .map(|e| {
                vec![
                    opt_text(e.cluster.as_deref()),
                    e.cidr.clone(),
                    e.nomatch
                        .map(|b| if b { "yes" } else { "no" }.to_string())
                        .unwrap_or_else(|| "no".to_string()),
                    opt_text(e.comment.as_deref()),
                ]
            })
            .collect();
        return write_output(
            out,
            cfg.output,
            &["CLUSTER", "CIDR", "NOMATCH", "COMMENT"],
            rows,
            &entries,
        );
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
    require_force(args.force, "firewall ipset rm-entry")?;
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
