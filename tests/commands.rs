use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clap_complete::Shell;
use pvectl::cli::{
    AccessAclSetArgs, AccessAclsArgs, AccessAclsCommands, AccessArgs, AccessCommands,
    AccessDomainSyncArgs, AccessDomainsArgs, AccessDomainsCommands, AccessGroupsArgs,
    AccessGroupsCommands, AccessRoleCreateArgs, AccessRoleUpdateArgs, AccessRolesArgs,
    AccessRolesCommands, AccessTokenArgs, AccessTokenCommands, AccessTokenCreateArgs,
    AccessUserCreateArgs, AccessUsersArgs, AccessUsersCommands, AllClustersArgs, AuthArgs,
    AuthCommands, BackupMode, CephArgs, CephCommands, CephNodeTargetArgs, CephPoolCreateArgs,
    CephPoolRmArgs, CephPoolsArgs, CephPoolsCommands, Cli, CloudinitDumpType, ClusterArgs,
    ClusterBackupCreateArgs, ClusterBackupLsArgs, ClusterBackupScheduleArgs,
    ClusterBackupScheduleCommands, ClusterBackupUpdateArgs, ClusterCommands, ClusterCreateArgs,
    ClusterHaAddArgs, ClusterHaArgs, ClusterHaCommands, ClusterHaGroupsArgs, ClusterHaRulesArgs,
    ClusterHaUpdateArgs, ClusterJoinArgs, ClusterLogArgs, ClusterMappingArgs,
    ClusterMappingCommands, ClusterMappingKind, ClusterMappingKindArgs, ClusterMappingSetArgs,
    ClusterMetricCreateArgs, ClusterMetricUpdateArgs, ClusterMetricsArgs, ClusterMetricsCommands,
    ClusterNotificationsArgs, ClusterNotificationsCommands, ClusterOptionsArgs,
    ClusterOptionsCommands, ClusterOptionsSetArgs, ClusterPoolArgs, ClusterPoolCommands,
    ClusterPoolUpdateArgs, ClusterReplicationArgs, ClusterReplicationCommands,
    ClusterReplicationCreateArgs, ClusterReplicationUpdateArgs, ClusterResourceType,
    ClusterResourcesArgs, Commands, ConsoleType, CtArgs, CtBackupArgs, CtCommands, CtConvertArgs,
    CtCreateArgs, CtExportArgs, CtMountAddArgs, CtMountArgs, CtMountCommands, CtMoveVolumeArgs,
    CtRestoreArgs, ExecArgs, ExportCompress, FirewallAliasCreateArgs, FirewallAliasRmArgs,
    FirewallAliasUpdateArgs, FirewallAliasesArgs, FirewallAliasesCommands, FirewallArgs,
    FirewallCommands, FirewallGroupRulesArgs, FirewallGroupRulesCommands, FirewallGroupsArgs,
    FirewallGroupsCommands, FirewallIpsetAddEntryArgs, FirewallIpsetArgs, FirewallIpsetCommands,
    FirewallIpsetCreateArgs, FirewallIpsetEntriesArgs, FirewallIpsetRmArgs,
    FirewallIpsetRmEntryArgs, FirewallLogArgs, FirewallOptionsArgs, FirewallOptionsCommands,
    FirewallOptionsSetArgs, FirewallReadTargetArgs, FirewallRuleAddArgs, FirewallRulePayloadArgs,
    FirewallRuleRmArgs, FirewallRulesArgs, FirewallRulesCommands, FirewallScope,
    FirewallTargetArgs, GuestBackupArgs, GuestCloneArgs, GuestConsoleArgs, GuestMigrateArgs,
    GuestNetAddArgs, GuestNetArgs, GuestNetCommands, GuestPendingArgs, GuestPowerArgs,
    GuestResizeArgs, GuestRmArgs, GuestSetArgs, GuestStatsArgs, GuestTagArgs, GuestTagCommands,
    GuestTypeFilter, GuestWaitArgs, IpArgs, LogLevel, LogsArgs, LsArgs, NodeAptArgs,
    NodeAptCommands, NodeArgs, NodeCertArgs, NodeCertCommands, NodeCertUploadArgs, NodeCommands,
    NodeDisksArgs, NodeDisksCommands, NodeDisksLsArgs, NodeDisksSmartArgs, NodeDisksWipeArgs,
    NodeDisksZfsArgs, NodeDisksZfsCommands, NodeDisksZfsCreateArgs, NodeDnsArgs, NodeDnsCommands,
    NodeDnsSetArgs, NodeExecArgs, NodeHostsArgs, NodeHostsCommands, NodeHostsSetArgs,
    NodeJournalArgs, NodeNetArgs, NodeNetBondArgs, NodeNetBridgeArgs, NodeNetCommands,
    NodeNetUpdateArgs, NodePciArgs, NodePowerArgs, NodePowerCommands, NodePullArgs, NodePushArgs,
    NodeRepoArgs, NodeRepoCommands, NodeServiceActionArgs, NodeServicesArgs, NodeServicesCommands,
    NodeStatsArgs, NodeSubscriptionArgs, NodeSubscriptionCommands, NodeTimeArgs, NodeTimeCommands,
    NodeUsbArgs, PullArgs, PushArgs, ResolveArgs, ResourceTypeFilter, RrdTimeframe, SdnArgs,
    SdnCommands, SdnVnetCreateArgs, SdnVnetsArgs, SdnVnetsCommands, SdnZoneCreateArgs,
    SdnZonesArgs, SdnZonesCommands, SnapArgs, SnapCommands, StatusFilter, StorageArgs,
    StorageCommands, StorageContentArgs, StorageDefAddArgs, StorageDefUpdateArgs, StorageDefsArgs,
    StorageDownloadArgs, StoragePruneBackupsArgs, StorageRmArgs, StorageScanArgs, StorageScanType,
    StorageUploadArgs, StorageUploadContent, TaskStatusFilter, TasksArgs, TasksCommands,
    TemplatesArgs, TemplatesCommands, TemplatesPruneArgs, TemplatesRefreshArgs,
    TemplatesUploadArgs, VmAgentArgs, VmAgentCommands, VmAgentSetPasswordArgs, VmArgs,
    VmCloudinitArgs, VmCloudinitCommands, VmCloudinitSetArgs, VmCommands, VmCreateArgs,
    VmDiskAddArgs, VmDiskArgs, VmDiskCommands, VmMoveDiskArgs, VmPciAddArgs, VmPciArgs,
    VmPciCommands, VmRestoreArgs, VmUsbAddArgs, VmUsbArgs, VmUsbCommands, WakeArgs,
};
use pvectl::config::{
    load_config, local_config_path, normalize_api_token, normalize_api_token_with_id,
    resolve_config_layers, resolve_node_token, select_nodes, user_config_path, CliOverrides,
    ConfigFile, DefaultsConfig, LxcDefaults, NodeConfig, OutputFormat, ResolvedConfig,
    ResolvedLxcDefaults, STARTER_CONFIG,
};
use pvectl::error::PvectlError;
use pvectl::output::{format_bytes, format_uptime, style_prefix, style_status, write_output};
use pvectl::pve::client::ProxmoxClient;
use pvectl::pve::models::{GuestInfo, GuestKind};
use pvectl::pve::{resolve_target, MultiNodeCoordinator};
use pvectl::ssh::{shell_escape, SshOptions};
use pvectl::wol::{
    build_magic_packet, check_tcp_port, parse_mac, send_magic_packet, wait_for_node_ready,
};
use serde_json::json;
use tempfile::tempdir;
use wiremock::matchers::{body_json, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn fixture(name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("failed reading fixture {name}: {e}"))
}

fn write_cfg(dir: &Path, uri: &str, token_env: &str, output: &str, extra_mac: bool) -> PathBuf {
    let cfg_path = dir.join("pvectl.toml");
    let mac_block = if extra_mac {
        "mac = \"aa:bb:cc:dd:ee:ff\"\nbroadcast = \"127.0.0.1\"\n"
    } else {
        ""
    };
    let content = format!(
        r#"[defaults]
output = "{output}"
concurrency = 4
timeout_secs = 10
insecure = true

[lxc_defaults]
unprivileged = false
nesting = true
bridge = "vmbr0"
ip = "dhcp"
ip6 = "slaac"
template_match = "debian-13-standard"

[[nodes]]
name = "pve04"
api_url = "{uri}"
ssh_host = "pve04"
token_env = "{token_env}"
{mac_block}insecure = true
"#
    );
    fs::write(&cfg_path, content).unwrap();
    cfg_path
}

fn resolved_for(uri: &str, token_env: &str, output: OutputFormat) -> ResolvedConfig {
    ResolvedConfig {
        output,
        concurrency: 4,
        timeout_secs: 5,
        insecure: true,
        logs_since: pvectl::config::DEFAULT_LOGS_SINCE.to_string(),
        ssh_control_master: pvectl::config::DEFAULT_SSH_CONTROL_MASTER,
        ssh_control_persist: pvectl::config::DEFAULT_SSH_CONTROL_PERSIST_SECS,
        guest_cache_ttl: pvectl::config::DEFAULT_GUEST_CACHE_TTL_SECS,
        default_node: None,
        default_token_id: None,
        lxc_defaults: ResolvedLxcDefaults::default(),
        nodes: vec![NodeConfig {
            name: "pve04".to_string(),
            api_url: uri.to_string(),
            ssh_host: Some("pve04".to_string()),
            token_id: None,
            token_env: Some(token_env.to_string()),
            token_cmd: None,
            keyring_user: None,
            mac: Some("aa:bb:cc:dd:ee:ff".to_string()),
            broadcast: Some("127.0.0.1".to_string()),
            wol_relay: None,
            insecure: Some(true),
        }],
        aliases: Default::default(),
        loaded_paths: vec![],
    }
}

fn sample_cli(
    command: Commands,
    config: PathBuf,
    output: Option<OutputFormat>,
    node: Option<&str>,
) -> Cli {
    Cli {
        config: Some(config),
        node: node.map(str::to_string),
        output,
        concurrency: None,
        timeout: None,
        insecure: false,
        command,
    }
}

#[test]
fn test_output_and_error_helpers() {
    assert!(!style_status("running").is_empty());
    assert!(!style_status("ONLINE").is_empty());
    assert!(!style_status("active").is_empty());
    assert!(!style_status("stopped").is_empty());
    assert!(!style_status("offline").is_empty());
    assert!(!style_status("inactive").is_empty());
    assert!(!style_status("disabled").is_empty());
    assert!(!style_status("paused").is_empty());
    assert!(!style_status("env").is_empty());
    assert!(!style_status("keyring").is_empty());
    assert!(!style_status("missing").is_empty());
    assert!(!style_status("invalid").is_empty());
    assert!(style_prefix("[pve04/caddy]", true).contains("caddy"));
    assert!(style_prefix("[pve04/caddy]", false).contains("caddy"));

    let mut buf = Vec::new();
    let payload = json!([{"k": "v"}]);
    write_output(&mut buf, OutputFormat::Table, &["A", "B"], vec![], &payload).unwrap();
    assert_eq!(String::from_utf8(buf).unwrap().trim(), "(none)");

    let mut buf = Vec::new();
    write_output(
        &mut buf,
        OutputFormat::Table,
        &["A", "B"],
        vec![vec!["1".into(), "2".into()]],
        &payload,
    )
    .unwrap();
    let tbl = String::from_utf8(buf).unwrap();
    assert!(tbl.contains('1'));
    assert!(tbl.contains('2'));

    let mut buf = Vec::new();
    write_output(
        &mut buf,
        OutputFormat::Plain,
        &["A", "B"],
        vec![vec!["x".into(), "y".into()]],
        &payload,
    )
    .unwrap();
    assert_eq!(String::from_utf8(buf).unwrap(), "x\ty\n");

    let mut buf = Vec::new();
    write_output(&mut buf, OutputFormat::Json, &["A"], vec![], &payload).unwrap();
    assert!(String::from_utf8(buf).unwrap().contains("\"k\": \"v\""));

    assert_eq!(format_bytes(512), "512B");
    assert_eq!(format_bytes(5 * 1024 * 1024), "5M");
    assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.0G");
    assert_eq!(format_bytes(2 * 1024 * 1024 * 1024 * 1024), "2.0T");

    assert_eq!(format_uptime(0), "-");
    assert_eq!(format_uptime(45), "45s");
    assert_eq!(format_uptime(7500), "2h5m");
    assert_eq!(format_uptime(100_000), "1d3h");

    assert_eq!(
        PvectlError::ExecFailed {
            exit_code: 0,
            message: "fail".into()
        }
        .exit_code(),
        1
    );
    assert_eq!(
        PvectlError::ExecFailed {
            exit_code: 42,
            message: "fail".into()
        }
        .exit_code(),
        42
    );
    assert_eq!(PvectlError::NotFound { target: "x".into() }.exit_code(), 1);
}

#[tokio::test]
async fn test_wol_and_ssh_helpers() {
    assert_eq!(
        parse_mac("aa:bb:cc:dd:ee:ff").unwrap(),
        [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]
    );
    assert_eq!(
        parse_mac("AA-BB-CC-DD-EE-FF").unwrap(),
        [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]
    );
    assert!(parse_mac("aabbccddeeff").is_err());
    assert!(parse_mac("aa:bb:cc").is_err());
    assert!(parse_mac("aaa:bb:cc:dd:ee:ff").is_err());
    assert!(parse_mac("zz:bb:cc:dd:ee:ff").is_err());

    let pkt = build_magic_packet([1, 2, 3, 4, 5, 6]);
    assert_eq!(pkt.len(), 102);
    assert_eq!(&pkt[..6], &[0xFF; 6]);
    assert_eq!(&pkt[6..12], &[1, 2, 3, 4, 5, 6]);

    send_magic_packet("aa:bb:cc:dd:ee:ff", Some("127.0.0.1")).unwrap();
    assert!(send_magic_packet("aa:bb:cc:dd:ee:ff", Some("not-an-ip")).is_err());

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    assert!(check_tcp_port("127.0.0.1", port, Duration::from_millis(300)).await);
    drop(listener);

    let closed_sock = tokio::net::TcpSocket::new_v4().unwrap();
    closed_sock.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let closed_port = closed_sock.local_addr().unwrap().port();
    assert!(!check_tcp_port("127.0.0.1", closed_port, Duration::from_millis(100)).await);
    drop(closed_sock);

    let err_loop = wait_for_node_ready("127.0.0.1", 1).await.unwrap_err();
    assert!(matches!(err_loop, PvectlError::Timeout { .. }));

    assert_eq!(shell_escape("uname"), "uname");
    assert_eq!(shell_escape(""), "''");
    assert_eq!(shell_escape("hello world"), "'hello world'");
    assert_eq!(shell_escape("it's"), "'it'\"'\"'s'");
    let opts = SshOptions::default();
    assert_eq!(opts.timeout_secs, 30);
    assert!(opts.control_master);
}

#[test]
fn test_config_layers_validation_and_tokens() {
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(
        dir.path(),
        "https://192.0.2.10:8006",
        "PVECTL_TOK_CFG",
        "plain",
        true,
    );

    assert!(local_config_path(dir.path()).ends_with(".pvectl.toml"));
    assert!(user_config_path().is_some());

    let loaded = load_config(&CliOverrides {
        config_path: Some(cfg_path),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(loaded.output, OutputFormat::Plain);
    assert_eq!(loaded.nodes[0].effective_ssh_host(), "pve04");
    assert!(loaded.nodes[0].is_insecure(false));

    let missing = load_config(&CliOverrides {
        config_path: Some(dir.path().join("nope.toml")),
        ..Default::default()
    })
    .unwrap_err();
    assert!(matches!(missing, PvectlError::Config(_)));

    let bad_path = dir.path().join("bad.toml");
    fs::write(&bad_path, "this = [not valid").unwrap();
    assert!(matches!(
        load_config(&CliOverrides {
            config_path: Some(bad_path),
            ..Default::default()
        })
        .unwrap_err(),
        PvectlError::Config(_)
    ));

    let user_cfg = ConfigFile {
        defaults: DefaultsConfig {
            output: Some(OutputFormat::Plain),
            concurrency: Some(2),
            timeout_secs: Some(15),
            insecure: Some(false),
            logs_since: Some("24h".into()),
            ..Default::default()
        },
        lxc_defaults: LxcDefaults {
            unprivileged: Some(true),
            nesting: Some(false),
            bridge: Some("vmbr1".into()),
            ip: Some("192.0.2.50/24".into()),
            ip6: Some("auto".into()),
            template_match: Some("ubuntu".into()),
            storage: Some("zfs".into()),
            memory: Some(512),
            cores: Some(1),
            rootfs_gb: Some(4),
            ..Default::default()
        },
        nodes: vec![NodeConfig {
            name: "pve01".into(),
            api_url: "https://192.0.2.1:8006".into(),
            ssh_host: None,
            token_id: None,
            token_env: Some("PVECTL_TOK_NONE_XYZ".into()),
            token_cmd: None,
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: None,
        }],
        ..Default::default()
    };
    let merged = resolve_config_layers(
        Some(&user_cfg),
        None,
        &CliOverrides {
            insecure: true,
            ..Default::default()
        },
        vec![],
    )
    .unwrap();
    assert_eq!(merged.logs_since, "24h");
    assert_eq!(merged.lxc_defaults.storage, "zfs");
    assert_eq!(merged.lxc_defaults.memory, 512);
    assert!(merged.nodes[0].is_insecure(merged.insecure));
    assert_eq!(merged.nodes[0].effective_ssh_host(), "pve01");
    assert_eq!(select_nodes(&merged, Some("pve01")).unwrap().len(), 1);
    assert!(select_nodes(&merged, Some("missing")).is_err());

    let empty_cfg = resolve_config_layers(None, None, &CliOverrides::default(), vec![]).unwrap();
    assert!(select_nodes(&empty_cfg, None).is_err());

    assert!(resolve_config_layers(
        None,
        None,
        &CliOverrides {
            concurrency: Some(0),
            ..Default::default()
        },
        vec![]
    )
    .is_err());
    let zero_timeout_cfg = resolve_config_layers(
        None,
        None,
        &CliOverrides {
            timeout_secs: Some(0),
            ..Default::default()
        },
        vec![],
    )
    .unwrap();
    assert_eq!(zero_timeout_cfg.timeout_secs, 0);

    assert_eq!(
        normalize_api_token("root@pam!id=sec").unwrap(),
        "PVEAPIToken=root@pam!id=sec"
    );
    assert_eq!(
        normalize_api_token("PVEAPIToken=root@pam!id=sec").unwrap(),
        "PVEAPIToken=root@pam!id=sec"
    );
    assert!(normalize_api_token("").is_err());
    assert!(normalize_api_token("bad").is_err());
    assert!(normalize_api_token("PVEAPIToken=bad").is_err());

    std::env::set_var("PVECTL_TEST_RESOLVE_TOK_OK", "root@pam!id=tok");
    let ok_node = NodeConfig {
        name: "pve04".into(),
        api_url: "https://192.0.2.10:8006".into(),
        ssh_host: None,
        token_id: None,
        token_env: Some("PVECTL_TEST_RESOLVE_TOK_OK".into()),
        token_cmd: None,
        keyring_user: None,
        mac: None,
        broadcast: None,
        wol_relay: None,
        insecure: None,
    };
    assert_eq!(
        resolve_node_token(&ok_node).unwrap(),
        "PVEAPIToken=root@pam!id=tok"
    );

    let missing_node = NodeConfig {
        token_env: Some("PVECTL_TEST_UNSET_VAR_999".into()),
        ..ok_node.clone()
    };
    assert!(matches!(
        resolve_node_token(&missing_node).unwrap_err(),
        PvectlError::MissingToken { .. }
    ));
    let no_env_node = NodeConfig {
        token_env: None,
        ..ok_node
    };
    assert!(matches!(
        resolve_node_token(&no_env_node).unwrap_err(),
        PvectlError::MissingToken { .. }
    ));

    let parsed: ConfigFile = toml::from_str(STARTER_CONFIG).unwrap();
    assert_eq!(parsed.nodes.len(), 2);
}

#[tokio::test]
async fn test_pve_client_and_coordinator_edges() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api2/json/access/ticket"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "ticket": "PVE:root@pam:123", "CSRFPreventionToken": "csrf123" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:pve04:start"})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": {"status": "running"}})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(403).set_body_string("forbidden"))
        .mount(&server)
        .await;

    // Client with `/api2/json` suffix already present + ticket login
    let mut client =
        ProxmoxClient::new("pve04", &format!("{}/api2/json", server.uri()), true, 5).unwrap();
    client.login("root@pam", "pw").await.unwrap();
    assert_eq!(client.get_version().await.unwrap().version, "8.3");
    assert!(client
        .guest_power_action("pve04", GuestKind::Lxc, 101, "start")
        .await
        .is_ok());
    assert_eq!(
        client
            .get_guest_status("pve04", GuestKind::Lxc, 101)
            .await
            .unwrap()["status"],
        "running"
    );
    assert!(matches!(
        client.get_lxc_list("pve04").await.unwrap_err(),
        PvectlError::Auth { .. }
    ));

    assert!(ProxmoxClient::new("pve04", "not a url", true, 5).is_err());

    // Partial warning path across 2 nodes (1 reachable, 1 unreachable)
    std::env::set_var("PVECTL_TEST_COORD_OK", "root@pam!pvectl=sec");
    let srv2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("nodes.json")))
        .mount(&srv2)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&srv2)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&srv2)
        .await;

    let mut cfg = resolved_for(&srv2.uri(), "PVECTL_TEST_COORD_OK", OutputFormat::Json);
    cfg.nodes.push(NodeConfig {
        name: "pve-down".into(),
        api_url: format!("{}/bad", server.uri()),
        ssh_host: None,
        token_id: None,
        token_env: Some("PVECTL_TEST_COORD_UNSET".into()),
        token_cmd: None,
        keyring_user: None,
        mac: None,
        broadcast: None,
        wol_relay: None,
        insecure: Some(true),
    });
    let coord = MultiNodeCoordinator::from_config(&cfg);
    let (nodes, node_warns) = coord.list_nodes(&cfg, None).await.unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(node_warns.len(), 1);
    let (guests, guest_warns) = coord.list_guests(&cfg, None).await.unwrap();
    assert_eq!(guests.len(), 3);
    assert_eq!(guest_warns.len(), 1);

    // Pure target resolution edges
    let g_list = vec![
        GuestInfo {
            node: "pve04".into(),
            vmid: 101,
            name: "web".into(),
            kind: GuestKind::Lxc,
            status: "running".into(),
            cpus: None,
            mem: None,
            maxmem: None,
            uptime: None,
        },
        GuestInfo {
            node: "pve03".into(),
            vmid: 102,
            name: "web".into(),
            kind: GuestKind::Qemu,
            status: "stopped".into(),
            cpus: None,
            mem: None,
            maxmem: None,
            uptime: None,
        },
    ];
    assert!(resolve_target("", None, &g_list).is_err());
    assert!(matches!(
        resolve_target("web", None, &g_list).unwrap_err(),
        PvectlError::AmbiguousTarget { .. }
    ));
    assert_eq!(resolve_target("102", None, &g_list).unwrap().node, "pve03");
    assert_eq!(
        resolve_target("web", Some("pve04"), &g_list).unwrap().vmid,
        101
    );
}

#[tokio::test]
async fn test_run_ls_ip_snap_logs_templates_completions() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("nodes.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc_interfaces.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/102/interfaces"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "CT is not running\n"
        })))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu_interfaces.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("snapshots.json")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:snap"})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api2/json/nodes/pve04/lxc/101/snapshot/pre-upgrade/rollback",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:rb"})))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot/pre-upgrade"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:del"})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("syslog.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "25"))
        .and(query_param("since", "2026-12-05 22:00:00"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("syslog.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("storages.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage/local/content"))
        .and(query_param("content", "vztmpl"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("templates.json")))
        .mount(&server)
        .await;

    std::env::set_var("PVECTL_CMD_TEST_MAIN_TOK", "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(
        dir.path(),
        &server.uri(),
        "PVECTL_CMD_TEST_MAIN_TOK",
        "table",
        true,
    );

    // Completions & Man
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Completions { shell: Shell::Bash },
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("pvectl"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(Commands::Man, cfg_path.clone(), None, None),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains(".TH pvectl"));

    // ls filters & formats
    for (rtype, status, fmt) in [
        (
            Some(ResourceTypeFilter::Node),
            Some(StatusFilter::Running),
            OutputFormat::Table,
        ),
        (
            Some(ResourceTypeFilter::Lxc),
            Some(StatusFilter::Running),
            OutputFormat::Plain,
        ),
        (
            Some(ResourceTypeFilter::Vm),
            Some(StatusFilter::Stopped),
            OutputFormat::Table,
        ),
        (None, None, OutputFormat::Json),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ls(LsArgs {
                    resource_type: rtype,
                    status,
                }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
    }

    // ip: LXC v4/v6, QEMU v4/v6, missing IP error
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "caddy".into(),
                guest_type: None,
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("192.168.1.101"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "101".into(),
                guest_type: None,
                ipv6: true,
                running: false,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "2001:db8::101");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "k3s-node1".into(),
                guest_type: None,
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("192.168.1.201"));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "adguard".into(),
                guest_type: None,
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::Other(_)), "{err:?}");
    assert!(
        err.to_string()
            .contains("CT pve04/102 (adguard) is not running"),
        "{err}"
    );

    // snap ls, create, rollback, del
    for cmd in [
        SnapCommands::Ls {
            target: "101".into(),
        },
        SnapCommands::Create {
            target: "101".into(),
            name: "s1".into(),
            description: Some("desc".into()),
            vmstate: true,
            wait: false,
        },
        SnapCommands::Rollback {
            target: "101".into(),
            name: "pre-upgrade".into(),
            wait: false,
            force: true,
        },
        SnapCommands::Del {
            target: "101".into(),
            name: "pre-upgrade".into(),
            wait: false,
            force: true,
        },
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Snap(SnapArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Table),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
    }

    // logs (Table & Plain, --since, resolve_since) & templates
    let fixed_now =
        chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 12, 5, 22, 30, 0).unwrap();
    assert_eq!(
        pvectl::commands::logs::resolve_since("all", fixed_now).unwrap(),
        None
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("30s", fixed_now)
            .unwrap()
            .as_deref(),
        Some("2026-12-05 22:29:30")
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("15m", fixed_now)
            .unwrap()
            .as_deref(),
        Some("2026-12-05 22:15:00")
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("2h", fixed_now)
            .unwrap()
            .as_deref(),
        Some("2026-12-05 20:30:00")
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("1d", fixed_now)
            .unwrap()
            .as_deref(),
        Some("2026-12-04 22:30:00")
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("2026-12-05", fixed_now)
            .unwrap()
            .as_deref(),
        Some("2026-12-05")
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("2026-12-05 22:00:00", fixed_now)
            .unwrap()
            .as_deref(),
        Some("2026-12-05 22:00:00")
    );
    for current in ["now", "NOW", "0s", "0m", "0h", "0d"] {
        assert_eq!(
            pvectl::commands::logs::resolve_since(current, fixed_now)
                .unwrap()
                .as_deref(),
            Some("2026-12-05 22:30:00")
        );
    }
    for bad in ["", "-1h", "abc", "2026-99-99"] {
        assert!(matches!(
            pvectl::commands::logs::resolve_since(bad, fixed_now).unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
    }

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Logs(LogsArgs {
                level: Some(LogLevel::Warn),
                service: Some("pvedaemon".into()),
                limit: 50,
                since: None,
                until: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("backup job slow"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Logs(LogsArgs {
                level: None,
                service: None,
                limit: 25,
                since: Some("2026-12-05 22:00:00".into()),
                until: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("Started Proxmox VE"));

    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Logs(LogsArgs {
                    level: None,
                    service: None,
                    limit: 50,
                    since: Some("bad".into()),
                    until: None,
                }),
                cfg_path.clone(),
                None,
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    let mut out = Vec::new();
    pvectl::commands::init::run_in(
        &dir.path().join("init_sub").join(".pvectl.toml"),
        false,
        &mut out,
    )
    .unwrap();
    assert!(dir.path().join("init_sub").join(".pvectl.toml").exists());

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: Some("local".into()),
                command: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("debian-13-standard"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: None,
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("debian-13-standard"));
}

#[tokio::test]
async fn test_run_ct_exec_and_wake() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    for action in ["start", "stop", "shutdown", "reboot"] {
        Mock::given(method("POST"))
            .and(path(format!(
                "/api2/json/nodes/pve04/lxc/101/status/{action}"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:ok"})))
            .mount(&server)
            .await;
    }
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": {"status": "running"}})),
        )
        .mount(&server)
        .await;
    for action in ["start", "stop", "shutdown", "reboot"] {
        Mock::given(method("POST"))
            .and(path(format!(
                "/api2/json/nodes/pve04/qemu/201/status/{action}"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:vm-ok"})))
            .mount(&server)
            .await;
    }
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": {"status": "running"}})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("agent_exec.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "4242"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("agent_exec_status.json")))
        .mount(&server)
        .await;

    std::env::set_var("PVECTL_CMD_TEST_CT_TOK", "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(
        dir.path(),
        &server.uri(),
        "PVECTL_CMD_TEST_CT_TOK",
        "table",
        true,
    );

    // ct create validation + dry-run (Json & Table, with & without vmid/bootstrap)
    let base_create = CtCreateArgs {
        hostname: "app01".into(),
        dry_run: true,
        ..Default::default()
    };
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Create(base_create.clone()),
                }),
                cfg_path.clone(),
                None,
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Create(base_create.clone()),
                }),
                cfg_path.clone(),
                None,
                Some("missing-node"),
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::NotFound { .. }
    ));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Create(CtCreateArgs {
                    bootstrap: true,
                    ..base_create.clone()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("<next-vmid>"));

    // Invalid network flags fail before touching API/SSH
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Create(CtCreateArgs {
                        pin_dhcp: true,
                        ip: Some("192.168.1.50/24".into()),
                        ..base_create.clone()
                    }),
                }),
                cfg_path.clone(),
                None,
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // Missing --ssh-public-keys file fails upfront on non-dry-run
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Create(CtCreateArgs {
                        dry_run: false,
                        ssh_public_keys: Some("/nonexistent/pvectl-key.pub".into()),
                        ..base_create.clone()
                    }),
                }),
                cfg_path.clone(),
                None,
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // Non-dry-run without --vmid queries /cluster/nextid (404 on bare mock -> Api error)
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Create(CtCreateArgs {
                        dry_run: false,
                        ..base_create
                    }),
                }),
                cfg_path.clone(),
                None,
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::Api { .. }
    ));

    // Dry-run against API auto-allocates nextid + newest arch-matched template
    let ct_srv = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": 115})))
        .mount(&ct_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"kversion": "Linux 6.8.12-8-pve #1 SMP aarch64 GNU/Linux"}
        })))
        .mount(&ct_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("storages.json")))
        .mount(&ct_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage/local/content"))
        .and(query_param("content", "vztmpl"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {"volid": "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst", "size": 100},
                {"volid": "local:vztmpl/debian-13-standard_13.1-2_arm64.tar.zst", "size": 100},
                {"volid": "local:vztmpl/debian-13-standard_13.10-1_arm64.tar.zst", "size": 100}
            ]
        })))
        .mount(&ct_srv)
        .await;
    let ct_cfg_dir = tempdir().unwrap();
    let ct_cfg_path = write_cfg(
        ct_cfg_dir.path(),
        &ct_srv.uri(),
        "PVECTL_CMD_TEST_CT_TOK",
        "json",
        true,
    );
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Create(CtCreateArgs {
                    hostname: "app02".into(),
                    dry_run: true,
                    pin_dhcp: true,
                    nameserver: Some("192.168.1.88 192.168.1.250".into()),
                    password_cmd: Some("printf secret".into()),
                    ..Default::default()
                }),
            }),
            ct_cfg_path,
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let dry_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(dry_json["vmid"], "115");
    assert_eq!(
        dry_json["template"],
        "local:vztmpl/debian-13-standard_13.10-1_arm64.tar.zst"
    );
    assert_eq!(dry_json["pin_dhcp"], true);
    assert!(dry_json["pct_create"]
        .as_str()
        .unwrap()
        .contains("<redacted>"));

    // ct start/stop/shutdown/restart/status + error on QEMU VM
    for cmd in [
        CtCommands::Start(GuestPowerArgs {
            target: Some("101".into()),
            ..Default::default()
        }),
        CtCommands::Stop(GuestPowerArgs {
            target: Some("101".into()),
            ..Default::default()
        }),
        CtCommands::Shutdown(GuestPowerArgs {
            target: Some("101".into()),
            ..Default::default()
        }),
        CtCommands::Restart(GuestPowerArgs {
            target: Some("101".into()),
            ..Default::default()
        }),
        CtCommands::Status {
            target: "101".into(),
        },
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Table),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
    }
    for bad_ct in [
        CtCommands::Start(GuestPowerArgs {
            target: Some("k3s-node1".into()),
            ..Default::default()
        }),
        CtCommands::Shutdown(GuestPowerArgs {
            target: Some("k3s-node1".into()),
            ..Default::default()
        }),
        CtCommands::Status {
            target: "k3s-node1".into(),
        },
    ] {
        let mut out = Vec::new();
        assert!(matches!(
            pvectl::run(
                sample_cli(
                    Commands::Ct(CtArgs { command: bad_ct }),
                    cfg_path.clone(),
                    None,
                    None,
                ),
                &mut out,
            )
            .await
            .unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
    }

    // vm start/stop/shutdown/restart/status across table/json/plain + error on LXC
    for (cmd, expected_word) in [
        (
            VmCommands::Start(GuestPowerArgs {
                target: Some("k3s-node1".into()),
                ..Default::default()
            }),
            "start",
        ),
        (
            VmCommands::Stop(GuestPowerArgs {
                target: Some("201".into()),
                ..Default::default()
            }),
            "stop",
        ),
        (
            VmCommands::Shutdown(GuestPowerArgs {
                target: Some("k3s-node1".into()),
                ..Default::default()
            }),
            "shutdown",
        ),
        (
            VmCommands::Restart(GuestPowerArgs {
                target: Some("201".into()),
                ..Default::default()
            }),
            "reboot",
        ),
        (
            VmCommands::Status {
                target: "k3s-node1".into(),
            },
            "running",
        ),
    ] {
        for fmt in [OutputFormat::Table, OutputFormat::Json, OutputFormat::Plain] {
            let mut out = Vec::new();
            pvectl::run(
                sample_cli(
                    Commands::Vm(VmArgs {
                        command: cmd.clone(),
                    }),
                    cfg_path.clone(),
                    Some(fmt),
                    None,
                ),
                &mut out,
            )
            .await
            .unwrap();
            let text = String::from_utf8(out).unwrap();
            assert!(text.contains(expected_word));
            if fmt == OutputFormat::Json && matches!(cmd, VmCommands::Status { .. }) {
                continue;
            }
            assert!(text.contains("pve04"));
            assert!(text.contains("201"));
            assert!(text.contains("k3s-node1"));
            if fmt == OutputFormat::Json {
                assert!(text.contains("UPID:vm-ok"));
            }
        }
    }
    for bad_vm in [
        VmCommands::Start(GuestPowerArgs {
            target: Some("101".into()),
            ..Default::default()
        }),
        VmCommands::Status {
            target: "101".into(),
        },
    ] {
        let mut out = Vec::new();
        assert!(matches!(
            pvectl::run(
                sample_cli(
                    Commands::Vm(VmArgs { command: bad_vm }),
                    cfg_path.clone(),
                    None,
                    None,
                ),
                &mut out,
            )
            .await
            .unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
    }

    // exec validation errors
    for (args, fmt) in [
        (
            ExecArgs {
                target: None,
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uptime".into()],
            },
            None,
        ),
        (
            ExecArgs {
                target: None,
                all: false,
                match_glob: Some("[bad".into()),
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uptime".into()],
            },
            None,
        ),
        (
            ExecArgs {
                target: None,
                all: false,
                match_glob: Some("no-match-*".into()),
                running: true,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uptime".into()],
            },
            None,
        ),
        (
            ExecArgs {
                target: None,
                all: true,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: true,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uptime".into()],
            },
            None,
        ),
        (
            ExecArgs {
                target: None,
                all: false,
                match_glob: Some("k3s-*".into()),
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: true,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uptime".into()],
            },
            None,
        ),
        (
            ExecArgs {
                target: None,
                all: true,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: true,
                login: false,
                path: vec![],
                cmd: vec!["cat".into()],
            },
            None,
        ),
        (
            ExecArgs {
                target: None,
                all: false,
                match_glob: Some("k3s-*".into()),
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: true,
                login: false,
                path: vec![],
                cmd: vec!["cat".into()],
            },
            None,
        ),
        (
            ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: true,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uptime".into()],
            },
            Some(OutputFormat::Json),
        ),
    ] {
        let mut out = Vec::new();
        assert!(pvectl::run(
            sample_cli(Commands::Exec(args), cfg_path.clone(), fmt, None),
            &mut out
        )
        .await
        .is_err());
    }

    // exec QEMU single target (Json, Plain, Table) + fanout match
    for fmt in [OutputFormat::Json, OutputFormat::Plain, OutputFormat::Table] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Exec(ExecArgs {
                    target: Some("201".into()),
                    all: false,
                    match_glob: None,
                    running: false,
                    guest_type: None,
                    fuzzy: false,
                    cwd: None,
                    env: vec![],
                    script: None,
                    stream: false,
                    stdin: false,
                    login: false,
                    path: vec![],
                    cmd: vec!["uname".into(), "-a".into()],
                }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert!(String::from_utf8(out).unwrap().contains("Linux k3s-node1"));
    }

    // exec QEMU single target with --stream and --timeout 0
    {
        let mut out = Vec::new();
        let mut cli = sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: true,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uname".into(), "-a".into()],
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        );
        cli.timeout = Some(0);
        pvectl::run(cli, &mut out).await.unwrap();
        assert!(String::from_utf8(out).unwrap().contains("Linux k3s-node1"));
    }

    for fmt in [OutputFormat::Json, OutputFormat::Plain, OutputFormat::Table] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Exec(ExecArgs {
                    target: None,
                    all: false,
                    match_glob: Some("k3s-*".into()),
                    running: true,
                    guest_type: None,
                    fuzzy: false,
                    cwd: None,
                    env: vec![],
                    script: None,
                    stream: false,
                    stdin: false,
                    login: false,
                    path: vec![],
                    cmd: vec!["uname".into(), "-a".into()],
                }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
    }

    // QEMU agent non-zero exitcode propagation
    let err_srv = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .mount(&err_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&err_srv)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("agent_exec.json")))
        .mount(&err_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "4242"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"exited": 1, "exitcode": 7, "out-data": "", "err-data": "boom\n"}
        })))
        .mount(&err_srv)
        .await;

    let err_cfg_path = dir.path().join("err_exec.toml");
    fs::write(
        &err_cfg_path,
        format!(
            "[defaults]\noutput = \"table\"\nconcurrency = 2\ntimeout_secs = 5\ninsecure = true\n[[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_CMD_TEST_CT_TOK\"\ninsecure = true\n",
            err_srv.uri()
        ),
    )
    .unwrap();
    let mut out = Vec::new();
    let exec_err = pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["false".into()],
            }),
            err_cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert_eq!(exec_err.exit_code(), 7);

    let mut out = Vec::new();
    let stream_exec_err = pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: true,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["false".into()],
            }),
            err_cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert_eq!(stream_exec_err.exit_code(), 7);

    // push / pull validation errors
    let sample_file = dir.path().join("sample.txt");
    fs::write(&sample_file, "hello\n").unwrap();
    for bad_push in [
        PushArgs {
            paths: vec![sample_file.to_string_lossy().into_owned()],
            mode: None,
            mkdir: false,
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PushArgs {
            paths: vec![
                sample_file.to_string_lossy().into_owned(),
                "no-colon".into(),
            ],
            mode: None,
            mkdir: false,
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PushArgs {
            paths: vec![sample_file.to_string_lossy().into_owned(), "caddy:".into()],
            mode: None,
            mkdir: false,
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PushArgs {
            paths: vec![
                dir.path()
                    .join("does-not-exist.txt")
                    .to_string_lossy()
                    .into_owned(),
                "caddy:/tmp/x".into(),
            ],
            mode: None,
            mkdir: false,
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PushArgs {
            paths: vec![
                dir.path().to_string_lossy().into_owned(),
                "caddy:/tmp/x".into(),
            ],
            mode: None,
            mkdir: false,
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PushArgs {
            paths: vec![
                sample_file.to_string_lossy().into_owned(),
                dir.path().to_string_lossy().into_owned(),
                "caddy:/tmp/".into(),
            ],
            mode: None,
            mkdir: false,
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PushArgs {
            paths: vec![
                sample_file.to_string_lossy().into_owned(),
                "caddy:/tmp/x".into(),
            ],
            mode: Some("999".into()),
            mkdir: false,
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PushArgs {
            paths: vec![
                sample_file.to_string_lossy().into_owned(),
                sample_file.to_string_lossy().into_owned(),
                "caddy:/tmp/".into(),
            ],
            mode: Some("999".into()),
            mkdir: true,
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
    ] {
        let mut out = Vec::new();
        assert!(matches!(
            pvectl::run(
                sample_cli(Commands::Push(bad_push), err_cfg_path.clone(), None, None),
                &mut out,
            )
            .await
            .unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
    }

    for bad_pull in [
        PullArgs {
            remote: "missing-colon".into(),
            local: dir.path().join("out.txt"),
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PullArgs {
            remote: "caddy:/etc/dir/".into(),
            local: dir.path().join("out.txt"),
            recursive: false,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
        PullArgs {
            remote: "caddy:/etc/dir/".into(),
            local: sample_file.clone(),
            recursive: true,
            running: false,
            guest_type: None,
            fuzzy: false,
            agent: false,
        },
    ] {
        let mut out = Vec::new();
        assert!(matches!(
            pvectl::run(
                sample_cli(Commands::Pull(bad_pull), err_cfg_path.clone(), None, None),
                &mut out,
            )
            .await
            .unwrap_err(),
            PvectlError::InvalidInput(_)
        ));
    }

    // wake tests: missing node, invalid url, check-only (Table & Json), direct UDP, missing mac, --wait timeout
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Wake(WakeArgs {
                    node: "missing".into(),
                    via: None,
                    wait: false,
                    check_only: false,
                    force: false,
                }),
                cfg_path.clone(),
                None,
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::NotFound { .. }
    ));

    let wake_cfg = resolved_for(
        "http://127.0.0.1:65432",
        "PVECTL_CMD_TEST_CT_TOK",
        OutputFormat::Table,
    );
    for fmt in [OutputFormat::Table, OutputFormat::Json] {
        let mut c = wake_cfg.clone();
        c.output = fmt;
        let mut out = Vec::new();
        pvectl::commands::wake::run(
            WakeArgs {
                node: "pve04".into(),
                via: None,
                wait: false,
                check_only: true,
                force: false,
            },
            &c,
            &mut out,
        )
        .await
        .unwrap();

        let mut out = Vec::new();
        pvectl::commands::wake::run(
            WakeArgs {
                node: "pve04".into(),
                via: None,
                wait: false,
                check_only: false,
                force: false,
            },
            &c,
            &mut out,
        )
        .await
        .unwrap();
    }

    let mut no_mac = wake_cfg.clone();
    no_mac.nodes[0].mac = None;
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::commands::wake::run(
            WakeArgs {
                node: "pve04".into(),
                via: None,
                wait: false,
                check_only: false,
                force: false,
            },
            &no_mac,
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::Config(_)
    ));

    let mut bad_url = wake_cfg.clone();
    bad_url.nodes[0].api_url = "not-a-url".into();
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::commands::wake::run(
            WakeArgs {
                node: "pve04".into(),
                via: None,
                wait: false,
                check_only: true,
                force: false,
            },
            &bad_url,
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidUrl { .. }
    ));

    let mut short_to = wake_cfg;
    short_to.timeout_secs = 1;
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::commands::wake::run(
            WakeArgs {
                node: "pve04".into(),
                via: None,
                wait: true,
                check_only: false,
                force: false,
            },
            &short_to,
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::Timeout { secs: 1, .. }
    ));
}

#[tokio::test]
async fn test_wait_polling_and_tasks_command() {
    let server = MockServer::start().await;
    let upid_ok = "UPID:pve04:00001001:000ABC01:67521000:vzstart:101:root@pam!pvectl:";
    let upid_fail = "UPID:pve04:00001002:000ABC02:67521001:qmstop:201:root@pam!pvectl:";
    let upid_snap = "UPID:pve04:00001003:000ABC03:67521002:vzsnapshot:101:root@pam!pvectl:";
    let upid_timeout = "UPID:pve04:00001004:000ABC04:67521003:vzreboot:101:root@pam!pvectl:";

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;

    // LXC power ops returning UPIDs
    for action in ["start", "stop", "shutdown"] {
        Mock::given(method("POST"))
            .and(path(format!(
                "/api2/json/nodes/pve04/lxc/101/status/{action}"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_ok})))
            .mount(&server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/reboot"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_timeout})))
        .mount(&server)
        .await;

    // QEMU power ops returning OK or failing UPID
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_ok})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/shutdown"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_fail})))
        .mount(&server)
        .await;

    // Snapshot ops returning UPIDs
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_snap})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api2/json/nodes/pve04/lxc/101/snapshot/pre-upgrade/rollback",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_snap})))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot/pre-upgrade"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_fail})))
        .mount(&server)
        .await;

    // Task status endpoints
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_ok}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_snap}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running" }
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_snap}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_fail}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "TASK ERROR: lock failed" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_timeout}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running" }
        })))
        .mount(&server)
        .await;

    // Node tasks list endpoints
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "50"))
        .and(query_param("source", "all"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "10"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "10"))
        .and(query_param("statusfilter", "ok"))
        .and(query_param("source", "archive"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "10"))
        .and(query_param("errors", "1"))
        .and(query_param("source", "archive"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;

    std::env::set_var("PVECTL_CMD_TEST_TASKS_TOK", "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(
        dir.path(),
        &server.uri(),
        "PVECTL_CMD_TEST_TASKS_TOK",
        "table",
        true,
    );

    // ct start/stop/shutdown --wait across Table/Json/Plain
    for (cmd, fmt) in [
        (
            CtCommands::Start(GuestPowerArgs {
                target: Some("101".into()),
                wait: true,
                ..Default::default()
            }),
            OutputFormat::Table,
        ),
        (
            CtCommands::Stop(GuestPowerArgs {
                target: Some("101".into()),
                wait: true,
                ..Default::default()
            }),
            OutputFormat::Json,
        ),
        (
            CtCommands::Shutdown(GuestPowerArgs {
                target: Some("101".into()),
                wait: true,
                ..Default::default()
            }),
            OutputFormat::Plain,
        ),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs { command: cmd }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("OK"));
    }

    // ct restart --wait timeout (timeout = 1s)
    let mut timeout_cli = sample_cli(
        Commands::Ct(CtArgs {
            command: CtCommands::Restart(GuestPowerArgs {
                target: Some("101".into()),
                wait: true,
                ..Default::default()
            }),
        }),
        cfg_path.clone(),
        None,
        None,
    );
    timeout_cli.timeout = Some(1);
    let mut out = Vec::new();
    let to_err = pvectl::run(timeout_cli, &mut out).await.unwrap_err();
    assert!(matches!(to_err, PvectlError::Timeout { secs: 1, .. }));

    // vm start --wait OK & vm shutdown --wait TaskFailed
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Start(GuestPowerArgs {
                    target: Some("201".into()),
                    wait: true,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let vm_text = String::from_utf8(out).unwrap();
    assert!(vm_text.contains("\"task_status\": \"OK\""));

    let mut out = Vec::new();
    let vm_fail = pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Shutdown(GuestPowerArgs {
                    target: Some("201".into()),
                    wait: true,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(vm_fail, PvectlError::TaskFailed { .. }));
    assert_eq!(vm_fail.exit_code(), 1);

    // snap create/rollback --wait OK & snap del --wait TaskFailed
    for (cmd, fmt) in [
        (
            SnapCommands::Create {
                target: "101".into(),
                name: "s-wait".into(),
                description: None,
                vmstate: false,
                wait: true,
            },
            OutputFormat::Table,
        ),
        (
            SnapCommands::Rollback {
                target: "101".into(),
                name: "pre-upgrade".into(),
                wait: true,
                force: true,
            },
            OutputFormat::Json,
        ),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Snap(SnapArgs { command: cmd }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert!(String::from_utf8(out).unwrap().contains("OK"));
    }

    let mut out = Vec::new();
    let snap_fail = pvectl::run(
        sample_cli(
            Commands::Snap(SnapArgs {
                command: SnapCommands::Del {
                    target: "101".into(),
                    name: "pre-upgrade".into(),
                    wait: true,
                    force: true,
                },
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(snap_fail, PvectlError::TaskFailed { .. }));

    // pvectl tasks across Table/Json/Plain and filters
    for fmt in [OutputFormat::Table, OutputFormat::Json, OutputFormat::Plain] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Tasks(TasksArgs {
                    limit: 50,
                    start: None,
                    status: None,
                    errors: false,
                    since: None,
                    until: None,
                    task_type: None,
                    vmid: None,
                    guest: None,
                    user: None,
                    command: None,
                }),
                cfg_path.clone(),
                Some(fmt),
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("vzstart"));
        assert!(text.contains("vzsnapshot"));
    }

    for (args, expected, forbidden) in [
        (
            TasksArgs {
                limit: 10,
                start: None,
                status: Some(TaskStatusFilter::Running),
                errors: false,
                since: None,
                until: None,
                task_type: None,
                vmid: None,
                guest: None,
                user: None,
                command: None,
            },
            "00001001",
            "00001002",
        ),
        (
            TasksArgs {
                limit: 10,
                start: None,
                status: Some(TaskStatusFilter::Ok),
                errors: false,
                since: None,
                until: None,
                task_type: None,
                vmid: None,
                guest: None,
                user: None,
                command: None,
            },
            "00001002",
            "00001003",
        ),
        (
            TasksArgs {
                limit: 10,
                start: None,
                status: Some(TaskStatusFilter::Error),
                errors: true,
                since: None,
                until: None,
                task_type: None,
                vmid: None,
                guest: None,
                user: None,
                command: None,
            },
            "00001003",
            "00001002",
        ),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Tasks(args),
                cfg_path.clone(),
                Some(OutputFormat::Plain),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains(expected));
        assert!(!text.contains(forbidden));
    }

    // contradictory --errors + --status ok -> InvalidInput
    let mut out = Vec::new();
    let bad_flags = pvectl::run(
        sample_cli(
            Commands::Tasks(TasksArgs {
                limit: 10,
                start: None,
                status: Some(TaskStatusFilter::Ok),
                errors: true,
                since: None,
                until: None,
                task_type: None,
                vmid: None,
                guest: None,
                user: None,
                command: None,
            }),
            cfg_path,
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(bad_flags, PvectlError::InvalidInput(_)));

    // multi-node tasks aggregation with one unreachable node warning
    let dead_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_port = dead_listener.local_addr().unwrap().port();
    drop(dead_listener);
    let mut multi_cfg = resolved_for(
        &server.uri(),
        "PVECTL_CMD_TEST_TASKS_TOK",
        OutputFormat::Plain,
    );
    multi_cfg.nodes.push(NodeConfig {
        name: "pve-dead".to_string(),
        api_url: format!("http://127.0.0.1:{dead_port}"),
        ssh_host: None,
        token_id: None,
        token_env: Some("PVECTL_CMD_TEST_TASKS_TOK".to_string()),
        token_cmd: None,
        keyring_user: None,
        mac: None,
        broadcast: None,
        wol_relay: None,
        insecure: Some(true),
    });
    let mut out = Vec::new();
    pvectl::commands::tasks::run(
        TasksArgs {
            limit: 50,
            start: None,
            status: None,
            errors: false,
            since: None,
            until: None,
            task_type: None,
            vmid: None,
            guest: None,
            user: None,
            command: None,
        },
        &multi_cfg,
        &mut out,
    )
    .await
    .unwrap();
    let multi_text = String::from_utf8(out).unwrap();
    assert!(multi_text.contains("UPID:pve04:00001001"));
}

#[tokio::test]
async fn test_run_storage_subcommand() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("storages.json")))
        .mount(&server)
        .await;

    std::env::set_var("PVECTL_CMD_TEST_STORAGE_TOK", "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(
        dir.path(),
        &server.uri(),
        "PVECTL_CMD_TEST_STORAGE_TOK",
        "table",
        true,
    );

    // Table, Json, Plain outputs
    for fmt in [OutputFormat::Table, OutputFormat::Json, OutputFormat::Plain] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Storage(StorageArgs {
                    content: None,
                    active: false,
                    command: None,
                }),
                cfg_path.clone(),
                Some(fmt),
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        match fmt {
            OutputFormat::Table => {
                assert!(text.contains('┌'));
                assert!(text.contains("NODE"));
                assert!(text.contains("TYPE"));
                assert!(text.contains("USE%"));
                assert!(text.contains("pve04"));
                assert!(text.contains("local"));
                assert!(text.contains("10.0G"));
                assert!(text.contains("10.0%"));
            }
            OutputFormat::Json => {
                assert!(text.contains("\"local\""));
                assert!(text.contains("\"local-lvm\""));
                assert!(text.contains("\"nfs-backup\""));
                assert!(text.contains("\"used_fraction\": 0.5"));
                assert!(text.contains("\"node\": \"pve04\""));
            }
            OutputFormat::Plain => {
                assert!(text.contains(
                    "pve04\tlocal\tdir\tactive\t10.0G\t90.0G\t100.0G\t10.0%\tbackup,iso,vztmpl"
                ));
                assert!(text.contains("local-lvm\t"));
                assert!(text.contains("nfs-backup\t"));
                assert!(text.contains("\tinactive\t"));
                assert!(text.contains("-\t-\t-\t-"));
            }
        }
    }

    // --content iso (matches local and nfs-backup, excludes local-lvm)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: Some("iso".to_string()),
                active: false,
                command: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("local\t"));
    assert!(text.contains("nfs-backup\t"));
    assert!(!text.contains("local-lvm"));

    // --active (excludes nfs-backup)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: true,
                command: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("local\t"));
    assert!(text.contains("local-lvm\t"));
    assert!(!text.contains("nfs-backup"));

    // --content iso --active (only local)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: Some("iso".to_string()),
                active: true,
                command: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("local\t"));
    assert!(!text.contains("local-lvm"));
    assert!(!text.contains("nfs-backup"));

    // --content images (only local-lvm)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: Some("images".to_string()),
                active: false,
                command: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("local-lvm\t"));
    assert!(!text.contains("nfs-backup"));

    // empty --content -> InvalidInput
    let mut out = Vec::new();
    let bad = pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: Some("  ".to_string()),
                active: false,
                command: None,
            }),
            cfg_path,
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(bad, PvectlError::InvalidInput(_)));

    // Multi-node aggregation: 1 reachable + 1 dead node succeeds with warning
    let dead_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_port = dead_listener.local_addr().unwrap().port();
    drop(dead_listener);
    let mut multi_cfg = resolved_for(
        &server.uri(),
        "PVECTL_CMD_TEST_STORAGE_TOK",
        OutputFormat::Plain,
    );
    multi_cfg.nodes.push(NodeConfig {
        name: "pve-dead".to_string(),
        api_url: format!("http://127.0.0.1:{dead_port}"),
        ssh_host: None,
        token_id: None,
        token_env: Some("PVECTL_CMD_TEST_STORAGE_TOK".to_string()),
        token_cmd: None,
        keyring_user: None,
        mac: None,
        broadcast: None,
        wol_relay: None,
        insecure: Some(true),
    });
    let mut out = Vec::new();
    pvectl::commands::storage::run(
        StorageArgs {
            content: None,
            active: false,
            command: None,
        },
        &multi_cfg,
        &mut out,
    )
    .await
    .unwrap();
    let multi_text = String::from_utf8(out).unwrap();
    assert!(multi_text.contains("pve04\tlocal\t"));

    // All nodes dead -> returns Err
    let dead_cfg = resolved_for(
        &format!("http://127.0.0.1:{dead_port}"),
        "PVECTL_CMD_TEST_STORAGE_TOK",
        OutputFormat::Plain,
    );
    let mut out = Vec::new();
    assert!(pvectl::commands::storage::run(
        StorageArgs {
            content: None,
            active: false,
            command: None,
        },
        &dead_cfg,
        &mut out,
    )
    .await
    .is_err());
}

#[tokio::test]
async fn test_run_auth_status_env() {
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(
        dir.path(),
        "https://192.0.2.10:8006",
        "PVECTL_CMD_TEST_AUTH_TOK",
        "table",
        false,
    );
    let secret = "super-secret-auth-status-987";
    std::env::set_var(
        "PVECTL_CMD_TEST_AUTH_TOK",
        format!("root@pam!pvectl={secret}"),
    );

    for fmt in [OutputFormat::Json, OutputFormat::Table, OutputFormat::Plain] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Auth(AuthArgs {
                    command: AuthCommands::Status,
                }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let rendered = String::from_utf8(out).unwrap();
        assert!(rendered.contains("pve04"));
        assert!(rendered.contains("env"));
        assert!(!rendered.contains(secret));
    }
}

#[test]
fn test_run_with_auth_set_rm_status() {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::io::Cursor;

    use pvectl::commands::auth::{
        inspect_node_auth, run_with, KeyringProbe, KeyringStore, TokenSource,
    };

    struct InMemoryKeyring(RefCell<HashMap<String, String>>);

    impl KeyringStore for InMemoryKeyring {
        fn set(&self, account: &str, token: &str) -> pvectl::error::Result<()> {
            self.0
                .borrow_mut()
                .insert(account.to_string(), token.to_string());
            Ok(())
        }
        fn delete(&self, account: &str) -> pvectl::error::Result<()> {
            self.0
                .borrow_mut()
                .remove(account)
                .map(|_| ())
                .ok_or_else(|| PvectlError::NotFound {
                    target: format!("keyring token for '{account}'"),
                })
        }
        fn probe(&self, account: &str, token_id: Option<&str>) -> KeyringProbe {
            match self.0.borrow().get(account) {
                Some(v) => match normalize_api_token_with_id(v, token_id) {
                    Ok(_) => KeyringProbe::Present,
                    Err(e) => KeyringProbe::Invalid(e.to_string()),
                },
                None => KeyringProbe::Missing,
            }
        }
    }

    let store = InMemoryKeyring(RefCell::new(HashMap::new()));
    let mut cfg = resolved_for(
        "https://192.0.2.10:8006",
        "PVECTL_AUTH_MOCK_UNSET",
        OutputFormat::Json,
    );
    cfg.nodes[0].keyring_user = Some("pve04-acct".to_string());

    // set --stdin
    let mut out = Vec::new();
    run_with(
        AuthArgs {
            command: AuthCommands::Set {
                node: "pve04".into(),
                stdin: true,
            },
        },
        &cfg,
        &store,
        &mut Cursor::new(b"root@pam!pvectl=kr-tok-123\n"),
        |_| unreachable!(),
        |_| None,
        &mut out,
    )
    .unwrap();
    let set_out = String::from_utf8(out).unwrap();
    assert!(set_out.contains("\"action\": \"stored\""));
    assert!(!set_out.contains("kr-tok-123"));

    // status -> keyring
    let mut out = Vec::new();
    run_with(
        AuthArgs {
            command: AuthCommands::Status,
        },
        &cfg,
        &store,
        &mut Cursor::new(b""),
        |_| unreachable!(),
        |_| None,
        &mut out,
    )
    .unwrap();
    let st_out = String::from_utf8(out).unwrap();
    assert!(st_out.contains("\"source\": \"keyring\""));
    assert!(!st_out.contains("kr-tok-123"));

    // set via interactive prompt + inspect invalid env
    let mut out = Vec::new();
    run_with(
        AuthArgs {
            command: AuthCommands::Set {
                node: "pve04".into(),
                stdin: false,
            },
        },
        &cfg,
        &store,
        &mut Cursor::new(b""),
        |_| Ok("PVEAPIToken=root@pam!pvectl=prompt-tok-456".to_string()),
        |_| None,
        &mut out,
    )
    .unwrap();
    assert!(!String::from_utf8(out).unwrap().contains("prompt-tok-456"));

    let bad_env = inspect_node_auth(&cfg.nodes[0], &store, |_| Some("bad".to_string()));
    assert_eq!(bad_env.source, TokenSource::Invalid);
    assert!(bad_env.detail.contains("env var"));
    assert!(bad_env.detail.contains("user@realm!tokenid=secret"));
    assert!(!bad_env.detail.contains("bad"));

    // rm -> missing
    let mut out = Vec::new();
    run_with(
        AuthArgs {
            command: AuthCommands::Rm {
                node: "pve04".into(),
                force: true,
            },
        },
        &cfg,
        &store,
        &mut Cursor::new(b""),
        |_| unreachable!(),
        |_| None,
        &mut out,
    )
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("\"action\": \"removed\""));

    let miss = inspect_node_auth(&cfg.nodes[0], &store, |_| None);
    assert_eq!(miss.source, TokenSource::Missing);
}

#[tokio::test]
async fn test_run_guest_clone_and_rm() {
    // 1. Safety guard check: rm without --force/--yes fails BEFORE any HTTP request is made.
    let guard_server = MockServer::start().await;
    std::env::set_var("PVECTL_CMD_TEST_CLONE_TOK", "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let guard_cfg = write_cfg(
        dir.path(),
        &guard_server.uri(),
        "PVECTL_CMD_TEST_CLONE_TOK",
        "table",
        false,
    );

    for cmd in [
        Commands::Ct(CtArgs {
            command: CtCommands::Rm(GuestRmArgs {
                target: "101".into(),
                force: false,
                purge: false,
                wait: false,
            }),
        }),
        Commands::Vm(VmArgs {
            command: VmCommands::Rm(GuestRmArgs {
                target: "201".into(),
                force: false,
                purge: true,
                wait: true,
            }),
        }),
    ] {
        let mut out = Vec::new();
        let err = pvectl::run(sample_cli(cmd, guard_cfg.clone(), None, None), &mut out)
            .await
            .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
        assert!(err.to_string().contains("--force"));
    }
    assert!(guard_server.received_requests().await.unwrap().is_empty());

    // 2. Full clone & rm flow against mock PVE API
    let server = MockServer::start().await;
    let upid_ct_clone = "UPID:pve04:00003001:000ABCDE:67521000:vzclone:101:root@pam!pvectl:";
    let upid_vm_clone = "UPID:pve04:00003002:000ABCDF:67521001:qmclone:201:root@pam!pvectl:";
    let upid_ct_rm = "UPID:pve04:00003003:000ABCE0:67521002:vzdestroy:101:root@pam!pvectl:";
    let upid_vm_rm = "UPID:pve04:00003004:000ABCE1:67521003:qmdestroy:201:root@pam!pvectl:";

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "250"})))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/clone"))
        .and(body_json(json!({
            "newid": 150,
            "hostname": "caddy-clone",
            "target": "pve05",
            "storage": "local-lvm",
            "full": 1
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_ct_clone})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/clone"))
        .and(body_json(json!({
            "newid": 250,
            "name": "k3s-node2"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_vm_clone})))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101"))
        .and(query_param("purge", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_ct_rm})))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/qemu/201"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": upid_vm_rm})))
        .mount(&server)
        .await;

    for upid in [upid_ct_clone, upid_vm_clone, upid_ct_rm, upid_vm_rm] {
        Mock::given(method("GET"))
            .and(path(format!("/api2/json/nodes/pve04/tasks/{upid}/status")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "stopped", "exitstatus": "OK" }
            })))
            .mount(&server)
            .await;
    }

    let cfg_path = write_cfg(
        dir.path(),
        &server.uri(),
        "PVECTL_CMD_TEST_CLONE_TOK",
        "table",
        false,
    );

    // ct clone with explicit --newid, --hostname, --target, --storage, --full, --wait (table & json)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Clone(GuestCloneArgs {
                    source: "101".into(),
                    name: Some("caddy-clone".into()),
                    newid: Some(150),
                    target_node: Some("pve05".into()),
                    storage: Some("local-lvm".into()),
                    full: true,
                    wait: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_table = String::from_utf8(out).unwrap();
    assert!(ct_table.contains("150"));
    assert!(ct_table.contains("caddy-clone"));
    assert!(ct_table.contains("pve05"));
    assert!(ct_table.contains("OK"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Clone(GuestCloneArgs {
                    source: "caddy".into(),
                    name: Some("caddy-clone".into()),
                    newid: Some(150),
                    target_node: Some("pve05".into()),
                    storage: Some("local-lvm".into()),
                    full: true,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(ct_json["newid"], 150);
    assert_eq!(ct_json["target_node"], "pve05");
    assert_eq!(ct_json["full"], true);

    // vm clone with omitted --newid (auto-allocated via cluster/nextid)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Clone(GuestCloneArgs {
                    source: "k3s-node1".into(),
                    name: Some("k3s-node2".into()),
                    newid: None,
                    target_node: None,
                    storage: None,
                    full: false,
                    wait: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let vm_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(vm_json["newid"], 250);
    assert_eq!(vm_json["target_node"], "pve04");
    assert_eq!(vm_json["task_status"], "OK");

    // Wrong-kind rejection
    let mut out = Vec::new();
    let wrong_clone = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Clone(GuestCloneArgs {
                    source: "201".into(),
                    name: None,
                    newid: Some(300),
                    target_node: None,
                    storage: None,
                    full: false,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(wrong_clone, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let wrong_rm = pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Rm(GuestRmArgs {
                    target: "101".into(),
                    force: true,
                    purge: false,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(wrong_rm, PvectlError::InvalidInput(_)));

    // ct rm --force --purge --wait
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Rm(GuestRmArgs {
                    target: "101".into(),
                    force: true,
                    purge: true,
                    wait: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_rm_table = String::from_utf8(out).unwrap();
    assert!(ct_rm_table.contains("destroy"));
    assert!(ct_rm_table.contains("OK"));

    // vm rm --force --wait (without purge)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Rm(GuestRmArgs {
                    target: "201".into(),
                    force: true,
                    purge: false,
                    wait: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let vm_rm_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(vm_rm_json["action"], "destroy");
    assert_eq!(vm_rm_json["purge"], false);
    assert_eq!(vm_rm_json["task_status"], "OK");
}

#[tokio::test]
async fn test_logs_default_since_and_tail_first_run() {
    let server = MockServer::start().await;

    // First page returns total=50 > limit=5 -> triggers tail request with start=45
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 50,
            "data": [{"n": 1, "t": "old head line"}]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "45"))
        .and(query_param("limit", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 50,
            "data": [
                {"n": 46, "t": "recent tail line 46"},
                {"n": 50, "t": "recent tail line 50"}
            ]
        })))
        .mount(&server)
        .await;

    std::env::set_var("PVECTL_CMD_TEST_LOGS_TOK", "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(
        dir.path(),
        &server.uri(),
        "PVECTL_CMD_TEST_LOGS_TOK",
        "plain",
        false,
    );

    // 1. Bare `logs --limit 5` sends default `since` (~1h ago) and returns tail lines
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Logs(LogsArgs {
                level: None,
                service: None,
                limit: 5,
                since: None,
                until: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("recent tail line 50"));
    assert!(!text.contains("old head line"));

    let reqs = server.received_requests().await.unwrap();
    assert_eq!(reqs.len(), 2);
    for req in &reqs {
        let q = req.url.query().unwrap_or_default();
        assert!(q.contains("since="), "expected default since in query: {q}");
    }

    // 2. `--since all` omits `since` query param completely
    let server_all = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("since"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2,
            "data": [{"n": 1, "t": "full history entry"}]
        })))
        .expect(1)
        .mount(&server_all)
        .await;

    let cfg_all = write_cfg(
        dir.path(),
        &server_all.uri(),
        "PVECTL_CMD_TEST_LOGS_TOK",
        "plain",
        false,
    );
    let mut out_all = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Logs(LogsArgs {
                level: None,
                service: None,
                limit: 5,
                since: Some("all".into()),
                until: None,
            }),
            cfg_all,
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out_all,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out_all)
        .unwrap()
        .contains("full history entry"));

    // 3. Config `[defaults].logs_since = "all"` omits `since` when `--since` is omitted
    let server_cfg_all = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("since"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{"n": 1, "t": "config all history"}]
        })))
        .expect(1)
        .mount(&server_cfg_all)
        .await;

    let cfg_custom_path = dir.path().join("pvectl-logs-all.toml");
    fs::write(
        &cfg_custom_path,
        format!(
            r#"
[defaults]
output = "plain"
timeout_secs = 5
insecure = true
logs_since = "all"

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "PVECTL_CMD_TEST_LOGS_TOK"
insecure = true
"#,
            server_cfg_all.uri()
        ),
    )
    .unwrap();

    let mut out_cfg_all = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Logs(LogsArgs {
                level: None,
                service: None,
                limit: 5,
                since: None,
                until: None,
            }),
            cfg_custom_path,
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out_cfg_all,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out_cfg_all)
        .unwrap()
        .contains("config all history"));
}

#[tokio::test]
async fn test_run_guest_config_set_and_node_exec_validation() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "name": "k3s-node1",
                "memory": 4096,
                "onboot": true,
                "usb0": "host=0bc2:ab31"
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "hostname": "caddy",
                "memory": 512,
                "cores": 2
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .and(body_json(json!({ "usb0": "host=0bc2:ab31" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .and(body_json(json!({ "cores": "4", "memory": "2048" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    std::env::set_var("PVECTL_CMD_TEST_CFG_TOK", "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(
        dir.path(),
        &server.uri(),
        "PVECTL_CMD_TEST_CFG_TOK",
        "table",
        false,
    );

    // 1. vm config in Json, Plain, Table
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Config {
                    target: "201".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed["name"], "k3s-node1");
    assert_eq!(parsed["memory"], 4096);
    assert_eq!(parsed["usb0"], "host=0bc2:ab31");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Config {
                    target: "k3s-node1".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "memory\t4096\nname\tk3s-node1\nonboot\ttrue\nusb0\thost=0bc2:ab31\n"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Config {
                    target: "caddy".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let tbl = String::from_utf8(out).unwrap();
    assert!(tbl.contains("KEY"));
    assert!(tbl.contains("hostname"));
    assert!(tbl.contains("caddy"));

    // 2. Wrong-kind rejection
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Config {
                        target: "101".into(),
                    },
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Config {
                        target: "201".into(),
                    },
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // 3. vm set & ct set in Json, Plain, Table + validation errors
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Set(GuestSetArgs {
                    target: "201".into(),
                    pairs: vec!["usb0=host=0bc2:ab31".into()],
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let set_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(set_json["vmid"], 201);
    assert_eq!(set_json["updated"]["usb0"], "host=0bc2:ab31");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Set(GuestSetArgs {
                    target: "caddy".into(),
                    pairs: vec!["memory=2048".into(), "cores=4".into()],
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "pve04\t101\tcaddy\tcores\t4\npve04\t101\tcaddy\tmemory\t2048\n"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Set(GuestSetArgs {
                    target: "201".into(),
                    pairs: vec!["usb0=host=0bc2:ab31".into()],
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let set_tbl = String::from_utf8(out).unwrap();
    assert!(set_tbl.contains("usb0"));
    assert!(set_tbl.contains("host=0bc2:ab31"));

    // Malformed key=value fails with InvalidInput before API calls
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Set(GuestSetArgs {
                        target: "201".into(),
                        pairs: vec!["not-a-pair".into()],
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // Wrong-kind rejection for set
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Set(GuestSetArgs {
                        target: "201".into(),
                        pairs: vec!["memory=1024".into()],
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // 4. node exec validation (unknown node, --stream + json)
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Exec(NodeExecArgs {
                        node: Some("missing-node".into()),
                        cmd: vec!["lsusb".into()],
                        ..Default::default()
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Plain),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::NotFound { .. }
    ));

    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Exec(NodeExecArgs {
                        node: Some("pve04".into()),
                        stream: true,
                        cmd: vec!["lsusb".into()],
                        ..Default::default()
                    }),
                }),
                cfg_path,
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));
}

#[tokio::test]
async fn test_ct_export_and_templates_refresh_workflows() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": 999})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"kversion": "Linux 6.8.12-8-pve x86_64 GNU/Linux"}
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("storages.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage/local/content"))
        .and(query_param("content", "vztmpl"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("templates.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "upid": "UPID:pve04:0000ABCD:00012345:67521020:vzdump:101:root@pam:",
                    "node": "pve04",
                    "type": "vzdump",
                    "id": "101",
                    "user": "root@pam",
                    "starttime": 1764972020
                }
            ]
        })))
        .mount(&server)
        .await;

    let env_name = "PVECTL_TEST_TPL_WORKFLOW";
    std::env::set_var(env_name, "root@pam!pvectl=secret");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);

    // 1. ct export skips cleanly when active vzdump is running (JSON + Table)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Export(CtExportArgs {
                    target: "101".into(),
                    dest: "custom-debian".into(),
                    compress: ExportCompress::Zstd,
                    dumpdir: "/var/lib/vz/template/cache".into(),
                    storage: "local".into(),
                    force: false,
                    dry_run: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed["status"], "skipped");
    assert_eq!(
        parsed["active_vzdump"],
        "UPID:pve04:0000ABCD:00012345:67521020:vzdump:101:root@pam:"
    );
    assert_eq!(parsed["dest"], "custom-debian.tar.zst");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Export(CtExportArgs {
                    target: "101".into(),
                    dest: "custom-debian".into(),
                    compress: ExportCompress::Zstd,
                    dumpdir: "/var/lib/vz/template/cache".into(),
                    storage: "local".into(),
                    force: false,
                    dry_run: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("skipped"));

    // 2. ct export rejects QEMU VM target
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Export(CtExportArgs {
                        target: "201".into(),
                        dest: "vm-export".into(),
                        compress: ExportCompress::Zstd,
                        dumpdir: "/var/lib/vz/template/cache".into(),
                        storage: "local".into(),
                        force: false,
                        dry_run: true,
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // 3. templates refresh requires --node
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Templates(TemplatesArgs {
                    storage: None,
                    command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs::default())),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // 4. templates refresh rejects --storage before subcommand
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Templates(TemplatesArgs {
                    storage: Some("local".into()),
                    command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs::default())),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // 5. templates refresh skips cleanly when active vzdump is running (JSON + Table)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs::default())),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed["status"], "skipped");
    assert_eq!(
        parsed["active_vzdump"],
        "UPID:pve04:0000ABCD:00012345:67521020:vzdump:101:root@pam:"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs::default())),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("skipped"));

    // 6. templates refresh --dry-run resolves base template & next VMID
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs {
                    dry_run: true,
                    ..Default::default()
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed["status"], "dry-run");
    assert_eq!(parsed["builder_vmid"], "999");
    assert!(parsed["base"]
        .as_str()
        .unwrap()
        .contains("debian-13-standard"));

    // 7. templates ls subcommand lists templates
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Ls {
                    storage: Some("local".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("debian-13-standard"));

    // 8. Fresh server with NO active vzdump -> ct export --dry-run succeeds cleanly
    let idle_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&idle_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&idle_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .mount(&idle_server)
        .await;

    let idle_cfg = write_cfg(dir.path(), &idle_server.uri(), env_name, "json", false);
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Export(CtExportArgs {
                    target: "101".into(),
                    dest: "custom-debian".into(),
                    compress: ExportCompress::Zstd,
                    dumpdir: "/var/lib/vz/template/cache".into(),
                    storage: "local".into(),
                    force: false,
                    dry_run: true,
                }),
            }),
            idle_cfg,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed["status"], "dry-run");
    assert_eq!(parsed["dest"], "custom-debian.tar.zst");
    assert!(parsed["command"]
        .as_str()
        .unwrap()
        .contains("vzdump 101 --mode stop --compress zstd"));
}

#[tokio::test]
async fn test_exec_ip_running_fuzzy_and_cluster_status() {
    let env_name = "PVECTL_CMD_TEST_ISSUE12_TOK";
    std::env::set_var(env_name, "root@pam!pvectl=tok123");

    let srv3 = MockServer::start().await;
    let srv4 = MockServer::start().await;

    // pve03 has stopped homepage (117)
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv3)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 117, "name": "homepage", "status": "stopped" }
            ]
        })))
        .mount(&srv3)
        .await;

    // pve04 has running homepage (110) and running home-assistant (112)
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 112, "name": "home-assistant", "status": "running" }
            ]
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 110, "name": "homepage", "status": "running" }
            ]
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/110/agent/network-get-interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "result": [
                    { "name": "eth0", "ip-addresses": [{ "ip-address": "10.0.0.110", "ip-address-type": "ipv4" }] }
                ]
            }
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/112/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "name": "eth0", "inet": "10.0.0.112/24" }
            ]
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/110/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 77 } })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/110/agent/exec-status"))
        .and(query_param("pid", "77"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "exitcode": 0, "out-data": "homepage-pve04\n", "err-data": "" }
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("cluster_status.json")))
        .mount(&srv4)
        .await;
    // srv3 returns 500 for cluster/status to verify partial-node warning fallback
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(500).set_body_string("cluster down"))
        .mount(&srv3)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"table\"\nconcurrency = 4\ntimeout_secs = 5\ninsecure = true\n\
             [[nodes]]\nname = \"pve03\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n",
            srv3.uri(),
            srv4.uri()
        ),
    )
    .unwrap();

    // 1. exec homepage without --running is ambiguous
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("homepage".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["hostname".into()],
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::AmbiguousTarget { .. }));

    // 2. exec --running homepage resolves to running pve04/110
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("homepage".into()),
                all: false,
                match_glob: None,
                running: true,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["hostname".into()],
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "homepage-pve04");

    // 3. exec --fuzzy --all is rejected
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: None,
                all: true,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: true,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uptime".into()],
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    // 4. ip --running disambiguates homepage and ip --fuzzy resolves home_assistant -> home-assistant
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "homepage".into(),
                guest_type: None,
                ipv6: false,
                running: true,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "10.0.0.110");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "home_assistant".into(),
                guest_type: None,
                ipv6: false,
                running: false,
                fuzzy: true,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "10.0.0.112");

    // 5. cluster status (Table, Plain, Json) with partial-node warning fallback
    for fmt in [OutputFormat::Table, OutputFormat::Plain, OutputFormat::Json] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Cluster(ClusterArgs {
                    command: ClusterCommands::Status(AllClustersArgs::default()),
                }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("homelab"));
        assert!(text.contains("pve01"));
        if fmt == OutputFormat::Json {
            let v: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(v["quorate"], true);
            assert_eq!(v["online_votes"], 2);
            assert_eq!(v["total_votes"], 3);
        }
    }
}

struct BrokenPipeWriter {
    remaining: usize,
}

impl BrokenPipeWriter {
    fn new(limit: usize) -> Self {
        Self { remaining: limit }
    }
}

impl std::io::Write for BrokenPipeWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.remaining == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "broken pipe",
            ));
        }
        let n = buf.len().min(self.remaining);
        self.remaining -= n;
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn test_broken_pipe_error_handling() {
    let bp_io = PvectlError::Io(std::io::Error::new(
        std::io::ErrorKind::BrokenPipe,
        "broken pipe",
    ));
    assert!(bp_io.is_broken_pipe());
    assert_eq!(bp_io.exit_code(), 0);

    let other_io = PvectlError::Io(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "denied",
    ));
    assert!(!other_io.is_broken_pipe());
    assert_eq!(other_io.exit_code(), 1);

    let payload = json!([{"vmid": 101, "name": "caddy", "status": "running"}]);
    let json_bp_err = serde_json::to_writer_pretty(&mut BrokenPipeWriter::new(4), &payload)
        .expect_err("expected broken pipe from serde_json");
    let bp_json = PvectlError::Json(json_bp_err);
    assert!(bp_json.is_broken_pipe());
    assert_eq!(bp_json.exit_code(), 0);

    let parse_err = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
    let non_bp_json = PvectlError::Json(parse_err);
    assert!(!non_bp_json.is_broken_pipe());
    assert_eq!(non_bp_json.exit_code(), 1);

    let not_found = PvectlError::NotFound { target: "x".into() };
    assert!(!not_found.is_broken_pipe());
    assert_eq!(not_found.exit_code(), 1);

    for fmt in [OutputFormat::Json, OutputFormat::Plain, OutputFormat::Table] {
        let mut writer = BrokenPipeWriter::new(4);
        let err = write_output(
            &mut writer,
            fmt,
            &["VMID", "NAME"],
            vec![vec!["101".into(), "caddy".into()]],
            &payload,
        )
        .expect_err("expected broken pipe from write_output");
        assert!(err.is_broken_pipe(), "format {fmt:?} was not broken pipe");
        assert_eq!(err.exit_code(), 0);
    }

    let mut comp_writer = BrokenPipeWriter::new(16);
    let comp_err =
        pvectl::commands::completions::generate_completions(Shell::Bash, &mut comp_writer)
            .expect_err("expected broken pipe from generate_completions");
    assert!(comp_err.is_broken_pipe());
    assert_eq!(comp_err.exit_code(), 0);
}

#[tokio::test]
async fn test_resolve_command() {
    let env_name = "PVECTL_TEST_RESOLVE_TOKEN";
    unsafe { std::env::set_var(env_name, "user@pam!tok=secret") };

    let srv3 = MockServer::start().await;
    let srv4 = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 101, "name": "homepage", "status": "stopped" },
                { "vmid": 102, "name": "shared-app", "status": "stopped" }
            ]
        })))
        .mount(&srv3)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 201, "name": "db-vm", "status": "running" }
            ]
        })))
        .mount(&srv3)
        .await;
    // Stopped guest should never trigger interface lookup even with --with-ip
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc/102/interfaces"))
        .respond_with(ResponseTemplate::new(500).set_body_string("should not be called"))
        .expect(0)
        .mount(&srv3)
        .await;
    // Running QEMU VM with guest agent disabled returns HTTP 500 -> graceful None IP
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve03/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(500).set_body_string("QEMU guest agent is not running"))
        .mount(&srv3)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 110, "name": "homepage", "status": "running" },
                { "vmid": 112, "name": "home-assistant", "status": "running" },
                { "vmid": 113, "name": "home-assistant-proxy", "status": "running" }
            ]
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 210, "name": "shared-app", "status": "running" }
            ]
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/112/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "name": "lo", "inet": "127.0.0.1/8" },
                { "name": "eth0", "inet": "10.0.0.112/24" }
            ]
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/210/agent/network-get-interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "result": [
                    { "name": "eth0", "ip-addresses": [{ "ip-address": "10.0.0.210", "ip-address-type": "ipv4" }] }
                ]
            }
        })))
        .mount(&srv4)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"table\"\nconcurrency = 4\ntimeout_secs = 5\ninsecure = true\n\
             [[nodes]]\nname = \"pve03\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n",
            srv3.uri(),
            srv4.uri()
        ),
    )
    .unwrap();

    // 1. Exact hostname across Json, Plain, Table without --with-ip
    for fmt in [OutputFormat::Json, OutputFormat::Plain, OutputFormat::Table] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Resolve(ResolveArgs {
                    target: "home-assistant".into(),
                    guest_type: None,
                    running: false,
                    fuzzy: false,
                    with_ip: false,
                    ipv4: false,
                    ipv6: false,
                }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        match fmt {
            OutputFormat::Json => {
                let v: serde_json::Value = serde_json::from_str(&text).unwrap();
                assert_eq!(v["kind"], "lxc");
                assert_eq!(v["node"], "pve04");
                assert_eq!(v["vmid"], 112);
                assert_eq!(v["name"], "home-assistant");
                assert_eq!(v["status"], "running");
                assert!(v.get("ip").is_none());
            }
            OutputFormat::Plain => {
                assert_eq!(text, "lxc\tpve04\t112\thome-assistant\trunning\n");
            }
            OutputFormat::Table => {
                assert!(text.contains("TYPE"));
                assert!(text.contains("home-assistant"));
                assert!(!text.contains("IP"));
            }
        }
    }

    // 2. Exact VMID lookup
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "112".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["name"], "home-assistant");

    // 3. Normalized and substring matching requires --fuzzy
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "home_assistant".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }));

    for query in ["home_assistant", "proxy"] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Resolve(ResolveArgs {
                    target: query.into(),
                    guest_type: None,
                    running: false,
                    fuzzy: true,
                    with_ip: false,
                    ipv4: false,
                    ipv6: false,
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(v["node"], "pve04");
    }

    // 4. --type lxc vs --type vm disambiguation + mismatch NotFound
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "shared-app".into(),
                guest_type: Some(GuestTypeFilter::Lxc),
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["kind"], "lxc");
    assert_eq!(v["node"], "pve03");
    assert_eq!(v["vmid"], 102);
    assert_eq!(v["status"], "stopped");
    assert!(v.get("ip").is_none());

    // Stopped guest with --with-ip in plain format prints '-'
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "shared-app".into(),
                guest_type: Some(GuestTypeFilter::Lxc),
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "lxc\tpve03\t102\tshared-app\tstopped\t-\n"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "shared-app".into(),
                guest_type: Some(GuestTypeFilter::Vm),
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["kind"], "vm");
    assert_eq!(v["node"], "pve04");
    assert_eq!(v["vmid"], 210);
    assert_eq!(v["ip"], "10.0.0.210");

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "db-vm".into(),
                guest_type: Some(GuestTypeFilter::Lxc),
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }));

    // 5. --running and -n <node> disambiguation
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "homepage".into(),
                guest_type: None,
                running: true,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["node"], "pve04");
    assert_eq!(v["vmid"], 110);

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "homepage".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve03"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["node"], "pve03");
    assert_eq!(v["vmid"], 101);

    // 6. --with-ip on running LXC and running QEMU with disabled guest agent
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "home_assistant".into(),
                guest_type: Some(GuestTypeFilter::Lxc),
                running: true,
                fuzzy: true,
                with_ip: true,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["vmid"], 112);
    assert_eq!(v["ip"], "10.0.0.112");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "db-vm".into(),
                guest_type: Some(GuestTypeFilter::Vm),
                running: true,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["kind"], "vm");
    assert_eq!(v["vmid"], 201);
    assert!(v.get("ip").is_none());

    // 7. Ambiguous exact and ambiguous fuzzy substring errors
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "homepage".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::AmbiguousTarget { .. }));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "assist".into(),
                guest_type: None,
                running: false,
                fuzzy: true,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::AmbiguousTarget { .. }));
}

#[tokio::test]
async fn test_resolve_with_ip_ipv4_ipv6_flags() {
    let env_name = "PVECTL_TEST_RESOLVE_IP_FAM_TOK";
    unsafe { std::env::set_var(env_name, "user@pam!tok=secret") };

    let srv = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 112, "name": "dual-ct", "status": "running" },
                { "vmid": 114, "name": "v6only-ct", "status": "running" },
                { "vmid": 115, "name": "v4only-ct", "status": "running" }
            ]
        })))
        .mount(&srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 210, "name": "v6only-vm", "status": "running" }
            ]
        })))
        .mount(&srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/112/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "name": "lo", "inet": "127.0.0.1/8", "inet6": "::1/128" },
                {
                    "name": "eth0",
                    "inet": "10.0.0.112/24",
                    "inet6": "fe80::1/64",
                    "ip-addresses": [
                        { "ip-address": "10.0.0.112", "ip-address-type": "inet", "prefix": 24 },
                        { "ip-address": "fe80::1", "ip-address-type": "inet6", "prefix": 64 },
                        { "ip-address": "2001:db8::112", "ip-address-type": "inet6", "prefix": 64 }
                    ]
                }
            ]
        })))
        .mount(&srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/114/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "name": "lo", "inet6": "::1/128" },
                {
                    "name": "eth0",
                    "inet6": "fe80::2/64",
                    "ip-addresses": [
                        { "ip-address": "fe80::2", "ip-address-type": "inet6", "prefix": 64 },
                        { "ip-address": "2001:db8::114", "ip-address-type": "inet6", "prefix": 64 }
                    ]
                }
            ]
        })))
        .mount(&srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/115/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "name": "eth0", "inet": "10.0.0.115/24", "inet6": "fe80::3/64" }
            ]
        })))
        .mount(&srv)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/210/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "result": [
                    {
                        "name": "eth0",
                        "ip-addresses": [
                            { "ip-address": "fe80::210", "ip-address-type": "ipv6" },
                            { "ip-address": "2001:db8::210", "ip-address-type": "ipv6" }
                        ]
                    }
                ]
            }
        })))
        .mount(&srv)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 4\ntimeout_secs = 5\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n",
            srv.uri()
        ),
    )
    .unwrap();

    // 1. Dual-stack LXC: default --with-ip picks IPv4, --ipv4 picks IPv4, --ipv6 skips fe80:: and picks global IPv6
    for (with_ip, ipv4, ipv6, expected) in [
        (true, false, false, "10.0.0.112"),
        (true, true, false, "10.0.0.112"),
        (true, false, true, "2001:db8::112"),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Resolve(ResolveArgs {
                    target: "dual-ct".into(),
                    guest_type: Some(GuestTypeFilter::Lxc),
                    running: false,
                    fuzzy: false,
                    with_ip,
                    ipv4,
                    ipv6,
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(v["ip"], expected);
    }

    // Standalone --ipv6 / --ipv4 imply --with-ip and emit the IP column in Plain output
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "dual-ct".into(),
                guest_type: Some(GuestTypeFilter::Lxc),
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: true,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "lxc\tpve04\t112\tdual-ct\trunning\t2001:db8::112\n"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "dual-ct".into(),
                guest_type: Some(GuestTypeFilter::Lxc),
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: true,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "lxc\tpve04\t112\tdual-ct\trunning\t10.0.0.112\n"
    );

    // 2. IPv6-only LXC: --with-ip without --ipv6 omits IP (no silent fallback to IPv6)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "v6only-ct".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert!(v.get("ip").is_none());

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "v6only-ct".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "lxc\tpve04\t114\tv6only-ct\trunning\t-\n"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "v6only-ct".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: true,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert!(v.get("ip").is_none());

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "v6only-ct".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: true,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["ip"], "2001:db8::114");

    // 3. IPv4-only LXC with only link-local IPv6: --ipv6 omits IP (no fallback to IPv4 or fe80::)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "v4only-ct".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: true,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert!(v.get("ip").is_none());

    // 4. IPv6-only QEMU VM: --with-ip omits IP; --with-ip --ipv6 returns IPv6
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "v6only-vm".into(),
                guest_type: Some(GuestTypeFilter::Vm),
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert!(v.get("ip").is_none());

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "v6only-vm".into(),
                guest_type: Some(GuestTypeFilter::Vm),
                running: false,
                fuzzy: false,
                with_ip: true,
                ipv4: false,
                ipv6: true,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["ip"], "2001:db8::210");
}

#[tokio::test]
async fn test_exec_cwd_env_script_and_stream_timeout() {
    let env_name = "PVECTL_TEST_EXEC_EXT_TOK";
    unsafe { std::env::set_var(env_name, "user@pam!tok=secret") };

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 201, "name": "k3s-node1", "status": "running" }
            ]
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .and(wiremock::matchers::body_json(json!({
            "command": [
                "sh",
                "-c",
                "cd -- /opt/app && export FOO=bar MSG='hello world' && exec \"$@\"",
                "pvectl",
                "uname",
                "-a"
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 401 } })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "401"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "exitcode": 0, "out-data": "cwd-env-ok\n", "err-data": "" }
        })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"plain\"\nconcurrency = 2\ntimeout_secs = 1\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n",
            server.uri()
        ),
    )
    .unwrap();

    // 1. --cwd and repeatable --env wrap QEMU agent exec command
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: Some("/opt/app".into()),
                env: vec!["FOO=bar".into(), "MSG=hello world".into()],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uname".into(), "-a".into()],
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "cwd-env-ok\n");

    // 2. --script sends sh -c wrapper via input-data (not in command argv) and normalizes CRLF
    let script_path = dir.path().join("deploy.sh");
    fs::write(&script_path, "#!/bin/sh\r\necho \"deploy:$1\"\r\n").unwrap();

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .and(wiremock::matchers::body_string_contains("chmod 0700"))
        .and(wiremock::matchers::body_string_contains(
            "\"input-data\":\"#!/bin/sh\\necho \\\"deploy:$1\\\"\\n\"",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 402 } })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "402"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "exitcode": 0, "out-data": "deploy:arg1\n", "err-data": "" }
        })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: Some(script_path),
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["arg1".into()],
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "deploy:arg1\n");

    // 3. Invalid --env, empty --cwd, and missing --script fail with InvalidInput
    for bad_args in [
        ExecArgs {
            target: Some("201".into()),
            all: false,
            match_glob: None,
            running: false,
            guest_type: None,
            fuzzy: false,
            cwd: None,
            env: vec!["NO_EQUALS".into()],
            script: None,
            stream: false,
            stdin: false,
            login: false,
            path: vec![],
            cmd: vec!["true".into()],
        },
        ExecArgs {
            target: Some("201".into()),
            all: false,
            match_glob: None,
            running: false,
            guest_type: None,
            fuzzy: false,
            cwd: Some("".into()),
            env: vec![],
            script: None,
            stream: false,
            stdin: false,
            login: false,
            path: vec![],
            cmd: vec!["true".into()],
        },
        ExecArgs {
            target: Some("201".into()),
            all: false,
            match_glob: None,
            running: false,
            guest_type: None,
            fuzzy: false,
            cwd: None,
            env: vec![],
            script: Some(dir.path().join("missing.sh")),
            stream: false,
            stdin: false,
            login: false,
            path: vec![],
            cmd: vec![],
        },
    ] {
        let mut out = Vec::new();
        let err = pvectl::run(
            sample_cli(Commands::Exec(bad_args), cfg_path.clone(), None, None),
            &mut out,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)), "got: {err:?}");
    }

    // 4. --stream defaults timeout to 0 (unbounded) past config timeout_secs=1,
    //    while explicit -t 1 enforces the 1s timeout.
    let stream_srv = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&stream_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 201, "name": "k3s-node1", "status": "running" }
            ]
        })))
        .mount(&stream_srv)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 500 } })))
        .mount(&stream_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "500"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "exited": 0 } })))
        .up_to_n_times(6)
        .mount(&stream_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "500"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "exitcode": 0, "out-data": "stream-after-1s\n", "err-data": "" }
        })))
        .mount(&stream_srv)
        .await;

    let stream_cfg = dir.path().join("stream.toml");
    fs::write(
        &stream_cfg,
        format!(
            "[defaults]\noutput = \"table\"\nconcurrency = 2\ntimeout_secs = 1\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n",
            stream_srv.uri()
        ),
    )
    .unwrap();

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: true,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["slow-build".into()],
            }),
            stream_cfg.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "stream-after-1s\n");

    let timeout_srv = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&timeout_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 201, "name": "k3s-node1", "status": "running" }
            ]
        })))
        .mount(&timeout_srv)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 501 } })))
        .mount(&timeout_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "501"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "exited": 0 } })))
        .mount(&timeout_srv)
        .await;

    let timeout_cfg = dir.path().join("stream-timeout.toml");
    fs::write(
        &timeout_cfg,
        format!(
            "[defaults]\noutput = \"table\"\nconcurrency = 2\ntimeout_secs = 1\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n",
            timeout_srv.uri()
        ),
    )
    .unwrap();

    let mut cli_explicit = sample_cli(
        Commands::Exec(ExecArgs {
            target: Some("201".into()),
            all: false,
            match_glob: None,
            running: false,
            guest_type: None,
            fuzzy: false,
            cwd: None,
            env: vec![],
            script: None,
            stream: true,
            stdin: false,
            login: false,
            path: vec![],
            cmd: vec!["slow-build".into()],
        }),
        timeout_cfg,
        Some(OutputFormat::Table),
        None,
    );
    cli_explicit.timeout = Some(1);
    let mut out = Vec::new();
    let err = pvectl::run(cli_explicit, &mut out).await.unwrap_err();
    assert!(
        matches!(err, PvectlError::Timeout { secs: 1, .. }),
        "expected Timeout(1), got: {err:?}"
    );
}

#[tokio::test]
async fn test_node_exec_push_pull_validation_and_node_usb_command() {
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_NODE_ISSUE17_TOK";
    std::env::set_var(env_name, "root@pam!pvectl=secret");

    let srv1 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/hardware/usb"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("usb.json")))
        .mount(&srv1)
        .await;

    let srv2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve02/hardware/usb"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "busnum": 1,
                    "devnum": 2,
                    "vendid": "10c4",
                    "prodid": "ea60",
                    "manufacturer": "Silicon Labs",
                    "product": "Sonoff Zigbee 3.0",
                    "serial": "0001",
                    "usbpath": "1-2",
                    "speed": "12"
                }
            ]
        })))
        .mount(&srv2)
        .await;

    let cfg_path = dir.path().join("nodes.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 2
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve02"
api_url = "{}"
token_env = "{env_name}"
insecure = true
"#,
            srv1.uri(),
            srv2.uri()
        ),
    )
    .unwrap();

    // 1. node exec validation errors
    let nul_script = dir.path().join("nul.sh");
    fs::write(&nul_script, b"echo hi\0echo bye\n").unwrap();
    let missing_script = dir.path().join("does-not-exist.sh");
    for args in [
        NodeExecArgs {
            cmd: vec!["uname".into()],
            ..Default::default()
        },
        NodeExecArgs {
            node: Some("pve01".into()),
            all: true,
            cmd: vec!["uname".into()],
            ..Default::default()
        },
        NodeExecArgs {
            all: true,
            stream: true,
            cmd: vec!["uname".into()],
            ..Default::default()
        },
        NodeExecArgs {
            all: true,
            stdin: true,
            cmd: vec!["uname".into()],
            ..Default::default()
        },
        NodeExecArgs {
            node: Some("pve01".into()),
            env: vec!["NOEQ".into()],
            cmd: vec!["uname".into()],
            ..Default::default()
        },
        NodeExecArgs {
            node: Some("pve01".into()),
            env: vec!["1BAD=x".into()],
            cmd: vec!["uname".into()],
            ..Default::default()
        },
        NodeExecArgs {
            node: Some("pve01".into()),
            cwd: Some(String::new()),
            cmd: vec!["uname".into()],
            ..Default::default()
        },
        NodeExecArgs {
            node: Some("pve01".into()),
            script: Some(missing_script),
            ..Default::default()
        },
        NodeExecArgs {
            node: Some("pve01".into()),
            script: Some(nul_script),
            ..Default::default()
        },
    ] {
        let mut out = Vec::new();
        let err = pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Exec(args),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Plain),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)), "got {err:?}");
    }

    // 1b. node exec --all and node push --all reject explicit -n/--node
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Exec(NodeExecArgs {
                    all: true,
                    cmd: vec!["uname".into()],
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve01"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)), "got {err:?}");

    let local_file_node_flag = dir.path().join("node_flag.txt");
    fs::write(&local_file_node_flag, b"hello").unwrap();
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Push(NodePushArgs {
                    paths: vec![local_file_node_flag.display().to_string(), "/tmp/x".into()],
                    all: true,
                    mode: None,
                    mkdir: false,
                    recursive: false,
                }),
            }),
            cfg_path.clone(),
            None,
            Some("pve01"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)), "got {err:?}");

    // 2. node push / pull validation errors
    let local_file = dir.path().join("hello.txt");
    fs::write(&local_file, b"hello").unwrap();

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Push(NodePushArgs {
                    paths: vec![local_file.display().to_string(), "pve01:/tmp/x".into()],
                    all: true,
                    mode: None,
                    mkdir: false,
                    recursive: false,
                }),
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Push(NodePushArgs {
                    paths: vec![local_file.display().to_string(), "missing:/tmp/x".into()],
                    all: false,
                    mode: None,
                    mkdir: false,
                    recursive: false,
                }),
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Push(NodePushArgs {
                    paths: vec![local_file.display().to_string(), "badspec".into()],
                    all: false,
                    mode: None,
                    mkdir: false,
                    recursive: false,
                }),
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Pull(NodePullArgs {
                    remote: "pve01:/etc".into(),
                    local: local_file.clone(),
                    recursive: true,
                }),
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Pull(NodePullArgs {
                    remote: "missing:/etc/hosts".into(),
                    local: dir.path().join("hosts"),
                    recursive: false,
                }),
            }),
            cfg_path.clone(),
            None,
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }));

    // 3. node usb multi-node json, -n filter plain, and table
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Usb(NodeUsbArgs { node: None }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let arr = parsed.as_array().unwrap();
    assert_eq!(arr.len(), 3);
    assert_eq!(arr[0]["node"], "pve01");
    assert_eq!(arr[2]["node"], "pve02");
    assert_eq!(arr[2]["vendid"], "10c4");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Usb(NodeUsbArgs { node: None }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve02"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let plain = String::from_utf8(out).unwrap();
    assert!(
        plain.contains("pve02\t001:002\t10c4:ea60\t1-2\t12\tSilicon Labs Sonoff Zigbee 3.0\t0001")
    );
    assert!(!plain.contains("pve01"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Usb(NodeUsbArgs {
                    node: Some("pve01".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let table = String::from_utf8(out).unwrap();
    assert!(table.contains("0bc2:ab31"), "table:\n{table}");
    assert!(table.contains("Seagate"), "table:\n{table}");

    // 4. node usb partial failure (one node down -> warning + remaining node results)
    let dead_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_port = dead_listener.local_addr().unwrap().port();
    drop(dead_listener);
    let partial_cfg = dir.path().join("partial.toml");
    fs::write(
        &partial_cfg,
        format!(
            r#"[defaults]
output = "json"
concurrency = 2
timeout_secs = 2
insecure = true

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve-down"
api_url = "http://127.0.0.1:{dead_port}"
token_env = "{env_name}"
insecure = true
"#,
            srv1.uri()
        ),
    )
    .unwrap();

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Usb(NodeUsbArgs { node: None }),
            }),
            partial_cfg,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let partial_arr: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(partial_arr.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn test_aliases_resolve_override_and_doctor_validation() {
    let srv_pve03 = MockServer::start().await;
    let srv_pve04 = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 117, "name": "homepage", "status": "running" }]
        })))
        .mount(&srv_pve03)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv_pve03)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 110, "name": "homepage", "status": "running" }]
        })))
        .mount(&srv_pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv_pve04)
        .await;

    let env_name = "PVECTL_TEST_ALIAS_TOKEN";
    std::env::set_var(env_name, "root@pam!pvectl=secret");

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 4
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve03"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[aliases]
homepage = "pve04/110"
"#,
            srv_pve03.uri(),
            srv_pve04.uri()
        ),
    )
    .unwrap();

    // Without -n: alias disambiguates duplicate hostname 'homepage' -> pve04/110
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "homepage".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(val["node"], "pve04");
    assert_eq!(val["vmid"], 110);

    // With explicit -n pve03: overrides alias and resolves pve03/117
    let mut out_override = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Resolve(ResolveArgs {
                target: "homepage".into(),
                guest_type: None,
                running: false,
                fuzzy: false,
                with_ip: false,
                ipv4: false,
                ipv6: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve03"),
        ),
        &mut out_override,
    )
    .await
    .unwrap();
    let val_override: serde_json::Value = serde_json::from_slice(&out_override).unwrap();
    assert_eq!(val_override["node"], "pve03");
    assert_eq!(val_override["vmid"], 117);

    // doctor fails when config has invalid alias syntax
    let bad_cfg_path = dir.path().join("bad_alias.toml");
    fs::write(
        &bad_cfg_path,
        r#"[defaults]
output = "json"
timeout_secs = 2

[aliases]
homepage = "missing_node_slash"
"#,
    )
    .unwrap();
    let mut doc_out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Doctor,
            bad_cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut doc_out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::Other(_)));
    let doc_checks: serde_json::Value = serde_json::from_slice(&doc_out).unwrap();
    let alias_row = doc_checks
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["component"] == "alias:homepage")
        .unwrap();
    assert_eq!(alias_row["status"], "err");
}

#[tokio::test]
async fn test_qemu_exec_probe_contract_raw_stdout_and_exit_codes() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 201, "name": "omv", "status": "running" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 7001 } })))
        .mount(&server)
        .await;

    // 1. Exit 0 -> raw stdout only (zero extra framing in Table and Plain)
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "7001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "exitcode": 0, "out-data": "pkg1\npkg2\n" }
        })))
        .expect(2)
        .mount(&server)
        .await;

    let env_name = "PVECTL_TEST_QEMU_PROBE_TOKEN";
    std::env::set_var(env_name, "root@pam!pvectl=secret");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    for fmt in [OutputFormat::Table, OutputFormat::Plain] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Exec(ExecArgs {
                    target: Some("omv".into()),
                    all: false,
                    match_glob: None,
                    running: false,
                    guest_type: None,
                    fuzzy: false,
                    cwd: None,
                    env: vec![],
                    script: None,
                    stream: false,
                    stdin: false,
                    login: false,
                    path: vec![],
                    cmd: vec!["apt".into(), "list".into()],
                }),
                cfg_path.clone(),
                Some(fmt),
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "pkg1\npkg2\n");
    }

    // 2. Non-zero exit code -> propagates exit code 42 and still writes raw stdout
    let server2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server2)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 201, "name": "omv", "status": "running" }]
        })))
        .mount(&server2)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 7002 } })))
        .mount(&server2)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "7002"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "exitcode": 42, "out-data": "partial-out\n" }
        })))
        .mount(&server2)
        .await;

    let cfg2 = write_cfg(dir.path(), &server2.uri(), env_name, "table", false);
    let mut out2 = Vec::new();
    let err2 = pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("omv".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["false".into()],
            }),
            cfg2,
            Some(OutputFormat::Table),
            Some("pve04"),
        ),
        &mut out2,
    )
    .await
    .unwrap_err();
    assert_eq!(err2.exit_code(), 42);
    assert_eq!(String::from_utf8(out2).unwrap(), "partial-out\n");

    // 3. Signaled guest process (signal: 9, no exitcode) -> 137
    let server3 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server3)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 201, "name": "omv", "status": "running" }]
        })))
        .mount(&server3)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 7003 } })))
        .mount(&server3)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "7003"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "signal": 9 }
        })))
        .mount(&server3)
        .await;

    let cfg3 = write_cfg(dir.path(), &server3.uri(), env_name, "table", false);
    let mut out3 = Vec::new();
    let err3 = pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("omv".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: None,
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["killme".into()],
            }),
            cfg3,
            Some(OutputFormat::Table),
            Some("pve04"),
        ),
        &mut out3,
    )
    .await
    .unwrap_err();
    assert_eq!(err3.exit_code(), 137);
}

#[tokio::test]
async fn test_templates_upload_and_prune_workflows() {
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_TPL_WAVE2";
    std::env::set_var(env_name, "root@pam!pvectl=secret");

    let srv_a = MockServer::start().await;
    let srv_b = MockServer::start().await;

    let upid_up_a = "UPID:pve04:0000AA01:00000001:67521100:imgcopy::root@pam:";
    let upid_up_b = "UPID:pve03:0000BB01:00000001:67521101:imgcopy::root@pam:";
    let upid_del = "UPID:pve04:0000AA02:00000002:67521102:imgdel::root@pam:";

    // srv_a mocks: upload, wait task, storage, templates list (with ctime), delete old
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/storage/local/upload"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": upid_up_a })))
        .mount(&srv_a)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_up_a}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&srv_a)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("storages.json")))
        .mount(&srv_a)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage/local/content"))
        .and(query_param("content", "vztmpl"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "volid": "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst",
                    "format": "tzst",
                    "size": 1000,
                    "ctime": 100
                },
                {
                    "volid": "local:vztmpl/debian-13-standard_13.4-2_amd64.tar.zst",
                    "format": "tzst",
                    "size": 2000,
                    "ctime": 200
                },
                {
                    "volid": "local:vztmpl/debian-13-standard_13.4-3_amd64.tar.zst",
                    "format": "tzst",
                    "size": 3000,
                    "ctime": 300
                }
            ]
        })))
        .mount(&srv_a)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": 999 })))
        .mount(&srv_a)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv_a)
        .await;

    // srv_b mocks: upload + wait task
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve03/storage/local/upload"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": upid_up_b })))
        .mount(&srv_b)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve03/tasks/{upid_up_b}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&srv_b)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/storage/local/content"))
        .and(query_param("content", "vztmpl"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv_b)
        .await;

    let cfg_path = dir.path().join("pvectl-multi.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 4
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve03"
api_url = "{}"
token_env = "{env_name}"
insecure = true
"#,
            srv_a.uri(),
            srv_b.uri()
        ),
    )
    .unwrap();

    let local_tpl = dir.path().join("debian-13-custom_13.4-1_amd64.tar.xz");
    fs::write(&local_tpl, b"xz-archive-bytes").unwrap();

    // 1. upload without --node or --all fails
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Upload(TemplatesUploadArgs {
                    file: local_tpl.clone(),
                    all: false,
                    storage: "local".into(),
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    // 2. single-node upload succeeds and returns structured object
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Upload(TemplatesUploadArgs {
                    file: local_tpl.clone(),
                    all: false,
                    storage: "local".into(),
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let up_single: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(up_single["node"], "pve04");
    assert_eq!(up_single["storage"], "local");
    assert_eq!(
        up_single["volid"],
        "local:vztmpl/debian-13-custom_13.4-1_amd64.tar.xz"
    );
    assert_eq!(up_single["status"], "uploaded");

    // 3. --all upload fans out to both nodes
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Upload(TemplatesUploadArgs {
                    file: local_tpl.clone(),
                    all: true,
                    storage: "local".into(),
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let up_all: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(up_all.as_array().unwrap().len(), 2);

    // 3b. --all upload with explicit -n/--node fails
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Upload(TemplatesUploadArgs {
                    file: local_tpl,
                    all: true,
                    storage: "local".into(),
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)), "got {err:?}");

    // 4. prune --dry-run makes zero DELETE requests
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Prune(TemplatesPruneArgs {
                    keep: 1,
                    match_pattern: Some("debian-13-*".into()),
                    storage: Some("local".into()),
                    dry_run: true,
                    force: false,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let prune_dry: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(prune_dry["dry_run"], true);
    assert_eq!(
        prune_dry["kept"],
        json!(["local:vztmpl/debian-13-standard_13.4-3_amd64.tar.zst"])
    );
    assert_eq!(prune_dry["pruned"].as_array().unwrap().len(), 2);
    assert_eq!(prune_dry["pruned"][0]["status"], "dry-run");

    // 4b. live prune without --force/--yes is rejected before making any DELETE requests
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Prune(TemplatesPruneArgs {
                    keep: 1,
                    match_pattern: Some("debian-13-*".into()),
                    storage: Some("local".into()),
                    dry_run: false,
                    force: false,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, PvectlError::InvalidInput(ref msg) if msg.contains("--force/--yes")),
        "got {err:?}"
    );

    // 5. live prune deletes older 2 templates and keeps newest
    Mock::given(method("DELETE"))
        .and(path(
            "/api2/json/nodes/pve04/storage/local/content/local:vztmpl%2Fdebian-13-standard_13.4-2_amd64.tar.zst",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": upid_del })))
        .expect(1)
        .mount(&srv_a)
        .await;
    Mock::given(method("DELETE"))
        .and(path(
            "/api2/json/nodes/pve04/storage/local/content/local:vztmpl%2Fdebian-13-standard_13.4-1_amd64.tar.zst",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": upid_del })))
        .expect(1)
        .mount(&srv_a)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_del}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&srv_a)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Prune(TemplatesPruneArgs {
                    keep: 1,
                    match_pattern: Some("debian-13-*".into()),
                    storage: Some("local".into()),
                    dry_run: false,
                    force: true,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let prune_live: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(prune_live["dry_run"], false);
    assert_eq!(prune_live["pruned"].as_array().unwrap().len(), 2);
    assert_eq!(prune_live["pruned"][0]["status"], "deleted");

    // 6. templates refresh --dry-run -o json emits node, storage, volid, path, base_volid
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs {
                    dry_run: true,
                    ..Default::default()
                })),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let refresh_dry: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(refresh_dry["node"], "pve04");
    assert_eq!(refresh_dry["storage"], "local");
    assert!(refresh_dry["volid"]
        .as_str()
        .unwrap()
        .starts_with("local:vztmpl/"));
    assert!(refresh_dry["path"]
        .as_str()
        .unwrap()
        .starts_with("/var/lib/vz/template/cache/"));
    assert_eq!(refresh_dry["base_volid"], refresh_dry["base"]);
}

#[tokio::test]
async fn test_templates_refresh_all_and_prune_keep_dry_run() {
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_TPL_REFRESH_WAVE2";
    std::env::set_var(env_name, "root@pam!pvectl=secret");

    let srv_a = MockServer::start().await;
    let srv_b = MockServer::start().await;

    for (srv, node, arch) in [(&srv_a, "pve04", "amd64"), (&srv_b, "pve03", "arm64")] {
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/nextid"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": 990 })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/api2/json/nodes/{node}/tasks")))
            .and(query_param("source", "active"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/api2/json/nodes/{node}/storage")))
            .respond_with(ResponseTemplate::new(200).set_body_string(fixture("storages.json")))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/api2/json/nodes/{node}/storage/local/content")))
            .and(query_param("content", "vztmpl"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [
                    {
                        "volid": format!("local:vztmpl/debian-13-standard_13.4-1_{arch}.tar.zst"),
                        "format": "tzst",
                        "size": 1000,
                        "ctime": 100
                    },
                    {
                        "volid": format!("local:vztmpl/debian-13-standard_13.4-2_{arch}.tar.zst"),
                        "format": "tzst",
                        "size": 2000,
                        "ctime": 200
                    },
                    {
                        "volid": format!("local:vztmpl/ubuntu-24.04-standard_24.04-1_{arch}.tar.zst"),
                        "format": "tzst",
                        "size": 2500,
                        "ctime": 50
                    }
                ]
            })))
            .mount(srv)
            .await;
    }

    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 2
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve03"
api_url = "{}"
token_env = "{env_name}"
insecure = true
"#,
            srv_a.uri(),
            srv_b.uri()
        ),
    )
    .unwrap();

    // 1. --all with explicit -n pve04 rejects with InvalidInput
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs {
                    all: true,
                    dry_run: true,
                    ..Default::default()
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)), "got {err:?}");

    // 2. --prune-keep 0 rejects with InvalidInput
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs {
                    prune_keep: Some(0),
                    dry_run: true,
                    ..Default::default()
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)), "got {err:?}");

    // 3. --all --dry-run --prune-keep 2 emits sorted JSON array and marks oldest matching as dry-run while sparing ubuntu
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs {
                    all: true,
                    prune_keep: Some(2),
                    dry_run: true,
                    ..Default::default()
                })),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let plans: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let arr = plans.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["node"], "pve03");
    assert_eq!(arr[1]["node"], "pve04");
    for (item, expected_del) in [
        (
            &arr[0],
            "local:vztmpl/debian-13-standard_13.4-1_arm64.tar.zst",
        ),
        (
            &arr[1],
            "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst",
        ),
    ] {
        assert_eq!(item["status"], "dry-run");
        let pruned = item["pruned"].as_array().unwrap();
        assert_eq!(pruned.len(), 1);
        assert_eq!(pruned[0]["volid"], expected_del);
        assert_eq!(pruned[0]["status"], "dry-run");
    }
}

#[tokio::test]
async fn test_ct_backup_restore_and_convert_workflows() {
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_CT_WAVE2";
    std::env::set_var(env_name, "root@pam!pvectl=secret");

    let server = MockServer::start().await;
    let bkp_upid = "UPID:pve04:0000C101:00000001:67521200:vzdump:101:root@pam:";
    let rst_upid = "UPID:pve04:0000C102:00000002:67521201:vzrestore:101:root@pam:";

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/vzdump"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": bkp_upid })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{bkp_upid}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": rst_upid })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{rst_upid}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "hostname": "caddy", "unprivileged": 1 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "caddy" }
        })))
        .mount(&server)
        .await;

    let cfg_path = dir.path().join("pvectl-ct.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 4
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[aliases]
web = "pve04/101"
"#,
            server.uri()
        ),
    )
    .unwrap();

    // 1. ct backup via alias with --wait
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Backup(CtBackupArgs {
                    target: "web".into(),
                    storage: Some("local".into()),
                    compress: ExportCompress::Zstd,
                    mode: BackupMode::Snapshot,
                    wait: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let bkp_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(bkp_json["vmid"], 101);
    assert_eq!(bkp_json["task_status"], "OK");

    // 2. ct backup rejects QEMU VM target
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Backup(CtBackupArgs {
                    target: "201".into(),
                    storage: None,
                    compress: ExportCompress::Zstd,
                    mode: BackupMode::Snapshot,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    // 3. ct restore requires --node
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Restore(CtRestoreArgs {
                    vmid: 101,
                    archive: "local:backup/vzdump-lxc-101.tar.zst".into(),
                    storage: Some("local-lvm".into()),
                    privileged: true,
                    unprivileged: false,
                    force: true,
                    wait: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    // 4. ct restore with --node and --wait succeeds
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Restore(CtRestoreArgs {
                    vmid: 101,
                    archive: "local:backup/vzdump-lxc-101.tar.zst".into(),
                    storage: Some("local-lvm".into()),
                    privileged: true,
                    unprivileged: false,
                    force: true,
                    wait: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let rst_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(rst_json["vmid"], 101);
    assert_eq!(rst_json["unprivileged"], false);
    assert_eq!(rst_json["task_status"], "OK");

    // 5. ct convert --unprivileged when already unprivileged returns unchanged
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Convert(CtConvertArgs {
                    target: "101".into(),
                    privileged: false,
                    unprivileged: true,
                    backup_storage: "local".into(),
                    target_storage: None,
                    dry_run: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let unchanged: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(unchanged["status"], "unchanged");

    // 6. ct convert --privileged --dry-run returns ordered commands
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Convert(CtConvertArgs {
                    target: "web".into(),
                    privileged: true,
                    unprivileged: false,
                    backup_storage: "local".into(),
                    target_storage: Some("local-lvm".into()),
                    dry_run: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let dry: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(dry["status"], "dry-run");
    assert_eq!(dry["from_mode"], "unprivileged");
    assert_eq!(dry["to_mode"], "privileged");
    let cmds = dry["commands"].as_array().unwrap();
    assert_eq!(cmds[0], "pct stop 101");
    assert_eq!(cmds[2], "pct destroy 101");

    // 7. active vzdump task blocks ct backup, ct restore, and live ct convert
    let lock_srv = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&lock_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&lock_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "hostname": "caddy", "unprivileged": 1 }
        })))
        .mount(&lock_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "caddy" }
        })))
        .mount(&lock_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "upid": "UPID:pve04:00009999:00000001:67521299:vzdump:101:root@pam:",
                "type": "vzdump",
                "id": "101",
                "status": "running"
            }]
        })))
        .mount(&lock_srv)
        .await;

    let lock_cfg = write_cfg(dir.path(), &lock_srv.uri(), env_name, "json", false);
    for cmd in [
        Commands::Ct(CtArgs {
            command: CtCommands::Backup(CtBackupArgs {
                target: "101".into(),
                storage: None,
                compress: ExportCompress::Zstd,
                mode: BackupMode::Snapshot,
                wait: false,
            }),
        }),
        Commands::Ct(CtArgs {
            command: CtCommands::Restore(CtRestoreArgs {
                vmid: 101,
                archive: "local:backup/vzdump-lxc-101.tar.zst".into(),
                storage: None,
                privileged: false,
                unprivileged: false,
                force: false,
                wait: false,
            }),
        }),
        Commands::Ct(CtArgs {
            command: CtCommands::Convert(CtConvertArgs {
                target: "101".into(),
                privileged: true,
                unprivileged: false,
                backup_storage: "local".into(),
                target_storage: None,
                dry_run: false,
            }),
        }),
    ] {
        let mut out = Vec::new();
        let err = pvectl::run(
            sample_cli(
                cmd,
                lock_cfg.clone(),
                Some(OutputFormat::Json),
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("active vzdump task"));
    }
}

#[tokio::test]
async fn test_push_pull_running_and_fuzzy_resolution() {
    let env_name = "PVECTL_TEST_TRANSFER_RES_TOK";
    unsafe { std::env::set_var(env_name, "user@pam!tok=secret") };

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 101, "name": "web-app", "status": "stopped" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);
    let sample_file = dir.path().join("sample.txt");
    fs::write(&sample_file, "hello\n").unwrap();

    // --running rejects stopped guest on push and pull
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Push(PushArgs {
                paths: vec![
                    sample_file.to_string_lossy().into_owned(),
                    "web-app:/tmp/sample.txt".into(),
                ],
                mode: None,
                mkdir: false,
                recursive: false,
                running: true,
                guest_type: None,
                fuzzy: false,
                agent: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }), "got {err:?}");

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Pull(PullArgs {
                remote: "web-app:/tmp/sample.txt".into(),
                local: dir.path().join("out.txt"),
                recursive: false,
                running: true,
                guest_type: None,
                fuzzy: false,
                agent: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }), "got {err:?}");

    // Without --fuzzy, partial/variant name fails with NotFound
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Push(PushArgs {
                paths: vec![
                    sample_file.to_string_lossy().into_owned(),
                    "webapp:/tmp/sample.txt".into(),
                ],
                mode: None,
                mkdir: false,
                recursive: false,
                running: false,
                guest_type: None,
                fuzzy: false,
                agent: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }), "got {err:?}");

    // With --fuzzy + --running, stopped guest is still filtered out before matching
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Pull(PullArgs {
                remote: "webapp:/tmp/sample.txt".into(),
                local: dir.path().join("out.txt"),
                recursive: false,
                running: true,
                guest_type: None,
                fuzzy: true,
                agent: false,
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }), "got {err:?}");
}

#[tokio::test]
async fn test_templates_upload_all_partial_and_total_failure() {
    let env_name = "PVECTL_TEST_TPL_PARTIAL_TOK";
    unsafe { std::env::set_var(env_name, "user@pam!tok=secret") };

    let srv_ok = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/storage/local/upload"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00001001:00000001:67521000:imgcopy::root@pam:"
        })))
        .mount(&srv_ok)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/tasks/UPID:pve04:00001001:00000001:67521000:imgcopy::root@pam:/status",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&srv_ok)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage/local/content"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv_ok)
        .await;

    let srv_fail = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve03/storage/local/upload"))
        .respond_with(ResponseTemplate::new(500).set_body_string("upload failed"))
        .mount(&srv_fail)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 2\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n\
             [[nodes]]\nname = \"pve03\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n",
            srv_ok.uri(),
            srv_fail.uri()
        ),
    )
    .unwrap();

    let local_tpl = dir.path().join("debian-13-custom_13.4-1_amd64.tar.xz");
    fs::write(&local_tpl, b"xz-archive-bytes").unwrap();

    // 1. One node succeeds, one fails: renders successful node result AND returns non-zero Err
    let mut out = Vec::new();
    let partial_err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Upload(TemplatesUploadArgs {
                    file: local_tpl.clone(),
                    all: true,
                    storage: "local".into(),
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert_eq!(partial_err.exit_code(), 1);
    assert!(
        partial_err.to_string().contains("pve03"),
        "expected failed node name in error: {partial_err}"
    );
    let arr: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(arr.as_array().unwrap().len(), 1);
    assert_eq!(arr[0]["node"], "pve04");

    // 2. All nodes fail: returns Err
    let fail_cfg_path = write_cfg(dir.path(), &srv_fail.uri(), env_name, "json", false);
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/storage/local/upload"))
        .respond_with(ResponseTemplate::new(500).set_body_string("upload failed"))
        .mount(&srv_fail)
        .await;
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Upload(TemplatesUploadArgs {
                    file: local_tpl,
                    all: true,
                    storage: "local".into(),
                })),
            }),
            fail_cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::Api { .. }), "got {err:?}");
}

#[tokio::test]
async fn test_ct_and_vm_wait_wiremock() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;

    // LXC 101: stopped once, then running; interfaces empty once, then IPv4
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped" }
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc_interfaces.json")))
        .mount(&server)
        .await;

    // QEMU 201: stopped once, then running; interfaces 500 once, then IPv4; agent/ping 200
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped" }
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(500).set_body_string("agent not ready"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu_interfaces.json")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
        .mount(&server)
        .await;

    let env_name = "PVECTL_TEST_WAIT_WIREMOCK_TOK";
    std::env::set_var(env_name, "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);

    // 1. ct wait caddy (stopped -> running)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(GuestWaitArgs {
                    target: "caddy".into(),
                    ip: false,
                    ready: false,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_res: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(ct_res["vmid"], 101);
    assert_eq!(ct_res["kind"], "lxc");
    assert_eq!(ct_res["status"], "running");
    assert!(ct_res.get("ip").is_none());

    // 2. ct wait 101 --ip
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(GuestWaitArgs {
                    target: "101".into(),
                    ip: true,
                    ready: false,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_ip_res: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(ct_ip_res["ip"], "192.168.1.101");

    // 3. vm wait k3s-node1 --ip --ready (agent/ping 200)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(GuestWaitArgs {
                    target: "k3s-node1".into(),
                    ip: true,
                    ready: true,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let vm_res: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(vm_res["vmid"], 201);
    assert_eq!(vm_res["kind"], "vm");
    assert_eq!(vm_res["status"], "running");
    assert_eq!(vm_res["ip"], "192.168.1.201");
    assert_eq!(vm_res["ready"], true);
    assert_eq!(vm_res["probe"], "agent");

    // 4. Kind mismatches fail with InvalidInput
    let mut out = Vec::new();
    let err_ct_vm = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(GuestWaitArgs {
                    target: "201".into(),
                    ip: false,
                    ready: false,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err_ct_vm, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let err_vm_ct = pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(GuestWaitArgs {
                    target: "101".into(),
                    ip: false,
                    ready: false,
                    ..Default::default()
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err_vm_ct, PvectlError::InvalidInput(_)));
}

#[tokio::test]
async fn test_ct_and_vm_wait_status_stopped_and_ports() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("nodes.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;

    // LXC 101: running once, then stopped
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "caddy" }
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "name": "caddy" }
        })))
        .mount(&server)
        .await;

    // QEMU 201: running once, then stopped
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "k3s-node1" }
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "name": "k3s-node1" }
        })))
        .mount(&server)
        .await;

    // LXC 102 & QEMU 202: running with name "127.0.0.1" and no primary IP so port check uses 127.0.0.1
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/102/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "127.0.0.1" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/102/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/202/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "127.0.0.1" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/202/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(500).set_body_string("no agent"))
        .mount(&server)
        .await;

    let env_name = "PVECTL_TEST_WAIT_STOPPED_PORTS_TOK";
    std::env::set_var(env_name, "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);

    // 1. ct wait caddy --status stopped
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(GuestWaitArgs {
                    target: "caddy".into(),
                    status: StatusFilter::Stopped,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_stopped: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(ct_stopped["status"], "stopped");
    assert!(ct_stopped.get("ip").is_none());
    assert!(ct_stopped.get("ports").is_none());

    // 2. vm wait k3s-node1 --status stopped
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(GuestWaitArgs {
                    target: "k3s-node1".into(),
                    status: StatusFilter::Stopped,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let vm_stopped: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(vm_stopped["status"], "stopped");

    // 3. --status stopped + --port fails fast with InvalidInput without API calls
    let bad_dir = tempdir().unwrap();
    let bad_cfg_path = write_cfg(
        bad_dir.path(),
        "http://127.0.0.1:1",
        env_name,
        "json",
        false,
    );
    let mut out = Vec::new();
    let bad_err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(GuestWaitArgs {
                    target: "101".into(),
                    status: StatusFilter::Stopped,
                    ports: vec![9000],
                    ..Default::default()
                }),
            }),
            bad_cfg_path,
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(
        matches!(bad_err, PvectlError::InvalidInput(_)),
        "{bad_err:?}"
    );

    // 4. Real TCP listeners for ct wait and vm wait --port <p1> --port <p2>
    let l1 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let l2 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let p1 = l1.local_addr().unwrap().port();
    let p2 = l2.local_addr().unwrap().port();

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Wait(GuestWaitArgs {
                    target: "102".into(),
                    ports: vec![p1, p2],
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_ports: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(ct_ports["status"], "running");
    assert_eq!(ct_ports["ports"], json!([p1, p2]));

    let mut out_table = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(GuestWaitArgs {
                    target: "202".into(),
                    ports: vec![p1, p2],
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            Some("pve04"),
        ),
        &mut out_table,
    )
    .await
    .unwrap();
    let table_str = String::from_utf8(out_table).unwrap();
    assert!(table_str.contains("PORTS"), "{table_str}");
    assert!(table_str.contains(&format!("{p1},{p2}")), "{table_str}");

    let mut out_plain = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(GuestWaitArgs {
                    target: "202".into(),
                    ports: vec![p1, p2],
                    ..Default::default()
                }),
            }),
            cfg_path,
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out_plain,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out_plain).unwrap().trim(),
        format!("pve04\t202\t127.0.0.1\trunning\t{p1},{p2}")
    );
}

#[tokio::test]
async fn test_doctor_verifies_aliases_against_live_guests() {
    let srv_ok = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .mount(&srv_ok)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 101, "name": "caddy", "status": "running" },
                { "vmid": 102, "name": "dup", "status": "running" },
                { "vmid": 103, "name": "dup", "status": "stopped" }
            ]
        })))
        .mount(&srv_ok)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 201, "name": "omv", "status": "running" }
            ]
        })))
        .mount(&srv_ok)
        .await;

    let srv_fail = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(500).set_body_string("api down"))
        .mount(&srv_fail)
        .await;

    let env_name = "PVECTL_TEST_DOCTOR_ALIASES_TOK";
    std::env::set_var(env_name, "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 4\ntimeout_secs = 2\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\nssh_host = \"127.0.0.1\"\ntoken_env = \"{env_name}\"\ninsecure = true\n\
             [[nodes]]\nname = \"pve03\"\napi_url = \"{}\"\nssh_host = \"127.0.0.1\"\ntoken_env = \"{env_name}\"\ninsecure = true\n\
             [aliases]\n\
             web_id = \"pve04/101\"\n\
             nas_name = \"pve04/OMV\"\n\
             missing_id = \"pve04/999\"\n\
             missing_name = \"pve04/nope\"\n\
             ambig_name = \"pve04/dup\"\n\
             unknown_node = \"pve99/101\"\n\
             down_node = \"pve03/110\"\n",
            srv_ok.uri(),
            srv_fail.uri()
        ),
    )
    .unwrap();

    let mut out = Vec::new();
    let _ = pvectl::run(
        sample_cli(Commands::Doctor, cfg_path, Some(OutputFormat::Json), None),
        &mut out,
    )
    .await;

    let checks: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let arr = checks.as_array().unwrap();
    let find_alias = |name: &str| {
        let comp = format!("alias:{name}");
        let matching: Vec<&serde_json::Value> =
            arr.iter().filter(|c| c["component"] == comp).collect();
        assert_eq!(
            matching.len(),
            1,
            "expected 1 row for {comp}, got {matching:?}"
        );
        matching[0]
    };

    assert_eq!(find_alias("web_id")["status"], "ok");
    assert!(find_alias("web_id")["detail"]
        .as_str()
        .unwrap()
        .contains("lxc 101 (caddy, running)"));

    assert_eq!(find_alias("nas_name")["status"], "ok");
    assert!(find_alias("nas_name")["detail"]
        .as_str()
        .unwrap()
        .contains("vm 201 (omv, running)"));

    assert_eq!(find_alias("missing_id")["status"], "warn");
    assert!(find_alias("missing_id")["detail"]
        .as_str()
        .unwrap()
        .contains("not found on 'pve04'"));

    assert_eq!(find_alias("missing_name")["status"], "warn");
    assert!(find_alias("missing_name")["detail"]
        .as_str()
        .unwrap()
        .contains("not found on 'pve04'"));

    assert_eq!(find_alias("ambig_name")["status"], "warn");
    assert!(find_alias("ambig_name")["detail"]
        .as_str()
        .unwrap()
        .contains("ambiguous on 'pve04'"));

    assert_eq!(find_alias("unknown_node")["status"], "warn");
    assert!(find_alias("unknown_node")["detail"]
        .as_str()
        .unwrap()
        .contains("unknown node 'pve99'"));

    assert_eq!(find_alias("down_node")["status"], "warn");
    assert!(find_alias("down_node")["detail"]
        .as_str()
        .unwrap()
        .contains("API unavailable"));
}

#[tokio::test]
async fn test_ls_surfaces_aliases_when_present_and_omits_when_absent() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("nodes.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;

    let env_name = "PVECTL_TEST_LS_ALIAS_TOK";
    std::env::set_var(env_name, "root@pam!pvectl=sec");
    let dir = tempdir().unwrap();

    // 1. With matching aliases (VMID + hostname, including multiple aliases on same guest)
    let cfg_with = dir.path().join("with_aliases.toml");
    fs::write(
        &cfg_with,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 4\ntimeout_secs = 5\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n\
             [aliases]\n\
             proxy = \"pve04/101\"\n\
             web = \"pve04/caddy\"\n\
             k3s = \"pve04/K3S-NODE1\"\n",
            server.uri()
        ),
    )
    .unwrap();

    let mut json_out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ls(LsArgs {
                resource_type: None,
                status: None,
            }),
            cfg_with.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut json_out,
    )
    .await
    .unwrap();
    let rows: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
    let arr = rows.as_array().unwrap();
    let node_row = arr.iter().find(|r| r["kind"] == "node").unwrap();
    assert!(node_row.get("aliases").is_none());
    let caddy_row = arr.iter().find(|r| r["vmid"] == 101).unwrap();
    assert_eq!(caddy_row["aliases"], json!(["proxy", "web"]));
    let k3s_row = arr.iter().find(|r| r["vmid"] == 201).unwrap();
    assert_eq!(k3s_row["aliases"], json!(["k3s"]));
    let unaliased_row = arr.iter().find(|r| r["vmid"] == 102).unwrap();
    assert!(unaliased_row.get("aliases").is_none());

    let mut table_out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ls(LsArgs {
                resource_type: None,
                status: None,
            }),
            cfg_with.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut table_out,
    )
    .await
    .unwrap();
    let table_str = String::from_utf8(table_out).unwrap();
    let aliases_col: String = table_str
        .lines()
        .filter_map(|line| line.rsplit('┆').next())
        .map(|cell| cell.trim_matches(|c: char| c.is_whitespace() || c == '│'))
        .collect();
    assert!(table_str.contains("ALIASES"), "{table_str}");
    assert!(aliases_col.contains("proxy,web"), "{table_str}");
    assert!(aliases_col.contains("k3s"), "{table_str}");

    let mut plain_out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ls(LsArgs {
                resource_type: None,
                status: None,
            }),
            cfg_with,
            Some(OutputFormat::Plain),
            None,
        ),
        &mut plain_out,
    )
    .await
    .unwrap();
    let plain_str = String::from_utf8(plain_out).unwrap();
    let caddy_line = plain_str.lines().find(|l| l.contains("\tcaddy\t")).unwrap();
    assert!(caddy_line.ends_with("\tproxy,web"));

    // 2. Without matching aliases: Table omits ALIASES header and JSON omits aliases field
    let cfg_without = write_cfg(dir.path(), &server.uri(), env_name, "table", false);
    let mut table_no_alias = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ls(LsArgs {
                resource_type: None,
                status: None,
            }),
            cfg_without.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut table_no_alias,
    )
    .await
    .unwrap();
    assert!(!String::from_utf8(table_no_alias)
        .unwrap()
        .contains("ALIASES"));

    let mut json_no_alias = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ls(LsArgs {
                resource_type: None,
                status: None,
            }),
            cfg_without,
            Some(OutputFormat::Json),
            None,
        ),
        &mut json_no_alias,
    )
    .await
    .unwrap();
    let rows_no_alias: serde_json::Value = serde_json::from_slice(&json_no_alias).unwrap();
    assert!(rows_no_alias
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r.get("aliases").is_none()));
}

#[tokio::test]
async fn test_templates_refresh_all_vmid_rejection_and_partial_failure() {
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_TPL_REFRESH_PARTIAL_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=secret") };

    let srv_ok = MockServer::start().await;
    // Active vzdump on pve04 causes refresh_single_node to return Ok(skipped) without SSH
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv_ok)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "upid": "UPID:pve04:00001234:00000001:67521000:vzdump:101:root@pam:",
                    "type": "vzdump",
                    "status": "running",
                    "node": "pve04",
                    "starttime": 1700000000
                }
            ]
        })))
        .mount(&srv_ok)
        .await;

    let srv_fail = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv_fail)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(500).set_body_string("node unreachable"))
        .mount(&srv_fail)
        .await;

    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 2\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n\
             [[nodes]]\nname = \"pve03\"\napi_url = \"{}\"\ntoken_env = \"{env_name}\"\ninsecure = true\n",
            srv_ok.uri(),
            srv_fail.uri()
        ),
    )
    .unwrap();

    // 1. --all combined with --vmid is rejected with InvalidInput
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs {
                    all: true,
                    vmid: Some(900),
                    dry_run: true,
                    ..Default::default()
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)), "got {err:?}");

    // 2. Partial failure under --all renders succeeded/skipped node AND exits non-zero
    let mut out = Vec::new();
    let partial_err = pvectl::run(
        sample_cli(
            Commands::Templates(TemplatesArgs {
                storage: None,
                command: Some(TemplatesCommands::Refresh(TemplatesRefreshArgs {
                    all: true,
                    ..Default::default()
                })),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert_eq!(partial_err.exit_code(), 1);
    assert!(
        partial_err.to_string().contains("pve03"),
        "expected failed node in error: {partial_err}"
    );
    let rendered: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let arr = rendered.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["node"], "pve04");
    assert_eq!(arr[0]["status"], "skipped");
}

#[tokio::test]
async fn test_guest_kind_filtered_api_queries() {
    let env_name = "PVECTL_TEST_KIND_FILTER_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=secret") };

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 101, "name": "shared-host", "status": "running" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 201, "name": "shared-host", "status": "running" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "uptime": 120 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "uptime": 240 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "upid": "UPID:pve04:00001234:00000001:67521000:vzdump:101:root@pam:",
                    "type": "vzdump",
                    "status": "running",
                    "node": "pve04",
                    "starttime": 1700000000
                }
            ]
        })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);

    let count_endpoint = |reqs: &[wiremock::Request], endpoint: &str| -> usize {
        reqs.iter().filter(|r| r.url.path() == endpoint).count()
    };

    // 1. ct status shared-host queries only /lxc and resolves VMID 101 without AmbiguousTarget
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Status {
                    target: "shared-host".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_st = String::from_utf8(out).unwrap();
    assert_eq!(ct_st.trim(), "pve04\t101\tshared-host\trunning");
    let reqs = server.received_requests().await.unwrap();
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/lxc"), 1);
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/qemu"), 0);

    // 2. vm status shared-host queries only /qemu and resolves VMID 201 without AmbiguousTarget
    server.reset().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 101, "name": "shared-host", "status": "running" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 201, "name": "shared-host", "status": "running" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "uptime": 240 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "upid": "UPID:pve04:00001234:00000001:67521000:vzdump:101:root@pam:",
                    "type": "vzdump",
                    "status": "running",
                    "node": "pve04",
                    "starttime": 1700000000
                }
            ]
        })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Status {
                    target: "shared-host".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let vm_st = String::from_utf8(out).unwrap();
    assert_eq!(vm_st.trim(), "pve04\t201\tshared-host\trunning");
    let reqs = server.received_requests().await.unwrap();
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/qemu"), 1);
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/lxc"), 0);

    // 3. ls --type lxc queries only /lxc
    server.received_requests().await.unwrap();
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ls(LsArgs {
                resource_type: Some(ResourceTypeFilter::Lxc),
                status: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ls_lxc: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(ls_lxc.as_array().unwrap().len(), 1);
    assert_eq!(ls_lxc[0]["kind"], "lxc");

    // 4. ls --type vm queries only /qemu
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ls(LsArgs {
                resource_type: Some(ResourceTypeFilter::Vm),
                status: None,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ls_vm: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(ls_vm.as_array().unwrap().len(), 1);
    assert_eq!(ls_vm[0]["kind"], "vm");

    // 5. ct export shared-host queries only /lxc (skipped cleanly by active vzdump)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Export(CtExportArgs {
                    target: "shared-host".into(),
                    dest: "debian-13-custom".into(),
                    storage: "local".into(),
                    dumpdir: "/var/lib/vz/template/cache".into(),
                    compress: ExportCompress::Zstd,
                    force: false,
                    dry_run: false,
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let export_res: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(export_res["vmid"], 101);
    assert_eq!(export_res["status"], "skipped");

    let reqs = server.received_requests().await.unwrap();
    // Since step 2 reset:
    // - step 2 (vm status): +1 /qemu, +0 /lxc
    // - step 3 (ls --type lxc): +1 /lxc, +0 /qemu
    // - step 4 (ls --type vm): +1 /qemu, +0 /lxc
    // - step 5 (ct export): +1 /lxc, +0 /qemu
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/lxc"), 2);
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/qemu"), 2);
}

#[tokio::test]
async fn test_ct_vm_zero_discovery_fast_path() {
    let env_name = "PVECTL_TEST_CT_VM_FAST_PATH_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=secret") };

    // Fast-path server: deliberately does NOT mount /lxc or /qemu listing endpoints.
    let server = MockServer::start().await;

    // status/current with "name" present for 101 and 201, and omitted for 102 and 202.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "caddy" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "k3s-node1" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/102/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/202/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running" }
        })))
        .mount(&server)
        .await;

    // config & set
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "hostname": "caddy", "cores": 2 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "name": "k3s-node1", "memory": 4096 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    // power actions
    for action in ["start", "stop", "shutdown", "reboot"] {
        Mock::given(method("POST"))
            .and(path(format!(
                "/api2/json/nodes/pve04/lxc/101/status/{action}"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:ct" })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path(format!(
                "/api2/json/nodes/pve04/qemu/201/status/{action}"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:vm" })))
            .mount(&server)
            .await;
    }

    // rm
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:ct-rm" })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/qemu/201"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:vm-rm" })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 4
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[aliases]
web = "pve04/101"
db = "pve04/201"
"#,
            server.uri()
        ),
    )
    .unwrap();

    // 1. All 9 ct subcommands via explicit -n pve04 + numeric 101 AND alias "web" without -n
    for (target, node_opt) in [("101", Some("pve04")), ("web", None)] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Status {
                        target: target.into(),
                    },
                }),
                cfg_path.clone(),
                Some(OutputFormat::Plain),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap().trim(),
            "pve04\t101\tcaddy\trunning"
        );

        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Config {
                        target: target.into(),
                    },
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let cfg_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(cfg_val["hostname"], "caddy");

        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Set(GuestSetArgs {
                        target: target.into(),
                        pairs: vec!["cores=4".into()],
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let set_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(set_val["vmid"], 101);

        for cmd in [
            CtCommands::Start(GuestPowerArgs {
                target: Some(target.into()),
                ..Default::default()
            }),
            CtCommands::Stop(GuestPowerArgs {
                target: Some(target.into()),
                ..Default::default()
            }),
            CtCommands::Shutdown(GuestPowerArgs {
                target: Some(target.into()),
                ..Default::default()
            }),
            CtCommands::Restart(GuestPowerArgs {
                target: Some(target.into()),
                ..Default::default()
            }),
        ] {
            let mut out = Vec::new();
            pvectl::run(
                sample_cli(
                    Commands::Ct(CtArgs { command: cmd }),
                    cfg_path.clone(),
                    Some(OutputFormat::Json),
                    node_opt,
                ),
                &mut out,
            )
            .await
            .unwrap();
        }

        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Wait(GuestWaitArgs {
                        target: target.into(),
                        ip: false,
                        ready: false,
                        ..Default::default()
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let wait_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(wait_val["vmid"], 101);
        assert_eq!(wait_val["name"], "caddy");

        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Rm(GuestRmArgs {
                        target: target.into(),
                        force: true,
                        purge: false,
                        wait: false,
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let rm_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(rm_val["vmid"], 101);
    }

    // 2. All 9 vm subcommands via explicit -n pve04 + numeric 201 AND alias "db" without -n
    for (target, node_opt) in [("201", Some("pve04")), ("db", None)] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Status {
                        target: target.into(),
                    },
                }),
                cfg_path.clone(),
                Some(OutputFormat::Plain),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap().trim(),
            "pve04\t201\tk3s-node1\trunning"
        );

        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Config {
                        target: target.into(),
                    },
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let cfg_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(cfg_val["name"], "k3s-node1");

        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Set(GuestSetArgs {
                        target: target.into(),
                        pairs: vec!["memory=8192".into()],
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let set_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(set_val["vmid"], 201);

        for cmd in [
            VmCommands::Start(GuestPowerArgs {
                target: Some(target.into()),
                ..Default::default()
            }),
            VmCommands::Stop(GuestPowerArgs {
                target: Some(target.into()),
                ..Default::default()
            }),
            VmCommands::Shutdown(GuestPowerArgs {
                target: Some(target.into()),
                ..Default::default()
            }),
            VmCommands::Restart(GuestPowerArgs {
                target: Some(target.into()),
                ..Default::default()
            }),
        ] {
            let mut out = Vec::new();
            pvectl::run(
                sample_cli(
                    Commands::Vm(VmArgs { command: cmd }),
                    cfg_path.clone(),
                    Some(OutputFormat::Json),
                    node_opt,
                ),
                &mut out,
            )
            .await
            .unwrap();
        }

        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Wait(GuestWaitArgs {
                        target: target.into(),
                        ip: false,
                        ready: false,
                        ..Default::default()
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let wait_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(wait_val["vmid"], 201);
        assert_eq!(wait_val["name"], "k3s-node1");

        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Rm(GuestRmArgs {
                        target: target.into(),
                        force: true,
                        purge: false,
                        wait: false,
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let rm_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(rm_val["vmid"], 201);
    }

    // 3. status & wait fall back to synthetic ct-{vmid} / vm-{vmid} when status/current omits "name"
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Status {
                    target: "102".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap().trim(),
        "pve04\t102\tct-102\trunning"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Wait(GuestWaitArgs {
                    target: "202".into(),
                    ip: false,
                    ready: false,
                    ..Default::default()
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let wait_fallback: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(wait_fallback["name"], "vm-202");

    // Verify 0 discovery requests hit the server across all fast-path runs
    let reqs = server.received_requests().await.unwrap();
    assert_eq!(
        reqs.iter()
            .filter(|r| {
                r.url.path() == "/api2/json/nodes/pve04/lxc"
                    || r.url.path() == "/api2/json/nodes/pve04/qemu"
            })
            .count(),
        0
    );

    // 4. Unknown node (-n missing) with numeric vmid fails with NotFound and 0 HTTP requests
    server.reset().await;
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Status {
                    target: "101".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("missing"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }));
    assert!(server.received_requests().await.unwrap().is_empty());

    // 5. Fallback to discovery when:
    //    (a) -n omitted with numeric 101
    //    (b) -n pve04 with hostname "caddy"
    //    (c) alias pointing to hostname (web_name = "pve04/caddy")
    //    (d) -n pve03 overrides alias web = "pve04/101"
    let srv_pve03 = MockServer::start().await;
    let srv_pve04 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 101, "name": "caddy", "status": "running" }]
        })))
        .mount(&srv_pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "caddy" }
        })))
        .mount(&srv_pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 301, "name": "web", "status": "running" }]
        })))
        .mount(&srv_pve03)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc/301/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "web" }
        })))
        .mount(&srv_pve03)
        .await;

    let fallback_cfg = dir.path().join("fallback.toml");
    fs::write(
        &fallback_cfg,
        format!(
            r#"[defaults]
output = "plain"
concurrency = 4
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve03"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[aliases]
web = "pve04/101"
web_name = "pve04/caddy"
"#,
            srv_pve03.uri(),
            srv_pve04.uri()
        ),
    )
    .unwrap();

    for (target, node_opt, expected_line) in [
        ("101", None, "pve04\t101\tcaddy\trunning"),
        ("caddy", Some("pve04"), "pve04\t101\tcaddy\trunning"),
        ("web_name", None, "pve04\t101\tcaddy\trunning"),
        ("web", Some("pve03"), "pve03\t301\tweb\trunning"),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Status {
                        target: target.into(),
                    },
                }),
                fallback_cfg.clone(),
                Some(OutputFormat::Plain),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert_eq!(String::from_utf8(out).unwrap().trim(), expected_line);
    }
    assert_eq!(
        srv_pve04
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.url.path() == "/api2/json/nodes/pve04/lxc")
            .count(),
        3
    );
    assert_eq!(
        srv_pve03
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.url.path() == "/api2/json/nodes/pve03/lxc")
            .count(),
        2
    );
}

#[tokio::test]
async fn test_ip_guest_type_narrows_discovery_and_disambiguates() {
    let env_name = "PVECTL_TEST_IP_GUEST_TYPE_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=secret") };

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 101, "name": "web", "status": "running" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 201, "name": "web", "status": "running" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "name": "lo", "inet": "127.0.0.1/8" },
                { "name": "eth0", "inet": "10.0.0.101/24" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "result": [
                    {
                        "name": "ens18",
                        "ip-addresses": [
                            { "ip-address": "10.0.0.201", "ip-address-type": "ipv4", "prefix": 24 }
                        ]
                    }
                ]
            }
        })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "plain", false);
    let count_endpoint = |reqs: &[wiremock::Request], endpoint: &str| -> usize {
        reqs.iter().filter(|r| r.url.path() == endpoint).count()
    };

    // 1. ip --type lxc web resolves LXC 101 without querying /qemu
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "web".into(),
                guest_type: Some(GuestTypeFilter::Lxc),
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "10.0.0.101");
    let reqs = server.received_requests().await.unwrap();
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/lxc"), 1);
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/qemu"), 0);
    assert_eq!(
        count_endpoint(&reqs, "/api2/json/nodes/pve04/lxc/101/interfaces"),
        1
    );

    // 2. ip --type vm web resolves VM 201 without querying /lxc
    server.reset().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 101, "name": "web", "status": "running" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 201, "name": "web", "status": "running" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "name": "eth0", "inet": "10.0.0.101/24" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "result": [{
                    "name": "ens18",
                    "ip-addresses": [
                        { "ip-address": "10.0.0.201", "ip-address-type": "ipv4", "prefix": 24 }
                    ]
                }]
            }
        })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "web".into(),
                guest_type: Some(GuestTypeFilter::Vm),
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "10.0.0.201");
    let reqs = server.received_requests().await.unwrap();
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/lxc"), 0);
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/qemu"), 1);

    // 3. -n pve04 ip --type lxc --running 101 stays on the API path (no SSH fast-path when --running)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "101".into(),
                guest_type: Some(GuestTypeFilter::Lxc),
                ipv6: false,
                running: true,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "10.0.0.101");

    // 4. -n pve04 ip --type vm 201 queries /qemu and /qemu/201/agent/network-get-interfaces
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "201".into(),
                guest_type: Some(GuestTypeFilter::Vm),
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path,
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "10.0.0.201");

    let reqs = server.received_requests().await.unwrap();
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/lxc"), 1);
    assert_eq!(count_endpoint(&reqs, "/api2/json/nodes/pve04/qemu"), 2);
    assert_eq!(
        count_endpoint(&reqs, "/api2/json/nodes/pve04/lxc/101/interfaces"),
        1
    );
    assert_eq!(
        count_endpoint(
            &reqs,
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces"
        ),
        2
    );
}

#[tokio::test]
async fn test_issue_39_40_41_42_regressions() {
    let env_name = "PVECTL_TEST_ISSUES_39_42_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=secret") };

    let server = MockServer::start().await;

    // Issue #39: LXC /interfaces with link-local inet6 and SLAAC/ULA IPv6 in ip-addresses
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 108, "name": "gitea", "status": "running" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc/108/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "name": "lo",
                    "inet": "127.0.0.1/8",
                    "inet6": "::1/128"
                },
                {
                    "name": "eth0",
                    "inet": "192.168.1.108/24",
                    "inet6": "fe80::be24:11ff:fedf:eea6/64",
                    "ip-addresses": [
                        { "ip-address": "192.168.1.108", "ip-address-type": "inet", "prefix": 24 },
                        { "ip-address": "fe80::be24:11ff:fedf:eea6", "ip-address-type": "inet6", "prefix": 64 },
                        { "ip-address": "fd8b:71d0:5c06:46c5:be24:11ff:fedf:eea6", "ip-address-type": "inet6", "prefix": 64 }
                    ]
                }
            ]
        })))
        .mount(&server)
        .await;

    // Issue #40: cluster /nodes returns both pve01 and pve03
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "node": "pve01", "status": "online", "maxcpu": 4, "mem": 1024, "maxmem": 4096, "uptime": 100 },
                { "node": "pve03", "status": "online", "maxcpu": 8, "mem": 2048, "maxmem": 8192, "uptime": 200 }
            ]
        })))
        .mount(&server)
        .await;

    // Issue #41: fast-path ct status / vm status on wrong-kind and missing VMIDs
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/lxc/100/status/current"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve01/lxc/100.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/qemu/100/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "omv" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/qemu/108/status/current"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve03/qemu-server/108.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc/108/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "gitea" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc/99999/status/current"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve03/lxc/99999.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/qemu/99999/status/current"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve03/qemu-server/99999.conf' does not exist\n"
        })))
        .mount(&server)
        .await;

    // Issue #42: stopped QEMU VM 121 on pve03
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 121, "name": "win11", "status": "stopped" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve03/qemu/121/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "VM 121 is not running\n"
        })))
        .expect(0)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 4
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve01"
api_url = "{uri}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve03"
api_url = "{uri}"
token_env = "{env_name}"
insecure = true
"#,
            uri = server.uri()
        ),
    )
    .unwrap();

    // #39: ip 108 --ipv6 via API path returns ULA IPv6
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "108".into(),
                guest_type: None,
                ipv6: true,
                running: false,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve03"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap().trim(),
        "fd8b:71d0:5c06:46c5:be24:11ff:fedf:eea6"
    );

    // #40: -n pve01 / -n pve03 filters ls --type node; unfiltered returns both
    for (node_flag, expected) in [
        (Some("pve01"), vec!["pve01"]),
        (Some("pve03"), vec!["pve03"]),
        (None, vec!["pve01", "pve03"]),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ls(LsArgs {
                    resource_type: Some(ResourceTypeFilter::Node),
                    status: None,
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_flag,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let rows: Vec<serde_json::Value> = serde_json::from_slice(&out).unwrap();
        let names: Vec<&str> = rows.iter().map(|r| r["node"].as_str().unwrap()).collect();
        assert_eq!(names, expected);
    }

    // #41: ct status 100 (wrong kind), vm status 108 (wrong kind), ct status 99999 (missing)
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Status {
                    target: "100".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve01"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)), "{err:?}");
    assert!(err.to_string().contains("omv"), "{err}");

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Status {
                    target: "108".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve03"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)), "{err:?}");
    assert!(err.to_string().contains("gitea"), "{err}");

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Status {
                    target: "99999".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve03"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }), "{err:?}");
    assert!(err.to_string().contains("pve03/99999"), "{err}");

    // #42: ip --type vm 121 on stopped VM errors cleanly before guest-agent call
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "121".into(),
                guest_type: Some(GuestTypeFilter::Vm),
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path,
            Some(OutputFormat::Plain),
            Some("pve03"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::Other(_)), "{err:?}");
    assert!(err.to_string().contains("not running"), "{err}");
}

#[tokio::test]
async fn test_doctor_with_token_id_and_bare_uuid_sends_combined_header() {
    let server = MockServer::start().await;
    let uuid = "12345678-1234-1234-1234-123456789abc";
    let expected_auth = format!("PVEAPIToken=root@pam!pvectl={uuid}");

    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .and(wiremock::matchers::header(
            "authorization",
            expected_auth.as_str(),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .mount(&server)
        .await;

    let env_name = "PVECTL_TEST_DOCTOR_BARE_UUID_43";
    std::env::set_var(env_name, uuid);

    let cfg = ResolvedConfig {
        output: OutputFormat::Json,
        concurrency: 2,
        timeout_secs: 2,
        insecure: true,
        logs_since: pvectl::config::DEFAULT_LOGS_SINCE.to_string(),
        ssh_control_master: pvectl::config::DEFAULT_SSH_CONTROL_MASTER,
        ssh_control_persist: pvectl::config::DEFAULT_SSH_CONTROL_PERSIST_SECS,
        guest_cache_ttl: pvectl::config::DEFAULT_GUEST_CACHE_TTL_SECS,
        default_node: None,
        default_token_id: None,
        lxc_defaults: ResolvedLxcDefaults::default(),
        nodes: vec![NodeConfig {
            name: "pve04".to_string(),
            api_url: server.uri(),
            ssh_host: Some("127.0.0.1".to_string()),
            token_id: Some("root@pam!pvectl".to_string()),
            token_env: Some(env_name.to_string()),
            token_cmd: None,
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: Some(true),
        }],
        aliases: Default::default(),
        loaded_paths: vec![],
    };

    let mut out = Vec::new();
    let _ = pvectl::commands::doctor::run(&cfg, &mut out).await;
    std::env::remove_var(env_name);

    let checks: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let arr = checks.as_array().unwrap();
    let token_check = arr
        .iter()
        .find(|c| c["component"] == "pve04:token")
        .unwrap();
    assert_eq!(token_check["status"], "ok");
    let api_check = arr.iter().find(|c| c["component"] == "pve04:api").unwrap();
    assert_eq!(api_check["status"], "ok");
    assert!(api_check["detail"].as_str().unwrap().contains("Proxmox VE"));
}

#[tokio::test]
async fn test_ip_stopped_lxc_fails_fast_and_running_empty_returns_not_found() {
    let server = MockServer::start().await;
    let env_name = "PVECTL_TEST_IP_LXC_44";
    std::env::set_var(env_name, "root@pam!pvectl=tok123");

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/102/interfaces"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "CT is not running\n"
        })))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(1)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "plain"
concurrency = 4
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve04"
api_url = "{uri}"
token_env = "{env_name}"
insecure = true
"#,
            uri = server.uri()
        ),
    )
    .unwrap();

    // Stopped LXC fails fast before calling /lxc/{vmid}/interfaces on API path
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "102".into(),
                guest_type: None,
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::Other(_)), "{err:?}");
    assert!(
        err.to_string()
            .contains("CT pve04/102 (adguard) is not running"),
        "{err}"
    );

    // Running LXC with empty interfaces list returns NotFound on API path
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "101".into(),
                guest_type: None,
                ipv6: false,
                running: false,
                fuzzy: false,
            }),
            cfg_path,
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    std::env::remove_var(env_name);
    assert!(matches!(err, PvectlError::NotFound { .. }), "{err:?}");
}

#[tokio::test]
async fn test_qemu_vm_zero_discovery_fast_path_exec() {
    let env_name = "PVECTL_TEST_EXEC_VM_FAST_PATH_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=secret") };

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 8001 } })))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "8001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "exitcode": 0, "out-data": "vm-fast-ok\n" }
        })))
        .expect(2)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "plain"
concurrency = 2
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve04"
api_url = "{uri}"
ssh_host = "pve04"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve03"
api_url = "http://127.0.0.1:1"
ssh_host = "pve03"
token_env = "{env_name}"
insecure = true

[aliases]
k3s = "pve04/201"
"#,
            uri = server.uri()
        ),
    )
    .unwrap();

    // 1. -n pve04 exec --type vm 201 skips /lxc and /qemu discovery
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: Some(GuestTypeFilter::Vm),
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uname".into(), "-a".into()],
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "vm-fast-ok\n");

    // 2. Alias k3s = "pve04/201" without -n also hits QEMU VM fast-path
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("k3s".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: Some(GuestTypeFilter::Vm),
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uname".into(), "-a".into()],
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "vm-fast-ok\n");

    // 3. -n missing exec --type vm 201 returns NotFound
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: false,
                guest_type: Some(GuestTypeFilter::Vm),
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uname".into(), "-a".into()],
            }),
            cfg_path,
            Some(OutputFormat::Plain),
            Some("missing"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { .. }), "{err:?}");

    drop(server);

    // 4. --running forces /qemu discovery
    let server2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(0)
        .mount(&server2)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 201, "name": "k3s-node1", "status": "running" }]
        })))
        .expect(1)
        .mount(&server2)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "pid": 8002 } })))
        .expect(1)
        .mount(&server2)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .and(query_param("pid", "8002"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exited": 1, "exitcode": 0, "out-data": "vm-running-ok\n" }
        })))
        .expect(1)
        .mount(&server2)
        .await;

    let cfg_path2 = write_cfg(dir.path(), &server2.uri(), env_name, "plain", false);
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Exec(ExecArgs {
                target: Some("201".into()),
                all: false,
                match_glob: None,
                running: true,
                guest_type: Some(GuestTypeFilter::Vm),
                fuzzy: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uname".into(), "-a".into()],
            }),
            cfg_path2,
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "vm-running-ok\n");

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_ct_vm_snap_fast_path_parity() {
    let env_name = "PVECTL_TEST_FAST_PATH_PARITY_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=secret") };

    // Fast-path server: deliberately does NOT mount /lxc or /qemu listing endpoints.
    let server = MockServer::start().await;

    // status/current for 101 (running LXC), 102 (stopped LXC), 201 (running QEMU), 99999 (missing)
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "caddy" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/102/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "name": "caddy-stopped" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "k3s-node1" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/201/status/current"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/lxc/201.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/101/status/current"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/qemu-server/101.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/99999/status/current"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/lxc/99999.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/99999/status/current"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/qemu-server/99999.conf' does not exist\n"
        })))
        .mount(&server)
        .await;

    // clone endpoints
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/clone"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00003001:000ABCDE:67521000:vzclone:101:root@pam!pvectl:"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/clone"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00003002:000ABCDF:67521001:qmclone:201:root@pam!pvectl:"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/201/clone"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/lxc/201.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/101/clone"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/qemu-server/101.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/99999/clone"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/lxc/99999.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/99999/clone"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/qemu-server/99999.conf' does not exist\n"
        })))
        .mount(&server)
        .await;

    // tasks + vzdump
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/vzdump"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:0000C101:00000001:67521200:vzdump:101:root@pam:"
        })))
        .mount(&server)
        .await;

    // config for convert (101, 102, 201 missing lxc, 99999 missing lxc)
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "hostname": "caddy", "unprivileged": 1 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/102/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "hostname": "caddy-stopped", "unprivileged": 1 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/201/config"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/lxc/201.conf' does not exist\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/99999/config"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "Configuration file 'nodes/pve04/lxc/99999.conf' does not exist\n"
        })))
        .mount(&server)
        .await;

    // snapshots: 101 (LXC), 201 (QEMU with LXC missing-config fallback), 99999 (both missing)
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("snapshots.json")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:ct-snap" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api2/json/nodes/pve04/lxc/101/snapshot/pre-upgrade/rollback",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:ct-rb" })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot/pre-upgrade"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:ct-del" })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot/nope"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "snapshot 'nope' does not exist\n"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("snapshots.json")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:vm-snap" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/snapshot/pre-upgrade/rollback",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:vm-rb" })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/qemu/201/snapshot/pre-upgrade"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:vm-del" })))
        .mount(&server)
        .await;

    for (vmid, conf_dir) in [
        (201u64, "lxc"),
        (99999u64, "lxc"),
        (99999u64, "qemu-server"),
    ] {
        let kind_seg = if conf_dir == "lxc" { "lxc" } else { "qemu" };
        let msg =
            format!("Configuration file 'nodes/pve04/{conf_dir}/{vmid}.conf' does not exist\n");
        for (m, suffix) in [
            ("GET", ""),
            ("POST", ""),
            ("POST", "/pre-upgrade/rollback"),
            ("DELETE", "/pre-upgrade"),
        ] {
            Mock::given(method(m))
                .and(path(format!(
                    "/api2/json/nodes/pve04/{kind_seg}/{vmid}/snapshot{suffix}"
                )))
                .respond_with(ResponseTemplate::new(500).set_body_json(json!({
                    "data": null,
                    "message": msg
                })))
                .mount(&server)
                .await;
        }
    }

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 4
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[aliases]
web = "pve04/101"
db = "pve04/201"
"#,
            server.uri()
        ),
    )
    .unwrap();

    // 1. ct clone & vm clone via -n pve04 + numeric vmid AND alias without -n
    for (target, node_opt) in [("101", Some("pve04")), ("web", None)] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Clone(GuestCloneArgs {
                        source: target.into(),
                        name: Some("caddy-clone".into()),
                        newid: Some(150),
                        target_node: None,
                        storage: None,
                        full: false,
                        wait: false,
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(val["source_vmid"], 101);
        assert_eq!(val["newid"], 150);
    }

    for (target, node_opt) in [("201", Some("pve04")), ("db", None)] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Clone(GuestCloneArgs {
                        source: target.into(),
                        name: Some("k3s-clone".into()),
                        newid: Some(250),
                        target_node: None,
                        storage: None,
                        full: false,
                        wait: false,
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(val["source_vmid"], 201);
        assert_eq!(val["newid"], 250);
    }

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Clone(GuestCloneArgs {
                    source: "201".into(),
                    name: None,
                    newid: Some(300),
                    target_node: None,
                    storage: None,
                    full: false,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Clone(GuestCloneArgs {
                    source: "101".into(),
                    name: None,
                    newid: Some(301),
                    target_node: None,
                    storage: None,
                    full: false,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    for cmd in [
        Commands::Ct(CtArgs {
            command: CtCommands::Clone(GuestCloneArgs {
                source: "99999".into(),
                name: None,
                newid: Some(302),
                target_node: None,
                storage: None,
                full: false,
                wait: false,
            }),
        }),
        Commands::Vm(VmArgs {
            command: VmCommands::Clone(GuestCloneArgs {
                source: "99999".into(),
                name: None,
                newid: Some(303),
                target_node: None,
                storage: None,
                full: false,
                wait: false,
            }),
        }),
    ] {
        let mut out = Vec::new();
        let err = pvectl::run(
            sample_cli(
                cmd,
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { ref target } if target == "pve04/99999"));
    }

    // 2. ct backup via -n pve04 101 and alias web; wrong-kind & missing do not hit POST /vzdump
    for (target, node_opt) in [("101", Some("pve04")), ("web", None)] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Backup(CtBackupArgs {
                        target: target.into(),
                        storage: Some("local".into()),
                        compress: ExportCompress::Zstd,
                        mode: BackupMode::Snapshot,
                        wait: false,
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(val["vmid"], 101);
        assert_eq!(val["name"], "caddy");
    }

    let vzdump_count_before = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path() == "/api2/json/nodes/pve04/vzdump")
        .count();

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Backup(CtBackupArgs {
                    target: "201".into(),
                    storage: None,
                    compress: ExportCompress::Zstd,
                    mode: BackupMode::Snapshot,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Backup(CtBackupArgs {
                    target: "99999".into(),
                    storage: None,
                    compress: ExportCompress::Zstd,
                    mode: BackupMode::Snapshot,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { ref target } if target == "pve04/99999"));

    let vzdump_count_after = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path() == "/api2/json/nodes/pve04/vzdump")
        .count();
    assert_eq!(vzdump_count_before, vzdump_count_after);

    // 3. ct export via -n pve04 101 and alias web; wrong-kind & missing rejected
    for (target, node_opt) in [("101", Some("pve04")), ("web", None)] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Export(CtExportArgs {
                        target: target.into(),
                        dest: "custom".into(),
                        compress: ExportCompress::Zstd,
                        dumpdir: "/var/lib/vz/template/cache".into(),
                        storage: "local".into(),
                        force: false,
                        dry_run: true,
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(val["vmid"], 101);
        assert_eq!(val["status"], "dry-run");
    }

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Export(CtExportArgs {
                    target: "201".into(),
                    dest: "custom".into(),
                    compress: ExportCompress::Zstd,
                    dumpdir: "/var/lib/vz/template/cache".into(),
                    storage: "local".into(),
                    force: false,
                    dry_run: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Export(CtExportArgs {
                    target: "99999".into(),
                    dest: "custom".into(),
                    compress: ExportCompress::Zstd,
                    dumpdir: "/var/lib/vz/template/cache".into(),
                    storage: "local".into(),
                    force: false,
                    dry_run: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { ref target } if target == "pve04/99999"));

    // 4. ct convert: unchanged skips status/current; running & stopped preserve stop/start semantics
    let status_101_before = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path() == "/api2/json/nodes/pve04/lxc/101/status/current")
        .count();

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Convert(CtConvertArgs {
                    target: "101".into(),
                    privileged: false,
                    unprivileged: true,
                    backup_storage: "local".into(),
                    target_storage: None,
                    dry_run: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let unchanged: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(unchanged["status"], "unchanged");
    assert_eq!(unchanged["name"], "caddy");

    let status_101_after = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path() == "/api2/json/nodes/pve04/lxc/101/status/current")
        .count();
    assert_eq!(status_101_before, status_101_after);

    for (target, node_opt) in [("101", Some("pve04")), ("web", None)] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ct(CtArgs {
                    command: CtCommands::Convert(CtConvertArgs {
                        target: target.into(),
                        privileged: true,
                        unprivileged: false,
                        backup_storage: "local".into(),
                        target_storage: None,
                        dry_run: true,
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_opt,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        let cmds = val["commands"].as_array().unwrap();
        assert_eq!(cmds.first().unwrap(), "pct stop 101");
        assert!(cmds.iter().any(|c| c == "pct start 101"));
    }

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Convert(CtConvertArgs {
                    target: "102".into(),
                    privileged: true,
                    unprivileged: false,
                    backup_storage: "local".into(),
                    target_storage: None,
                    dry_run: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let stopped_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let stopped_cmds = stopped_val["commands"].as_array().unwrap();
    assert!(!stopped_cmds.iter().any(|c| c == "pct stop 102"));
    assert!(!stopped_cmds.iter().any(|c| c == "pct start 102"));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Convert(CtConvertArgs {
                    target: "201".into(),
                    privileged: true,
                    unprivileged: false,
                    backup_storage: "local".into(),
                    target_storage: None,
                    dry_run: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Convert(CtConvertArgs {
                    target: "99999".into(),
                    privileged: true,
                    unprivileged: false,
                    backup_storage: "local".into(),
                    target_storage: None,
                    dry_run: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::NotFound { ref target } if target == "pve04/99999"));

    // 5. snap ls|create|rollback|del for LXC (101/web) and QEMU (201/db)
    for (target, node_opt) in [
        ("101", Some("pve04")),
        ("web", None),
        ("201", Some("pve04")),
        ("db", None),
    ] {
        for cmd in [
            SnapCommands::Ls {
                target: target.into(),
            },
            SnapCommands::Create {
                target: target.into(),
                name: "s1".into(),
                description: None,
                vmstate: false,
                wait: false,
            },
            SnapCommands::Rollback {
                target: target.into(),
                name: "pre-upgrade".into(),
                wait: false,
                force: true,
            },
            SnapCommands::Del {
                target: target.into(),
                name: "pre-upgrade".into(),
                wait: false,
                force: true,
            },
        ] {
            let mut out = Vec::new();
            pvectl::run(
                sample_cli(
                    Commands::Snap(SnapArgs { command: cmd }),
                    cfg_path.clone(),
                    Some(OutputFormat::Json),
                    node_opt,
                ),
                &mut out,
            )
            .await
            .unwrap();
        }
    }

    // snap create --vmstate hits qemu/201/snapshot directly without probing lxc/201/snapshot
    let lxc_201_snap_before = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path() == "/api2/json/nodes/pve04/lxc/201/snapshot")
        .count();
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Snap(SnapArgs {
                command: SnapCommands::Create {
                    target: "201".into(),
                    name: "s2".into(),
                    description: None,
                    vmstate: true,
                    wait: false,
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let lxc_201_snap_after = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path() == "/api2/json/nodes/pve04/lxc/201/snapshot")
        .count();
    assert_eq!(lxc_201_snap_before, lxc_201_snap_after);

    // snap missing guest (99999) returns NotFound("pve04/99999") across all 4 verbs
    for cmd in [
        SnapCommands::Ls {
            target: "99999".into(),
        },
        SnapCommands::Create {
            target: "99999".into(),
            name: "s1".into(),
            description: None,
            vmstate: false,
            wait: false,
        },
        SnapCommands::Rollback {
            target: "99999".into(),
            name: "pre-upgrade".into(),
            wait: false,
            force: true,
        },
        SnapCommands::Del {
            target: "99999".into(),
            name: "pre-upgrade".into(),
            wait: false,
            force: true,
        },
    ] {
        let mut out = Vec::new();
        let err = pvectl::run(
            sample_cli(
                Commands::Snap(SnapArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::NotFound { ref target } if target == "pve04/99999"));
    }

    // snap non-missing API error propagates directly without falling back to qemu
    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Snap(SnapArgs {
                command: SnapCommands::Del {
                    target: "101".into(),
                    name: "nope".into(),
                    wait: false,
                    force: true,
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::Api { status: 500, .. }));

    // Verify 0 discovery requests hit the server across all fast-path runs
    let reqs = server.received_requests().await.unwrap();
    assert_eq!(
        reqs.iter()
            .filter(|r| {
                r.url.path() == "/api2/json/nodes/pve04/lxc"
                    || r.url.path() == "/api2/json/nodes/pve04/qemu"
            })
            .count(),
        0
    );
    assert_eq!(
        reqs.iter()
            .filter(|r| r.url.path() == "/api2/json/nodes/pve04/qemu/101/snapshot/nope")
            .count(),
        0
    );

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_tier1_vm_lifecycle_parity_and_fast_path() {
    let server = MockServer::start().await;
    let env_name = "PVECTL_CMD_TEST_T1_VM_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=sec") };

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    // nextid + vm create + task wait
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": 305 })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .and(body_json(json!({
            "vmid": 305,
            "name": "app-vm",
            "memory": 4096,
            "cores": 4,
            "sockets": 1,
            "ostype": "l26",
            "scsihw": "virtio-scsi-single",
            "scsi0": "local-lvm:40",
            "net0": "virtio,bridge=vmbr0",
            "agent": "1"
        })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:createvm" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/tasks/UPID:pve04:createvm/status",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&server)
        .await;

    // 1. vm create --dry-run (no POST)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Create(VmCreateArgs {
                    name: "app-vm".into(),
                    vmid: Some(305),
                    memory: 4096,
                    cores: 4,
                    sockets: 1,
                    ostype: "l26".into(),
                    scsihw: "virtio-scsi-single".into(),
                    storage: Some("local-lvm".into()),
                    disk_gb: 40,
                    bridge: Some("vmbr0".into()),
                    iso: None,
                    no_agent: false,
                    start: false,
                    set: vec![],
                    wait: false,
                    dry_run: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let dry_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(dry_val["status"], "dry-run");
    assert_eq!(dry_val["scsi0"], "local-lvm:40");

    // 2. vm create real + --wait
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Create(VmCreateArgs {
                    name: "app-vm".into(),
                    vmid: None,
                    memory: 4096,
                    cores: 4,
                    sockets: 1,
                    ostype: "l26".into(),
                    scsihw: "virtio-scsi-single".into(),
                    storage: Some("local-lvm".into()),
                    disk_gb: 40,
                    bridge: Some("vmbr0".into()),
                    iso: None,
                    no_agent: false,
                    start: false,
                    set: vec![],
                    wait: true,
                    dry_run: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let create_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(create_val["vmid"], 305);
    assert_eq!(create_val["task_status"], "OK");

    // 3. vm suspend, resume, reset via fast-path (-n pve04 201)
    for action in ["suspend", "resume", "reset"] {
        Mock::given(method("POST"))
            .and(path(format!(
                "/api2/json/nodes/pve04/qemu/201/status/{action}"
            )))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "data": format!("UPID:vm-{action}") })),
            )
            .mount(&server)
            .await;

        let cmd = match action {
            "suspend" => VmCommands::Suspend {
                target: "201".into(),
                wait: false,
            },
            "resume" => VmCommands::Resume {
                target: "201".into(),
                wait: false,
            },
            _ => VmCommands::Reset {
                target: "201".into(),
                wait: false,
                force: true,
            },
        };
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Plain),
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap();
        let txt = String::from_utf8(out).unwrap();
        assert!(txt.contains(action), "{txt}");
    }

    // 4. vm backup & vm restore
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "vmid": 201, "name": "k3s-node1", "status": "running" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/vzdump"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:vmbak" })),
        )
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Backup(GuestBackupArgs {
                    target: "201".into(),
                    storage: Some("local".into()),
                    compress: ExportCompress::Zstd,
                    mode: BackupMode::Snapshot,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let bak_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(bak_val["vmid"], 201);
    assert_eq!(bak_val["upid"], "UPID:pve04:vmbak");

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .and(body_json(json!({
            "vmid": 310,
            "archive": "local:backup/vzdump-qemu-201.vma.zst",
            "storage": "local-lvm",
            "force": 1,
            "start": 1
        })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:vmres" })),
        )
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Restore(VmRestoreArgs {
                    vmid: 310,
                    archive: "local:backup/vzdump-qemu-201.vma.zst".into(),
                    storage: Some("local-lvm".into()),
                    force: true,
                    start: true,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("UPID:pve04:vmres"));

    // Verify 0 GET discovery requests hit /lxc or /qemu
    let reqs = server.received_requests().await.unwrap();
    assert_eq!(
        reqs.iter()
            .filter(|r| {
                r.method.as_str() == "GET"
                    && (r.url.path() == "/api2/json/nodes/pve04/lxc"
                        || r.url.path() == "/api2/json/nodes/pve04/qemu")
            })
            .count(),
        0
    );

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_tier1_migrate_template_resize_tag_and_bulk_power() {
    let server = MockServer::start().await;
    let env_name = "PVECTL_CMD_TEST_T1_LIFE_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=sec") };

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    // migrate
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/migrate"))
        .and(body_json(json!({ "target": "pve02", "restart": 1 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:mig" })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Migrate(GuestMigrateArgs {
                    target: "101".into(),
                    to: "pve02".into(),
                    online: true,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let mig_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(mig_val["to"], "pve02");

    // Same-node migrate rejected
    let mut out = Vec::new();
    let same_err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Migrate(GuestMigrateArgs {
                    target: "101".into(),
                    to: "pve04".into(),
                    online: false,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            None,
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(matches!(same_err, PvectlError::InvalidInput(_)));

    // template + resize
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/template"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/resize"))
        .and(body_json(json!({ "disk": "scsi0", "size": "+10G" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Template {
                    target: "201".into(),
                },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("templated"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Resize(GuestResizeArgs {
                    target: "201".into(),
                    disk: "scsi0".into(),
                    size: "+10G".into(),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("scsi0\t+10G"));

    // negative size rejected
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Vm(VmArgs {
                    command: VmCommands::Resize(GuestResizeArgs {
                        target: "201".into(),
                        disk: "scsi0".into(),
                        size: "-5G".into(),
                    }),
                }),
                cfg_path.clone(),
                None,
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    // tag add -> rm -> set --clear (read-modify-write preserves existing tags)
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "hostname": "caddy", "tags": "prod;infra" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .and(body_json(json!({ "tags": "prod;infra;web" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Tag(GuestTagArgs {
                    command: GuestTagCommands::Add {
                        target: "101".into(),
                        tags: vec!["web".into(), "PROD".into()],
                    },
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let tag_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(tag_val["tags_raw"], "prod;infra;web");

    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .and(body_json(json!({ "tags": "prod" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Tag(GuestTagArgs {
                    command: GuestTagCommands::Rm {
                        target: "101".into(),
                        tags: vec!["INFRA".into()],
                    },
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("pve04\t101\tct-101\tprod"));

    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .and(body_json(json!({ "tags": "" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Tag(GuestTagArgs {
                    command: GuestTagCommands::Set {
                        target: "101".into(),
                        tags: vec![],
                        clear: true,
                    },
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("\t-"));

    // Bulk power: ct start --match 'web-*' with partial failure
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 101, "name": "web-1", "status": "stopped" },
                { "vmid": 102, "name": "web-2", "status": "stopped" },
                { "vmid": 103, "name": "db-1", "status": "stopped" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:101" })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/102/status/start"))
        .respond_with(ResponseTemplate::new(500).set_body_string("locked"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/103/status/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:103" })))
        .expect(0)
        .mount(&server)
        .await;

    let mut out = Vec::new();
    let bulk_err = pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Start(GuestPowerArgs {
                    target: None,
                    all: false,
                    match_glob: Some("web-*".into()),
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(bulk_err
        .to_string()
        .contains("1 of 2 start operations failed"));
    let bulk_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(bulk_json.as_array().unwrap().len(), 2);
    assert_eq!(bulk_json[0]["upid"], "UPID:101");
    assert!(bulk_json[1]["error"].as_str().unwrap().contains("locked"));

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_tier1_tasks_storage_agent_transfer_and_rrd_stats() {
    let server = MockServer::start().await;
    let env_name = "PVECTL_CMD_TEST_T1_OPS_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=sec") };

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    // #54 tasks status / wait / log (auto node resolution from UPID without -n!)
    let upid = "UPID:pve04:00001001:00000001:67521000:vzdump:101:root@pam:";
    Mock::given(method("GET"))
        .and(path(format!("/api2/json/nodes/pve04/tasks/{upid}/status")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "upid": upid,
                "node": "pve04",
                "type": "vzdump",
                "id": "101",
                "user": "root@pam",
                "status": "stopped",
                "exitstatus": "OK"
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/api2/json/nodes/pve04/tasks/{upid}/log")))
        .and(query_param("limit", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "n": 1, "t": "INFO: backup ok" }, { "n": 2, "t": "TASK OK" }]
        })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Tasks(TasksArgs {
                limit: 50,
                start: None,
                status: None,
                errors: false,
                since: None,
                until: None,
                task_type: None,
                vmid: None,
                guest: None,
                user: None,
                command: Some(TasksCommands::Status { upid: upid.into() }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("vzdump\t101\tstopped\tOK"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Tasks(TasksArgs {
                limit: 50,
                start: None,
                status: None,
                errors: false,
                since: None,
                until: None,
                task_type: None,
                vmid: None,
                guest: None,
                user: None,
                command: Some(TasksCommands::Wait {
                    upid: upid.into(),
                    timeout: Some(5),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let tw: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(tw["exitstatus"], "OK");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Tasks(TasksArgs {
                limit: 50,
                start: None,
                status: None,
                errors: false,
                since: None,
                until: None,
                task_type: None,
                vmid: None,
                guest: None,
                user: None,
                command: Some(TasksCommands::Log {
                    upid: upid.into(),
                    limit: Some(10),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let log_txt = String::from_utf8(out).unwrap();
    assert!(log_txt.contains("1\tINFO: backup ok"));
    assert!(log_txt.contains("2\tTASK OK"));

    // #55 storage content / download / rm
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage/local/content"))
        .and(query_param("content", "iso"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "volid": "local:iso/debian.iso",
                "content": "iso",
                "format": "iso",
                "size": 104857600,
                "ctime": 1700000000
            }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/storage/local/download-url"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": upid })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(
            "/api2/json/nodes/pve04/storage/local/content/local:iso%2Fdebian.iso",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Content(StorageContentArgs {
                    storage: "local".into(),
                    content: Some("iso".into()),
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("local:iso/debian.iso\tiso\tiso\t100M"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Download(StorageDownloadArgs {
                    storage: "local".into(),
                    url: "https://example.com/debian.iso".into(),
                    filename: "debian.iso".into(),
                    content: "iso".into(),
                    checksum: None,
                    checksum_algorithm: None,
                    wait: true,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let dl_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(dl_val["task_status"], "OK");

    // storage rm without --force fails
    let mut out = Vec::new();
    assert!(matches!(
        pvectl::run(
            sample_cli(
                Commands::Storage(StorageArgs {
                    content: None,
                    active: false,
                    command: Some(StorageCommands::Rm(StorageRmArgs {
                        volid: "local:iso/debian.iso".into(),
                        force: false,
                        wait: false,
                    })),
                }),
                cfg_path.clone(),
                None,
                Some("pve04"),
            ),
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::InvalidInput(_)
    ));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Rm(StorageRmArgs {
                    volid: "local:iso/debian.iso".into(),
                    force: true,
                    wait: false,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("deleted"));

    // #56 push/pull --agent (fast-path --type vm -n pve04 201:..., zero discovery)
    let local_src = dir.path().join("hello.txt");
    fs::write(&local_src, "hello-agent\n").unwrap();
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/file-write"))
        .and(body_json(json!({
            "file": "/tmp/hello.txt",
            "content": "hello-agent\n",
            "encode": 1
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Push(PushArgs {
                paths: vec![
                    local_src.to_string_lossy().into_owned(),
                    "201:/tmp/hello.txt".into(),
                ],
                mode: None,
                mkdir: false,
                recursive: false,
                running: false,
                guest_type: Some(GuestTypeFilter::Vm),
                fuzzy: false,
                agent: true,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let push_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(push_val["bytes"], 12);

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/file-read"))
        .and(query_param("file", "/tmp/hello.txt"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "content": "from-guest\n", "truncated": 0 }
        })))
        .mount(&server)
        .await;

    let pull_dest = dir.path().join("pulled.txt");
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Pull(PullArgs {
                remote: "201:/tmp/hello.txt".into(),
                local: pull_dest.clone(),
                recursive: false,
                running: false,
                guest_type: Some(GuestTypeFilter::Vm),
                fuzzy: false,
                agent: true,
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(fs::read_to_string(&pull_dest).unwrap(), "from-guest\n");

    // Truncated response returns error
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/file-read"))
        .and(query_param("file", "/tmp/huge.bin"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "content": "partial", "truncated": 1 }
        })))
        .mount(&server)
        .await;
    let mut out = Vec::new();
    let trunc_err = pvectl::run(
        sample_cli(
            Commands::Pull(PullArgs {
                remote: "201:/tmp/huge.bin".into(),
                local: dir.path().join("huge.bin"),
                recursive: false,
                running: false,
                guest_type: Some(GuestTypeFilter::Vm),
                fuzzy: false,
                agent: true,
            }),
            cfg_path.clone(),
            None,
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert!(trunc_err.to_string().contains("truncated"));

    // #57 node stats & ct/vm stats
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/rrddata"))
        .and(query_param("timeframe", "day"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "time": 1000,
                "cpu": 0.15,
                "memused": 2147483648.0,
                "memtotal": 8589934592.0,
                "loadavg": 0.75,
                "netin": 1048576.0,
                "netout": 524288.0
            }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/rrddata"))
        .and(query_param("timeframe", "hour"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "time": 1000,
                "cpu": 0.25,
                "mem": 536870912.0,
                "maxmem": 1073741824.0,
                "diskread": 2048.0,
                "diskwrite": 4096.0,
                "netin": 1024.0,
                "netout": 2048.0
            }]
        })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Stats(NodeStatsArgs {
                    node: Some("pve04".into()),
                    timeframe: RrdTimeframe::Day,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let n_stats = String::from_utf8(out).unwrap();
    assert!(n_stats.contains("pve04\tday\t15.0%\t15.0%/15.0%\t2.0G/8.0G (25%)\t0.75"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Stats(GuestStatsArgs {
                    target: "101".into(),
                    timeframe: RrdTimeframe::Hour,
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ct_stats_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(ct_stats_val["vmid"], 101);
    assert_eq!(ct_stats_val["summary"]["cpu_current_pct"], 25.0);

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_tier2_hardware_mappings_and_guest_helpers() {
    let server = MockServer::start().await;
    let env_name = "PVECTL_CMD_TEST_T2_HW_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=sec") };

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    // node pci (Table + Plain + Json)
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/hardware/pci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": "0000:01:00.0",
                "class": "0x030000",
                "vendor_name": "NVIDIA",
                "device_name": "RTX 4090",
                "iommugroup": 12,
                "mdev": 0
            }]
        })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Pci(NodePciArgs {
                    node: Some("pve04".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let pci_table = String::from_utf8(out).unwrap();
    assert!(pci_table.contains("0000:01:00.0"));
    assert!(pci_table.contains("NVIDIA"));

    // cluster mapping pci ls / set (create path) and usb set (update path) / rm
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/mapping/pci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/mapping/pci"))
        .and(body_json(json!({
            "id": "gpu0",
            "map": ["node=pve04,path=0000:01:00.0"],
            "description": "Main GPU"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/mapping/usb"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "zigbee", "map": ["node=pve04,id=10c4:ea60"] }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/mapping/usb/zigbee"))
        .and(body_json(json!({ "map": ["node=pve04,id=10c4:ea61"] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/mapping/usb/zigbee"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Mapping(ClusterMappingArgs {
                    all: false,
                    kind: ClusterMappingKind::Pci(ClusterMappingKindArgs {
                        all: false,
                        command: Some(ClusterMappingCommands::Set(ClusterMappingSetArgs {
                            id: "gpu0".into(),
                            map: vec!["node=pve04,path=0000:01:00.0".into()],
                            description: Some("Main GPU".into()),
                            extra: vec![],
                        })),
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let map_create: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(map_create["action"], "created");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Mapping(ClusterMappingArgs {
                    all: false,
                    kind: ClusterMappingKind::Usb(ClusterMappingKindArgs {
                        all: false,
                        command: Some(ClusterMappingCommands::Set(ClusterMappingSetArgs {
                            id: "zigbee".into(),
                            map: vec!["node=pve04,id=10c4:ea61".into()],
                            description: None,
                            extra: vec![],
                        })),
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("mapping/usb\tzigbee\tupdated"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Mapping(ClusterMappingArgs {
                    all: false,
                    kind: ClusterMappingKind::Usb(ClusterMappingKindArgs {
                        all: false,
                        command: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("zigbee"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Mapping(ClusterMappingArgs {
                    all: false,
                    kind: ClusterMappingKind::Usb(ClusterMappingKindArgs {
                        all: false,
                        command: Some(ClusterMappingCommands::Rm {
                            id: "zigbee".into(),
                            force: true,
                        }),
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("deleted"));

    // Guest helpers (fast-path with -n pve04 + numeric VMID)
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .and(body_json(
            json!({ "mp0": "local-lvm:16,mp=/mnt/data,ro=1" }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .and(body_json(
            json!({ "net1": "name=eth1,bridge=vmbr0,ip=dhcp" }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .and(body_json(json!({ "delete": "mp0" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Mount(CtMountArgs {
                    command: CtMountCommands::Add(CtMountAddArgs {
                        target: "101".into(),
                        id: "0".into(),
                        volume: "local-lvm:16".into(),
                        mp: "/mnt/data".into(),
                        ro: true,
                        backup: None,
                        extra: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("mp0"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Net(GuestNetArgs {
                    command: GuestNetCommands::Add(GuestNetAddArgs {
                        target: "101".into(),
                        device: "net1".into(),
                        bridge: "vmbr0".into(),
                        model: None,
                        name: None,
                        mac: None,
                        ip: Some("dhcp".into()),
                        gw: None,
                        tag: None,
                        firewall: false,
                        extra: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("net1"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Mount(CtMountArgs {
                    command: CtMountCommands::Rm {
                        target: "101".into(),
                        id: "mp0".into(),
                        force: true,
                    },
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("delete\tmp0"));

    // VM disk, net, cloudinit (with cipassword redaction + sshkeys URL encoding), pci, usb
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .and(body_json(json!({ "scsi1": "local-lvm:64,format=raw" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .and(body_json(json!({ "net1": "virtio,bridge=vmbr1,tag=10" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .and(body_json(json!({
            "ciuser": "ubuntu",
            "cipassword": "top-secret-password",
            "sshkeys": "ssh-ed25519%20AAAATEST%20me%40box",
            "ipconfig0": "ip=dhcp"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .and(body_json(json!({ "hostpci0": "0000:01:00.0,pcie=1" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .and(body_json(json!({ "usb0": "mapping=zigbee,usb3=1" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .and(body_json(json!({ "delete": "scsi1" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Disk(VmDiskArgs {
                    command: VmDiskCommands::Add(VmDiskAddArgs {
                        target: "201".into(),
                        device: "scsi1".into(),
                        storage: "local-lvm".into(),
                        size: 64,
                        format: Some("raw".into()),
                        extra: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("scsi1"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Net(GuestNetArgs {
                    command: GuestNetCommands::Add(GuestNetAddArgs {
                        target: "201".into(),
                        device: "1".into(),
                        bridge: "vmbr1".into(),
                        model: None,
                        name: None,
                        mac: None,
                        ip: None,
                        gw: None,
                        tag: Some(10),
                        firewall: false,
                        extra: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("net1"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Cloudinit(VmCloudinitArgs {
                    command: VmCloudinitCommands::Set(Box::new(VmCloudinitSetArgs {
                        target: "201".into(),
                        ciuser: Some("ubuntu".into()),
                        cipassword: Some("top-secret-password".into()),
                        sshkeys: Some("ssh-ed25519 AAAATEST me@box".into()),
                        ipconfig0: Some("ip=dhcp".into()),
                        ipconfig: vec![],
                        nameserver: None,
                        searchdomain: None,
                        cicustom: None,
                        extra: vec![],
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let ci_out = String::from_utf8(out).unwrap();
    assert!(!ci_out.contains("top-secret-password"));
    let ci_json: serde_json::Value = serde_json::from_str(&ci_out).unwrap();
    assert_eq!(ci_json["updated"]["cipassword"], "***");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Pci(VmPciArgs {
                    command: VmPciCommands::Add(VmPciAddArgs {
                        target: "201".into(),
                        device: "0".into(),
                        host: Some("0000:01:00.0".into()),
                        mapping: None,
                        pcie: true,
                        rombar: None,
                        xvga: false,
                        mdev: None,
                        extra: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("hostpci0"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Usb(VmUsbArgs {
                    command: VmUsbCommands::Add(VmUsbAddArgs {
                        target: "201".into(),
                        device: "0".into(),
                        host: None,
                        mapping: Some("zigbee".into()),
                        spice: false,
                        usb3: true,
                        extra: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("usb0"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Disk(VmDiskArgs {
                    command: VmDiskCommands::Rm {
                        target: "201".into(),
                        device: "scsi1".into(),
                        force: true,
                    },
                }),
            }),
            cfg_path,
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("delete\tscsi1"));

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_tier2_node_system_and_network() {
    let server = MockServer::start().await;
    let env_name = "PVECTL_CMD_TEST_T2_NODE_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=sec") };

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    // #59 Services
    let svc_upid = "UPID:pve04:00001001:00000001:67521000:srvstart:pveproxy:root@pam:";
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/services"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "service": "pveproxy", "name": "PVE Proxy", "state": "running", "active-state": "active", "unit-state": "enabled" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/services/pveproxy/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": svc_upid })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/api2/json/nodes/pve04/tasks/{svc_upid}/status")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "upid": svc_upid, "node": "pve04", "type": "srvstart", "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Services(NodeServicesArgs { command: None }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("pve04\tpveproxy"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Services(NodeServicesArgs {
                    command: Some(NodeServicesCommands::Start(NodeServiceActionArgs {
                        service: "pveproxy".into(),
                        node: Some("pve04".into()),
                        wait: true,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let svc_res: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(svc_res["task_status"], "OK");

    // #59 APT & Repos
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/apt/update"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "Package": "pve-manager", "OldVersion": "8.1", "Version": "8.2" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/apt/update"))
        .and(body_json(json!({"notify": 1})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:apt" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/apt/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "Package": "proxmox-ve", "Version": "8.2.0", "RunningKernel": "6.8.12" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/apt/repositories"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "files": [{
                    "path": "/etc/apt/sources.list.d/pve-enterprise.list",
                    "repositories": [{
                        "Enabled": true,
                        "Types": ["deb"],
                        "URIs": ["https://enterprise.proxmox.com/debian/pve"],
                        "Suites": ["bookworm"],
                        "Components": ["pve-enterprise"]
                    }]
                }],
                "standard-repos": [{ "handle": "no-subscription", "status": false }]
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/apt/repositories"))
        .and(body_json(json!({"handle": "no-subscription"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/apt/repositories"))
        .and(body_json(json!({
            "path": "/etc/apt/sources.list.d/pve-enterprise.list",
            "index": 0,
            "enabled": 0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Apt(NodeAptArgs { command: None }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("pve-manager"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Apt(NodeAptArgs {
                    command: Some(NodeAptCommands::Update {
                        node: None,
                        notify: true,
                        wait: false,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("UPID:pve04:apt"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Apt(NodeAptArgs {
                    command: Some(NodeAptCommands::Versions { node: None }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("proxmox-ve"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Repo(NodeRepoArgs { command: None }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let repo_table = String::from_utf8(out).unwrap();
    let path_col: String = repo_table
        .lines()
        .filter_map(|line| line.split('┆').nth(1))
        .map(str::trim)
        .collect();
    assert!(
        path_col.contains("pve-enterprise.list"),
        "expected pve-enterprise.list in PATH column, got:\n{repo_table}"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Repo(NodeRepoArgs {
                    command: Some(NodeRepoCommands::Add {
                        handle: "no-subscription".into(),
                        node: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("added\tno-subscription"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Repo(NodeRepoArgs {
                    command: Some(NodeRepoCommands::Disable {
                        path: "/etc/apt/sources.list.d/pve-enterprise.list".into(),
                        index: 0,
                        node: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("disabled"));

    // #59 Certs & Subscription (including key redaction)
    let cert_file = dir.path().join("cert.pem");
    let key_file = dir.path().join("key.pem");
    fs::write(
        &cert_file,
        "-----BEGIN CERTIFICATE-----\nCERT\n-----END CERTIFICATE-----\n",
    )
    .unwrap();
    fs::write(
        &key_file,
        "DUMMY-KEY-HEADER\nSUPER_SECRET_KEY\nDUMMY-KEY-FOOTER\n",
    )
    .unwrap();

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/certificates/info"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "filename": "pve-ssl.pem", "subject": "/CN=pve04", "notafter": 1800000000 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/certificates/acme/certificate"))
        .and(body_json(json!({"force": 1})))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:acme" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/certificates/custom"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/subscription"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "Active", "level": "c", "productname": "Proxmox VE Community" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/subscription"))
        .and(body_json(json!({"key": "pve1c-secret-key"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Cert(NodeCertArgs { command: None }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("pve-ssl.pem"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Cert(NodeCertArgs {
                    command: Some(NodeCertCommands::Renew {
                        node: None,
                        force: true,
                        order: false,
                        wait: false,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("acme-renew"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Cert(NodeCertArgs {
                    command: Some(NodeCertCommands::Upload(NodeCertUploadArgs {
                        cert: cert_file,
                        key: key_file,
                        force: true,
                        restart: true,
                        node: None,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let upload_out = String::from_utf8(out).unwrap();
    assert!(!upload_out.contains("SUPER_SECRET_KEY"));
    assert!(upload_out.contains("uploaded"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Subscription(NodeSubscriptionArgs { command: None }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("Active"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Subscription(NodeSubscriptionArgs {
                    command: Some(NodeSubscriptionCommands::Set {
                        key: "pve1c-secret-key".into(),
                        node: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let sub_out = String::from_utf8(out).unwrap();
    assert!(!sub_out.contains("pve1c-secret-key"));
    let sub_json: serde_json::Value = serde_json::from_str(&sub_out).unwrap();
    assert_eq!(sub_json["key"], "***");

    // #60 Node Networking
    let net_apply_upid = "UPID:pve04:00001001:00000001:67521000:srvreload:networking:root@pam:";
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/network"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "iface": "vmbr0", "type": "bridge", "active": 1, "autostart": 1, "cidr": "192.0.2.10/24", "bridge_ports": "eno1" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/network"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/network/vmbr1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/network/vmbr1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/network"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": net_apply_upid })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/api2/json/nodes/pve04/tasks/{net_apply_upid}/status")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "upid": net_apply_upid, "node": "pve04", "type": "srvreload", "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/network"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Net(NodeNetArgs { command: None }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("vmbr0"));

    for cmd in [
        NodeNetCommands::Bridge(NodeNetBridgeArgs {
            iface: "vmbr1".into(),
            node: None,
            ports: Some("eno2".into()),
            cidr: Some("10.0.10.1/24".into()),
            gateway: None,
            vlan_aware: true,
            autostart: Some(true),
            comments: None,
            extra: vec![],
        }),
        NodeNetCommands::Bond(NodeNetBondArgs {
            iface: "bond0".into(),
            node: None,
            slaves: Some("eno3 eno4".into()),
            mode: "802.3ad".into(),
            xmit_hash_policy: None,
            cidr: None,
            gateway: None,
            autostart: None,
            comments: None,
            extra: vec![],
        }),
        NodeNetCommands::Update(NodeNetUpdateArgs {
            iface: "vmbr1".into(),
            iface_type: "bridge".into(),
            node: None,
            cidr: Some("10.0.10.2/24".into()),
            gateway: None,
            ports: None,
            slaves: None,
            autostart: None,
            comments: None,
            delete: None,
            extra: vec![],
        }),
        NodeNetCommands::Rm {
            iface: "vmbr1".into(),
            node: None,
            force: true,
        },
        NodeNetCommands::Apply {
            node: None,
            wait: true,
        },
        NodeNetCommands::Revert {
            node: None,
            force: true,
        },
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Net(NodeNetArgs { command: Some(cmd) }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Plain),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
    }

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_tier2_cluster_day2() {
    let server = MockServer::start().await;
    let env_name = "PVECTL_CMD_TEST_T2_CLUSTER_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=sec") };

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/log"))
        .and(query_param("max", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "time": 1700000000, "node": "pve04", "user": "root@pam", "tag": "pvedaemon", "pri": 6, "msg": "cluster ok" }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/backup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "backup-1", "schedule": "daily", "storage": "pbs", "all": 1, "enabled": 1 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/backup"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "id": "backup-2" } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/backup/backup-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/backup/backup-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/resources"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "sid": "vm:201", "type": "vm", "state": "started", "group": "prod" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "group": "prod", "nodes": "pve04,pve02", "restricted": 1 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/ha/resources"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/ha/resources/vm:201"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/ha/resources/vm:201"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/pools"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "poolid": "prod", "comment": "Production" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/pools/prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "comment": "Production", "members": [{ "id": "qemu/201", "type": "qemu", "node": "pve04", "vmid": 201, "name": "k3s-1", "status": "running" }] }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/pools"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/pools/prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/pools/prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/replication"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "101-0", "guest": 101, "target": "pve02", "schedule": "*/15", "rate": 50.0 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/replication"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/replication/101-0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/replication/101-0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    // Exercise Table, Plain, and Json across cluster commands
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Log(ClusterLogArgs {
                    limit: 50,
                    all: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("cluster ok"));

    for cmd in [
        ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
            all: false,
            command: None,
        }),
        ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
            all: false,
            command: Some(ClusterBackupScheduleCommands::Create(
                ClusterBackupCreateArgs {
                    schedule: "daily".into(),
                    storage: "pbs".into(),
                    vmid: None,
                    all: true,
                    target_node: Some("pve04".into()),
                    mode: Some("snapshot".into()),
                    compress: Some("zstd".into()),
                    enabled: Some(true),
                    comment: None,
                    extra: vec![],
                },
            )),
        }),
        ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
            all: false,
            command: Some(ClusterBackupScheduleCommands::Update(
                ClusterBackupUpdateArgs {
                    id: "backup-1".into(),
                    schedule: None,
                    storage: None,
                    vmid: None,
                    all: None,
                    target_node: None,
                    mode: None,
                    compress: None,
                    enabled: Some(false),
                    comment: None,
                    delete: None,
                    extra: vec![],
                },
            )),
        }),
        ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
            all: false,
            command: Some(ClusterBackupScheduleCommands::Rm {
                id: "backup-1".into(),
                force: true,
            }),
        }),
        ClusterCommands::Ha(ClusterHaArgs {
            all: false,
            command: None,
        }),
        ClusterCommands::Ha(ClusterHaArgs {
            all: false,
            command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs::default())),
        }),
        ClusterCommands::Ha(ClusterHaArgs {
            all: false,
            command: Some(ClusterHaCommands::Add(ClusterHaAddArgs {
                sid: "vm:201".into(),
                state: Some("started".into()),
                group: Some("prod".into()),
                max_restart: Some(2),
                max_relocate: Some(1),
                comment: None,
                extra: vec![],
            })),
        }),
        ClusterCommands::Ha(ClusterHaArgs {
            all: false,
            command: Some(ClusterHaCommands::Update(ClusterHaUpdateArgs {
                sid: "vm:201".into(),
                state: Some("stopped".into()),
                group: None,
                max_restart: None,
                max_relocate: None,
                comment: None,
                delete: None,
                extra: vec![],
            })),
        }),
        ClusterCommands::Ha(ClusterHaArgs {
            all: false,
            command: Some(ClusterHaCommands::Rm {
                sid: "vm:201".into(),
                force: true,
            }),
        }),
        ClusterCommands::Pool(ClusterPoolArgs {
            all: false,
            command: None,
        }),
        ClusterCommands::Pool(ClusterPoolArgs {
            all: false,
            command: Some(ClusterPoolCommands::Show {
                poolid: "prod".into(),
                all: false,
            }),
        }),
        ClusterCommands::Pool(ClusterPoolArgs {
            all: false,
            command: Some(ClusterPoolCommands::Create {
                poolid: "dev".into(),
                comment: Some("Dev".into()),
            }),
        }),
        ClusterCommands::Pool(ClusterPoolArgs {
            all: false,
            command: Some(ClusterPoolCommands::Update(ClusterPoolUpdateArgs {
                poolid: "prod".into(),
                comment: None,
                vms: Some("201".into()),
                storage: None,
                delete: false,
                allow_move: true,
            })),
        }),
        ClusterCommands::Pool(ClusterPoolArgs {
            all: false,
            command: Some(ClusterPoolCommands::Rm {
                poolid: "prod".into(),
                force: true,
            }),
        }),
        ClusterCommands::Replication(ClusterReplicationArgs {
            all: false,
            command: None,
        }),
        ClusterCommands::Replication(ClusterReplicationArgs {
            all: false,
            command: Some(ClusterReplicationCommands::Create(
                ClusterReplicationCreateArgs {
                    id: "101-0".into(),
                    target: "pve02".into(),
                    job_type: "local".into(),
                    schedule: Some("*/15".into()),
                    rate: Some(50.0),
                    disable: false,
                    comment: None,
                    extra: vec![],
                },
            )),
        }),
        ClusterCommands::Replication(ClusterReplicationArgs {
            all: false,
            command: Some(ClusterReplicationCommands::Update(
                ClusterReplicationUpdateArgs {
                    id: "101-0".into(),
                    schedule: None,
                    rate: Some(25.0),
                    disable: None,
                    comment: None,
                    delete: None,
                    extra: vec![],
                },
            )),
        }),
        ClusterCommands::Replication(ClusterReplicationArgs {
            all: false,
            command: Some(ClusterReplicationCommands::Rm {
                id: "101-0".into(),
                force: true,
                force_remove: false,
                keep: false,
            }),
        }),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Cluster(ClusterArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Table),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert!(!out.is_empty());
    }

    let mut json_out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Pool(ClusterPoolArgs {
                    all: false,
                    command: Some(ClusterPoolCommands::Show {
                        poolid: "prod".into(),
                        all: false,
                    }),
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut json_out,
    )
    .await
    .unwrap();
    let pool_json: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
    assert_eq!(pool_json["poolid"], "prod");
    assert_eq!(pool_json["members"][0]["vmid"], 201);

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_tier3_ceph_commands_end_to_end() {
    let dir = tempdir().unwrap();
    let server = MockServer::start().await;
    let env_name = "PVECTL_TEST_TIER3_CEPH_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=tok123") };
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    let ceph_payload = json!({
        "health": {
            "status": "HEALTH_WARN",
            "checks": {
                "OSD_NEARFULL": {
                    "severity": "HEALTH_WARN",
                    "summary": { "message": "1 nearfull osd(s)" }
                }
            }
        },
        "quorum_names": ["pve04"],
        "osdmap": { "osdmap": { "num_osds": 3, "num_up_osds": 3, "num_in_osds": 3 } },
        "pgmap": {
            "num_pgs": 128,
            "bytes_used": 1073741824_u64,
            "bytes_total": 4294967296_u64,
            "pgs_by_state": [{ "state_name": "active+clean", "count": 128 }]
        }
    });

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ceph/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": ceph_payload })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": ceph_payload })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/pool"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "pool_name": "rbd",
                "pool": 1,
                "size": 3,
                "min_size": 2,
                "pg_num": 128,
                "bytes_used": 1048576,
                "percent_used": 12.5,
                "crush_rule_name": "replicated_rule"
            }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/ceph/pool"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:ceph:0:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/ceph/pool/rbd"))
        .and(query_param("remove_storages", "1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:ceph:0:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/tasks/UPID:pve04:1:2:3:ceph:0:/status",
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "status": "stopped", "exitstatus": "OK" } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/osd"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "flags": "noout",
                "root": {
                    "type": "root",
                    "children": [{
                        "type": "osd",
                        "id": 0,
                        "name": "osd.0",
                        "host": "pve04",
                        "status": "up",
                        "in": 1,
                        "device_class": "nvme",
                        "crush_weight": 1.8,
                        "percent_used": 10.0,
                        "pgs": 64
                    }]
                }
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/mon"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "name": "pve04",
                "host": "pve04",
                "addr": "192.0.2.10:6789",
                "state": "running",
                "quorum": 1,
                "rank": 0
            }]
        })))
        .mount(&server)
        .await;

    // ceph health (cluster) JSON <= 1024 bytes
    let mut json_out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ceph(CephArgs {
                command: CephCommands::Health(CephNodeTargetArgs::default()),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut json_out,
    )
    .await
    .unwrap();
    assert!(json_out.len() <= 1024);
    let health_json: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
    assert_eq!(health_json["health"], "HEALTH_WARN");
    assert_eq!(health_json["source"], "/cluster/ceph/status");

    // ceph health (node-scoped) plain
    let mut plain_out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ceph(CephArgs {
                command: CephCommands::Health(CephNodeTargetArgs {
                    node: Some("pve04".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut plain_out,
    )
    .await
    .unwrap();
    assert!(String::from_utf8(plain_out)
        .unwrap()
        .contains("/nodes/pve04/ceph/status"));

    // ceph pools rm without --force fails
    let err = pvectl::run(
        sample_cli(
            Commands::Ceph(CephArgs {
                command: CephCommands::Pools(CephPoolsArgs {
                    command: Some(CephPoolsCommands::Rm(CephPoolRmArgs {
                        name: "rbd".into(),
                        remove_storages: false,
                        force: false,
                        wait: false,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    for cmd in [
        CephCommands::Status(CephNodeTargetArgs::default()),
        CephCommands::Pools(CephPoolsArgs { command: None }),
        CephCommands::Pools(CephPoolsArgs {
            command: Some(CephPoolsCommands::Create(CephPoolCreateArgs {
                name: "rbd".into(),
                size: Some(3),
                min_size: Some(2),
                pg_num: Some(128),
                crush_rule: None,
                application: Some("rbd".into()),
                add_storages: Some(true),
                wait: true,
                extra: vec![],
            })),
        }),
        CephCommands::Pools(CephPoolsArgs {
            command: Some(CephPoolsCommands::Rm(CephPoolRmArgs {
                name: "rbd".into(),
                remove_storages: true,
                force: true,
                wait: true,
            })),
        }),
        CephCommands::Osds(CephNodeTargetArgs::default()),
        CephCommands::Monitors(CephNodeTargetArgs::default()),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Ceph(CephArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Table),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert!(!out.is_empty());
    }

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_tier3_firewall_sdn_access_and_infra_commands_end_to_end() {
    let dir = tempdir().unwrap();
    let server = MockServer::start().await;
    let env_name = "PVECTL_TEST_TIER3_MAIN_TOK";
    let pw_env = "PVECTL_TEST_TIER3_USER_PW";
    let metric_tok_env = "PVECTL_TEST_TIER3_INFLUX_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=tok123");
        std::env::set_var(pw_env, "s3cr3t-user-pw-value");
        std::env::set_var(metric_tok_env, "s3cr3t-influx-token-value");
    }
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    // Firewall mocks (cluster, node, guest LXC 101, groups)
    for base in [
        "/api2/json/cluster/firewall",
        "/api2/json/nodes/pve04/firewall",
        "/api2/json/nodes/pve04/lxc/101/firewall",
    ] {
        Mock::given(method("GET"))
            .and(path(format!("{base}/rules")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "pos": 0, "type": "in", "action": "ACCEPT", "enable": 1, "proto": "tcp", "dport": "22" }]
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("{base}/rules")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path(format!("{base}/rules/0")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
            .mount(&server)
            .await;
    }
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/aliases"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "name": "lan", "cidr": "192.168.1.0/24" }] })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/aliases"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/firewall/aliases/lan"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/aliases/lan"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/groups"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "group": "web", "comment": "web" }] })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/groups/web"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/groups/web"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "pos": 0, "type": "in", "action": "ACCEPT" }] })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/groups/web"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/groups/web/0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    for (cmd, node_override) in [
        (
            FirewallCommands::Rules(FirewallRulesArgs {
                all: false,
                command: None,
            }),
            None,
        ),
        (
            FirewallCommands::Rules(FirewallRulesArgs {
                all: false,
                command: Some(FirewallRulesCommands::Ls(FirewallReadTargetArgs::default())),
            }),
            Some("pve04"),
        ),
        (
            FirewallCommands::Rules(FirewallRulesArgs {
                all: false,
                command: Some(FirewallRulesCommands::Ls(FirewallReadTargetArgs {
                    target: FirewallTargetArgs {
                        scope: Some(FirewallScope::Cluster),
                        guest: None,
                        guest_type: None,
                    },
                    all: false,
                })),
            }),
            Some("pve04"),
        ),
        (
            FirewallCommands::Rules(FirewallRulesArgs {
                all: false,
                command: Some(FirewallRulesCommands::Ls(FirewallReadTargetArgs {
                    target: FirewallTargetArgs {
                        scope: None,
                        guest: Some("101".into()),
                        guest_type: Some(GuestTypeFilter::Lxc),
                    },
                    all: false,
                })),
            }),
            Some("pve04"),
        ),
        (
            FirewallCommands::Rules(FirewallRulesArgs {
                all: false,
                command: Some(FirewallRulesCommands::Add(Box::new(FirewallRuleAddArgs {
                    target: FirewallTargetArgs::default(),
                    rule: FirewallRulePayloadArgs {
                        direction: "in".into(),
                        action: "ACCEPT".into(),
                        enable: Some(true),
                        proto: Some("tcp".into()),
                        source: None,
                        dest: None,
                        sport: None,
                        dport: Some("22".into()),
                        iface: None,
                        macro_name: None,
                        log: None,
                        comment: None,
                        pos: None,
                        extra: vec![],
                    },
                }))),
            }),
            None,
        ),
        (
            FirewallCommands::Rules(FirewallRulesArgs {
                all: false,
                command: Some(FirewallRulesCommands::Rm(FirewallRuleRmArgs {
                    pos: 0,
                    target: FirewallTargetArgs::default(),
                    force: true,
                })),
            }),
            None,
        ),
        (
            FirewallCommands::Aliases(FirewallAliasesArgs {
                all: false,
                command: None,
            }),
            None,
        ),
        (
            FirewallCommands::Aliases(FirewallAliasesArgs {
                all: false,
                command: Some(FirewallAliasesCommands::Create(FirewallAliasCreateArgs {
                    name: "lan".into(),
                    cidr: "192.168.1.0/24".into(),
                    comment: None,
                    target: FirewallTargetArgs::default(),
                })),
            }),
            None,
        ),
        (
            FirewallCommands::Aliases(FirewallAliasesArgs {
                all: false,
                command: Some(FirewallAliasesCommands::Update(FirewallAliasUpdateArgs {
                    name: "lan".into(),
                    cidr: "10.0.0.0/8".into(),
                    comment: Some("updated".into()),
                    rename: None,
                    target: FirewallTargetArgs::default(),
                })),
            }),
            None,
        ),
        (
            FirewallCommands::Aliases(FirewallAliasesArgs {
                all: false,
                command: Some(FirewallAliasesCommands::Rm(FirewallAliasRmArgs {
                    name: "lan".into(),
                    target: FirewallTargetArgs::default(),
                    force: true,
                })),
            }),
            None,
        ),
        (
            FirewallCommands::Groups(FirewallGroupsArgs {
                all: false,
                command: None,
            }),
            None,
        ),
        (
            FirewallCommands::Groups(FirewallGroupsArgs {
                all: false,
                command: Some(FirewallGroupsCommands::Create {
                    name: "web".into(),
                    comment: Some("web".into()),
                }),
            }),
            None,
        ),
        (
            FirewallCommands::Groups(FirewallGroupsArgs {
                all: false,
                command: Some(FirewallGroupsCommands::Rules(Box::new(
                    FirewallGroupRulesArgs {
                        group: "web".into(),
                        all: false,
                        command: None,
                    },
                ))),
            }),
            None,
        ),
        (
            FirewallCommands::Groups(FirewallGroupsArgs {
                all: false,
                command: Some(FirewallGroupsCommands::Rules(Box::new(
                    FirewallGroupRulesArgs {
                        group: "web".into(),
                        all: false,
                        command: Some(FirewallGroupRulesCommands::Add(Box::new(
                            FirewallRulePayloadArgs {
                                direction: "in".into(),
                                action: "ACCEPT".into(),
                                enable: None,
                                proto: Some("tcp".into()),
                                source: None,
                                dest: None,
                                sport: None,
                                dport: Some("443".into()),
                                iface: None,
                                macro_name: None,
                                log: None,
                                comment: None,
                                pos: None,
                                extra: vec![],
                            },
                        ))),
                    },
                ))),
            }),
            None,
        ),
        (
            FirewallCommands::Groups(FirewallGroupsArgs {
                all: false,
                command: Some(FirewallGroupsCommands::Rules(Box::new(
                    FirewallGroupRulesArgs {
                        group: "web".into(),
                        all: false,
                        command: Some(FirewallGroupRulesCommands::Rm {
                            pos: 0,
                            force: true,
                        }),
                    },
                ))),
            }),
            None,
        ),
        (
            FirewallCommands::Groups(FirewallGroupsArgs {
                all: false,
                command: Some(FirewallGroupsCommands::Rm {
                    name: "web".into(),
                    force: true,
                }),
            }),
            None,
        ),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Firewall(FirewallArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Table),
                node_override,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert!(!out.is_empty());
    }

    // SDN mocks & commands
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/sdn/zones"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({ "data": [{ "zone": "z1", "type": "vlan", "bridge": "vmbr0" }] }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/sdn/zones"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/sdn/zones/z1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/sdn/vnets"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(
                json!({ "data": [{ "vnet": "vn10", "zone": "z1", "vlanaware": 1 }] }),
            ),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/sdn/vnets"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/sdn/vnets/vn10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/sdn"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:sdn:0:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/tasks/UPID:pve04:1:2:3:sdn:0:/status",
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "status": "stopped", "exitstatus": "OK" } })),
        )
        .mount(&server)
        .await;

    for cmd in [
        SdnCommands::Zones(SdnZonesArgs {
            all: false,
            command: None,
        }),
        SdnCommands::Zones(SdnZonesArgs {
            all: false,
            command: Some(SdnZonesCommands::Create(SdnZoneCreateArgs {
                zone: "z1".into(),
                zone_type: "vlan".into(),
                bridge: Some("vmbr0".into()),
                mtu: Some(1500),
                nodes: None,
                tag: None,
                ipam: None,
                dns: None,
                dnszone: None,
                extra: vec![],
            })),
        }),
        SdnCommands::Vnets(SdnVnetsArgs {
            all: false,
            command: None,
        }),
        SdnCommands::Vnets(SdnVnetsArgs {
            all: false,
            command: Some(SdnVnetsCommands::Create(SdnVnetCreateArgs {
                vnet: "vn10".into(),
                zone: "z1".into(),
                alias: Some("prod".into()),
                tag: Some(10),
                vlanaware: Some(true),
                extra: vec![],
            })),
        }),
        SdnCommands::Apply { wait: true },
        SdnCommands::Vnets(SdnVnetsArgs {
            all: false,
            command: Some(SdnVnetsCommands::Rm {
                vnet: "vn10".into(),
                force: true,
            }),
        }),
        SdnCommands::Zones(SdnZonesArgs {
            all: false,
            command: Some(SdnZonesCommands::Rm {
                zone: "z1".into(),
                force: true,
            }),
        }),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Sdn(SdnArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Plain),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert!(!out.is_empty());
    }

    // Access mocks & commands
    Mock::given(method("GET"))
        .and(path("/api2/json/access/users"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "userid": "alice@pve", "enable": 1 }] })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/access/users/alice@pve"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/access/roles"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(
                json!({ "data": [{ "roleid": "AuditorPlus", "privs": "VM.Audit" }] }),
            ),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/roles"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/access/roles/AuditorPlus"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/access/roles/AuditorPlus"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/access/acl"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({ "data": [{ "path": "/", "type": "user", "ugid": "alice@pve", "roleid": "PVEAuditor", "propagate": 1 }] }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/access/acl"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    for cmd in [
        AccessCommands::Users(AccessUsersArgs {
            all: false,
            command: None,
        }),
        AccessCommands::Users(AccessUsersArgs {
            all: false,
            command: Some(AccessUsersCommands::Create(Box::new(
                AccessUserCreateArgs {
                    userid: "alice@pve".into(),
                    password: None,
                    password_env: Some(pw_env.into()),
                    password_cmd: None,
                    email: Some("alice@example.com".into()),
                    firstname: Some("Alice".into()),
                    lastname: None,
                    expire: None,
                    enable: Some(true),
                    comment: None,
                    groups: None,
                    extra: vec![],
                },
            ))),
        }),
        AccessCommands::Users(AccessUsersArgs {
            all: false,
            command: Some(AccessUsersCommands::Rm {
                userid: "alice@pve".into(),
                force: true,
            }),
        }),
        AccessCommands::Roles(AccessRolesArgs {
            all: false,
            command: None,
        }),
        AccessCommands::Roles(AccessRolesArgs {
            all: false,
            command: Some(AccessRolesCommands::Create(AccessRoleCreateArgs {
                roleid: "AuditorPlus".into(),
                privs: "VM.Audit".into(),
            })),
        }),
        AccessCommands::Roles(AccessRolesArgs {
            all: false,
            command: Some(AccessRolesCommands::Update(AccessRoleUpdateArgs {
                roleid: "AuditorPlus".into(),
                privs: "Datastore.Audit".into(),
                append: true,
            })),
        }),
        AccessCommands::Roles(AccessRolesArgs {
            all: false,
            command: Some(AccessRolesCommands::Rm {
                roleid: "AuditorPlus".into(),
                force: true,
            }),
        }),
        AccessCommands::Acls(AccessAclsArgs {
            all: false,
            command: None,
        }),
        AccessCommands::Acls(AccessAclsArgs {
            all: false,
            command: Some(AccessAclsCommands::Set(AccessAclSetArgs {
                path: "/".into(),
                roles: "PVEAuditor".into(),
                users: Some("alice@pve".into()),
                groups: None,
                tokens: None,
                propagate: Some(true),
                delete: false,
                extra: vec![],
            })),
        }),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Access(AccessArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(!text.is_empty());
        assert!(!text.contains("s3cr3t-user-pw-value"));
    }

    // #66 Infra mocks & commands (metrics, cluster create/join-info/join, storage defs, console)
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/metrics/server"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({ "data": [{ "id": "influx1", "type": "influxdb", "server": "10.0.0.5", "port": 8086, "disable": 0 }] }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/metrics/server/influx1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({ "data": { "id": "influx1", "type": "influxdb", "port": 8086 } }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/metrics/server"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/metrics/server/influx1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/metrics/server/influx1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/config"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": "UPID:pve04:1:2:3:cluster:0:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/config/join"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "preferred_node": "pve04",
                "nodelist": [{ "name": "pve04", "pve_addr": "192.0.2.10", "pve_fp": "AA:BB" }]
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/config/join"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": "UPID:pve04:1:2:3:cluster:0:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/tasks/UPID:pve04:1:2:3:cluster:0:/status",
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "status": "stopped", "exitstatus": "OK" } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/storage/nfs-bak"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/storage/nfs-bak"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    for cmd in [
        ClusterCommands::Metrics(ClusterMetricsArgs {
            all: false,
            command: None,
        }),
        ClusterCommands::Metrics(ClusterMetricsArgs {
            all: false,
            command: Some(ClusterMetricsCommands::Show {
                id: "influx1".into(),
                all: false,
            }),
        }),
        ClusterCommands::Metrics(ClusterMetricsArgs {
            all: false,
            command: Some(ClusterMetricsCommands::Create(ClusterMetricCreateArgs {
                id: "influx1".into(),
                server_type: "influxdb".into(),
                server: "10.0.0.5".into(),
                port: 8086,
                proto: None,
                disable: Some(false),
                server_timeout: Some(10),
                mtu: None,
                bucket: Some("proxmox".into()),
                organization: Some("homelab".into()),
                token: None,
                token_env: Some(metric_tok_env.into()),
                token_cmd: None,
                influxdbproto: Some("https".into()),
                path: None,
                extra: vec![],
            })),
        }),
        ClusterCommands::Metrics(ClusterMetricsArgs {
            all: false,
            command: Some(ClusterMetricsCommands::Update(ClusterMetricUpdateArgs {
                id: "influx1".into(),
                server: None,
                port: Some(8087),
                proto: None,
                disable: None,
                server_timeout: None,
                mtu: None,
                bucket: None,
                organization: None,
                token: None,
                token_env: None,
                token_cmd: None,
                influxdbproto: None,
                path: None,
                delete: None,
                extra: vec![],
            })),
        }),
        ClusterCommands::Metrics(ClusterMetricsArgs {
            all: false,
            command: Some(ClusterMetricsCommands::Rm {
                id: "influx1".into(),
                force: true,
            }),
        }),
        ClusterCommands::Create(ClusterCreateArgs {
            clustername: "homelab".into(),
            link0: Some("192.0.2.10".into()),
            link1: None,
            wait: true,
            extra: vec![],
        }),
        ClusterCommands::JoinInfo,
        ClusterCommands::Join(ClusterJoinArgs {
            hostname: "pve01".into(),
            fingerprint: "AA:BB".into(),
            password: None,
            password_env: Some(pw_env.into()),
            password_cmd: None,
            link0: None,
            force: true,
            wait: true,
            extra: vec![],
        }),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Cluster(ClusterArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Table),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(!text.is_empty());
        assert!(!text.contains("s3cr3t-influx-token-value"));
        assert!(!text.contains("s3cr3t-user-pw-value"));
    }

    for scmd in [
        StorageCommands::Add(StorageDefAddArgs {
            storage: "nfs-bak".into(),
            storage_type: "nfs".into(),
            content: Some("backup,iso".into()),
            nodes: Some("pve04".into()),
            enable: Some(true),
            extra: vec!["server=10.0.0.10".into(), "export=/bak".into()],
        }),
        StorageCommands::Update(StorageDefUpdateArgs {
            storage: "nfs-bak".into(),
            content: Some("backup".into()),
            nodes: None,
            enable: None,
            delete: None,
            extra: vec![],
        }),
        StorageCommands::RmDef {
            storage: "nfs-bak".into(),
            force: true,
        },
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Storage(StorageArgs {
                    content: None,
                    active: false,
                    command: Some(scmd),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Table),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        assert!(!out.is_empty());
    }

    // Console URL: zero-API fast-path (no token env needed!) + API discovery
    let mut no_tok_cfg = dir.path().join("no_tok.toml");
    fs::write(
        &no_tok_cfg,
        format!(
            "[[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\n",
            server.uri()
        ),
    )
    .unwrap();
    let mut plain_console = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::Console(GuestConsoleArgs {
                    target: "101".into(),
                    console_type: ConsoleType::Novnc,
                }),
            }),
            no_tok_cfg.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut plain_console,
    )
    .await
    .unwrap();
    let plain_url = String::from_utf8(plain_console).unwrap();
    assert_eq!(
        plain_url.trim(),
        format!("{}/?console=lxc&novnc=1&vmid=101&node=pve04", server.uri())
    );

    // VM console via API discovery + JSON output
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    let mut json_console = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Console(GuestConsoleArgs {
                    target: "201".into(),
                    console_type: ConsoleType::Xtermjs,
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut json_console,
    )
    .await
    .unwrap();
    let console_json: serde_json::Value = serde_json::from_slice(&json_console).unwrap();
    assert_eq!(console_json["node"], "pve04");
    assert_eq!(console_json["type"], "vm");
    assert_eq!(console_json["vmid"], 201);
    assert_eq!(console_json["console_type"], "xtermjs");
    assert_eq!(
        console_json["url"],
        format!(
            "{}/?console=kvm&xtermjs=1&vmid=201&node=pve04",
            server.uri()
        )
    );

    let _ = fs::remove_file(&mut no_tok_cfg);
    unsafe {
        std::env::remove_var(env_name);
        std::env::remove_var(pw_env);
        std::env::remove_var(metric_tok_env);
    }
}

#[tokio::test]
async fn test_tier4_commands_end_to_end() {
    let server = MockServer::start().await;
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_TOKEN_TIER4";
    let scan_pw_env = "PVECTL_TEST_SCAN_PW_TIER4";
    let agent_pw_env = "PVECTL_TEST_AGENT_PW_TIER4";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=tok123");
        std::env::set_var(scan_pw_env, "scan-secret-pw");
        std::env::set_var(agent_pw_env, "agent-secret-pw");
    }
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);

    // #67: storage defs, info, scan, upload, prune-backups, node subscription update, tasks stop
    Mock::given(method("GET"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "storage": "local", "type": "dir", "content": "iso,vztmpl", "shared": 0 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/storage/local/content/local:iso%2Fdebian.iso",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "volid": "local:iso/debian.iso", "size": 2048, "format": "iso" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/scan/cifs"))
        .and(query_param("server", "10.0.0.10"))
        .and(query_param("username", "smbuser"))
        .and(query_param("password", "scan-secret-pw"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "share": "isos", "description": "ISO Share" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/storage/local/upload"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": "UPID:pve04:1:2:3:imgcopy:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage/local/prunebackups"))
        .and(query_param("prune-backups", "keep-last=2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "volid": "local:backup/vzdump-101.tar.zst", "type": "lxc", "vmid": 101, "mark": "keep" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/storage/local/prunebackups"))
        .and(query_param("prune-backups", "keep-last=2"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:prune:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/subscription"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(
            "/api2/json/nodes/pve04/tasks/UPID:pve04:1:2:3:backup:101:root@pam:",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Defs(StorageDefsArgs { all: false })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()[0]["storage"],
        "local"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Info {
                    volid: "local:iso/debian.iso".into(),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["format"],
        "iso"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Scan(Box::new(StorageScanArgs {
                    scan_type: StorageScanType::Cifs,
                    server: Some("10.0.0.10".into()),
                    username: Some("smbuser".into()),
                    password: None,
                    password_env: Some(scan_pw_env.into()),
                    password_cmd: None,
                    domain: None,
                    fingerprint: None,
                    port: None,
                    vg: None,
                }))),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let scan_text = String::from_utf8(out).unwrap();
    assert!(scan_text.contains("isos"));
    assert!(!scan_text.contains("scan-secret-pw"));

    let iso_file = dir.path().join("debian.iso");
    fs::write(&iso_file, b"iso-content").unwrap();
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Upload(StorageUploadArgs {
                    storage: "local".into(),
                    file: iso_file,
                    content: StorageUploadContent::Iso,
                    filename: None,
                    wait: false,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["content"],
        "iso"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::PruneBackups(StoragePruneBackupsArgs {
                    storage: "local".into(),
                    dry_run: true,
                    prune_backups: None,
                    keep_all: false,
                    keep_last: Some(2),
                    keep_hourly: None,
                    keep_daily: None,
                    keep_weekly: None,
                    keep_monthly: None,
                    keep_yearly: None,
                    vmid: None,
                    backup_type: None,
                    wait: false,
                    force: false,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()[0]["mark"],
        "keep"
    );

    let mut out = Vec::new();
    let unguarded = pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::PruneBackups(StoragePruneBackupsArgs {
                    storage: "local".into(),
                    dry_run: false,
                    prune_backups: None,
                    keep_all: false,
                    keep_last: Some(2),
                    keep_hourly: None,
                    keep_daily: None,
                    keep_weekly: None,
                    keep_monthly: None,
                    keep_yearly: None,
                    vmid: None,
                    backup_type: None,
                    wait: false,
                    force: false,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await;
    assert!(unguarded.unwrap_err().to_string().contains("--force/--yes"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::PruneBackups(StoragePruneBackupsArgs {
                    storage: "local".into(),
                    dry_run: false,
                    prune_backups: None,
                    keep_all: false,
                    keep_last: Some(2),
                    keep_hourly: None,
                    keep_daily: None,
                    keep_weekly: None,
                    keep_monthly: None,
                    keep_yearly: None,
                    vmid: None,
                    backup_type: None,
                    wait: false,
                    force: true,
                })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["action"],
        "pruned"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Subscription(NodeSubscriptionArgs {
                    command: Some(NodeSubscriptionCommands::Update {
                        node: Some("pve04".into()),
                        force: false,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["action"],
        "refreshed"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Tasks(TasksArgs {
                limit: 50,
                start: None,
                status: None,
                errors: false,
                since: None,
                until: None,
                task_type: None,
                vmid: None,
                guest: None,
                user: None,
                command: Some(TasksCommands::Stop {
                    upid: "UPID:pve04:1:2:3:backup:101:root@pam:".into(),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["action"],
        "stopped"
    );

    // #68: node disks + wipe guard
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "devpath": "/dev/sdb", "type": "ssd", "size": 1000, "health": "PASSED" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/smart"))
        .and(query_param("disk", "/dev/sdb"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "health": "PASSED", "type": "sat", "attributes": [] }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/zfs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "name": "tank", "size": 1000, "alloc": 100, "free": 900, "health": "ONLINE" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/lvm"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "children": [{ "name": "pve", "size": 1024, "free": 128, "lvcount": 2 }] }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/lvmthin"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "lv": "data", "vg": "pve", "lv_size": 1024, "used": 256 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/directory"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "path": "/mnt/pve/nvme", "device": "/dev/nvme0n1p1", "type": "ext4" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/disks/wipedisk"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:wipe:" })),
        )
        .mount(&server)
        .await;

    let wipe_refused = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Wipe(NodeDisksWipeArgs {
                        disk: "/dev/sdb".into(),
                        node: Some("pve04".into()),
                        force: false,
                        wait: false,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await;
    assert!(matches!(wipe_refused, Err(PvectlError::InvalidInput(_))));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Wipe(NodeDisksWipeArgs {
                        disk: "/dev/sdb".into(),
                        node: Some("pve04".into()),
                        force: true,
                        wait: false,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["action"],
        "wiped"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Ls(NodeDisksLsArgs::default())),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()[0]["devpath"],
        "/dev/sdb"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Smart(NodeDisksSmartArgs {
                        disk: "/dev/sdb".into(),
                        node: None,
                        health_only: false,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["health"],
        "PASSED"
    );

    // #69: node status, power guard, dns, hosts, time, journal
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "cpu": 0.12,
                "memory": { "used": 1073741824u64, "total": 4294967296u64 },
                "swap": { "used": 0, "total": 1073741824u64 },
                "loadavg": ["0.10", "0.15", "0.20"],
                "uptime": 3600,
                "current-kernel": { "release": "6.8.12-pve" }
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/status"))
        .and(body_json(json!({ "command": "shutdown" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/dns"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "search": "home.arpa", "dns1": "1.1.1.1" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/hosts"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "data": "127.0.0.1 localhost\n", "digest": "d1" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/hosts"))
        .and(body_json(json!({ "data": "127.0.0.1 localhost\n" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/time"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "timezone": "UTC", "time": 1700000000, "localtime": 1700000000 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": ["systemd started"]
        })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Status { node: None },
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let status_table = String::from_utf8(out).unwrap();
    assert!(status_table.contains("6.8.12-pve"));

    let power_refused = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Power(NodePowerArgs {
                    command: NodePowerCommands::Shutdown {
                        node: "pve04".into(),
                        force: false,
                    },
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await;
    assert!(matches!(power_refused, Err(PvectlError::InvalidInput(_))));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Power(NodePowerArgs {
                    command: NodePowerCommands::Shutdown {
                        node: "pve04".into(),
                        force: true,
                    },
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["command"],
        "shutdown"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Journal(NodeJournalArgs::default()),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let arr = parsed.as_array().expect("expected JSON array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["node"], "pve04");
    assert_eq!(arr[0]["entries"][0], "systemd started");

    // #70: fast-path guest move-disk/move-volume, pending, cloudinit dump/regen, agent
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/move_disk"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:qmmove:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/move_volume"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:vzmove:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/pending"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "key": "cores", "value": 2 },
                { "key": "memory", "value": 2048, "pending": 4096 }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/cloudinit/dump"))
        .and(query_param("type", "user"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "#cloud-config\nhostname: web01\n"
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/cloudinit"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/set-user-password",
        ))
        .and(body_json(
            json!({ "username": "ops", "password": "agent-secret-pw" }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::MoveDisk(VmMoveDiskArgs {
                    target: "201".into(),
                    disk: "scsi0".into(),
                    storage: Some("ceph".into()),
                    delete: true,
                    format: None,
                    target_vmid: None,
                    target_disk: None,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["disk"],
        "scsi0"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ct(CtArgs {
                command: CtCommands::MoveVolume(CtMoveVolumeArgs {
                    target: "101".into(),
                    volume: "rootfs".into(),
                    storage: Some("local-zfs".into()),
                    delete: false,
                    target_vmid: None,
                    target_volume: None,
                    wait: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["volume"],
        "rootfs"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Pending(GuestPendingArgs {
                    target: "201".into(),
                    all: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let pending_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(pending_json.as_array().unwrap().len(), 1);
    assert_eq!(pending_json[0]["key"], "memory");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Cloudinit(VmCloudinitArgs {
                    command: VmCloudinitCommands::Dump {
                        target: "201".into(),
                        dump_type: CloudinitDumpType::User,
                    },
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "#cloud-config\nhostname: web01\n"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Vm(VmArgs {
                command: VmCommands::Agent(VmAgentArgs {
                    command: VmAgentCommands::SetPassword(VmAgentSetPasswordArgs {
                        target: "201".into(),
                        username: "ops".into(),
                        password: None,
                        password_env: Some(agent_pw_env.into()),
                        password_cmd: None,
                        crypted: false,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let pw_out = String::from_utf8(out).unwrap();
    assert!(pw_out.contains("password-updated"));
    assert!(!pw_out.contains("agent-secret-pw"));

    // #71: firewall options & ipset
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "enable": 1, "policy_in": "DROP" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/firewall/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(
            "/api2/json/cluster/firewall/ipset/allowlist/10.0.0.0%2F24",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Options(FirewallOptionsArgs {
                    all: false,
                    command: Some(FirewallOptionsCommands::Set(Box::new(
                        FirewallOptionsSetArgs {
                            target: FirewallTargetArgs {
                                scope: Some(FirewallScope::Cluster),
                                guest: None,
                                guest_type: None,
                            },
                            enable: Some(true),
                            policy_in: Some("DROP".into()),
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
                        },
                    ))),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["action"],
        "updated"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Ipset(FirewallIpsetArgs {
                    all: false,
                    command: Some(FirewallIpsetCommands::RmEntry(FirewallIpsetRmEntryArgs {
                        target: FirewallTargetArgs {
                            scope: Some(FirewallScope::Cluster),
                            guest: None,
                            guest_type: None,
                        },
                        name: "allowlist".into(),
                        cidr: "10.0.0.0/24".into(),
                        force: true,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["action"],
        "deleted"
    );

    // #72: access token/groups/domains & cluster resources/options/notifications
    Mock::given(method("POST"))
        .and(path("/api2/json/access/users/ops@pve/token/ci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "full-tokenid": "ops@pve!ci", "value": "once-only-secret", "info": { "tokenid": "ci", "privsep": 0 } }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/access/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "groupid": "admins", "comment": "Admins" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/domains/ldap/sync"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "synced" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/resources"))
        .and(query_param("type", "vm"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "qemu/201", "type": "qemu", "node": "pve04", "vmid": 201, "status": "running", "name": "app" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "keyboard": "en-us" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/notifications/targets"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "name": "mail-default", "type": "sendmail", "origin": "builtin" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api2/json/cluster/notifications/targets/mail-default/test",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Access(AccessArgs {
                command: AccessCommands::Token(AccessTokenArgs {
                    command: AccessTokenCommands::Create(AccessTokenCreateArgs {
                        userid: "ops@pve".into(),
                        tokenid: "ci".into(),
                        privsep: Some(false),
                        expire: None,
                        comment: None,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let tok_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(tok_json["value"], "once-only-secret");
    assert_eq!(tok_json["full-tokenid"], "ops@pve!ci");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Resources(ClusterResourcesArgs {
                    resource_type: Some(ClusterResourceType::Vm),
                    all: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()[0]["id"],
        "qemu/201"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Notifications(ClusterNotificationsArgs {
                    all: false,
                    command: Some(ClusterNotificationsCommands::Test {
                        target: "mail-default".into(),
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()["action"],
        "tested"
    );

    // Also verify node zfs/lvm/dns/hosts/time, firewall ipset create/ls/entries/add-entry/rm,
    // access groups/domains, and cluster options end-to-end.
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Zfs(NodeDisksZfsArgs {
                        command: Some(NodeDisksZfsCommands::Ls { node: None }),
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()[0]["name"],
        "tank"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Dns(NodeDnsArgs {
                    command: Some(NodeDnsCommands::Get { node: None }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()[0]["dns1"],
        "1.1.1.1"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Hosts(NodeHostsArgs {
                    command: Some(NodeHostsCommands::Get { node: None }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()[0]["digest"],
        "d1"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Hosts(NodeHostsArgs {
                    command: Some(NodeHostsCommands::Set(NodeHostsSetArgs {
                        node: None,
                        data: Some("127.0.0.1 localhost\n".into()),
                        file: None,
                        digest: None,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Time(NodeTimeArgs {
                    command: Some(NodeTimeCommands::Get { node: None }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out).unwrap()[0]["timezone"],
        "UTC"
    );

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/ipset"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "name": "allowlist", "comment": "trusted" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/ipset"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "cidr": "10.0.0.0/24" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    for cmd in [
        Commands::Firewall(FirewallArgs {
            command: FirewallCommands::Ipset(FirewallIpsetArgs {
                all: false,
                command: Some(FirewallIpsetCommands::Create(FirewallIpsetCreateArgs {
                    target: FirewallTargetArgs {
                        scope: Some(FirewallScope::Cluster),
                        guest: None,
                        guest_type: None,
                    },
                    name: "allowlist".into(),
                    comment: None,
                })),
            }),
        }),
        Commands::Firewall(FirewallArgs {
            command: FirewallCommands::Ipset(FirewallIpsetArgs {
                all: false,
                command: Some(FirewallIpsetCommands::Entries(FirewallIpsetEntriesArgs {
                    target: FirewallTargetArgs {
                        scope: Some(FirewallScope::Cluster),
                        guest: None,
                        guest_type: None,
                    },
                    name: "allowlist".into(),
                    all: false,
                })),
            }),
        }),
        Commands::Firewall(FirewallArgs {
            command: FirewallCommands::Ipset(FirewallIpsetArgs {
                all: false,
                command: Some(FirewallIpsetCommands::AddEntry(FirewallIpsetAddEntryArgs {
                    target: FirewallTargetArgs {
                        scope: Some(FirewallScope::Cluster),
                        guest: None,
                        guest_type: None,
                    },
                    name: "allowlist".into(),
                    cidr: "10.0.0.0/24".into(),
                    nomatch: false,
                    comment: None,
                })),
            }),
        }),
        Commands::Firewall(FirewallArgs {
            command: FirewallCommands::Ipset(FirewallIpsetArgs {
                all: false,
                command: Some(FirewallIpsetCommands::Rm(FirewallIpsetRmArgs {
                    target: FirewallTargetArgs {
                        scope: Some(FirewallScope::Cluster),
                        guest: None,
                        guest_type: None,
                    },
                    name: "allowlist".into(),
                    force: true,
                    force_referenced: false,
                })),
            }),
        }),
        Commands::Access(AccessArgs {
            command: AccessCommands::Groups(AccessGroupsArgs {
                all: false,
                command: Some(AccessGroupsCommands::Ls(AllClustersArgs::default())),
            }),
        }),
        Commands::Access(AccessArgs {
            command: AccessCommands::Domains(AccessDomainsArgs {
                all: false,
                command: Some(AccessDomainsCommands::Sync(AccessDomainSyncArgs {
                    realm: "ldap".into(),
                    dry_run: true,
                    scope: None,
                    enable_new: None,
                    remove_vanished: None,
                    full: None,
                    set: vec![],
                })),
            }),
        }),
        Commands::Cluster(ClusterArgs {
            command: ClusterCommands::Options(ClusterOptionsArgs {
                all: false,
                command: Some(ClusterOptionsCommands::Get(AllClustersArgs::default())),
            }),
        }),
    ] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(cmd, cfg_path.clone(), Some(OutputFormat::Json), None),
            &mut out,
        )
        .await
        .unwrap();
    }

    // Exercise validation error paths for NodeDisksZfsCreateArgs, NodeDnsSetArgs, NodeHostsSetArgs, ClusterOptionsSetArgs
    assert!(pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Disks(NodeDisksArgs {
                    command: Some(NodeDisksCommands::Zfs(NodeDisksZfsArgs {
                        command: Some(NodeDisksZfsCommands::Create(NodeDisksZfsCreateArgs {
                            name: "tank".into(),
                            devices: vec![],
                            raidlevel: "single".into(),
                            ashift: None,
                            compression: None,
                            add_storage: false,
                            node: None,
                            wait: false,
                        })),
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .is_err());

    assert!(pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Dns(NodeDnsArgs {
                    command: Some(NodeDnsCommands::Set(NodeDnsSetArgs {
                        node: None,
                        search: None,
                        dns1: None,
                        dns2: None,
                        dns3: None,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .is_err());

    assert!(pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Hosts(NodeHostsArgs {
                    command: Some(NodeHostsCommands::Set(NodeHostsSetArgs {
                        node: None,
                        data: None,
                        file: None,
                        digest: None,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .is_err());

    assert!(pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Options(ClusterOptionsArgs {
                    all: false,
                    command: Some(ClusterOptionsCommands::Set(
                        Box::<ClusterOptionsSetArgs>::default(),
                    )),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .is_err());

    unsafe {
        std::env::remove_var(env_name);
        std::env::remove_var(scan_pw_env);
        std::env::remove_var(agent_pw_env);
    }
}

#[tokio::test]
async fn test_node_journal_separates_cursors_and_parses_durations() {
    let server = MockServer::start().await;
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_JOURNAL_CURSORS_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=secret");
    }
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);
    // write_cfg uses node name "pve01" — match config node name dynamically
    let cfg_text = fs::read_to_string(&cfg_path).unwrap();
    let cfg_text = cfg_text.replace("name = \"pve01\"", "name = \"pve04\"");
    fs::write(&cfg_path, cfg_text).unwrap();

    let start_cursor =
        "s=0123456789abcdef0123456789abcdef;i=1a2b;b=fedcba9876543210fedcba9876543210;m=1;t=2;x=3";
    let end_cursor =
        "s=0123456789abcdef0123456789abcdef;i=1a2d;b=fedcba9876543210fedcba9876543210;m=4;t=5;x=6";
    let line1 = "Dec 19 10:00:01 pve04 systemd[1]: Started foo.";
    let line2 = "Dec 19 10:00:02 pve04 kernel: ok";

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .and(query_param("until", "4102444800"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [start_cursor, line1, line2, end_cursor]
        })))
        .mount(&server)
        .await;

    let journal_args = || NodeJournalArgs {
        node: Some("pve04".into()),
        all: false,
        lastentries: None,
        since: Some("1h".into()),
        until: Some("4102444800".into()),
        startcursor: None,
        endcursor: None,
    };

    // JSON exposes start_cursor/end_cursor and keeps only log lines in entries.
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Journal(journal_args()),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let json_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let arr = json_val.as_array().expect("expected JSON array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["node"], "pve04");
    assert_eq!(arr[0]["start_cursor"], start_cursor);
    assert_eq!(arr[0]["end_cursor"], end_cursor);
    assert_eq!(arr[0]["entries"], json!([line1, line2]));

    // Verify `since` sent as numeric epoch seconds to mock server.
    let reqs = server.received_requests().await.unwrap();
    let since_val = reqs[0]
        .url
        .query_pairs()
        .find(|(k, _)| k == "since")
        .map(|(_, v)| v.to_string())
        .expect("since query param missing");
    assert!(
        since_val.parse::<i64>().is_ok(),
        "expected numeric epoch for since, got '{since_val}'"
    );

    // Table and plain omit raw cursors, include NODE column, and number log entries starting at 1.
    for fmt in [OutputFormat::Table, OutputFormat::Plain] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Journal(journal_args()),
                }),
                cfg_path.clone(),
                Some(fmt),
                None,
            ),
            &mut out,
        )
        .await
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains(line1));
        assert!(text.contains(line2));
        assert!(!text.contains(start_cursor));
        assert!(!text.contains(end_cursor));
        if matches!(fmt, OutputFormat::Table) {
            assert!(text.contains("NODE"));
        }
        if matches!(fmt, OutputFormat::Plain) {
            let rows: Vec<&str> = text.lines().collect();
            assert_eq!(rows.len(), 2);
            assert!(rows[0].starts_with("pve04\t1\t"));
            assert!(rows[1].starts_with("pve04\t2\t"));
        }
    }

    // Invalid --since fails with InvalidInput.
    let err = pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Journal(NodeJournalArgs {
                    node: Some("pve04".into()),
                    since: Some("bogus".into()),
                    ..Default::default()
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await;
    assert!(matches!(err, Err(PvectlError::InvalidInput(_))));

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_node_subcommands_reject_conflicting_node_flag_and_positional() {
    let server = MockServer::start().await;
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_NODE_CONFLICT_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=secret");
    }
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{uri}"
token_env = "{env_name}"

[[nodes]]
name = "pve04"
api_url = "{uri}"
token_env = "{env_name}"
"#,
            uri = server.uri(),
        ),
    )
    .unwrap();

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "kversion": "6.8.12-pve", "uptime": 42 }
        })))
        .mount(&server)
        .await;

    // Conflicting -n pve04 with positional pve01 must fail across all node-resolution paths.
    let conflicts = vec![
        Commands::Node(NodeArgs {
            command: NodeCommands::Status {
                node: Some("pve01".into()),
            },
        }),
        Commands::Node(NodeArgs {
            command: NodeCommands::Stats(NodeStatsArgs {
                node: Some("pve01".into()),
                timeframe: RrdTimeframe::Hour,
            }),
        }),
        Commands::Node(NodeArgs {
            command: NodeCommands::Journal(NodeJournalArgs {
                node: Some("pve01".into()),
                ..Default::default()
            }),
        }),
        Commands::Node(NodeArgs {
            command: NodeCommands::Exec(NodeExecArgs {
                node: Some("pve01".into()),
                all: false,
                cwd: None,
                env: vec![],
                script: None,
                stream: false,
                stdin: false,
                login: false,
                path: vec![],
                cmd: vec!["uname".into()],
            }),
        }),
    ];
    for cmd in conflicts {
        let res = pvectl::run(
            sample_cli(
                cmd,
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve04"),
            ),
            &mut Vec::new(),
        )
        .await;
        assert!(matches!(res, Err(PvectlError::InvalidInput(_))));
    }

    // Matching -n pve04 and positional pve04 succeeds.
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Status {
                    node: Some("pve04".into()),
                },
            }),
            cfg_path,
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(val[0]["node"], "pve04");

    unsafe {
        std::env::remove_var(env_name);
    }
}

fn closed_loopback_uri() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    format!("http://{addr}")
}

#[tokio::test]
async fn test_cluster_scoped_failover_across_commands() {
    let env_name = "PVECTL_TEST_WAVE3_FAILOVER_TOK";
    unsafe {
        std::env::set_var(env_name, "secret-token");
    }

    let dead_uri = closed_loopback_uri();
    let live = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/resources"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "qemu/201", "type": "qemu", "node": "pve03", "status": "running", "name": "db" }]
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "keyboard": "en-us" }
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "1", "time": 1700000000, "node": "pve03", "msg": "failover ok" }]
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/backup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "backup-1", "schedule": "daily", "storage": "pbs" }]
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/access/users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userid": "root@pam", "enable": 1 }]
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/rules"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "pos": 0, "type": "in", "action": "ACCEPT", "enable": 1 }]
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "group": "web", "comment": "allow http" }]
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/sdn/zones"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "zone": "localz", "type": "simple" }]
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "storage": "nas", "type": "nfs" }]
        })))
        .mount(&live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ceph/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "health": { "status": "HEALTH_OK" } }
        })))
        .mount(&live)
        .await;

    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{dead_uri}"
token_id = "root@pam!test"
token_env = "{env_name}"

[[nodes]]
name = "pve03"
api_url = "{live_uri}"
token_id = "root@pam!test"
token_env = "{env_name}"
"#,
            live_uri = live.uri(),
        ),
    )
    .unwrap();

    let cmds = vec![
        Commands::Cluster(ClusterArgs {
            command: ClusterCommands::Resources(ClusterResourcesArgs {
                resource_type: None,
                all: false,
            }),
        }),
        Commands::Cluster(ClusterArgs {
            command: ClusterCommands::Options(ClusterOptionsArgs {
                all: false,
                command: None,
            }),
        }),
        Commands::Cluster(ClusterArgs {
            command: ClusterCommands::Log(ClusterLogArgs {
                limit: 10,
                all: false,
            }),
        }),
        Commands::Cluster(ClusterArgs {
            command: ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                all: false,
                command: None,
            }),
        }),
        Commands::Access(AccessArgs {
            command: AccessCommands::Users(AccessUsersArgs {
                all: false,
                command: None,
            }),
        }),
        Commands::Firewall(FirewallArgs {
            command: FirewallCommands::Rules(FirewallRulesArgs {
                all: false,
                command: None,
            }),
        }),
        Commands::Firewall(FirewallArgs {
            command: FirewallCommands::Groups(FirewallGroupsArgs {
                all: false,
                command: None,
            }),
        }),
        Commands::Sdn(SdnArgs {
            command: SdnCommands::Zones(SdnZonesArgs {
                all: false,
                command: None,
            }),
        }),
        Commands::Storage(StorageArgs {
            content: None,
            active: false,
            command: Some(StorageCommands::Defs(StorageDefsArgs { all: false })),
        }),
        Commands::Ceph(CephArgs {
            command: CephCommands::Health(CephNodeTargetArgs::default()),
        }),
    ];

    for cmd in cmds {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(cmd, cfg_path.clone(), Some(OutputFormat::Json), None),
            &mut out,
        )
        .await
        .unwrap();
        assert!(!out.is_empty());
    }

    // Pinned -n pve01 must NOT fail over to pve03.
    let err = pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Options(ClusterOptionsArgs {
                    all: false,
                    command: None,
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            Some("pve01"),
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::Network { .. }));

    // Non-failover HTTP errors (404, 403, 500) on nodes[0] abort immediately without hitting nodes[1].
    for status in [404u16, 403, 500] {
        let first = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(status).set_body_string("boom"))
            .mount(&first)
            .await;
        let second = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
            .expect(0)
            .mount(&second)
            .await;
        let err_cfg = tmp.path().join(format!("err-{status}.toml"));
        fs::write(
            &err_cfg,
            format!(
                r#"
[[nodes]]
name = "pve01"
api_url = "{u1}"
token_id = "root@pam!test"
token_env = "{env_name}"

[[nodes]]
name = "pve03"
api_url = "{u2}"
token_id = "root@pam!test"
token_env = "{env_name}"
"#,
                u1 = first.uri(),
                u2 = second.uri(),
            ),
        )
        .unwrap();
        let res = pvectl::run(
            sample_cli(
                Commands::Cluster(ClusterArgs {
                    command: ClusterCommands::Options(ClusterOptionsArgs {
                        all: false,
                        command: None,
                    }),
                }),
                err_cfg,
                Some(OutputFormat::Json),
                None,
            ),
            &mut Vec::new(),
        )
        .await;
        assert!(
            res.is_err(),
            "expected HTTP {status} to fail without failover"
        );
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_multi_cluster_all_fanout_and_offline_member() {
    let env_name = "PVECTL_TEST_WAVE3_ALL_TOK";
    unsafe {
        std::env::set_var(env_name, "secret-token");
    }

    let cluster_status_body = json!({
        "data": [
            { "id": "cluster", "type": "cluster", "name": "homelab", "quorate": 1, "nodes": 2 },
            { "id": "node/pve01", "type": "node", "name": "pve01", "nodeid": 1, "online": 1 },
            { "id": "node/pve03", "type": "node", "name": "pve03", "nodeid": 2, "online": 1 }
        ]
    });
    let standalone_status_body = json!({
        "data": [
            { "id": "node/pve04", "type": "node", "name": "pve04", "online": 1 }
        ]
    });

    let pve01 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_status_body))
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/resources"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": "lxc/100", "type": "lxc", "node": "pve01", "status": "running", "name": "dns-a" },
                { "id": "qemu/200", "type": "qemu", "node": "pve03", "status": "running", "name": "app" }
            ]
        })))
        .expect(1)
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/backup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "job-1", "schedule": "daily", "storage": "nas" }]
        })))
        .expect(2) // backup-schedule --all + backup-schedule ls --all
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": "1", "time": 100, "node": "pve01", "pid": 1, "tag": "t", "msg": "old" },
                { "id": "2", "time": 300, "node": "pve01", "pid": 2, "tag": "t", "msg": "newest" },
                { "id": "3", "time": 200, "node": "pve01", "pid": 3, "tag": "t", "msg": "shared" }
            ]
        })))
        .expect(1)
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "storage": "local", "type": "dir" },
                { "storage": "nas", "type": "nfs" }
            ]
        })))
        .expect(1)
        .mount(&pve01)
        .await;

    // pve03 is same cluster ("homelab"): inventory endpoints must NOT be hit when pve01 succeeds.
    let pve03 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_status_body))
        .mount(&pve03)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/resources"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(0)
        .mount(&pve03)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(0)
        .mount(&pve03)
        .await;

    // pve04 is standalone.
    let pve04 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&standalone_status_body))
        .mount(&pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/resources"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": "lxc/100", "type": "lxc", "node": "pve04", "status": "running", "name": "dns-b" }
            ]
        })))
        .expect(1)
        .mount(&pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/backup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "job-1", "schedule": "hourly", "storage": "usb" }]
        })))
        .expect(2)
        .mount(&pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": "9", "time": 250, "node": "pve04", "pid": 9, "tag": "t", "msg": "mid" },
                { "id": "3", "time": 200, "node": "pve01", "pid": 3, "tag": "t", "msg": "shared" },
                { "id": "10", "time": 50, "node": "pve04", "pid": 10, "tag": "t", "msg": "oldest" }
            ]
        })))
        .expect(1)
        .mount(&pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "storage": "local", "type": "dir" },
                { "storage": "usb", "type": "dir" }
            ]
        })))
        .expect(1)
        .mount(&pve04)
        .await;

    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{u1}"
token_id = "root@pam!test"
token_env = "{env_name}"

[[nodes]]
name = "pve03"
api_url = "{u3}"
token_id = "root@pam!test"
token_env = "{env_name}"

[[nodes]]
name = "pve04"
api_url = "{u4}"
token_id = "root@pam!test"
token_env = "{env_name}"
"#,
            u1 = pve01.uri(),
            u3 = pve03.uri(),
            u4 = pve04.uri(),
        ),
    )
    .unwrap();

    // 1. cluster resources --all (JSON + Table)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Resources(ClusterResourcesArgs {
                    resource_type: None,
                    all: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let res_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(res_json.as_array().unwrap().len(), 3);
    assert!(res_json
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["cluster"] == "homelab" && r["id"] == "lxc/100" && r["node"] == "pve01"));
    assert!(res_json
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["cluster"] == "pve04" && r["id"] == "lxc/100" && r["node"] == "pve04"));

    let mut tbl = Vec::new();
    // Avoid extra server hit by just verifying backup-schedule table below.
    // 2. cluster backup-schedule --all (top-level) & ls --all (subcommand)
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                    all: true,
                    command: None,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            None,
        ),
        &mut tbl,
    )
    .await
    .unwrap();
    let tbl_str = String::from_utf8(tbl).unwrap();
    assert!(tbl_str.contains("CLUSTER"));
    assert!(tbl_str.contains("homelab"));
    assert!(tbl_str.contains("pve04"));

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                    all: false,
                    command: Some(ClusterBackupScheduleCommands::Ls(ClusterBackupLsArgs {
                        all: true,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let bkp_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(bkp_json.as_array().unwrap().len(), 2);

    // 3. cluster log --all --limit 3 (deduplicated, newest-first, truncated)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Log(ClusterLogArgs {
                    limit: 3,
                    all: true,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let log_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let logs = log_json.as_array().unwrap();
    assert_eq!(logs.len(), 3);
    assert_eq!(logs[0]["time"], 300);
    assert_eq!(logs[1]["time"], 250);
    assert_eq!(logs[2]["time"], 200);

    // 4. storage defs --all (both local definitions kept, homelab queried once)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Defs(StorageDefsArgs { all: true })),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let defs_json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(defs_json.as_array().unwrap().len(), 4);

    // 5. --all combined with -n pve04 fails with InvalidInput across all 4 commands.
    for cmd in [
        Commands::Cluster(ClusterArgs {
            command: ClusterCommands::Resources(ClusterResourcesArgs {
                resource_type: None,
                all: true,
            }),
        }),
        Commands::Cluster(ClusterArgs {
            command: ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                all: true,
                command: None,
            }),
        }),
        Commands::Cluster(ClusterArgs {
            command: ClusterCommands::Log(ClusterLogArgs {
                limit: 10,
                all: true,
            }),
        }),
        Commands::Storage(StorageArgs {
            content: None,
            active: false,
            command: Some(StorageCommands::Defs(StorageDefsArgs { all: true })),
        }),
    ] {
        let res = pvectl::run(
            sample_cli(
                cmd,
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve04"),
            ),
            &mut Vec::new(),
        )
        .await;
        assert!(matches!(res, Err(PvectlError::InvalidInput(_))));
    }

    // 6. Offline pve01 + online pve03 (homelab) + online pve04 (standalone): --all succeeds via pve03 + pve04.
    let dead_uri = closed_loopback_uri();
    let pve03_live = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_status_body))
        .mount(&pve03_live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "storage": "nas", "type": "nfs" }]
        })))
        .mount(&pve03_live)
        .await;
    let pve04_live = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&standalone_status_body))
        .mount(&pve04_live)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "storage": "usb", "type": "dir" }]
        })))
        .mount(&pve04_live)
        .await;
    let off_cfg = tmp.path().join("offline.toml");
    fs::write(
        &off_cfg,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{dead_uri}"
token_id = "root@pam!test"
token_env = "{env_name}"

[[nodes]]
name = "pve03"
api_url = "{u3}"
token_id = "root@pam!test"
token_env = "{env_name}"

[[nodes]]
name = "pve04"
api_url = "{u4}"
token_id = "root@pam!test"
token_env = "{env_name}"
"#,
            u3 = pve03_live.uri(),
            u4 = pve04_live.uri(),
        ),
    )
    .unwrap();
    let mut off_out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::Defs(StorageDefsArgs { all: true })),
            }),
            off_cfg,
            Some(OutputFormat::Json),
            None,
        ),
        &mut off_out,
    )
    .await
    .unwrap();
    let off_json: serde_json::Value = serde_json::from_slice(&off_out).unwrap();
    assert_eq!(off_json.as_array().unwrap().len(), 2);

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_81_82_84_node_conflicts_and_journal_exclusion() {
    let server = MockServer::start().await;
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_ISSUES_81_82_84_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=secret");
    }
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{uri}"
token_env = "{env_name}"

[[nodes]]
name = "pve04"
api_url = "{uri}"
token_env = "{env_name}"
"#,
            uri = server.uri(),
        ),
    )
    .unwrap();

    // #81: ceph status/health reject conflicting -n/--node and positional <node>.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "health": { "status": "HEALTH_OK" } }
        })))
        .mount(&server)
        .await;
    for cmd in [
        Commands::Ceph(CephArgs {
            command: CephCommands::Status(CephNodeTargetArgs {
                node: Some("pve04".into()),
            }),
        }),
        Commands::Ceph(CephArgs {
            command: CephCommands::Health(CephNodeTargetArgs {
                node: Some("pve04".into()),
            }),
        }),
    ] {
        let res = pvectl::run(
            sample_cli(
                cmd,
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve01"),
            ),
            &mut Vec::new(),
        )
        .await;
        assert!(matches!(res, Err(PvectlError::InvalidInput(_))));
    }
    // Matching -n pve04 and positional pve04 succeeds.
    let mut ceph_out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ceph(CephArgs {
                command: CephCommands::Health(CephNodeTargetArgs {
                    node: Some("pve04".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve04"),
        ),
        &mut ceph_out,
    )
    .await
    .unwrap();
    let ceph_val: serde_json::Value = serde_json::from_slice(&ceph_out).unwrap();
    assert_eq!(ceph_val["health"], "HEALTH_OK");

    // #82: node push (non---all) and node pull (regular + --recursive) reject conflicting -n and <node>:<path>.
    let src_file = dir.path().join("src.txt");
    fs::write(&src_file, "hello").unwrap();
    let dest_file = dir.path().join("dst.txt");
    let dest_dir = dir.path().join("dst_dir");
    for cmd in [
        Commands::Node(NodeArgs {
            command: NodeCommands::Push(NodePushArgs {
                paths: vec![
                    src_file.to_string_lossy().into_owned(),
                    "pve04:/tmp/x".into(),
                ],
                mode: None,
                recursive: false,
                mkdir: false,
                all: false,
            }),
        }),
        Commands::Node(NodeArgs {
            command: NodeCommands::Pull(NodePullArgs {
                remote: "pve04:/tmp/x".into(),
                local: dest_file,
                recursive: false,
            }),
        }),
        Commands::Node(NodeArgs {
            command: NodeCommands::Pull(NodePullArgs {
                remote: "pve04:/tmp/dir".into(),
                local: dest_dir,
                recursive: true,
            }),
        }),
    ] {
        let res = pvectl::run(
            sample_cli(
                cmd,
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve01"),
            ),
            &mut Vec::new(),
        )
        .await;
        assert!(matches!(res, Err(PvectlError::InvalidInput(_))));
    }

    // #84: programmatic run_journal rejects lastentries combined with since/until/startcursor/endcursor.
    for args in [
        NodeJournalArgs {
            node: Some("pve04".into()),
            lastentries: Some(10),
            since: Some("1h".into()),
            ..Default::default()
        },
        NodeJournalArgs {
            node: Some("pve04".into()),
            lastentries: Some(10),
            until: Some("1700000000".into()),
            ..Default::default()
        },
        NodeJournalArgs {
            node: Some("pve04".into()),
            lastentries: Some(10),
            startcursor: Some("s=abc".into()),
            ..Default::default()
        },
        NodeJournalArgs {
            node: Some("pve04".into()),
            lastentries: Some(10),
            endcursor: Some("s=def".into()),
            ..Default::default()
        },
    ] {
        let res = pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Journal(args),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut Vec::new(),
        )
        .await;
        assert!(matches!(res, Err(PvectlError::InvalidInput(_))));
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_85_86_87_88_bug_fixes() {
    use pvectl::cli::{
        AuthArgs, AuthCommands, FirewallAliasCreateArgs, FirewallAliasRmArgs,
        FirewallAliasUpdateArgs, FirewallAliasesArgs, FirewallAliasesCommands, FirewallArgs,
        FirewallCommands, FirewallIpsetAddEntryArgs, FirewallIpsetArgs, FirewallIpsetCommands,
        FirewallIpsetCreateArgs, FirewallIpsetEntriesArgs, FirewallIpsetRmArgs,
        FirewallIpsetRmEntryArgs, FirewallOptionsArgs, FirewallOptionsCommands, FirewallRulesArgs,
        FirewallRulesCommands, FirewallScope, FirewallTargetArgs, NodeArgs, NodeCommands,
        NodeJournalArgs, TasksArgs, TasksCommands, WakeArgs,
    };
    use pvectl::pve::MultiNodeCoordinator;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let srv1 = MockServer::start().await;
    let srv3 = MockServer::start().await;
    let srv4 = MockServer::start().await;

    // #88: pve01 + pve03 belong to cluster pxe01; pve04 is standalone.
    let cluster_pxe01 = json!({
        "data": [
            { "type": "cluster", "id": "cluster", "name": "pxe01", "version": 5, "nodes": 2, "quorate": 1 },
            { "type": "node", "id": "node/pve01", "name": "pve01", "nodeid": 1, "online": 1, "local": 1, "ip": "192.0.2.11" },
            { "type": "node", "id": "node/pve03", "name": "pve03", "nodeid": 2, "online": 1, "local": 0, "ip": "192.0.2.13" }
        ]
    });
    let standalone_pve04 = json!({
        "data": [
            { "type": "node", "id": "node/pve04", "name": "pve04", "online": 1, "local": 1, "ip": "192.0.2.14" }
        ]
    });
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(cluster_pxe01.clone()))
        .mount(&srv1)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(cluster_pxe01))
        .mount(&srv3)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(standalone_pve04))
        .mount(&srv4)
        .await;

    // #85: aliases & ipset with -n pve04 hit cluster/firewall/* on pve04.
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/aliases"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv4)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/aliases"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&srv4)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/firewall/aliases/lan"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&srv4)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/aliases/lan"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/ipset"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv4)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/ipset"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&srv4)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv4)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&srv4)
        .await;
    Mock::given(method("DELETE"))
        .and(path(
            "/api2/json/cluster/firewall/ipset/allowlist/10.0.0.0%2F24",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&srv4)
        .await;
    // Guest firewall alias target still works.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 101, "name": "app", "status": "running" }]
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/firewall/aliases"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv4)
        .await;
    // Node-scoped rules and options still default to /nodes/pve04/firewall/*.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/firewall/rules"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/firewall/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
        .mount(&srv4)
        .await;

    // #86: valid journal cross-pairs succeed.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": ["ok"] })))
        .mount(&srv4)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    let env_name = "PVECTL_TEST_TOKEN_ISSUES_85_88";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=secret");
    }
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 4
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve03"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true
"#,
            srv1.uri(),
            srv3.uri(),
            srv4.uri()
        ),
    )
    .unwrap();

    let node_scope_target = FirewallTargetArgs {
        scope: Some(FirewallScope::Node),
        ..Default::default()
    };

    // #85: --scope node rejected for aliases and ipset.
    for cmd in [
        FirewallCommands::Aliases(FirewallAliasesArgs {
            all: false,
            command: Some(FirewallAliasesCommands::Ls(FirewallReadTargetArgs {
                target: node_scope_target.clone(),
                all: false,
            })),
        }),
        FirewallCommands::Ipset(FirewallIpsetArgs {
            all: false,
            command: Some(FirewallIpsetCommands::Ls(FirewallReadTargetArgs {
                target: node_scope_target,
                all: false,
            })),
        }),
    ] {
        let err = pvectl::run(
            sample_cli(
                Commands::Firewall(FirewallArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }

    // #85: aliases & ipset with -n pve04 route to cluster/firewall/* on pve04.
    for cmd in [
        FirewallCommands::Aliases(FirewallAliasesArgs {
            all: false,
            command: Some(FirewallAliasesCommands::Ls(
                FirewallReadTargetArgs::default(),
            )),
        }),
        FirewallCommands::Aliases(FirewallAliasesArgs {
            all: false,
            command: Some(FirewallAliasesCommands::Create(FirewallAliasCreateArgs {
                target: FirewallTargetArgs::default(),
                name: "lan".into(),
                cidr: "10.0.0.0/24".into(),
                comment: None,
            })),
        }),
        FirewallCommands::Aliases(FirewallAliasesArgs {
            all: false,
            command: Some(FirewallAliasesCommands::Update(FirewallAliasUpdateArgs {
                target: FirewallTargetArgs::default(),
                name: "lan".into(),
                cidr: "10.0.1.0/24".into(),
                comment: None,
                rename: None,
            })),
        }),
        FirewallCommands::Aliases(FirewallAliasesArgs {
            all: false,
            command: Some(FirewallAliasesCommands::Rm(FirewallAliasRmArgs {
                target: FirewallTargetArgs::default(),
                name: "lan".into(),
                force: true,
            })),
        }),
        FirewallCommands::Ipset(FirewallIpsetArgs {
            all: false,
            command: Some(FirewallIpsetCommands::Ls(FirewallReadTargetArgs::default())),
        }),
        FirewallCommands::Ipset(FirewallIpsetArgs {
            all: false,
            command: Some(FirewallIpsetCommands::Create(FirewallIpsetCreateArgs {
                target: FirewallTargetArgs::default(),
                name: "allowlist".into(),
                comment: None,
            })),
        }),
        FirewallCommands::Ipset(FirewallIpsetArgs {
            all: false,
            command: Some(FirewallIpsetCommands::Entries(FirewallIpsetEntriesArgs {
                target: FirewallTargetArgs::default(),
                name: "allowlist".into(),
                all: false,
            })),
        }),
        FirewallCommands::Ipset(FirewallIpsetArgs {
            all: false,
            command: Some(FirewallIpsetCommands::AddEntry(FirewallIpsetAddEntryArgs {
                target: FirewallTargetArgs::default(),
                name: "allowlist".into(),
                cidr: "10.0.0.0/24".into(),
                nomatch: false,
                comment: None,
            })),
        }),
        FirewallCommands::Ipset(FirewallIpsetArgs {
            all: false,
            command: Some(FirewallIpsetCommands::RmEntry(FirewallIpsetRmEntryArgs {
                target: FirewallTargetArgs::default(),
                name: "allowlist".into(),
                cidr: "10.0.0.0/24".into(),
                force: true,
            })),
        }),
        FirewallCommands::Ipset(FirewallIpsetArgs {
            all: false,
            command: Some(FirewallIpsetCommands::Rm(FirewallIpsetRmArgs {
                target: FirewallTargetArgs::default(),
                name: "allowlist".into(),
                force: true,
                force_referenced: false,
            })),
        }),
        // Guest alias still targets guest firewall.
        FirewallCommands::Aliases(FirewallAliasesArgs {
            all: false,
            command: Some(FirewallAliasesCommands::Ls(FirewallReadTargetArgs {
                target: FirewallTargetArgs {
                    guest: Some("101".into()),
                    ..Default::default()
                },
                all: false,
            })),
        }),
        // Rules and options with -n pve04 still target node firewall.
        FirewallCommands::Rules(FirewallRulesArgs {
            all: false,
            command: Some(FirewallRulesCommands::Ls(FirewallReadTargetArgs::default())),
        }),
        FirewallCommands::Options(FirewallOptionsArgs {
            all: false,
            command: Some(FirewallOptionsCommands::Get(
                FirewallReadTargetArgs::default(),
            )),
        }),
    ] {
        pvectl::run(
            sample_cli(
                Commands::Firewall(FirewallArgs { command: cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve04"),
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap();
    }

    // #86: run_journal rejects --since/--startcursor and --until/--endcursor; cross-pairs succeed.
    for bad in [
        NodeJournalArgs {
            node: Some("pve04".into()),
            since: Some("1h".into()),
            startcursor: Some("s=abc".into()),
            ..Default::default()
        },
        NodeJournalArgs {
            node: Some("pve04".into()),
            until: Some("1700000000".into()),
            endcursor: Some("s=def".into()),
            ..Default::default()
        },
    ] {
        let err = pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Journal(bad),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }
    for ok in [
        NodeJournalArgs {
            node: Some("pve04".into()),
            since: Some("1h".into()),
            endcursor: Some("s=def".into()),
            ..Default::default()
        },
        NodeJournalArgs {
            node: Some("pve04".into()),
            until: Some("1700000000".into()),
            startcursor: Some("s=abc".into()),
            ..Default::default()
        },
    ] {
        pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Journal(ok),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap();
    }

    // #87: conflicting -n/--node rejected in wake, auth set|rm, tasks status|wait|log|stop;
    // wake --check-only with --force or --wait rejected.
    let wake_cases = [
        (
            Some("pve01"),
            WakeArgs {
                node: "pve04".into(),
                via: None,
                wait: false,
                check_only: true,
                force: false,
            },
        ),
        (
            None,
            WakeArgs {
                node: "pve04".into(),
                via: None,
                wait: false,
                check_only: true,
                force: true,
            },
        ),
        (
            None,
            WakeArgs {
                node: "pve04".into(),
                via: None,
                wait: true,
                check_only: true,
                force: false,
            },
        ),
    ];
    for (node_flag, wake_args) in wake_cases {
        let err = pvectl::run(
            sample_cli(
                Commands::Wake(wake_args),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                node_flag,
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }

    for auth_cmd in [
        AuthCommands::Set {
            node: "pve04".into(),
            stdin: true,
        },
        AuthCommands::Rm {
            node: "pve04".into(),
            force: true,
        },
    ] {
        let err = pvectl::run(
            sample_cli(
                Commands::Auth(AuthArgs { command: auth_cmd }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve01"),
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }

    let upid = "UPID:pve04:00001001:00000001:67521000:vzstart:101:root@pam:".to_string();
    for task_cmd in [
        TasksCommands::Status { upid: upid.clone() },
        TasksCommands::Wait {
            upid: upid.clone(),
            timeout: Some(5),
        },
        TasksCommands::Log {
            upid: upid.clone(),
            limit: None,
        },
        TasksCommands::Stop { upid },
    ] {
        let err = pvectl::run(
            sample_cli(
                Commands::Tasks(TasksArgs {
                    limit: 50,
                    start: None,
                    status: None,
                    errors: false,
                    since: None,
                    until: None,
                    task_type: None,
                    vmid: None,
                    guest: None,
                    user: None,
                    command: Some(task_cmd),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                Some("pve01"),
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }

    // #88: get_cluster_status warns when standalone pve04 is omitted from pxe01 view;
    // pinning pve04 returns standalone status with no omission warning.
    let cfg = load_config(&CliOverrides {
        config_path: Some(cfg_path),
        output: Some(OutputFormat::Json),
        ..Default::default()
    })
    .unwrap();
    let coord = MultiNodeCoordinator::from_config(&cfg);
    let (mixed_status, mixed_warnings) = coord.get_cluster_status(&cfg, None).await.unwrap();
    assert_eq!(mixed_status.cluster_name.as_deref(), Some("pxe01"));
    assert!(
        mixed_warnings
            .iter()
            .any(|w| w.contains("pxe01") && w.contains("pve04")),
        "expected omission warning mentioning pxe01 and pve04, got: {mixed_warnings:?}"
    );

    let (solo_status, solo_warnings) = coord.get_cluster_status(&cfg, Some("pve04")).await.unwrap();
    assert!(!solo_status.clustered);
    assert_eq!(solo_status.members.len(), 1);
    assert_eq!(solo_status.members[0].name, "pve04");
    assert!(solo_warnings.is_empty(), "{solo_warnings:?}");

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_83_mutating_cluster_ops_respect_cluster_boundaries() {
    use clap::Parser;

    let env_name = "PVECTL_TEST_ISSUE_83_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=secret");
    }

    let cluster_status = json!({
        "data": [
            { "id": "cluster", "type": "cluster", "name": "homelab", "quorate": 1, "nodes": 2 },
            { "id": "node/pve01", "type": "node", "name": "pve01", "nodeid": 1, "online": 1 },
            { "id": "node/pve03", "type": "node", "name": "pve03", "nodeid": 2, "online": 1 }
        ]
    });
    let standalone_status = json!({
        "data": [
            { "id": "node/pve04", "type": "node", "name": "pve04", "online": 1 }
        ]
    });

    let dead_uri = closed_loopback_uri();
    let pve04 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&standalone_status))
        .mount(&pve04)
        .await;
    // Must receive zero writes from unpinned mixed-config calls; pinned calls hit once each below.
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/backup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "backup-1" })))
        .expect(1)
        .mount(&pve04)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(0)
        .mount(&pve04)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(0)
        .mount(&pve04)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(0)
        .mount(&pve04)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/sdn/zones"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(0)
        .mount(&pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/mapping/pci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(0)
        .mount(&pve04)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/mapping/pci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(0)
        .mount(&pve04)
        .await;

    let tmp = tempdir().unwrap();
    let mixed_cfg = tmp.path().join("mixed.toml");
    fs::write(
        &mixed_cfg,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{dead_uri}"
token_env = "{env_name}"

[[nodes]]
name = "pve03"
api_url = "{dead_uri}"
token_env = "{env_name}"

[[nodes]]
name = "pve04"
api_url = "{u4}"
token_env = "{env_name}"
"#,
            u4 = pve04.uri(),
        ),
    )
    .unwrap();
    let cfg_s = mixed_cfg.to_string_lossy().into_owned();

    let mutating_argvs: Vec<Vec<&str>> = vec![
        vec![
            "pvectl",
            "--config",
            &cfg_s,
            "-o",
            "json",
            "cluster",
            "backup-schedule",
            "create",
            "--schedule",
            "daily",
            "--storage",
            "pbs",
            "--all",
        ],
        vec![
            "pvectl",
            "--config",
            &cfg_s,
            "-o",
            "json",
            "storage",
            "add",
            "nas",
            "--type",
            "dir",
            "--extra",
            "path=/mnt/nas",
        ],
        vec![
            "pvectl",
            "--config",
            &cfg_s,
            "-o",
            "json",
            "access",
            "users",
            "create",
            "alice@pve",
        ],
        vec![
            "pvectl", "--config", &cfg_s, "-o", "json", "firewall", "groups", "create", "web",
        ],
        vec![
            "pvectl", "--config", &cfg_s, "-o", "json", "sdn", "zones", "create", "localz",
            "--type", "simple",
        ],
        vec![
            "pvectl",
            "--config",
            &cfg_s,
            "-o",
            "json",
            "cluster",
            "mapping",
            "pci",
            "set",
            "gpu0",
            "--map",
            "node=pve01,path=0000:01:00.0,id=10de:2684",
        ],
    ];
    for argv in mutating_argvs {
        let cli = Cli::try_parse_from(argv.clone()).unwrap();
        let res = pvectl::run(cli, &mut Vec::new()).await;
        assert!(
            matches!(res, Err(PvectlError::InvalidInput(_))),
            "expected InvalidInput for unpinned mutating command {argv:?}, got {res:?}"
        );
    }

    // Pinned -n pve04 succeeds.
    let pinned_cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        &cfg_s,
        "-o",
        "json",
        "-n",
        "pve04",
        "cluster",
        "backup-schedule",
        "create",
        "--schedule",
        "daily",
        "--storage",
        "pbs",
        "--all",
    ])
    .unwrap();
    pvectl::run(pinned_cli, &mut Vec::new()).await.unwrap();

    // Pure single-cluster config (pve01 offline, pve03 online) fails over cleanly.
    let pve03 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_status))
        .mount(&pve03)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/backup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "backup-2" })))
        .expect(1)
        .mount(&pve03)
        .await;

    let pure_cfg = tmp.path().join("pure.toml");
    fs::write(
        &pure_cfg,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{dead_uri}"
token_env = "{env_name}"

[[nodes]]
name = "pve03"
api_url = "{u3}"
token_env = "{env_name}"
"#,
            u3 = pve03.uri(),
        ),
    )
    .unwrap();
    let pure_s = pure_cfg.to_string_lossy().into_owned();
    let pure_cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        &pure_s,
        "-o",
        "json",
        "cluster",
        "backup-schedule",
        "create",
        "--schedule",
        "daily",
        "--storage",
        "pbs",
        "--all",
    ])
    .unwrap();
    pvectl::run(pure_cli, &mut Vec::new()).await.unwrap();

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_firewall_log_outputs_pagination_and_validation() {
    let env_name = "PVECTL_TEST_FW_LOG_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let pve01 = MockServer::start().await;
    let pve02 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "15"))
        .and(query_param("start", "5"))
        .and(query_param("since", "1700000000"))
        .and(query_param("until", "1700003600"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "n": 5, "t": "0 5 - 10/Dec/2026:10:00:00 +0000 policy DROP: IN=vmbr0" },
                { "n": 6, "t": "0 5 - 10/Dec/2026:10:00:01 +0000 policy ACCEPT: IN=vmbr0" }
            ]
        })))
        .expect(3) // json + plain + table
        .mount(&pve01)
        .await;

    let tmp = tempfile::TempDir::new().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{u1}"
token_env = "{env_name}"

[[nodes]]
name = "pve02"
api_url = "{u2}"
token_env = "{env_name}"
"#,
            u1 = pve01.uri(),
            u2 = pve02.uri(),
        ),
    )
    .unwrap();

    // JSON
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: None,
                    all: false,
                    limit: 15,
                    start: Some(5),
                    since: Some("1700000000".into()),
                    until: Some("1700003600".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve01"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 2);
    assert_eq!(parsed[0]["node"], "pve01");
    assert_eq!(parsed[0]["n"], 5);
    assert!(parsed[0]["t"].as_str().unwrap().contains("policy DROP"));

    // Plain
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: Some("pve01".into()),
                    all: false,
                    limit: 15,
                    start: Some(5),
                    since: Some("1700000000".into()),
                    until: Some("1700003600".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let plain = String::from_utf8(out).unwrap();
    assert!(plain.contains("pve01\t5\t"));
    assert!(plain.contains("policy DROP"));

    // Table
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: None,
                    all: false,
                    limit: 15,
                    start: Some(5),
                    since: Some("1700000000".into()),
                    until: Some("1700003600".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            Some("pve01"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let table = String::from_utf8(out).unwrap();
    assert!(table.contains("NODE") && table.contains("LINE") && table.contains("MESSAGE"));
    assert!(table.contains("policy DROP"));

    // --since > --until rejected
    let err = pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: None,
                    all: false,
                    limit: 50,
                    start: None,
                    since: Some("1700003600".into()),
                    until: Some("1700000000".into()),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve01"),
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(ref m) if m.contains("--since")));

    // invalid --since rejected
    let err = pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: None,
                    all: false,
                    limit: 50,
                    start: None,
                    since: Some("not-a-time".into()),
                    until: None,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve01"),
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(ref m) if m.contains("--since")));

    // multi-node without -n fans out across all configured nodes
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "n": 1, "t": "pve01 line" }]
        })))
        .expect(1)
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve02/firewall/log"))
        .and(query_param("limit", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "n": 2, "t": "pve02 line" }]
        })))
        .expect(1)
        .mount(&pve02)
        .await;
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: None,
                    all: false,
                    limit: 50,
                    start: None,
                    since: None,
                    until: None,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let fanout: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let nodes: Vec<&str> = fanout
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["node"].as_str().unwrap())
        .collect();
    assert!(nodes.contains(&"pve01"));
    assert!(nodes.contains(&"pve02"));

    // conflicting -n and positional [NODE] rejected
    let err = pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: Some("pve02".into()),
                    all: false,
                    limit: 50,
                    start: None,
                    since: None,
                    until: None,
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            Some("pve01"),
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(ref m) if m.contains("conflicting")));

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_firewall_log_no_content_renders_empty() {
    let dir = tempdir().unwrap();
    let server = MockServer::start().await;
    let env_name = "PVECTL_TEST_FW_LOG_EMPTY_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=tok123") };
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/firewall/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{ "n": 1, "t": "no content" }]
        })))
        .mount(&server)
        .await;

    let cmd = || {
        Commands::Firewall(FirewallArgs {
            command: FirewallCommands::Log(FirewallLogArgs {
                node: Some("pve04".into()),
                all: false,
                limit: 3,
                start: None,
                since: None,
                until: None,
            }),
        })
    };

    // Table
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(cmd(), cfg_path.clone(), Some(OutputFormat::Table), None),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "(none)\n");

    // JSON
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(cmd(), cfg_path.clone(), Some(OutputFormat::Json), None),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed, json!([]));

    // Plain
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(cmd(), cfg_path, Some(OutputFormat::Plain), None),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "");

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_cluster_ha_rules_and_migrated_groups() {
    let dir = tempdir().unwrap();
    let pve9 = MockServer::start().await;
    let pve8 = MockServer::start().await;
    let env_name = "PVECTL_TEST_HA_RULES_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=tok123") };

    // PVE 9 node: /cluster/status, /cluster/ha/rules -> 200, /cluster/ha/groups -> 500 migrated
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": "cluster", "type": "cluster", "name": "prod9", "quorate": 1, "nodes": 1 },
                { "id": "node/pve01", "type": "node", "name": "pve01", "nodeid": 1, "online": 1, "local": 1 }
            ]
        })))
        .mount(&pve9)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/rules"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "rule": "pin-prod",
                    "type": "node-affinity",
                    "resources": "vm:101,ct:200",
                    "nodes": "pve01:2",
                    "strict": 1,
                    "disable": 0,
                    "comment": "preferred"
                }
            ]
        })))
        .mount(&pve9)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/groups"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "cannot index groups: ha groups have been migrated to rules\n"
        })))
        .mount(&pve9)
        .await;

    // PVE 8 node: /cluster/status, /cluster/ha/groups -> 200, /cluster/ha/rules -> 501
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": "cluster", "type": "cluster", "name": "legacy8", "quorate": 1, "nodes": 1 },
                { "id": "node/pve04", "type": "node", "name": "pve04", "nodeid": 1, "online": 1, "local": 1 }
            ]
        })))
        .mount(&pve8)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "group": "g-legacy",
                    "nodes": "pve04",
                    "restricted": 0,
                    "nofailback": 1,
                    "comment": "pve8 group"
                }
            ]
        })))
        .mount(&pve8)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/rules"))
        .respond_with(
            ResponseTemplate::new(501)
                .set_body_json(json!({ "data": null, "message": "not implemented\n" })),
        )
        .mount(&pve8)
        .await;

    let cfg_path = dir.path().join("pvectl.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"default_output = "table"
[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
insecure = true
"#,
            pve9.uri(),
            pve8.uri()
        ),
    )
    .unwrap();

    // 1. cluster ha rules on PVE 9 (table, plain, json)
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs::default())),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            Some("pve01"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let table = String::from_utf8(out).unwrap();
    let header_cols: Vec<String> = table
        .lines()
        .take_while(|l| !l.starts_with('╞'))
        .filter(|l| l.starts_with('│'))
        .fold(Vec::new(), |mut acc, line| {
            let trimmed = line.trim_matches('│');
            for (i, part) in trimmed.split('┆').enumerate() {
                if acc.len() <= i {
                    acc.push(String::new());
                }
                acc[i].push_str(part.trim());
            }
            acc
        });
    assert_eq!(
        header_cols,
        vec![
            "RULE",
            "TYPE",
            "RESOURCES",
            "NODES",
            "AFFINITY",
            "STRICT",
            "DISABLED",
            "COMMENT"
        ],
        "unexpected table headers:\n{table}"
    );
    let body_cols: Vec<String> = table
        .lines()
        .skip_while(|l| !l.starts_with('╞'))
        .skip(1)
        .take_while(|l| l.starts_with('│'))
        .fold(Vec::new(), |mut acc, line| {
            let trimmed = line.trim_matches('│');
            for (i, part) in trimmed.split('┆').enumerate() {
                if acc.len() <= i {
                    acc.push(String::new());
                }
                acc[i].push_str(part.trim());
            }
            acc
        });
    assert_eq!(
        body_cols,
        vec![
            "pin-prod",
            "node-affinity",
            "vm:101,ct:200",
            "pve01:2",
            "-",
            "yes",
            "no",
            "preferred"
        ],
        "unexpected table row:\n{table}"
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs::default())),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Plain),
            Some("pve01"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let plain = String::from_utf8(out).unwrap();
    assert!(
        plain.contains("pin-prod\tnode-affinity\tvm:101,ct:200\tpve01:2\t-\tyes\tno\tpreferred")
    );

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs::default())),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            Some("pve01"),
        ),
        &mut out,
    )
    .await
    .unwrap();
    let json_val: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(json_val.as_array().unwrap().len(), 1);
    assert_eq!(json_val[0]["rule"], "pin-prod");
    assert_eq!(json_val[0]["strict"], true);
    assert_eq!(json_val[0]["disable"], false);

    // 2. cluster ha groups on PVE 9 single-node returns actionable guidance
    let err = pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs::default())),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            Some("pve01"),
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(
        err.to_string().contains("pvectl cluster ha rules"),
        "unexpected error: {err}"
    );

    // 3. cluster ha groups --all across PVE 8 + PVE 9 succeeds and returns PVE 8 group
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: true,
                    command: Some(ClusterHaCommands::Groups(ClusterHaGroupsArgs::default())),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let groups_all: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(groups_all.as_array().unwrap().len(), 1);
    assert_eq!(groups_all[0]["cluster"], "legacy8");
    assert_eq!(groups_all[0]["group"], "g-legacy");

    // 4. cluster ha rules --all across PVE 9 + PVE 8 succeeds and returns PVE 9 rule
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: true,
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs::default())),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let rules_all: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(rules_all.as_array().unwrap().len(), 1);
    assert_eq!(rules_all[0]["cluster"], "prod9");
    assert_eq!(rules_all[0]["rule"], "pin-prod");

    // 5. cluster ha rules on PVE 8 single-node returns actionable guidance
    let err = pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Rules(ClusterHaRulesArgs::default())),
                }),
            }),
            cfg_path,
            Some(OutputFormat::Table),
            Some("pve04"),
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(
        err.to_string().contains("pvectl cluster ha groups"),
        "unexpected error: {err}"
    );

    unsafe { std::env::remove_var(env_name) };
}

#[tokio::test]
async fn test_multi_cluster_all_fanout_remaining_views() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ALL_REMAINING_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let cluster_status_body = json!({
        "data": [
            { "id": "cluster", "type": "cluster", "name": "homelab", "quorate": 1, "nodes": 2 },
            { "id": "node/pve01", "type": "node", "name": "pve01", "nodeid": 1, "online": 1, "local": 1, "ip": "10.0.0.1" },
            { "id": "node/pve03", "type": "node", "name": "pve03", "nodeid": 2, "online": 1, "local": 0, "ip": "10.0.0.3" }
        ]
    });
    let standalone_status_body = json!({
        "data": [
            { "id": "node/pve04", "type": "node", "name": "pve04", "online": 1, "local": 1, "ip": "10.0.0.4" }
        ]
    });

    async fn mount_read_mocks(srv: &MockServer, tag: &str, status_body: &serde_json::Value) {
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(status_body))
            .mount(srv)
            .await;

        let endpoints: Vec<(&str, serde_json::Value, u64)> = vec![
            (
                "/api2/json/cluster/ha/resources",
                json!([{ "sid": format!("ct:100-{tag}"), "type": "ct", "state": "started" }]),
                1,
            ),
            (
                "/api2/json/cluster/ha/groups",
                json!([{ "group": format!("grp-{tag}"), "nodes": "pve01" }]),
                2,
            ),
            (
                "/api2/json/pools",
                json!([{ "poolid": format!("pool-{tag}"), "comment": "c" }]),
                1,
            ),
            (
                "/api2/json/pools/prod",
                json!({ "poolid": "prod", "members": [{ "id": "lxc/100", "type": "lxc", "node": tag, "vmid": 100, "status": "running" }] }),
                1,
            ),
            (
                "/api2/json/cluster/mapping/pci",
                json!([{ "id": format!("gpu-{tag}"), "map": ["node=pve01,path=0000:01:00.0"] }]),
                1,
            ),
            (
                "/api2/json/cluster/mapping/usb",
                json!([{ "id": format!("zigbee-{tag}"), "map": ["node=pve01,id=1a86:7523"] }]),
                1,
            ),
            (
                "/api2/json/cluster/replication",
                json!([{ "id": format!("100-{tag}"), "guest": 100, "target": "pve03" }]),
                1,
            ),
            (
                "/api2/json/cluster/metrics/server",
                json!([{ "id": format!("influx-{tag}"), "type": "influxdb", "server": "10.0.0.9" }]),
                1,
            ),
            (
                "/api2/json/cluster/metrics/server/influx",
                json!({ "type": "influxdb", "server": format!("metrics-{tag}") }),
                1,
            ),
            (
                "/api2/json/cluster/options",
                json!({ "keyboard": "en-us", "tag": tag }),
                1,
            ),
            (
                "/api2/json/cluster/notifications/targets",
                json!([{ "name": format!("mail-{tag}"), "type": "sendmail" }]),
                1,
            ),
            (
                "/api2/json/cluster/notifications/matchers",
                json!([{ "name": format!("m-{tag}"), "mode": "all" }]),
                1,
            ),
            (
                "/api2/json/access/users",
                json!([{ "userid": format!("ops-{tag}@pve"), "enable": 1 }]),
                1,
            ),
            (
                "/api2/json/access/roles",
                json!([{ "roleid": format!("Role-{tag}"), "privs": "VM.Audit" }]),
                1,
            ),
            (
                "/api2/json/access/acl",
                json!([{ "path": "/", "type": "user", "ugid": format!("ops-{tag}@pve"), "roleid": "PVEAuditor", "propagate": 1 }]),
                1,
            ),
            (
                "/api2/json/access/users/root@pam/token",
                json!([{ "tokenid": format!("ci-{tag}"), "privsep": 0 }]),
                1,
            ),
            (
                "/api2/json/access/groups",
                json!([{ "groupid": format!("admins-{tag}") }]),
                1,
            ),
            (
                "/api2/json/access/domains",
                json!([{ "realm": format!("pam-{tag}"), "type": "pam" }]),
                1,
            ),
            (
                "/api2/json/cluster/sdn/zones",
                json!([{ "zone": format!("z-{tag}"), "type": "simple" }]),
                1,
            ),
            (
                "/api2/json/cluster/sdn/vnets",
                json!([{ "vnet": format!("v-{tag}"), "zone": format!("z-{tag}") }]),
                1,
            ),
        ];

        for (ep, data, expected) in endpoints {
            Mock::given(method("GET"))
                .and(path(ep))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
                .expect(expected)
                .mount(srv)
                .await;
        }
    }

    let pve01 = MockServer::start().await;
    let pve03 = MockServer::start().await;
    let pve04 = MockServer::start().await;

    // pve01 handles cluster "homelab"; pve03 is same cluster and must NOT receive list requests.
    mount_read_mocks(&pve01, "homelab", &cluster_status_body).await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&cluster_status_body))
        .mount(&pve03)
        .await;
    mount_read_mocks(&pve04, "pve04", &standalone_status_body).await;

    let tmp = tempfile::TempDir::new().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{u1}"
token_env = "{env_name}"

[[nodes]]
name = "pve03"
api_url = "{u3}"
token_env = "{env_name}"

[[nodes]]
name = "pve04"
api_url = "{u4}"
token_env = "{env_name}"
"#,
            u1 = pve01.uri(),
            u3 = pve03.uri(),
            u4 = pve04.uri(),
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_string_lossy().into_owned();

    // Helper: run CLI with JSON output and verify both clusters appear with "cluster" field.
    let json_cmds: Vec<Vec<&str>> = vec![
        vec!["cluster", "status", "--all"],
        vec!["cluster", "ha", "--all"],
        vec!["cluster", "ha", "groups", "--all"],
        vec!["cluster", "ha", "groups", "ls", "--all"],
        vec!["cluster", "pool", "--all"],
        vec!["cluster", "pool", "show", "prod", "--all"],
        vec!["cluster", "mapping", "pci", "--all"],
        vec!["cluster", "mapping", "usb", "ls", "--all"],
        vec!["cluster", "replication", "--all"],
        vec!["cluster", "metrics", "--all"],
        vec!["cluster", "metrics", "show", "influx", "--all"],
        vec!["cluster", "options", "--all"],
        vec!["cluster", "notifications", "targets", "--all"],
        vec!["cluster", "notifications", "matchers", "--all"],
        vec!["access", "users", "--all"],
        vec!["access", "roles", "--all"],
        vec!["access", "acls", "--all"],
        vec!["access", "token", "ls", "root@pam", "--all"],
        vec!["access", "groups", "--all"],
        vec!["access", "domains", "--all"],
        vec!["sdn", "zones", "--all"],
        vec!["sdn", "vnets", "--all"],
    ];

    for sub in &json_cmds {
        let mut argv = vec!["pvectl", "--config", &cfg_s, "-o", "json"];
        argv.extend_from_slice(sub);
        let cli = Cli::try_parse_from(&argv).unwrap();
        let mut out = Vec::new();
        pvectl::run(cli, &mut out).await.unwrap();
        let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        let arr = val
            .as_array()
            .unwrap_or_else(|| panic!("expected JSON array for {sub:?}: {val}"));
        let clusters: Vec<&str> = arr
            .iter()
            .filter_map(|item| item["cluster"].as_str())
            .collect();
        assert!(
            clusters.contains(&"homelab") && clusters.contains(&"pve04"),
            "missing clusters for {sub:?}: {val}"
        );
    }

    // Verify table/plain headers include CLUSTER for cluster status --all
    for fmt in ["plain", "table"] {
        let cli = Cli::try_parse_from([
            "pvectl", "--config", &cfg_s, "-o", fmt, "cluster", "status", "--all",
        ])
        .unwrap();
        let mut out = Vec::new();
        pvectl::run(cli, &mut out).await.unwrap();
        let text = String::from_utf8(out).unwrap();
        if fmt == "table" {
            assert!(
                text.contains("CLUSTER"),
                "missing CLUSTER header in {fmt}: {text}"
            );
        }
        assert!(
            text.contains("homelab") && text.contains("pve04"),
            "missing cluster names in {fmt}: {text}"
        );
    }

    // -n/--node combined with --all is rejected
    let conflict_cases: &[&[&str]] = &[
        &["cluster", "status", "--all"],
        &["cluster", "ha", "--all"],
        &["cluster", "pool", "--all"],
        &["cluster", "options", "--all"],
        &["access", "users", "--all"],
        &["sdn", "zones", "--all"],
    ];
    for sub in conflict_cases {
        let mut argv = vec!["pvectl", "--config", &cfg_s, "-n", "pve01"];
        argv.extend_from_slice(sub);
        let cli = Cli::try_parse_from(&argv).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(ref m) if m.contains("cannot specify both --node and --all")),
            "expected conflict error for {sub:?}, got {err:?}"
        );
    }

    // --all on write subcommands is rejected
    let write_cases: &[&[&str]] = &[
        &["cluster", "ha", "--all", "rm", "ct:100"],
        &["cluster", "pool", "--all", "rm", "prod"],
        &["cluster", "mapping", "--all", "pci", "rm", "gpu"],
        &["cluster", "replication", "--all", "rm", "100-0"],
        &["cluster", "metrics", "--all", "rm", "influx"],
        &["cluster", "options", "--all", "set", "--keyboard", "en-us"],
        &["cluster", "notifications", "--all", "test", "mail"],
        &["access", "users", "--all", "rm", "ops@pve"],
        &["access", "roles", "--all", "rm", "Role"],
        &["access", "groups", "--all", "rm", "admins"],
        &["access", "domains", "--all", "sync", "ldap"],
        &["sdn", "zones", "--all", "rm", "z1"],
        &["sdn", "vnets", "--all", "rm", "v1"],
    ];
    for sub in write_cases {
        let mut argv = vec!["pvectl", "--config", &cfg_s];
        argv.extend_from_slice(sub);
        let cli = Cli::try_parse_from(&argv).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(ref m) if m.contains("--all is only supported")),
            "expected --all rejection for {sub:?}, got {err:?}"
        );
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_firewall_ipset_rm_guard_and_force_referenced() {
    let env_name = "PVECTL_TEST_IPSET_RM_GUARD_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{url}"
token_env = "{env_name}"
"#,
            url = server.uri(),
        ),
    )
    .unwrap();

    // Missing --force/--yes fails locally with zero HTTP calls (even if --force-referenced is set).
    for force_referenced in [false, true] {
        let err = pvectl::run(
            sample_cli(
                Commands::Firewall(FirewallArgs {
                    command: FirewallCommands::Ipset(FirewallIpsetArgs {
                        all: false,
                        command: Some(FirewallIpsetCommands::Rm(FirewallIpsetRmArgs {
                            target: FirewallTargetArgs {
                                scope: Some(FirewallScope::Cluster),
                                guest: None,
                                guest_type: None,
                            },
                            name: "allowlist".into(),
                            force: false,
                            force_referenced,
                        })),
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(ref m) if m.contains("--force/--yes")),
            "expected confirmation guard error, got {err:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());

    // --force without --force-referenced must NOT send `force=1` to Proxmox.
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .and(query_param_is_missing("force"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Ipset(FirewallIpsetArgs {
                    all: false,
                    command: Some(FirewallIpsetCommands::Rm(FirewallIpsetRmArgs {
                        target: FirewallTargetArgs {
                            scope: Some(FirewallScope::Cluster),
                            guest: None,
                            guest_type: None,
                        },
                        name: "allowlist".into(),
                        force: true,
                        force_referenced: false,
                    })),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap();

    // --force with --force-referenced sends `force=1` to Proxmox.
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist-ref"))
        .and(query_param("force", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Ipset(FirewallIpsetArgs {
                    all: false,
                    command: Some(FirewallIpsetCommands::Rm(FirewallIpsetRmArgs {
                        target: FirewallTargetArgs {
                            scope: Some(FirewallScope::Cluster),
                            guest: None,
                            guest_type: None,
                        },
                        name: "allowlist-ref".into(),
                        force: true,
                        force_referenced: true,
                    })),
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap();

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_node_journal_since_until_and_empty_cursor_validation() {
    let env_name = "PVECTL_TEST_NODE_JOURNAL_VAL_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{url}"
token_env = "{env_name}"
"#,
            url = server.uri(),
        ),
    )
    .unwrap();

    let invalid_cases = [
        (
            NodeJournalArgs {
                node: Some("pve01".into()),
                since: Some("10m".into()),
                until: Some("1h".into()),
                ..Default::default()
            },
            "--since",
        ),
        (
            NodeJournalArgs {
                node: Some("pve01".into()),
                since: Some("1700003600".into()),
                until: Some("1700000000".into()),
                ..Default::default()
            },
            "--since",
        ),
        (
            NodeJournalArgs {
                node: Some("pve01".into()),
                startcursor: Some("".into()),
                ..Default::default()
            },
            "--startcursor",
        ),
        (
            NodeJournalArgs {
                node: Some("pve01".into()),
                startcursor: Some("   ".into()),
                ..Default::default()
            },
            "--startcursor",
        ),
        (
            NodeJournalArgs {
                node: Some("pve01".into()),
                endcursor: Some("".into()),
                ..Default::default()
            },
            "--endcursor",
        ),
        (
            NodeJournalArgs {
                node: Some("pve01".into()),
                endcursor: Some("   ".into()),
                ..Default::default()
            },
            "--endcursor",
        ),
    ];

    for (args, expected) in invalid_cases {
        let err = pvectl::run(
            sample_cli(
                Commands::Node(NodeArgs {
                    command: NodeCommands::Journal(args),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(ref m) if m.contains(expected)),
            "expected InvalidInput containing '{expected}', got {err:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());

    // Equal timestamps succeed.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/journal"))
        .and(query_param("since", "1700000000"))
        .and(query_param("until", "1700000000"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(1)
        .mount(&server)
        .await;
    pvectl::run(
        sample_cli(
            Commands::Node(NodeArgs {
                command: NodeCommands::Journal(NodeJournalArgs {
                    node: Some("pve01".into()),
                    since: Some("1700000000".into()),
                    until: Some("1700000000".into()),
                    ..Default::default()
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap();

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_cluster_rm_rejects_empty_ids() {
    let env_name = "PVECTL_TEST_CLUSTER_RM_EMPTY_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{url}"
token_env = "{env_name}"
"#,
            url = server.uri(),
        ),
    )
    .unwrap();

    for empty_id in ["", "   "] {
        let cases: Vec<(ClusterCommands, &str)> = vec![
            (
                ClusterCommands::Mapping(ClusterMappingArgs {
                    all: false,
                    kind: ClusterMappingKind::Pci(ClusterMappingKindArgs {
                        all: false,
                        command: Some(ClusterMappingCommands::Rm {
                            id: empty_id.into(),
                            force: false,
                        }),
                    }),
                }),
                "mapping id must not be empty",
            ),
            (
                ClusterCommands::Mapping(ClusterMappingArgs {
                    all: false,
                    kind: ClusterMappingKind::Usb(ClusterMappingKindArgs {
                        all: false,
                        command: Some(ClusterMappingCommands::Rm {
                            id: empty_id.into(),
                            force: false,
                        }),
                    }),
                }),
                "mapping id must not be empty",
            ),
            (
                ClusterCommands::BackupSchedule(ClusterBackupScheduleArgs {
                    all: false,
                    command: Some(ClusterBackupScheduleCommands::Rm {
                        id: empty_id.into(),
                        force: false,
                    }),
                }),
                "backup schedule id must not be empty",
            ),
            (
                ClusterCommands::Ha(ClusterHaArgs {
                    all: false,
                    command: Some(ClusterHaCommands::Rm {
                        sid: empty_id.into(),
                        force: false,
                    }),
                }),
                "HA resource SID must not be empty",
            ),
            (
                ClusterCommands::Pool(ClusterPoolArgs {
                    all: false,
                    command: Some(ClusterPoolCommands::Rm {
                        poolid: empty_id.into(),
                        force: false,
                    }),
                }),
                "poolid must not be empty",
            ),
            (
                ClusterCommands::Replication(ClusterReplicationArgs {
                    all: false,
                    command: Some(ClusterReplicationCommands::Rm {
                        id: empty_id.into(),
                        force: false,
                        force_remove: false,
                        keep: false,
                    }),
                }),
                "replication job id must not be empty",
            ),
            (
                ClusterCommands::Metrics(ClusterMetricsArgs {
                    all: false,
                    command: Some(ClusterMetricsCommands::Rm {
                        id: empty_id.into(),
                        force: false,
                    }),
                }),
                "metric server id must not be empty",
            ),
        ];

        for (cmd, expected) in cases {
            let err = pvectl::run(
                sample_cli(
                    Commands::Cluster(ClusterArgs { command: cmd }),
                    cfg_path.clone(),
                    Some(OutputFormat::Json),
                    None,
                ),
                &mut Vec::new(),
            )
            .await
            .unwrap_err();
            assert!(
                matches!(err, PvectlError::InvalidInput(ref m) if m == expected),
                "expected '{expected}' for id {empty_id:?}, got {err:?}"
            );
        }
    }
    assert!(server.received_requests().await.unwrap().is_empty());

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_firewall_log_command_tail_first_and_help_text() {
    use clap::CommandFactory;

    // Verify help text matches conflict-rejection behavior.
    let mut cmd = Cli::command();
    let fw = cmd.find_subcommand_mut("firewall").unwrap();
    let log = fw.find_subcommand_mut("log").unwrap();
    let help = log.render_help().to_string();
    assert!(
        !help.contains("overrides default node"),
        "stale help text still present:\n{help}"
    );
    assert!(
        help.contains("-n/--node") && help.contains("conflicts"),
        "expected updated help text mentioning -n/--node and conflicts:\n{help}"
    );

    let env_name = "PVECTL_TEST_FW_LOG_TAIL_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "2"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 10,
            "data": [{ "n": 1, "t": "oldest" }]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "2"))
        .and(query_param("start", "8"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 10,
            "data": [
                { "n": 9, "t": "latest 9" },
                { "n": 10, "t": "latest 10" }
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{url}"
token_env = "{env_name}"
"#,
            url = server.uri(),
        ),
    )
    .unwrap();

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Firewall(FirewallArgs {
                command: FirewallCommands::Log(FirewallLogArgs {
                    node: Some("pve01".into()),
                    all: false,
                    limit: 2,
                    start: None,
                    since: None,
                    until: None,
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 2);
    assert_eq!(parsed[0]["n"], 9);
    assert_eq!(parsed[1]["t"], "latest 10");

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_storage_rm_def_requires_force() {
    let env_name = "PVECTL_TEST_STORAGE_RM_DEF_GUARD_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{url}"
token_env = "{env_name}"
"#,
            url = server.uri(),
        ),
    )
    .unwrap();

    // Missing --force/--yes fails locally with zero HTTP calls.
    let err = pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::RmDef {
                    storage: "nfs-bak".into(),
                    force: false,
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, PvectlError::InvalidInput(ref m) if m.contains("--force/--yes")),
        "expected confirmation guard error, got {err:?}"
    );
    assert!(server.received_requests().await.unwrap().is_empty());

    // With --force, sends DELETE /storage/nfs-bak.
    Mock::given(method("DELETE"))
        .and(path("/api2/json/storage/nfs-bak"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;
    pvectl::run(
        sample_cli(
            Commands::Storage(StorageArgs {
                content: None,
                active: false,
                command: Some(StorageCommands::RmDef {
                    storage: "nfs-bak".into(),
                    force: true,
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap();

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_firewall_all_fanout_and_log_partial_failure() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_FW_ALL_FANOUT_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let c1 = MockServer::start().await;
    let c2 = MockServer::start().await;

    for (srv, cname, node, rule_c, alias_c, group_c, gr_c, opt_pol, ipset_c, entry_cidr) in [
        (
            &c1,
            "alpha",
            "pve-a1",
            "alpha-rule",
            "alpha-net",
            "alpha-grp",
            "alpha-gr",
            "DROP",
            "alpha-set",
            "10.1.0.0/16",
        ),
        (
            &c2,
            "beta",
            "pve-b1",
            "beta-rule",
            "beta-net",
            "beta-grp",
            "beta-gr",
            "REJECT",
            "beta-set",
            "10.2.0.0/16",
        ),
    ] {
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [
                    { "id": "cluster", "type": "cluster", "name": cname, "quorate": 1, "nodes": 1 },
                    { "id": format!("node/{node}"), "type": "node", "name": node, "nodeid": 1, "online": 1, "local": 1 }
                ]
            })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/firewall/rules"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "pos": 0, "type": "in", "action": "ACCEPT", "enable": 1, "comment": rule_c }]
            })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/firewall/aliases"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "name": alias_c, "cidr": entry_cidr }]
            })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/firewall/groups"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "group": group_c, "comment": cname }]
            })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/firewall/groups/web"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "pos": 0, "type": "in", "action": "ACCEPT", "dport": "443", "comment": gr_c }]
            })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/firewall/options"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "enable": 1, "policy_in": opt_pol }
            })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/firewall/ipset"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "name": ipset_c, "comment": cname }]
            })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/firewall/ipset/nets"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "cidr": entry_cidr, "nomatch": 0 }]
            })))
            .mount(srv)
            .await;
    }

    // Firewall log partial failure: c1 succeeds, c2 returns 500.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve-a1/firewall/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "n": 1, "t": "alpha fw log" }]
        })))
        .mount(&c1)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve-b1/firewall/log"))
        .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
        .mount(&c2)
        .await;

    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    let cfg_s = cfg_path.to_str().unwrap().to_string();
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve-a1"
api_url = "{u1}"
token_env = "{env_name}"

[[nodes]]
name = "pve-b1"
api_url = "{u2}"
token_env = "{env_name}"
"#,
            u1 = c1.uri(),
            u2 = c2.uri(),
        ),
    )
    .unwrap();

    // All 7 cluster-scoped firewall reads return merged alpha + beta rows with cluster field in JSON.
    let all_cases: &[(&[&str], &str, &str)] = &[
        (
            &["firewall", "rules", "ls", "--all"],
            "comment",
            "alpha-rule",
        ),
        (&["firewall", "aliases", "ls", "--all"], "name", "alpha-net"),
        (&["firewall", "groups", "ls", "--all"], "group", "alpha-grp"),
        (
            &["firewall", "groups", "rules", "web", "ls", "--all"],
            "comment",
            "alpha-gr",
        ),
        (
            &["firewall", "options", "get", "--all"],
            "policy_in",
            "DROP",
        ),
        (&["firewall", "ipset", "ls", "--all"], "name", "alpha-set"),
        (
            &["firewall", "ipset", "entries", "nets", "--all"],
            "cidr",
            "10.1.0.0/16",
        ),
    ];
    for (sub, field, expected_alpha) in all_cases {
        let mut argv = vec!["pvectl", "--config", &cfg_s, "-o", "json"];
        argv.extend_from_slice(sub);
        let cli = Cli::try_parse_from(&argv).unwrap();
        let mut out = Vec::new();
        pvectl::run(cli, &mut out).await.unwrap();
        let arr: serde_json::Value = serde_json::from_slice(&out).unwrap();
        let items = arr.as_array().expect("expected JSON array for --all");
        assert_eq!(items.len(), 2, "expected 2 merged entries for {sub:?}");
        assert!(
            items
                .iter()
                .any(|v| v["cluster"] == "alpha" && v[*field] == *expected_alpha),
            "missing alpha entry in {items:?} for {sub:?}"
        );
        assert!(
            items.iter().any(|v| v["cluster"] == "beta"),
            "missing beta entry in {items:?} for {sub:?}"
        );

        // Table output includes CLUSTER as first column (may wrap in narrow terminals).
        let mut targv = vec!["pvectl", "--config", &cfg_s, "-o", "table"];
        targv.extend_from_slice(sub);
        let tcli = Cli::try_parse_from(&targv).unwrap();
        let mut tout = Vec::new();
        pvectl::run(tcli, &mut tout).await.unwrap();
        let table = String::from_utf8(tout).unwrap();
        let first_header: String = table
            .lines()
            .take_while(|l| !l.starts_with('╞'))
            .filter(|l| l.starts_with('│'))
            .filter_map(|l| l.split('┆').next())
            .map(|cell| cell.trim_matches(|c: char| c == '│' || c.is_whitespace()))
            .collect();
        assert_eq!(
            first_header, "CLUSTER",
            "expected CLUSTER first column for {sub:?}:\n{table}"
        );
    }

    // Conflict rejections: --all with -n/--node, --scope node, --guest, and write subcommands.
    let bad_cases: &[&[&str]] = &[
        &["-n", "pve-a1", "firewall", "rules", "ls", "--all"],
        &["firewall", "rules", "ls", "--all", "--scope", "node"],
        &["firewall", "rules", "ls", "--all", "--guest", "101"],
        &["firewall", "aliases", "ls", "--all", "--guest", "101"],
        &["firewall", "options", "get", "--all", "--scope", "node"],
        &["firewall", "ipset", "ls", "--all", "--guest", "101"],
        &[
            "firewall", "ipset", "entries", "nets", "--all", "--guest", "101",
        ],
        &[
            "firewall",
            "rules",
            "--all",
            "add",
            "--direction",
            "in",
            "--action",
            "ACCEPT",
        ],
        &["firewall", "aliases", "--all", "rm", "lan"],
        &["firewall", "groups", "--all", "rm", "web"],
        &["firewall", "groups", "rules", "web", "--all", "rm", "0"],
        &["firewall", "options", "--all", "set", "--enable", "true"],
        &["firewall", "ipset", "--all", "rm", "nets", "--yes"],
    ];
    for sub in bad_cases {
        let mut argv = vec!["pvectl", "--config", &cfg_s];
        argv.extend_from_slice(sub);
        let cli = Cli::try_parse_from(&argv).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(_)),
            "expected InvalidInput for {sub:?}, got {err:?}"
        );
    }

    // Firewall log partial failure succeeds with pve-a1 lines while warning on pve-b1.
    let cli = Cli::try_parse_from([
        "pvectl", "--config", &cfg_s, "-o", "json", "firewall", "log",
    ])
    .unwrap();
    let mut out = Vec::new();
    pvectl::run(cli, &mut out).await.unwrap();
    let logs: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(logs.as_array().unwrap().len(), 1);
    assert_eq!(logs[0]["node"], "pve-a1");
    assert_eq!(logs[0]["t"], "alpha fw log");

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_destructive_rm_commands_require_force_guard_with_zero_http_calls() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ALL_RM_GUARD_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{url}"
token_env = "{env_name}"
"#,
            url = server.uri(),
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    let rm_cases: &[&[&str]] = &[
        &["node", "net", "rm", "vmbr1"],
        &["cluster", "mapping", "pci", "rm", "gpu"],
        &["cluster", "mapping", "usb", "rm", "zigbee"],
        &["cluster", "backup-schedule", "rm", "backup-1"],
        &["cluster", "ha", "rm", "vm:100"],
        &["cluster", "ha", "rules", "rm", "pin-prod"],
        &["snap", "del", "101", "pre"],
        &["snap", "rollback", "101", "pre"],
        &["vm", "reset", "201"],
        &["node", "net", "revert", "pve01"],
        &["auth", "rm", "pve01"],
        &["cluster", "pool", "rm", "prod"],
        &["cluster", "replication", "rm", "100-0"],
        &["cluster", "metrics", "rm", "influx1"],
        &["ct", "mount", "rm", "101", "mp0"],
        &["ct", "net", "rm", "101", "net1"],
        &["vm", "net", "rm", "201", "net1"],
        &["vm", "disk", "rm", "201", "scsi1"],
        &["vm", "pci", "rm", "201", "hostpci0"],
        &["vm", "usb", "rm", "201", "usb0"],
        &["firewall", "rules", "rm", "0"],
        &["firewall", "aliases", "rm", "lan"],
        &["firewall", "groups", "rm", "web"],
        &["firewall", "groups", "rules", "web", "rm", "0"],
        &["firewall", "ipset", "rm-entry", "allowlist", "10.0.0.0/24"],
        &["sdn", "zones", "rm", "z1"],
        &["sdn", "vnets", "rm", "vn1"],
        &["access", "users", "rm", "alice@pve"],
        &["access", "roles", "rm", "AuditorPlus"],
        &["access", "groups", "rm", "admins"],
        &["access", "token", "rm", "alice@pve", "ci"],
    ];

    for sub in rm_cases {
        let mut argv = vec!["pvectl", "--config", cfg_s];
        argv.extend_from_slice(sub);
        let cli = Cli::try_parse_from(&argv).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(ref m) if m.contains("requires --force/--yes")),
            "expected confirmation guard error for {sub:?}, got {err:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_cluster_replication_rm_guard_and_force_remove() {
    let env_name = "PVECTL_TEST_REPL_RM_GUARD_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{url}"
token_env = "{env_name}"
"#,
            url = server.uri(),
        ),
    )
    .unwrap();

    // Missing --force/--yes fails locally with zero HTTP calls (even if --force-remove is set).
    for force_remove in [false, true] {
        let err = pvectl::run(
            sample_cli(
                Commands::Cluster(ClusterArgs {
                    command: ClusterCommands::Replication(ClusterReplicationArgs {
                        all: false,
                        command: Some(ClusterReplicationCommands::Rm {
                            id: "100-0".into(),
                            force: false,
                            force_remove,
                            keep: false,
                        }),
                    }),
                }),
                cfg_path.clone(),
                Some(OutputFormat::Json),
                None,
            ),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(ref m) if m.contains("--force/--yes")),
            "expected confirmation guard error, got {err:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());

    // --force without --force-remove must NOT send `force=1` to Proxmox.
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/replication/100-0"))
        .and(query_param_is_missing("force"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Replication(ClusterReplicationArgs {
                    all: false,
                    command: Some(ClusterReplicationCommands::Rm {
                        id: "100-0".into(),
                        force: true,
                        force_remove: false,
                        keep: false,
                    }),
                }),
            }),
            cfg_path.clone(),
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap();

    // --force with --force-remove sends `force=1` to Proxmox.
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/replication/101-0"))
        .and(query_param("force", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;
    pvectl::run(
        sample_cli(
            Commands::Cluster(ClusterArgs {
                command: ClusterCommands::Replication(ClusterReplicationArgs {
                    all: false,
                    command: Some(ClusterReplicationCommands::Rm {
                        id: "101-0".into(),
                        force: true,
                        force_remove: true,
                        keep: false,
                    }),
                }),
            }),
            cfg_path,
            Some(OutputFormat::Json),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap();

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_firewall_log_and_node_journal_accept_0s_and_now() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ZERO_UNTIL_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let tmp = tempdir().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    std::fs::write(
        &cfg_path,
        format!(
            r#"
[[nodes]]
name = "pve01"
api_url = "{url}"
token_env = "{env_name}"
"#,
            url = server.uri(),
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "n": 1, "t": "fw entry" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": ["journal line"]
        })))
        .mount(&server)
        .await;

    for until_val in ["0s", "now"] {
        for sub in [
            vec![
                "pvectl", "--config", cfg_s, "-o", "json", "firewall", "log", "pve01", "--since",
                "1h", "--until", until_val, "--limit", "3",
            ],
            vec![
                "pvectl", "--config", cfg_s, "-o", "json", "node", "journal", "pve01", "--since",
                "1h", "--until", until_val,
            ],
        ] {
            let cli = Cli::try_parse_from(&sub).unwrap();
            pvectl::run(cli, &mut Vec::new()).await.unwrap();
        }
    }

    let reqs = server.received_requests().await.unwrap();
    assert_eq!(reqs.len(), 4);
    for req in reqs {
        let pairs: std::collections::HashMap<_, _> = req.url.query_pairs().into_owned().collect();
        let since: i64 = pairs
            .get("since")
            .expect("missing since query param")
            .parse()
            .unwrap();
        let until: i64 = pairs
            .get("until")
            .expect("missing until query param")
            .parse()
            .unwrap();
        assert!(
            since < until,
            "expected since ({since}) < until ({until}) for {}",
            req.url
        );
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_logs_accepts_0s_and_now_since() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_LOGS_ZERO_NOW_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);
    let cfg_s = cfg_path.to_str().unwrap();

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{ "n": 1, "t": "log entry" }]
        })))
        .mount(&server)
        .await;

    for since_val in ["0s", "now"] {
        let cli = Cli::try_parse_from([
            "pvectl", "--config", cfg_s, "-n", "pve04", "-o", "json", "logs", "--since", since_val,
        ])
        .unwrap();
        pvectl::run(cli, &mut Vec::new()).await.unwrap();
    }

    let reqs = server.received_requests().await.unwrap();
    assert_eq!(reqs.len(), 2);
    for req in reqs {
        let pairs: std::collections::HashMap<_, _> = req.url.query_pairs().into_owned().collect();
        let since = pairs.get("since").expect("missing since query param");
        assert!(
            chrono::NaiveDateTime::parse_from_str(since, "%Y-%m-%d %H:%M:%S").is_ok(),
            "unexpected since format: {since}"
        );
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_logs_no_entries_sentinel_renders_empty() {
    let dir = tempdir().unwrap();
    let server = MockServer::start().await;
    let env_name = "PVECTL_TEST_LOGS_NO_ENTRIES_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=tok123") };
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "table", false);

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{ "n": 1, "t": "-- No entries --" }]
        })))
        .mount(&server)
        .await;

    let cmd = || {
        Commands::Logs(LogsArgs {
            level: None,
            service: None,
            limit: 50,
            since: Some("2099-01-01".into()),
            until: None,
        })
    };

    let mut table_out = Vec::new();
    pvectl::run(
        sample_cli(
            cmd(),
            cfg_path.clone(),
            Some(OutputFormat::Table),
            Some("pve04"),
        ),
        &mut table_out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(table_out).unwrap(), "(none)\n");

    let mut json_out = Vec::new();
    pvectl::run(
        sample_cli(cmd(), cfg_path, Some(OutputFormat::Json), Some("pve04")),
        &mut json_out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
    assert_eq!(parsed, json!([]));

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_node_journal_empty_windows_and_pve9_error() {
    let dir = tempdir().unwrap();
    let env_name = "PVECTL_TEST_NODE_JOURNAL_EMPTY_ERR_TOK";
    unsafe { std::env::set_var(env_name, "root@pam!pvectl=tok123") };

    // 1. PVE 8 truncated empty window -> (none) / empty entries
    let s_pve8 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"data\":["))
        .mount(&s_pve8)
        .await;
    let cfg_pve8 = write_cfg(dir.path(), &s_pve8.uri(), env_name, "table", false);
    let journal_cmd = |cursor: Option<&str>| {
        Commands::Node(NodeArgs {
            command: NodeCommands::Journal(NodeJournalArgs {
                node: Some("pve04".into()),
                all: false,
                lastentries: None,
                since: if cursor.is_none() {
                    Some("2099-01-01".into())
                } else {
                    None
                },
                until: None,
                startcursor: cursor.map(str::to_string),
                endcursor: None,
            }),
        })
    };

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(journal_cmd(None), cfg_pve8, Some(OutputFormat::Table), None),
        &mut out,
    )
    .await
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "(none)\n");

    // 2. PVE 9 future window -> empty JSON entries
    let s_future = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [],
            "error": "Failed to get cursor: Cannot assign requested address\n",
            "success": 0
        })))
        .mount(&s_future)
        .await;
    let cfg_future = write_cfg(dir.path(), &s_future.uri(), env_name, "json", false);
    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            journal_cmd(None),
            cfg_future,
            Some(OutputFormat::Json),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed[0]["node"], "pve04");
    assert_eq!(parsed[0]["entries"], json!([]));

    // 3. PVE 9 invalid cursor -> PvectlError::Api { status: 200, .. }
    let s_err = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [],
            "error": "Failed to seek to begin/cursor: Invalid argument\n",
            "success": 0
        })))
        .mount(&s_err)
        .await;
    let cfg_err = write_cfg(dir.path(), &s_err.uri(), env_name, "table", false);
    let err = pvectl::run(
        sample_cli(
            journal_cmd(Some("invalid-cursor-xyz")),
            cfg_err,
            Some(OutputFormat::Table),
            None,
        ),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert_eq!(err.exit_code(), 1);
    assert!(matches!(err, PvectlError::Api { status: 200, .. }));

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_logs_until_support_and_validation() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_LOGS_UNTIL_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);
    let cfg_s = cfg_path.to_str().unwrap();

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{ "n": 1, "t": "log entry" }]
        })))
        .mount(&server)
        .await;

    // 1. --since > --until fails with zero HTTP requests
    let bad_cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve04", "logs", "--since", "1h", "--until", "2h",
    ])
    .unwrap();
    let err = pvectl::run(bad_cli, &mut Vec::new()).await.unwrap_err();
    assert!(
        matches!(err, PvectlError::InvalidInput(ref m) if m.contains("--since must not be after --until"))
    );
    assert!(server.received_requests().await.unwrap().is_empty());

    // 2. --since 2h --until 1h sends both query params
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve04", "-o", "json", "logs", "--since", "2h",
        "--until", "1h",
    ])
    .unwrap();
    pvectl::run(cli, &mut Vec::new()).await.unwrap();

    // 3. --since 0s --until now sends both query params
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve04", "-o", "json", "logs", "--since", "0s",
        "--until", "now",
    ])
    .unwrap();
    pvectl::run(cli, &mut Vec::new()).await.unwrap();

    // 4. --since all --until 2026-12-05 omits since and sends only until
    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_s,
        "-n",
        "pve04",
        "-o",
        "json",
        "logs",
        "--since",
        "all",
        "--until",
        "2026-12-05",
    ])
    .unwrap();
    pvectl::run(cli, &mut Vec::new()).await.unwrap();

    let reqs = server.received_requests().await.unwrap();
    assert_eq!(reqs.len(), 3);
    let q0: std::collections::HashMap<_, _> = reqs[0].url.query_pairs().into_owned().collect();
    assert!(q0.contains_key("since") && q0.contains_key("until"));
    let q1: std::collections::HashMap<_, _> = reqs[1].url.query_pairs().into_owned().collect();
    assert!(q1.contains_key("since") && q1.contains_key("until"));
    let q2: std::collections::HashMap<_, _> = reqs[2].url.query_pairs().into_owned().collect();
    assert!(!q2.contains_key("since"));
    assert_eq!(q2.get("until").map(String::as_str), Some("2026-12-05"));

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_cluster_ha_rules_crud_and_pve8_guidance() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_HA_RULES_CRUD_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let pve9 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "type": "cluster", "name": "prod", "quorate": 1 }]
        })))
        .mount(&pve9)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/ha/rules"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(2)
        .mount(&pve9)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/ha/rules/pin-prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&pve9)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/ha/rules/pin-prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&pve9)
        .await;

    let pve8 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "type": "node", "name": "pve04" }]
        })))
        .mount(&pve8)
        .await;
    for m in ["POST", "PUT", "DELETE"] {
        Mock::given(method(m))
            .and(wiremock::matchers::path_regex(
                "^/api2/json/cluster/ha/rules",
            ))
            .respond_with(ResponseTemplate::new(501).set_body_json(json!({
                "data": null,
                "message": "not implemented\n"
            })))
            .mount(&pve8)
            .await;
    }

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{pve9}"
token_env = "{env_name}"

[[nodes]]
name = "pve04"
api_url = "{pve8}"
token_env = "{env_name}"
"#,
            pve9 = pve9.uri(),
            pve8 = pve8.uri(),
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    // Mixed cluster/standalone mutating call without -n must fail
    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_s,
        "cluster",
        "ha",
        "rules",
        "add",
        "pin-prod",
        "--type",
        "node-affinity",
        "--resources",
        "vm:100",
        "--nodes",
        "pve01:2",
    ])
    .unwrap();
    let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
    assert!(matches!(err, PvectlError::InvalidInput(_)));

    // Validation errors for missing type-specific fields
    for bad_args in [
        vec![
            "pvectl",
            "--config",
            cfg_s,
            "-n",
            "pve01",
            "cluster",
            "ha",
            "rules",
            "add",
            "r1",
            "--type",
            "node-affinity",
            "--resources",
            "vm:100",
        ],
        vec![
            "pvectl",
            "--config",
            cfg_s,
            "-n",
            "pve01",
            "cluster",
            "ha",
            "rules",
            "add",
            "r2",
            "--type",
            "resource-affinity",
            "--resources",
            "vm:100,vm:101",
        ],
        vec![
            "pvectl",
            "--config",
            cfg_s,
            "-n",
            "pve01",
            "cluster",
            "ha",
            "rules",
            "update",
            "r1",
            "--type",
            "node-affinity",
        ],
    ] {
        let cli = Cli::try_parse_from(bad_args).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }

    // Add node-affinity & resource-affinity
    let mut out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_s,
        "-n",
        "pve01",
        "cluster",
        "ha",
        "rules",
        "add",
        "pin-prod",
        "--type",
        "node-affinity",
        "--resources",
        "vm:100",
        "--nodes",
        "pve01:2,pve02:1",
        "--strict",
        "true",
        "--disable",
        "false",
        "--comment",
        "prod pin",
        "--extra",
        "foo=bar",
    ])
    .unwrap();
    pvectl::run(cli, &mut out).await.unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("\"action\": \"added\""));

    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_s,
        "-n",
        "pve01",
        "cluster",
        "ha",
        "rules",
        "add",
        "keep-apart",
        "--type",
        "resource-affinity",
        "--resources",
        "vm:100,vm:101",
        "--affinity",
        "negative",
    ])
    .unwrap();
    pvectl::run(cli, &mut Vec::new()).await.unwrap();

    // Update
    let mut out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_s,
        "-n",
        "pve01",
        "cluster",
        "ha",
        "rules",
        "update",
        "pin-prod",
        "--type",
        "node-affinity",
        "--comment",
        "updated",
        "--delete",
        "strict",
    ])
    .unwrap();
    pvectl::run(cli, &mut out).await.unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("\"action\": \"updated\""));

    // Rm with --force
    let mut out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve01", "cluster", "ha", "rules", "rm", "pin-prod",
        "--force",
    ])
    .unwrap();
    pvectl::run(cli, &mut out).await.unwrap();
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("\"action\": \"deleted\""));

    // PVE 8 HTTP 501 guidance for add/update/rm
    for argv in [
        vec![
            "pvectl",
            "--config",
            cfg_s,
            "-n",
            "pve04",
            "cluster",
            "ha",
            "rules",
            "add",
            "pin-prod",
            "--type",
            "node-affinity",
            "--resources",
            "vm:100",
            "--nodes",
            "pve04:1",
        ],
        vec![
            "pvectl",
            "--config",
            cfg_s,
            "-n",
            "pve04",
            "cluster",
            "ha",
            "rules",
            "update",
            "pin-prod",
            "--type",
            "node-affinity",
            "--comment",
            "x",
        ],
        vec![
            "pvectl", "--config", cfg_s, "-n", "pve04", "cluster", "ha", "rules", "rm", "pin-prod",
            "--yes",
        ],
    ] {
        let cli = Cli::try_parse_from(argv).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            matches!(err, PvectlError::Other(ref m) if m.contains("requires Proxmox VE 9+") && m.contains("cluster ha groups")),
            "unexpected error: {err:?}"
        );
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_node_journal_multinode_fanout_and_validation() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_NODE_JOURNAL_FANOUT_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=secret");
    }

    let c1 =
        "s=0123456789abcdef0123456789abcdef;i=1a2b;b=fedcba9876543210fedcba9876543210;m=1;t=2;x=3";
    let c2 =
        "s=0123456789abcdef0123456789abcdef;i=1a2c;b=fedcba9876543210fedcba9876543210;m=4;t=5;x=6";
    let d1 =
        "s=1123456789abcdef0123456789abcdef;i=2a2b;b=fedcba9876543210fedcba9876543210;m=1;t=2;x=3";
    let d2 =
        "s=1123456789abcdef0123456789abcdef;i=2a2d;b=fedcba9876543210fedcba9876543210;m=4;t=5;x=6";

    let s1 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [c1, "pve01 line 1", c2]
        })))
        .mount(&s1)
        .await;

    let s2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve02/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [d1, "pve02 line 1", "pve02 line 2", d2]
        })))
        .mount(&s2)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "table"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{s1}"
token_env = "{env_name}"

[[nodes]]
name = "pve02"
api_url = "{s2}"
token_env = "{env_name}"
"#,
            s1 = s1.uri(),
            s2 = s2.uri(),
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    // 1. Omitted node fans out across all configured nodes (table includes NODE column)
    let mut table_out = Vec::new();
    let cli = Cli::try_parse_from(["pvectl", "--config", cfg_s, "node", "journal"]).unwrap();
    pvectl::run(cli, &mut table_out).await.unwrap();
    let table_text = String::from_utf8(table_out).unwrap();
    assert!(table_text.contains("NODE"));
    assert!(table_text.contains("pve01 line 1"));
    assert!(table_text.contains("pve02 line 2"));

    // 2. --all JSON output returns per-node array
    let mut json_out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-o", "json", "node", "journal", "--all",
    ])
    .unwrap();
    pvectl::run(cli, &mut json_out).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
    let arr = parsed.as_array().expect("expected JSON array for fan-out");
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["node"], "pve01");
    assert_eq!(arr[0]["entries"], json!(["pve01 line 1"]));
    assert_eq!(arr[1]["node"], "pve02");
    assert_eq!(arr[1]["entries"], json!(["pve02 line 1", "pve02 line 2"]));

    // 3. Single-node -n pve01 uses consistent array JSON schema and NODE column in table output
    let mut single_out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-o", "json", "-n", "pve01", "node", "journal",
    ])
    .unwrap();
    pvectl::run(cli, &mut single_out).await.unwrap();
    let single: serde_json::Value = serde_json::from_slice(&single_out).unwrap();
    let single_arr = single
        .as_array()
        .expect("expected JSON array for single-node");
    assert_eq!(single_arr.len(), 1);
    assert_eq!(single_arr[0]["node"], "pve01");
    assert_eq!(single_arr[0]["entries"], json!(["pve01 line 1"]));

    let mut single_table_out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-o", "table", "-n", "pve01", "node", "journal",
    ])
    .unwrap();
    pvectl::run(cli, &mut single_table_out).await.unwrap();
    let single_table = String::from_utf8(single_table_out).unwrap();
    assert!(single_table.contains("NODE"));
    assert!(single_table.contains("pve01 line 1"));

    // 4. Reject --startcursor/--endcursor in fan-out and --all with -n/positional node
    for bad in [
        vec![
            "pvectl",
            "--config",
            cfg_s,
            "node",
            "journal",
            "--startcursor",
            "s=abc",
        ],
        vec![
            "pvectl",
            "--config",
            cfg_s,
            "node",
            "journal",
            "--endcursor",
            "s=def",
        ],
        vec![
            "pvectl", "--config", cfg_s, "-n", "pve01", "node", "journal", "--all",
        ],
        vec![
            "pvectl", "--config", cfg_s, "node", "journal", "pve01", "--all",
        ],
    ] {
        let cli = Cli::try_parse_from(bad).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }

    // 5. Partial failure warns and succeeds with surviving node
    let s_fail = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve02/journal"))
        .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
        .mount(&s_fail)
        .await;
    let partial_cfg = dir.path().join("partial.toml");
    fs::write(
        &partial_cfg,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{s1}"
token_env = "{env_name}"

[[nodes]]
name = "pve02"
api_url = "{s_fail}"
token_env = "{env_name}"
"#,
            s1 = s1.uri(),
            s_fail = s_fail.uri(),
        ),
    )
    .unwrap();
    let mut partial_out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        partial_cfg.to_str().unwrap(),
        "node",
        "journal",
    ])
    .unwrap();
    pvectl::run(cli, &mut partial_out).await.unwrap();
    let partial: serde_json::Value = serde_json::from_slice(&partial_out).unwrap();
    let arr = partial.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["node"], "pve01");

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_112_partial_node_failure_with_empty_reachable_results() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_112_TOK";
    unsafe {
        std::env::set_var(env_name, "PVEAPIToken=root@pam!pvectl=tok123");
    }

    let ok_srv = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/syslog"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 0,
            "data": []
        })))
        .mount(&ok_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/tasks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&ok_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&ok_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&ok_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&ok_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&ok_srv)
        .await;

    let fail_srv = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
        .mount(&fail_srv)
        .await;

    let dir = tempdir().unwrap();
    let write_pair = |name: &str, u1: &str, u2: &str| {
        let p = dir.path().join(name);
        fs::write(
            &p,
            format!(
                r#"[defaults]
output = "table"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{u1}"
token_env = "{env_name}"

[[nodes]]
name = "pve02"
api_url = "{u2}"
token_env = "{env_name}"
"#
            ),
        )
        .unwrap();
        p
    };

    let partial_cfg = write_pair("partial.toml", &ok_srv.uri(), &fail_srv.uri());
    let partial_s = partial_cfg.to_str().unwrap();

    for argv in [
        vec!["pvectl", "--config", partial_s, "logs", "--level", "err"],
        vec!["pvectl", "--config", partial_s, "tasks", "--errors"],
        vec!["pvectl", "--config", partial_s, "templates", "ls"],
        vec!["pvectl", "--config", partial_s, "ls"],
    ] {
        let mut table_out = Vec::new();
        let cli = Cli::try_parse_from(&argv).unwrap();
        pvectl::run(cli, &mut table_out)
            .await
            .unwrap_or_else(|e| panic!("expected Ok for {argv:?}, got {e}"));
        assert_eq!(
            String::from_utf8(table_out).unwrap(),
            "(none)\n",
            "table output for {argv:?}"
        );

        let mut json_argv = argv.clone();
        json_argv.insert(3, "-o");
        json_argv.insert(4, "json");
        let mut json_out = Vec::new();
        let cli = Cli::try_parse_from(&json_argv).unwrap();
        pvectl::run(cli, &mut json_out)
            .await
            .unwrap_or_else(|e| panic!("expected Ok for {json_argv:?}, got {e}"));
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&json_out).unwrap(),
            json!([]),
            "json output for {json_argv:?}"
        );
    }

    let all_fail_cfg = write_pair("all_fail.toml", &fail_srv.uri(), &fail_srv.uri());
    let all_fail_s = all_fail_cfg.to_str().unwrap();
    for argv in [
        vec!["pvectl", "--config", all_fail_s, "logs", "--level", "err"],
        vec!["pvectl", "--config", all_fail_s, "tasks", "--errors"],
        vec!["pvectl", "--config", all_fail_s, "templates", "ls"],
        vec!["pvectl", "--config", all_fail_s, "ls"],
    ] {
        let cli = Cli::try_parse_from(&argv).unwrap();
        assert!(
            pvectl::run(cli, &mut Vec::new()).await.is_err(),
            "expected Err when all nodes fail for {argv:?}"
        );
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_113_logs_forwards_service_and_rejects_empty() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_113_TOK";
    unsafe {
        std::env::set_var(env_name, "PVEAPIToken=root@pam!pvectl=tok123");
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "10"))
        .and(query_param("service", "ssh.service"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [
                {"n": 1, "t": "Dec 22 09:00:00 pve04 sshd[123]: Accepted publickey"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);
    let cfg_s = cfg_path.to_str().unwrap();

    // Unit name `ssh.service` differs from syslog tag `sshd[123]` — must NOT be dropped client-side.
    let mut out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_s,
        "-n",
        "pve04",
        "-o",
        "json",
        "logs",
        "--service",
        "ssh.service",
        "--limit",
        "10",
    ])
    .unwrap();
    pvectl::run(cli, &mut out).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let arr = parsed.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert!(arr[0]["t"].as_str().unwrap().contains("sshd[123]"));

    // Empty/whitespace --service fails fast with zero HTTP requests.
    for bad in ["", "   "] {
        let cli = Cli::try_parse_from([
            "pvectl",
            "--config",
            cfg_s,
            "-n",
            "pve04",
            "logs",
            "--service",
            bad,
        ])
        .unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(matches!(err, PvectlError::InvalidInput(_)));
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 1);

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_114_ha_rule_update_rejects_empty_fields_without_http() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_114_TOK";
    unsafe {
        std::env::set_var(env_name, "PVEAPIToken=root@pam!pvectl=tok123");
    }

    let server = MockServer::start().await;
    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);
    let cfg_s = cfg_path.to_str().unwrap();

    for (flag, bad) in [
        ("--resources", ""),
        ("--resources", "   "),
        ("--nodes", ""),
        ("--nodes", "   "),
        ("--delete", ""),
        ("--delete", "   "),
    ] {
        let cli = Cli::try_parse_from([
            "pvectl",
            "--config",
            cfg_s,
            "-n",
            "pve04",
            "cluster",
            "ha",
            "rules",
            "update",
            "testrule",
            "--type",
            "node-affinity",
            flag,
            bad,
        ])
        .unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(_)),
            "expected InvalidInput for {flag} {bad:?}, got {err:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_cluster_ha_groups_ls_and_list_subcommands() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_HA_GROUPS_LS_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "group": "prod", "nodes": "pve01:2" }]
        })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = write_cfg(dir.path(), &server.uri(), env_name, "json", false);
    let cfg_s = cfg_path.to_str().unwrap();

    for argv in [
        vec![
            "pvectl", "--config", cfg_s, "-n", "pve04", "cluster", "ha", "groups",
        ],
        vec![
            "pvectl", "--config", cfg_s, "-n", "pve04", "cluster", "ha", "groups", "ls",
        ],
        vec![
            "pvectl", "--config", cfg_s, "-n", "pve04", "cluster", "ha", "groups", "list",
        ],
    ] {
        let cli = Cli::try_parse_from(argv).unwrap();
        let mut out = Vec::new();
        pvectl::run(cli, &mut out).await.unwrap();
        let val: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(val.as_array().unwrap().len(), 1);
        assert_eq!(val[0]["group"], "prod");
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_logs_since_all_timeout_emits_hint() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_LOGS_TIMEOUT_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!test=secret-token");
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/syslog"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_secs(2))
                .set_body_json(json!({ "data": [], "total": 0 })),
        )
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[defaults]
output = "json"
timeout_secs = 1

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
"#,
            server.uri()
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    // --since all timeout emits actionable hint
    let cli_all = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve01", "-t", "1", "logs", "--since", "all",
    ])
    .unwrap();
    let err_all = pvectl::run(cli_all, &mut Vec::new()).await.unwrap_err();
    let msg_all = err_all.to_string();
    assert!(
        msg_all.contains("network error talking to node 'pve01'"),
        "unexpected error: {msg_all}"
    );
    assert!(
        msg_all.contains("--since all") && msg_all.contains("-t`/`--timeout"),
        "missing timeout hint: {msg_all}"
    );

    // Bounded --since 1h timeout does NOT emit --since all hint
    let cli_bounded = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve01", "-t", "1", "logs", "--since", "1h",
    ])
    .unwrap();
    let err_bounded = pvectl::run(cli_bounded, &mut Vec::new()).await.unwrap_err();
    let msg_bounded = err_bounded.to_string();
    assert!(
        msg_bounded.contains("network error talking to node 'pve01'"),
        "unexpected error: {msg_bounded}"
    );
    assert!(
        !msg_bounded.contains("--since all"),
        "unexpected hint for bounded --since: {msg_bounded}"
    );

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_121_ceph_not_installed_returns_actionable_error() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_121_TOK";
    unsafe {
        std::env::set_var(env_name, "PVEAPIToken=root@pam!pvectl=tok123");
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/ceph/status"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "message": "binary not installed: /usr/bin/ceph-mon\n",
            "data": null
        })))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ceph/status"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "not initialized\n"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/ceph/osd"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "rados monitor timeout\n"
        })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[defaults]
output = "json"
timeout_secs = 5

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
"#,
            server.uri()
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    for sub in ["status", "health"] {
        let cli =
            Cli::try_parse_from(["pvectl", "--config", cfg_s, "-n", "pve01", "ceph", sub]).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert_eq!(
            err.to_string(),
            "Ceph is not installed or configured on node 'pve01'"
        );
    }

    let cli_cluster = Cli::try_parse_from(["pvectl", "--config", cfg_s, "ceph", "status"]).unwrap();
    let err_cluster = pvectl::run(cli_cluster, &mut Vec::new()).await.unwrap_err();
    assert_eq!(
        err_cluster.to_string(),
        "Ceph is not installed or configured on node 'pve01'"
    );

    let cli_osd =
        Cli::try_parse_from(["pvectl", "--config", cfg_s, "-n", "pve01", "ceph", "osds"]).unwrap();
    let err_osd = pvectl::run(cli_osd, &mut Vec::new()).await.unwrap_err();
    assert!(
        err_osd
            .to_string()
            .contains("Proxmox API error on node 'pve01' (HTTP 500)"),
        "unexpected error: {err_osd}"
    );

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_122_logs_level_filter_applied_before_limit_truncation() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_122_TOK";
    unsafe {
        std::env::set_var(env_name, "PVEAPIToken=root@pam!pvectl=tok123");
    }

    let server = MockServer::start().await;
    // Probe with limit=50 returns head containing 1 WARN (n=10) and total=500.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/syslog"))
        .and(query_param("limit", "50"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 500,
            "data": (1..=50).map(|n| {
                let msg = if n == 10 { "WARNING: head warning" } else { "INFO: normal" };
                json!({ "n": n, "t": msg })
            }).collect::<Vec<_>>()
        })))
        .expect(1)
        .mount(&server)
        .await;
    // Backward tail scan fetches start=50&limit=450; tail 50 lines are all INFO, earlier have 2 WARNs.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/syslog"))
        .and(query_param("start", "50"))
        .and(query_param("limit", "450"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 500,
            "data": (51..=500).map(|n| {
                let msg = match n {
                    120 => "WARNING: mid warning 1",
                    200 => "WARNING: mid warning 2",
                    _ => "INFO: normal",
                };
                json!({ "n": n, "t": msg })
            }).collect::<Vec<_>>()
        })))
        .expect(1)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[defaults]
output = "json"
timeout_secs = 5

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
"#,
            server.uri()
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    // 1. --level warn --limit 50 returns all 3 warnings in ascending n order.
    let mut out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve01", "-o", "json", "logs", "--since", "24h",
        "--level", "warn", "--limit", "50",
    ])
    .unwrap();
    pvectl::run(cli, &mut out).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let ns: Vec<u64> = parsed
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["n"].as_u64().unwrap())
        .collect();
    assert_eq!(ns, vec![10, 120, 200]);

    // 2. --level warn --limit 2 returns only newest 2 warnings ([120, 200]).
    let server_cap = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/syslog"))
        .and(query_param("limit", "2"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 500,
            "data": [
                {"n": 1, "t": "WARNING: oldest"},
                {"n": 2, "t": "INFO: ok"}
            ]
        })))
        .expect(1)
        .mount(&server_cap)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/syslog"))
        .and(query_param("start", "2"))
        .and(query_param("limit", "498"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 500,
            "data": [
                {"n": 120, "t": "WARNING: mid warning 1"},
                {"n": 200, "t": "WARNING: mid warning 2"},
                {"n": 500, "t": "INFO: tail"}
            ]
        })))
        .expect(1)
        .mount(&server_cap)
        .await;
    let cfg_cap = dir.path().join("cap.toml");
    fs::write(
        &cfg_cap,
        format!(
            r#"
[defaults]
output = "json"
timeout_secs = 5

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
"#,
            server_cap.uri()
        ),
    )
    .unwrap();
    let mut out_cap = Vec::new();
    let cli_cap = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_cap.to_str().unwrap(),
        "-n",
        "pve01",
        "-o",
        "json",
        "logs",
        "--since",
        "24h",
        "--level",
        "warn",
        "--limit",
        "2",
    ])
    .unwrap();
    pvectl::run(cli_cap, &mut out_cap).await.unwrap();
    let parsed_cap: serde_json::Value = serde_json::from_slice(&out_cap).unwrap();
    let ns_cap: Vec<u64> = parsed_cap
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["n"].as_u64().unwrap())
        .collect();
    assert_eq!(ns_cap, vec![120, 200]);

    // 3. --level info uses standard tail pagination (start = total - limit).
    let server_info = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 100,
            "data": [{"n": 1, "t": "INFO: head"}]
        })))
        .expect(1)
        .mount(&server_info)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/syslog"))
        .and(query_param("start", "95"))
        .and(query_param("limit", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 100,
            "data": [{"n": 100, "t": "INFO: tail"}]
        })))
        .expect(1)
        .mount(&server_info)
        .await;
    let cfg_info = dir.path().join("info.toml");
    fs::write(
        &cfg_info,
        format!(
            r#"
[defaults]
output = "json"
timeout_secs = 5

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"
"#,
            server_info.uri()
        ),
    )
    .unwrap();
    let mut out_info = Vec::new();
    let cli_info = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_info.to_str().unwrap(),
        "-n",
        "pve01",
        "-o",
        "json",
        "logs",
        "--since",
        "24h",
        "--level",
        "info",
        "--limit",
        "5",
    ])
    .unwrap();
    pvectl::run(cli_info, &mut out_info).await.unwrap();
    let parsed_info: serde_json::Value = serde_json::from_slice(&out_info).unwrap();
    assert_eq!(parsed_info[0]["n"], 100);

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_119_firewall_log_all_fanout_and_conflicts() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_119_FW_LOG_ALL_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=secret");
    }

    let s1 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{"n": 1, "t": "pve01 fw line"}]
        })))
        .mount(&s1)
        .await;

    let s2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve02/firewall/log"))
        .and(query_param("limit", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{"n": 1, "t": "pve02 fw line"}]
        })))
        .mount(&s2)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "plain"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{s1}"
token_env = "{env_name}"

[[nodes]]
name = "pve02"
api_url = "{s2}"
token_env = "{env_name}"
"#,
            s1 = s1.uri(),
            s2 = s2.uri(),
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    // --all plain output
    let mut plain_out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "firewall", "log", "--all", "--since", "1h", "--limit", "2",
        "-o", "plain",
    ])
    .unwrap();
    pvectl::run(cli, &mut plain_out).await.unwrap();
    let plain_text = String::from_utf8(plain_out).unwrap();
    assert!(plain_text.contains("pve01 fw line"));
    assert!(plain_text.contains("pve02 fw line"));

    // --all json output
    let mut json_out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-o", "json", "firewall", "log", "--all", "--since", "1h",
        "--limit", "2",
    ])
    .unwrap();
    pvectl::run(cli, &mut json_out).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&json_out).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 2);

    // Reject --all with -n/--node or positional [NODE]
    let cli_n = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve01", "firewall", "log", "--all",
    ])
    .unwrap();
    let err_n = pvectl::run(cli_n, &mut Vec::new()).await.unwrap_err();
    assert!(
        matches!(err_n, PvectlError::InvalidInput(ref m) if m.contains("cannot specify both --node and --all")),
        "unexpected error: {err_n}"
    );

    let cli_pos = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "firewall", "log", "pve01", "--all",
    ])
    .unwrap();
    let err_pos = pvectl::run(cli_pos, &mut Vec::new()).await.unwrap_err();
    assert!(
        matches!(err_pos, PvectlError::InvalidInput(ref m) if m.contains("cannot specify both node and --all")),
        "unexpected error: {err_pos}"
    );

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_120_tasks_filters_and_validation() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_120_TASKS_FILTERS_TOK";
    unsafe {
        std::env::set_var(env_name, "root@pam!pvectl=secret");
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/tasks"))
        .and(query_param("limit", "10"))
        .and(query_param("errors", "1"))
        .and(query_param("source", "archive"))
        .and(query_param("since", "1700000000"))
        .and(query_param("until", "1700003600"))
        .and(query_param("typefilter", "vzdump"))
        .and(query_param("vmid", "101"))
        .and(query_param("userfilter", "root@pam"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "upid": "UPID:pve01:1:2:3:vzdump:101:root@pam:",
                "type": "vzdump",
                "id": "101",
                "user": "root@pam",
                "status": "WARNINGS: 1",
                "starttime": 1700001000,
                "endtime": 1700001010
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{uri}"
token_env = "{env_name}"
"#,
            uri = server.uri(),
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    // 1. Explicit epoch + all filters forwarded
    let mut out = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_s,
        "tasks",
        "--limit",
        "10",
        "--errors",
        "--since",
        "1700000000",
        "--until",
        "1700003600",
        "--type",
        "vzdump",
        "--vmid",
        "101",
        "--user",
        "root@pam",
    ])
    .unwrap();
    pvectl::run(cli, &mut out).await.unwrap();
    let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 1);
    assert_eq!(parsed[0]["type"], "vzdump");

    // 2. Relative durations / 0s / now accepted and forwarded as UNIX timestamps
    let server_rel = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/tasks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .mount(&server_rel)
        .await;
    let cfg_rel = dir.path().join("rel.toml");
    fs::write(
        &cfg_rel,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve01"
api_url = "{uri}"
token_env = "{env_name}"
"#,
            uri = server_rel.uri(),
        ),
    )
    .unwrap();
    let cfg_rel_s = cfg_rel.to_str().unwrap();

    for (since, until) in [("0s", "now"), ("1h", "now"), ("now", "now")] {
        let cli = Cli::try_parse_from([
            "pvectl", "--config", cfg_rel_s, "tasks", "--since", since, "--until", until,
        ])
        .unwrap();
        pvectl::run(cli, &mut Vec::new()).await.unwrap();
    }
    let received = server_rel.received_requests().await.unwrap();
    assert_eq!(received.len(), 3);
    for req in received {
        let pairs: std::collections::HashMap<String, String> = req
            .url
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        let s: i64 = pairs["since"].parse().expect("numeric since");
        let u: i64 = pairs["until"].parse().expect("numeric until");
        assert!(s <= u);
    }

    // 3. Validation errors
    for bad in [
        vec![
            "pvectl",
            "--config",
            cfg_s,
            "tasks",
            "--since",
            "1700003600",
            "--until",
            "1700000000",
        ],
        vec!["pvectl", "--config", cfg_s, "tasks", "--since=-5"],
        vec!["pvectl", "--config", cfg_s, "tasks", "--until", "bad-time"],
        vec!["pvectl", "--config", cfg_s, "tasks", "--type", ""],
        vec!["pvectl", "--config", cfg_s, "tasks", "--user", "  "],
    ] {
        let cli = Cli::try_parse_from(&bad).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(_)),
            "expected InvalidInput for {bad:?}, got {err}"
        );
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_128_ceph_read_commands_failover_across_multi_node() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_128_TOK";
    unsafe {
        std::env::set_var(env_name, "PVEAPIToken=root@pam!pvectl=tok123");
    }

    let pve01 = MockServer::start().await;
    let pve02 = MockServer::start().await;

    for ep in ["pool", "osd", "mon"] {
        Mock::given(method("GET"))
            .and(path(format!("/api2/json/nodes/pve01/ceph/{ep}")))
            .respond_with(
                ResponseTemplate::new(503).set_body_json(json!({ "message": "node unavailable" })),
            )
            .mount(&pve01)
            .await;
    }

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve02/ceph/pool"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "pool_name": "rbd",
                "pool": 1,
                "size": 3,
                "min_size": 2,
                "pg_num": 128,
                "bytes_used": 1024,
                "percent_used": 1.0,
                "crush_rule_name": "replicated_rule"
            }]
        })))
        .mount(&pve02)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve02/ceph/osd"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "flags": "noout",
                "root": {
                    "type": "root",
                    "children": [{
                        "type": "osd",
                        "id": 0,
                        "name": "osd.0",
                        "host": "pve02",
                        "status": "up",
                        "in": 1
                    }]
                }
            }
        })))
        .mount(&pve02)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve02/ceph/mon"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "name": "pve02",
                "host": "pve02",
                "addr": "192.0.2.20:6789",
                "state": "running",
                "quorum": 1,
                "rank": 0
            }]
        })))
        .mount(&pve02)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[defaults]
output = "json"
timeout_secs = 5

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"

[[nodes]]
name = "pve02"
api_url = "{}"
token_env = "{env_name}"
"#,
            pve01.uri(),
            pve02.uri()
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    // Unpinned read-only Ceph commands fail over from pve01 (503) to pve02 (200).
    for (argv, expect_node) in [
        (
            vec!["pvectl", "--config", cfg_s, "ceph", "pools", "ls"],
            true,
        ),
        (vec!["pvectl", "--config", cfg_s, "ceph", "pools"], true),
        (vec!["pvectl", "--config", cfg_s, "ceph", "monitors"], true),
        (vec!["pvectl", "--config", cfg_s, "ceph", "osds"], false),
    ] {
        let mut buf = Vec::new();
        let cli = Cli::try_parse_from(&argv).unwrap();
        pvectl::run(cli, &mut buf).await.unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&buf).unwrap();
        if expect_node {
            assert_eq!(parsed[0]["node"], "pve02", "unexpected output for {argv:?}");
        } else {
            assert_eq!(parsed["node"], "pve02", "unexpected output for {argv:?}");
        }
    }

    // Pinned calls (positional or -n/--node) must NOT fail over.
    for argv in [
        vec!["pvectl", "--config", cfg_s, "ceph", "pools", "ls", "pve01"],
        vec!["pvectl", "--config", cfg_s, "-n", "pve01", "ceph", "osds"],
    ] {
        let cli = Cli::try_parse_from(&argv).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            err.to_string().contains("pve01") && err.to_string().contains("503"),
            "expected pinned pve01 HTTP 503 error for {argv:?}, got: {err}"
        );
    }

    // Conflicting -n/--node and positional node return InvalidInput.
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "-n", "pve01", "ceph", "monitors", "pve02",
    ])
    .unwrap();
    let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
    assert!(
        matches!(err, PvectlError::InvalidInput(_))
            && err.to_string().contains("conflicting node targets"),
        "unexpected error: {err}"
    );

    // Non-failover HTTP 500 "not installed" stops immediately without failing over to pve02.
    let pve01_nc = MockServer::start().await;
    let pve02_nc = MockServer::start().await;
    for ep in ["pool", "osd", "mon"] {
        Mock::given(method("GET"))
            .and(path(format!("/api2/json/nodes/pve01/ceph/{ep}")))
            .respond_with(ResponseTemplate::new(500).set_body_json(json!({
                "message": "binary not installed: /usr/bin/ceph-mon\n",
                "data": null
            })))
            .mount(&pve01_nc)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/api2/json/nodes/pve02/ceph/{ep}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
            .expect(0)
            .mount(&pve02_nc)
            .await;
    }

    let cfg_nc = dir.path().join("pvectl-noceph.toml");
    fs::write(
        &cfg_nc,
        format!(
            r#"
[defaults]
output = "json"
timeout_secs = 5

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"

[[nodes]]
name = "pve02"
api_url = "{}"
token_env = "{env_name}"
"#,
            pve01_nc.uri(),
            pve02_nc.uri()
        ),
    )
    .unwrap();
    let cfg_nc_s = cfg_nc.to_str().unwrap();

    for argv in [
        vec!["pvectl", "--config", cfg_nc_s, "ceph", "pools", "ls"],
        vec!["pvectl", "--config", cfg_nc_s, "ceph", "osds"],
        vec!["pvectl", "--config", cfg_nc_s, "ceph", "monitors"],
    ] {
        let cli = Cli::try_parse_from(&argv).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert_eq!(
            err.to_string(),
            "Ceph is not installed or configured on node 'pve01'",
            "unexpected error for {argv:?}"
        );
    }

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_125_127_node_exec_login_and_path_validation() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_125_127_TOK";
    unsafe {
        std::env::set_var(env_name, "PVEAPIToken=root@pam!pvectl=tok123");
    }

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[defaults]
output = "plain"
timeout_secs = 5

[[nodes]]
name = "pve01"
api_url = "http://127.0.0.1:9"
token_env = "{env_name}"
"#
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    for argv in [
        vec![
            "pvectl", "--config", cfg_s, "node", "exec", "-l", "--path", "", "pve01", "--", "uname",
        ],
        vec![
            "pvectl", "--config", cfg_s, "exec", "-l", "--path", "", "101", "--", "uname",
        ],
    ] {
        let cli = Cli::try_parse_from(&argv).unwrap();
        let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
        assert!(
            matches!(err, PvectlError::InvalidInput(_))
                && err.to_string().contains("--path cannot be empty"),
            "unexpected error for {argv:?}: {err}"
        );
    }

    // Valid node exec -l --path passes validation and fails only on unreachable SSH/host
    let cli = Cli::try_parse_from([
        "pvectl",
        "--config",
        cfg_s,
        "node",
        "exec",
        "-l",
        "--path",
        "/root/.cargo/bin",
        "pve01",
        "--",
        "cargo",
    ])
    .unwrap();
    assert!(matches!(
        cli.command,
        Commands::Node(NodeArgs {
            command: NodeCommands::Exec(NodeExecArgs {
                login: true,
                ref path,
                ..
            })
        }) if path == &vec!["/root/.cargo/bin".to_string()]
    ));

    unsafe {
        std::env::remove_var(env_name);
    }
}

#[tokio::test]
async fn test_issue_124_tasks_start_pagination_and_guest_resolution() {
    use clap::Parser;
    let env_name = "PVECTL_TEST_ISSUE_124_TOK";
    unsafe {
        std::env::set_var(env_name, "PVEAPIToken=root@pam!pvectl=tok123");
    }

    let pve01 = MockServer::start().await;
    let pve04 = MockServer::start().await;

    // Guest discovery mocks: colliding VMID 100 on both nodes (db on pve01, web01 on pve04).
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 100, "name": "db", "status": "running" }]
        })))
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "vmid": 100, "name": "web01", "status": "running" }]
        })))
        .mount(&pve04)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&pve04)
        .await;

    // Mock for tasks --start 25 --limit 10 on both nodes.
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/tasks"))
        .and(query_param("limit", "10"))
        .and(query_param("start", "25"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(1)
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "10"))
        .and(query_param("start", "25"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "upid": "UPID:pve04:00001001:00000001:67521000:vzstart:100:root@pam:",
                "type": "vzstart",
                "id": "100",
                "user": "root@pam",
                "status": "OK",
                "starttime": 1700001000,
                "endtime": 1700001005
            }]
        })))
        .expect(1)
        .mount(&pve04)
        .await;

    // Guest-scoped mocks: ONLY pve04 tasks endpoint should be hit (3 times: web01, alias web, -n pve04 100).
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/tasks"))
        .and(query_param("vmid", "100"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(0)
        .mount(&pve01)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("vmid", "100"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "upid": "UPID:pve04:00001002:00000001:67521000:vzstart:100:root@pam:",
                "type": "vzstart",
                "id": "100",
                "user": "root@pam",
                "status": "OK",
                "starttime": 1700002000,
                "endtime": 1700002005
            }]
        })))
        .expect(3)
        .mount(&pve04)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"
[defaults]
output = "json"
timeout_secs = 5

[aliases]
web = "pve04/100"

[[nodes]]
name = "pve01"
api_url = "{}"
token_env = "{env_name}"

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "{env_name}"
"#,
            pve01.uri(),
            pve04.uri()
        ),
    )
    .unwrap();
    let cfg_s = cfg_path.to_str().unwrap();

    // 1. --start pagination
    let mut buf = Vec::new();
    let cli = Cli::try_parse_from([
        "pvectl", "--config", cfg_s, "tasks", "--limit", "10", "--start", "25",
    ])
    .unwrap();
    pvectl::run(cli, &mut buf).await.unwrap();
    let paged: serde_json::Value = serde_json::from_slice(&buf).unwrap();
    assert_eq!(paged.as_array().unwrap().len(), 1);
    assert_eq!(paged[0]["node"], "pve04");

    // 2. --guest hostname, alias, and node-scoped colliding VMID
    for argv in [
        vec!["pvectl", "--config", cfg_s, "tasks", "--guest", "web01"],
        vec!["pvectl", "--config", cfg_s, "tasks", "--guest", "web"],
        vec![
            "pvectl", "--config", cfg_s, "-n", "pve04", "tasks", "--guest", "100",
        ],
    ] {
        let mut out = Vec::new();
        let cli = Cli::try_parse_from(&argv).unwrap();
        pvectl::run(cli, &mut out).await.unwrap();
        let rows: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(rows.as_array().unwrap().len(), 1, "unexpected for {argv:?}");
        assert_eq!(rows[0]["node"], "pve04");
        assert_eq!(rows[0]["id"], "100");
    }

    // 3. Unscoped colliding VMID returns AmbiguousTarget
    let cli =
        Cli::try_parse_from(["pvectl", "--config", cfg_s, "tasks", "--guest", "100"]).unwrap();
    let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
    assert!(
        matches!(err, PvectlError::AmbiguousTarget { .. }),
        "expected AmbiguousTarget, got: {err:?}"
    );

    // 4. Empty/whitespace --guest returns InvalidInput
    let cli =
        Cli::try_parse_from(["pvectl", "--config", cfg_s, "tasks", "--guest", "   "]).unwrap();
    let err = pvectl::run(cli, &mut Vec::new()).await.unwrap_err();
    assert!(
        matches!(err, PvectlError::InvalidInput(_)),
        "expected InvalidInput, got: {err:?}"
    );

    unsafe {
        std::env::remove_var(env_name);
    }
}
