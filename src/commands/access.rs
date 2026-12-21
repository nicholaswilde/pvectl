use std::io::Write;

use serde::Serialize;
use serde_json::{Map, Value};

use chrono::DateTime;

use crate::cli::{
    AccessAclSetArgs, AccessAclsCommands, AccessArgs, AccessCommands, AccessDomainSyncArgs,
    AccessDomainsCommands, AccessGroupsCommands, AccessRoleCreateArgs, AccessRoleUpdateArgs,
    AccessRolesCommands, AccessTokenCommands, AccessTokenCreateArgs, AccessUserCreateArgs,
    AccessUsersCommands, AllClustersArgs,
};
use crate::commands::node::{insert_extra_json_pairs, opt_text};
use crate::commands::{
    require_force, resolve_secret_input, run_cluster_list_op, run_cluster_write_op,
};
use crate::config::{OutputFormat, ResolvedConfig};
use crate::error::{PvectlError, Result};
use crate::output::{style_status, write_output};

/// Dispatch `pvectl access` subcommands.
pub async fn run(args: AccessArgs, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    match args.command {
        AccessCommands::Users(u_args) => {
            match u_args
                .command
                .unwrap_or_else(|| AccessUsersCommands::Ls(AllClustersArgs::default()))
            {
                AccessUsersCommands::Ls(ls_args) => {
                    run_users_ls(u_args.all || ls_args.all, cfg, out).await
                }
                AccessUsersCommands::Create(create_args) => {
                    if u_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access users ls`".to_string(),
                        ));
                    }
                    run_users_create(*create_args, cfg, out).await
                }
                AccessUsersCommands::Rm { userid, force } => {
                    if u_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access users ls`".to_string(),
                        ));
                    }
                    run_users_rm(&userid, force, cfg, out).await
                }
            }
        }
        AccessCommands::Roles(r_args) => {
            match r_args
                .command
                .unwrap_or_else(|| AccessRolesCommands::Ls(AllClustersArgs::default()))
            {
                AccessRolesCommands::Ls(ls_args) => {
                    run_roles_ls(r_args.all || ls_args.all, cfg, out).await
                }
                AccessRolesCommands::Create(create_args) => {
                    if r_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access roles ls`".to_string(),
                        ));
                    }
                    run_roles_create(create_args, cfg, out).await
                }
                AccessRolesCommands::Update(update_args) => {
                    if r_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access roles ls`".to_string(),
                        ));
                    }
                    run_roles_update(update_args, cfg, out).await
                }
                AccessRolesCommands::Rm { roleid, force } => {
                    if r_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access roles ls`".to_string(),
                        ));
                    }
                    run_roles_rm(&roleid, force, cfg, out).await
                }
            }
        }
        AccessCommands::Acls(a_args) => {
            match a_args
                .command
                .unwrap_or_else(|| AccessAclsCommands::Ls(AllClustersArgs::default()))
            {
                AccessAclsCommands::Ls(ls_args) => {
                    run_acls_ls(a_args.all || ls_args.all, cfg, out).await
                }
                AccessAclsCommands::Set(set_args) => {
                    if a_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access acls ls`".to_string(),
                        ));
                    }
                    run_acls_set(set_args, cfg, out).await
                }
            }
        }
        AccessCommands::Token(t_args) => match t_args.command {
            AccessTokenCommands::Ls { userid, all } => run_token_ls(&userid, all, cfg, out).await,
            AccessTokenCommands::Create(create_args) => {
                run_token_create(create_args, cfg, out).await
            }
            AccessTokenCommands::Rm {
                userid,
                tokenid,
                force,
            } => run_token_rm(&userid, &tokenid, force, cfg, out).await,
        },
        AccessCommands::Groups(g_args) => {
            match g_args
                .command
                .unwrap_or_else(|| AccessGroupsCommands::Ls(AllClustersArgs::default()))
            {
                AccessGroupsCommands::Ls(ls_args) => {
                    run_groups_ls(g_args.all || ls_args.all, cfg, out).await
                }
                AccessGroupsCommands::Create { groupid, comment } => {
                    if g_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access groups ls`".to_string(),
                        ));
                    }
                    run_groups_create(&groupid, comment.as_deref(), cfg, out).await
                }
                AccessGroupsCommands::Update { groupid, comment } => {
                    if g_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access groups ls`".to_string(),
                        ));
                    }
                    run_groups_update(&groupid, comment.as_deref(), cfg, out).await
                }
                AccessGroupsCommands::Rm { groupid, force } => {
                    if g_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access groups ls`".to_string(),
                        ));
                    }
                    run_groups_rm(&groupid, force, cfg, out).await
                }
            }
        }
        AccessCommands::Domains(d_args) => {
            match d_args
                .command
                .unwrap_or_else(|| AccessDomainsCommands::Ls(AllClustersArgs::default()))
            {
                AccessDomainsCommands::Ls(ls_args) => {
                    run_domains_ls(d_args.all || ls_args.all, cfg, out).await
                }
                AccessDomainsCommands::Sync(sync_args) => {
                    if d_args.all {
                        return Err(PvectlError::InvalidInput(
                            "--all is only supported for `access domains ls`".to_string(),
                        ));
                    }
                    run_domains_sync(sync_args, cfg, out).await
                }
            }
        }
    }
}

fn render_access_action(
    resource: &str,
    id: &str,
    action: &str,
    detail: Option<&str>,
    format: OutputFormat,
    out: &mut dyn Write,
) -> Result<()> {
    #[derive(Serialize)]
    struct AccessActionResult {
        resource: String,
        id: String,
        action: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    }
    let res = AccessActionResult {
        resource: resource.to_string(),
        id: id.to_string(),
        action: action.to_string(),
        detail: detail.map(ToString::to_string),
    };
    let rows = vec![vec![
        res.resource.clone(),
        res.id.clone(),
        res.action.clone(),
        detail.unwrap_or("-").to_string(),
    ]];
    write_output(
        out,
        format,
        &["RESOURCE", "ID", "ACTION", "DETAIL"],
        rows,
        &res,
    )
}

async fn run_users_ls(all: bool, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let mut users = run_cluster_list_op(
        all,
        cfg,
        |client| async move { client.get_users().await },
        |u| u.userid.clone(),
        |u, label| u.cluster = Some(label),
    )
    .await?;
    users.sort_by(|a, b| {
        a.cluster
            .cmp(&b.cluster)
            .then_with(|| a.userid.cmp(&b.userid))
    });
    let rows: Vec<Vec<String>> = users
        .iter()
        .map(|u| {
            let enable_col = match u.enable {
                Some(true) => {
                    if cfg.output == OutputFormat::Table {
                        style_status("ok")
                    } else {
                        "yes".to_string()
                    }
                }
                Some(false) => {
                    if cfg.output == OutputFormat::Table {
                        style_status("disabled")
                    } else {
                        "no".to_string()
                    }
                }
                None => "-".to_string(),
            };
            let full_name = match (u.firstname.as_deref(), u.lastname.as_deref()) {
                (Some(f), Some(l)) if !f.is_empty() && !l.is_empty() => format!("{f} {l}"),
                (Some(f), _) if !f.is_empty() => f.to_string(),
                (_, Some(l)) if !l.is_empty() => l.to_string(),
                _ => "-".to_string(),
            };
            let mut row = vec![
                u.userid.clone(),
                enable_col,
                full_name,
                opt_text(u.email.as_deref()),
                opt_text(u.groups.as_deref()),
                opt_text(u.comment.as_deref()),
            ];
            if all {
                row.insert(0, opt_text(u.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if all {
        &[
            "CLUSTER", "USERID", "ENABLE", "NAME", "EMAIL", "GROUPS", "COMMENT",
        ]
    } else {
        &["USERID", "ENABLE", "NAME", "EMAIL", "GROUPS", "COMMENT"]
    };
    write_output(out, cfg.output, headers, rows, &users)
}

pub(crate) fn build_user_create_payload(args: &AccessUserCreateArgs) -> Result<Value> {
    let userid = args.userid.trim();
    if userid.is_empty() {
        return Err(PvectlError::InvalidInput(
            "userid must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("userid".to_string(), Value::String(userid.to_string()));
    if let Some(pw) = resolve_secret_input(
        args.password.as_deref(),
        args.password_env.as_deref(),
        args.password_cmd.as_deref(),
        "password",
    )? {
        map.insert("password".to_string(), Value::String(pw));
    }
    if let Some(v) = &args.email {
        map.insert("email".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.firstname {
        map.insert("firstname".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.lastname {
        map.insert("lastname".to_string(), Value::String(v.clone()));
    }
    if let Some(expire) = args.expire {
        map.insert("expire".to_string(), Value::from(expire));
    }
    if let Some(enable) = args.enable {
        map.insert("enable".to_string(), Value::from(u8::from(enable)));
    }
    if let Some(v) = &args.comment {
        map.insert("comment".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &args.groups {
        map.insert("groups".to_string(), Value::String(v.clone()));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_users_create(
    args: AccessUserCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_user_create_payload(&args)?;
    run_cluster_write_op(cfg, |client| {
        let payload = payload.clone();
        async move { client.create_user(&payload).await }
    })
    .await?;
    render_access_action("user", args.userid.trim(), "created", None, cfg.output, out)
}

async fn run_users_rm(
    userid: &str,
    force: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = userid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "userid must not be empty".to_string(),
        ));
    }
    require_force(force, "access users rm")?;
    let user_owned = trimmed.to_string();
    run_cluster_write_op(cfg, |client| {
        let user_owned = user_owned.clone();
        async move { client.delete_user(&user_owned).await }
    })
    .await?;
    render_access_action("user", trimmed, "deleted", None, cfg.output, out)
}

async fn run_roles_ls(all: bool, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let mut roles = run_cluster_list_op(
        all,
        cfg,
        |client| async move { client.get_roles().await },
        |r| r.roleid.clone(),
        |r, label| r.cluster = Some(label),
    )
    .await?;
    roles.sort_by(|a, b| {
        a.cluster
            .cmp(&b.cluster)
            .then_with(|| a.roleid.cmp(&b.roleid))
    });
    let rows: Vec<Vec<String>> = roles
        .iter()
        .map(|r| {
            let special = match r.special {
                Some(true) => "yes".to_string(),
                Some(false) => "no".to_string(),
                None => "-".to_string(),
            };
            let mut row = vec![r.roleid.clone(), special, opt_text(r.privs.as_deref())];
            if all {
                row.insert(0, opt_text(r.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if all {
        &["CLUSTER", "ROLEID", "SPECIAL", "PRIVS"]
    } else {
        &["ROLEID", "SPECIAL", "PRIVS"]
    };
    write_output(out, cfg.output, headers, rows, &roles)
}

async fn run_roles_create(
    args: AccessRoleCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let roleid = args.roleid.trim();
    let privs = args.privs.trim();
    if roleid.is_empty() || privs.is_empty() {
        return Err(PvectlError::InvalidInput(
            "roleid and --privs must not be empty".to_string(),
        ));
    }
    let role_owned = roleid.to_string();
    let privs_owned = privs.to_string();
    run_cluster_write_op(cfg, |client| {
        let role_owned = role_owned.clone();
        let privs_owned = privs_owned.clone();
        async move { client.create_role(&role_owned, &privs_owned).await }
    })
    .await?;
    render_access_action("role", roleid, "created", Some(privs), cfg.output, out)
}

async fn run_roles_update(
    args: AccessRoleUpdateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let roleid = args.roleid.trim();
    let privs = args.privs.trim();
    if roleid.is_empty() || privs.is_empty() {
        return Err(PvectlError::InvalidInput(
            "roleid and --privs must not be empty".to_string(),
        ));
    }
    let role_owned = roleid.to_string();
    let privs_owned = privs.to_string();
    let append = args.append;
    run_cluster_write_op(cfg, |client| {
        let role_owned = role_owned.clone();
        let privs_owned = privs_owned.clone();
        async move { client.update_role(&role_owned, &privs_owned, append).await }
    })
    .await?;
    render_access_action("role", roleid, "updated", Some(privs), cfg.output, out)
}

async fn run_roles_rm(
    roleid: &str,
    force: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = roleid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "roleid must not be empty".to_string(),
        ));
    }
    require_force(force, "access roles rm")?;
    let role_owned = trimmed.to_string();
    run_cluster_write_op(cfg, |client| {
        let role_owned = role_owned.clone();
        async move { client.delete_role(&role_owned).await }
    })
    .await?;
    render_access_action("role", trimmed, "deleted", None, cfg.output, out)
}

async fn run_acls_ls(all: bool, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let mut acls = run_cluster_list_op(
        all,
        cfg,
        |client| async move { client.get_acls().await },
        |a| {
            (
                a.path.clone(),
                a.acl_type.clone(),
                a.ugid.clone(),
                a.roleid.clone(),
            )
        },
        |a, label| a.cluster = Some(label),
    )
    .await?;
    acls.sort_by(|a, b| {
        a.cluster
            .cmp(&b.cluster)
            .then_with(|| a.path.cmp(&b.path))
            .then_with(|| a.acl_type.cmp(&b.acl_type))
            .then_with(|| a.ugid.cmp(&b.ugid))
            .then_with(|| a.roleid.cmp(&b.roleid))
    });
    let rows: Vec<Vec<String>> = acls
        .iter()
        .map(|a| {
            let prop = match a.propagate {
                Some(true) => "yes".to_string(),
                Some(false) => "no".to_string(),
                None => "-".to_string(),
            };
            let mut row = vec![
                a.path.clone(),
                a.acl_type.clone(),
                a.ugid.clone(),
                a.roleid.clone(),
                prop,
            ];
            if all {
                row.insert(0, opt_text(a.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if all {
        &["CLUSTER", "PATH", "TYPE", "UGID", "ROLEID", "PROPAGATE"]
    } else {
        &["PATH", "TYPE", "UGID", "ROLEID", "PROPAGATE"]
    };
    write_output(out, cfg.output, headers, rows, &acls)
}

pub(crate) fn build_acl_set_payload(args: &AccessAclSetArgs) -> Result<Value> {
    let path = args.path.trim();
    let roles = args.roles.trim();
    if path.is_empty() || roles.is_empty() {
        return Err(PvectlError::InvalidInput(
            "ACL path and --roles must not be empty".to_string(),
        ));
    }
    if args.users.is_none()
        && args.groups.is_none()
        && args.tokens.is_none()
        && args.extra.is_empty()
    {
        return Err(PvectlError::InvalidInput(
            "access acls set requires at least one of --users, --groups, --tokens, or --extra"
                .to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("path".to_string(), Value::String(path.to_string()));
    map.insert("roles".to_string(), Value::String(roles.to_string()));
    if let Some(u) = &args.users {
        map.insert("users".to_string(), Value::String(u.clone()));
    }
    if let Some(g) = &args.groups {
        map.insert("groups".to_string(), Value::String(g.clone()));
    }
    if let Some(t) = &args.tokens {
        map.insert("tokens".to_string(), Value::String(t.clone()));
    }
    if let Some(p) = args.propagate {
        map.insert("propagate".to_string(), Value::from(u8::from(p)));
    }
    if args.delete {
        map.insert("delete".to_string(), Value::from(1));
    }
    insert_extra_json_pairs(&args.extra, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_acls_set(
    args: AccessAclSetArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_acl_set_payload(&args)?;
    run_cluster_write_op(cfg, |client| {
        let payload = payload.clone();
        async move { client.update_acl(&payload).await }
    })
    .await?;
    let action = if args.delete { "deleted" } else { "updated" };
    render_access_action(
        "acl",
        args.path.trim(),
        action,
        Some(args.roles.trim()),
        cfg.output,
        out,
    )
}

async fn run_token_ls(
    userid: &str,
    all: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let user = userid.trim();
    if user.is_empty() {
        return Err(PvectlError::InvalidInput(
            "userid must not be empty".to_string(),
        ));
    }
    let user_owned = user.to_string();
    let mut tokens = run_cluster_list_op(
        all,
        cfg,
        |client| {
            let user_owned = user_owned.clone();
            async move { client.get_user_tokens(&user_owned).await }
        },
        |t| t.tokenid.clone(),
        |t, label| t.cluster = Some(label),
    )
    .await?;
    tokens.sort_by(|a, b| {
        a.cluster
            .cmp(&b.cluster)
            .then_with(|| a.tokenid.cmp(&b.tokenid))
    });
    let rows: Vec<Vec<String>> = tokens
        .iter()
        .map(|t| {
            let expire = t
                .expire
                .filter(|&e| e > 0)
                .and_then(|ts| DateTime::from_timestamp(ts, 0))
                .map(|dt| dt.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "never".to_string());
            let mut row = vec![
                format!("{user}!{}", t.tokenid),
                t.privsep
                    .map(|b| if b { "yes" } else { "no" }.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                expire,
                opt_text(t.comment.as_deref()),
            ];
            if all {
                row.insert(0, opt_text(t.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if all {
        &["CLUSTER", "TOKENID", "PRIVSEP", "EXPIRE", "COMMENT"]
    } else {
        &["TOKENID", "PRIVSEP", "EXPIRE", "COMMENT"]
    };
    write_output(out, cfg.output, headers, rows, &tokens)
}

async fn run_token_create(
    args: AccessTokenCreateArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let userid = args.userid.trim();
    let tokenid = args.tokenid.trim();
    if userid.is_empty() || tokenid.is_empty() {
        return Err(PvectlError::InvalidInput(
            "userid and tokenid must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    if let Some(p) = args.privsep {
        map.insert("privsep".to_string(), Value::from(u8::from(p)));
    }
    if let Some(exp) = args.expire {
        map.insert("expire".to_string(), Value::from(exp));
    }
    if let Some(c) = args.comment {
        map.insert("comment".to_string(), Value::String(c));
    }
    let payload = Value::Object(map);
    let user_owned = userid.to_string();
    let tok_owned = tokenid.to_string();
    let created = run_cluster_write_op(cfg, |client| {
        let user_owned = user_owned.clone();
        let tok_owned = tok_owned.clone();
        let payload = payload.clone();
        async move {
            client
                .create_user_token(&user_owned, &tok_owned, &payload)
                .await
        }
    })
    .await?;
    let full = if created.full_tokenid.is_empty() {
        format!("{userid}!{tokenid}")
    } else {
        created.full_tokenid.clone()
    };
    let privsep = created
        .info
        .as_ref()
        .and_then(|i| i.privsep)
        .map(|b| if b { "yes" } else { "no" }.to_string())
        .unwrap_or_else(|| "-".to_string());
    let comment = created
        .info
        .as_ref()
        .and_then(|i| i.comment.as_deref())
        .unwrap_or("-")
        .to_string();
    write_output(
        out,
        cfg.output,
        &["FULL_TOKENID", "SECRET", "PRIVSEP", "COMMENT"],
        vec![vec![full, created.value.clone(), privsep, comment]],
        &created,
    )
}

async fn run_token_rm(
    userid: &str,
    tokenid: &str,
    force: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let user = userid.trim();
    let tok = tokenid.trim();
    if user.is_empty() || tok.is_empty() {
        return Err(PvectlError::InvalidInput(
            "userid and tokenid must not be empty".to_string(),
        ));
    }
    require_force(force, "access token rm")?;
    let user_owned = user.to_string();
    let tok_owned = tok.to_string();
    run_cluster_write_op(cfg, |client| {
        let user_owned = user_owned.clone();
        let tok_owned = tok_owned.clone();
        async move { client.delete_user_token(&user_owned, &tok_owned).await }
    })
    .await?;
    let full = format!("{user}!{tok}");
    render_access_action("token", &full, "deleted", None, cfg.output, out)
}

async fn run_groups_ls(all: bool, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let mut groups = run_cluster_list_op(
        all,
        cfg,
        |client| async move { client.get_groups().await },
        |g| g.groupid.clone(),
        |g, label| g.cluster = Some(label),
    )
    .await?;
    groups.sort_by(|a, b| {
        a.cluster
            .cmp(&b.cluster)
            .then_with(|| a.groupid.cmp(&b.groupid))
    });
    let rows: Vec<Vec<String>> = groups
        .iter()
        .map(|g| {
            let mut row = vec![
                g.groupid.clone(),
                opt_text(g.users.as_deref()),
                opt_text(g.comment.as_deref()),
            ];
            if all {
                row.insert(0, opt_text(g.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if all {
        &["CLUSTER", "GROUPID", "USERS", "COMMENT"]
    } else {
        &["GROUPID", "USERS", "COMMENT"]
    };
    write_output(out, cfg.output, headers, rows, &groups)
}

async fn run_groups_create(
    groupid: &str,
    comment: Option<&str>,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = groupid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "groupid must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    map.insert("groupid".to_string(), Value::String(trimmed.to_string()));
    if let Some(c) = comment {
        map.insert("comment".to_string(), Value::String(c.to_string()));
    }
    let payload = Value::Object(map);
    run_cluster_write_op(cfg, |client| {
        let payload = payload.clone();
        async move { client.create_group(&payload).await }
    })
    .await?;
    render_access_action("group", trimmed, "created", comment, cfg.output, out)
}

async fn run_groups_update(
    groupid: &str,
    comment: Option<&str>,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = groupid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "groupid must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    if let Some(c) = comment {
        map.insert("comment".to_string(), Value::String(c.to_string()));
    }
    if map.is_empty() {
        return Err(PvectlError::InvalidInput(
            "access groups update requires --comment".to_string(),
        ));
    }
    let payload = Value::Object(map);
    let group_owned = trimmed.to_string();
    run_cluster_write_op(cfg, |client| {
        let group_owned = group_owned.clone();
        let payload = payload.clone();
        async move { client.update_group(&group_owned, &payload).await }
    })
    .await?;
    render_access_action("group", trimmed, "updated", comment, cfg.output, out)
}

async fn run_groups_rm(
    groupid: &str,
    force: bool,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let trimmed = groupid.trim();
    if trimmed.is_empty() {
        return Err(PvectlError::InvalidInput(
            "groupid must not be empty".to_string(),
        ));
    }
    require_force(force, "access groups rm")?;
    let group_owned = trimmed.to_string();
    run_cluster_write_op(cfg, |client| {
        let group_owned = group_owned.clone();
        async move { client.delete_group(&group_owned).await }
    })
    .await?;
    render_access_action("group", trimmed, "deleted", None, cfg.output, out)
}

async fn run_domains_ls(all: bool, cfg: &ResolvedConfig, out: &mut dyn Write) -> Result<()> {
    let mut domains = run_cluster_list_op(
        all,
        cfg,
        |client| async move { client.get_domains().await },
        |d| d.realm.clone(),
        |d, label| d.cluster = Some(label),
    )
    .await?;
    domains.sort_by(|a, b| {
        a.cluster
            .cmp(&b.cluster)
            .then_with(|| a.realm.cmp(&b.realm))
    });
    let rows: Vec<Vec<String>> = domains
        .iter()
        .map(|d| {
            let mut row = vec![
                d.realm.clone(),
                opt_text(d.domain_type.as_deref()),
                opt_text(d.tfa.as_deref()),
                d.default
                    .map(|b| if b { "yes" } else { "no" }.to_string())
                    .unwrap_or_else(|| "no".to_string()),
                opt_text(d.comment.as_deref()),
            ];
            if all {
                row.insert(0, opt_text(d.cluster.as_deref()));
            }
            row
        })
        .collect();
    let headers: &[&str] = if all {
        &["CLUSTER", "REALM", "TYPE", "TFA", "DEFAULT", "COMMENT"]
    } else {
        &["REALM", "TYPE", "TFA", "DEFAULT", "COMMENT"]
    };
    write_output(out, cfg.output, headers, rows, &domains)
}

pub(crate) fn build_domain_sync_payload(args: &AccessDomainSyncArgs) -> Result<Value> {
    let realm = args.realm.trim();
    if realm.is_empty() {
        return Err(PvectlError::InvalidInput(
            "realm must not be empty".to_string(),
        ));
    }
    let mut map = Map::new();
    if args.dry_run {
        map.insert("dry-run".to_string(), Value::from(1));
    }
    if let Some(s) = args
        .scope
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("scope".to_string(), Value::String(s.to_string()));
    }
    if let Some(b) = args.enable_new {
        map.insert("enable-new".to_string(), Value::from(u8::from(b)));
    }
    if let Some(v) = args
        .remove_vanished
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        map.insert("remove-vanished".to_string(), Value::String(v.to_string()));
    }
    if let Some(b) = args.full {
        map.insert("full".to_string(), Value::from(u8::from(b)));
    }
    insert_extra_json_pairs(&args.set, &mut map)?;
    Ok(Value::Object(map))
}

async fn run_domains_sync(
    args: AccessDomainSyncArgs,
    cfg: &ResolvedConfig,
    out: &mut dyn Write,
) -> Result<()> {
    let payload = build_domain_sync_payload(&args)?;
    let realm_owned = args.realm.trim().to_string();
    let res = run_cluster_write_op(cfg, |client| {
        let realm_owned = realm_owned.clone();
        let payload = payload.clone();
        async move { client.sync_domain(&realm_owned, &payload).await }
    })
    .await?;
    let detail = res.as_str().map(ToString::to_string);
    let action = if args.dry_run { "dry-run" } else { "synced" };
    render_access_action(
        "domain",
        args.realm.trim(),
        action,
        detail.as_deref(),
        cfg.output,
        out,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_user_create_payload_and_secret_exclusion() {
        let ok = build_user_create_payload(&AccessUserCreateArgs {
            userid: "alice@pve".to_string(),
            password: None,
            password_env: None,
            password_cmd: None,
            email: Some("alice@example.com".to_string()),
            firstname: Some("Alice".to_string()),
            lastname: None,
            expire: Some(0),
            enable: Some(true),
            comment: None,
            groups: Some("admins".to_string()),
            extra: vec![],
        })
        .unwrap();
        assert_eq!(ok["userid"], "alice@pve");
        assert_eq!(ok["enable"], 1);
        assert_eq!(ok["groups"], "admins");

        let conflict = build_user_create_payload(&AccessUserCreateArgs {
            userid: "alice@pve".to_string(),
            password: Some("pw1".to_string()),
            password_env: Some("PW_VAR".to_string()),
            password_cmd: None,
            email: None,
            firstname: None,
            lastname: None,
            expire: None,
            enable: None,
            comment: None,
            groups: None,
            extra: vec![],
        });
        assert!(conflict.is_err());
    }

    #[test]
    fn test_build_acl_set_payload_validation() {
        let missing_principal = build_acl_set_payload(&AccessAclSetArgs {
            path: "/".to_string(),
            roles: "PVEAuditor".to_string(),
            users: None,
            groups: None,
            tokens: None,
            propagate: None,
            delete: false,
            extra: vec![],
        });
        assert!(missing_principal.is_err());

        let valid = build_acl_set_payload(&AccessAclSetArgs {
            path: "/vms/101".to_string(),
            roles: "PVEVMUser".to_string(),
            users: Some("alice@pve".to_string()),
            groups: None,
            tokens: None,
            propagate: Some(true),
            delete: false,
            extra: vec![],
        })
        .unwrap();
        assert_eq!(valid["path"], "/vms/101");
        assert_eq!(valid["propagate"], 1);
    }

    #[test]
    fn test_build_domain_sync_payload() {
        let payload = build_domain_sync_payload(&AccessDomainSyncArgs {
            realm: "ldap".into(),
            dry_run: true,
            scope: Some("both".into()),
            enable_new: Some(true),
            remove_vanished: Some("acl;entry".into()),
            full: None,
            set: vec![],
        })
        .unwrap();
        assert_eq!(payload["dry-run"], 1);
        assert_eq!(payload["scope"], "both");
        assert_eq!(payload["enable-new"], 1);
        assert_eq!(payload["remove-vanished"], "acl;entry");
    }
}
