use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clap_complete::Shell;
use pvectl::cli::{
    Cli, Commands, CtArgs, CtCommands, CtCreateArgs, ExecArgs, IpArgs, LogLevel, LogsArgs, LsArgs,
    ResourceTypeFilter, SnapArgs, SnapCommands, StatusFilter, TemplatesArgs, VmArgs, VmCommands,
    WakeArgs,
};
use pvectl::config::{
    load_config, local_config_path, normalize_api_token, resolve_config_layers, resolve_node_token,
    select_nodes, user_config_path, CliOverrides, ConfigFile, DefaultsConfig, LxcDefaults,
    NodeConfig, OutputFormat, ResolvedConfig, ResolvedLxcDefaults, STARTER_CONFIG,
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
use wiremock::matchers::{method, path, query_param};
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
        default_node: None,
        lxc_defaults: ResolvedLxcDefaults::default(),
        nodes: vec![NodeConfig {
            name: "pve04".to_string(),
            api_url: uri.to_string(),
            ssh_host: Some("pve04".to_string()),
            token_env: Some(token_env.to_string()),
            keyring_user: None,
            mac: Some("aa:bb:cc:dd:ee:ff".to_string()),
            broadcast: Some("127.0.0.1".to_string()),
            wol_relay: None,
            insecure: Some(true),
        }],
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
    assert!(!style_status("stopped").is_empty());
    assert!(!style_status("offline").is_empty());
    assert!(!style_status("paused").is_empty());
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
    assert!(!check_tcp_port("127.0.0.1", port, Duration::from_millis(100)).await);

    let err = wait_for_node_ready("127.0.0.1", 0).await.unwrap_err();
    assert!(matches!(err, PvectlError::Timeout { .. }));

    // Loop branch with 1-second timeout against closed port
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
        },
        nodes: vec![NodeConfig {
            name: "pve01".into(),
            api_url: "https://192.0.2.1:8006".into(),
            ssh_host: None,
            token_env: Some("PVECTL_TOK_NONE_XYZ".into()),
            keyring_user: None,
            mac: None,
            broadcast: None,
            wol_relay: None,
            insecure: None,
        }],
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
    assert!(resolve_config_layers(
        None,
        None,
        &CliOverrides {
            timeout_secs: Some(0),
            ..Default::default()
        },
        vec![]
    )
    .is_err());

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
        token_env: Some("PVECTL_TEST_RESOLVE_TOK_OK".into()),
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
        token_env: Some("PVECTL_TEST_COORD_UNSET".into()),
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
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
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
                ipv6: false,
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
    assert_eq!(String::from_utf8(out).unwrap().trim(), "2001:db8::101");

    let mut out = Vec::new();
    pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "k3s-node1".into(),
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
    assert!(String::from_utf8(out).unwrap().contains("192.168.1.201"));

    let mut out = Vec::new();
    let err = pvectl::run(
        sample_cli(
            Commands::Ip(IpArgs {
                target: "adguard".into(),
                ipv6: false,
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
        },
        SnapCommands::Rollback {
            target: "101".into(),
            name: "pre-upgrade".into(),
        },
        SnapCommands::Del {
            target: "101".into(),
            name: "pre-upgrade".into(),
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
        pvectl::commands::logs::resolve_since("30s", fixed_now).unwrap(),
        "2026-12-05 22:29:30"
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("15m", fixed_now).unwrap(),
        "2026-12-05 22:15:00"
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("2h", fixed_now).unwrap(),
        "2026-12-05 20:30:00"
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("1d", fixed_now).unwrap(),
        "2026-12-04 22:30:00"
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("2026-12-05", fixed_now).unwrap(),
        "2026-12-05"
    );
    assert_eq!(
        pvectl::commands::logs::resolve_since("2026-12-05 22:00:00", fixed_now).unwrap(),
        "2026-12-05 22:00:00"
    );
    for bad in ["", "0h", "abc", "2026-99-99"] {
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
            Commands::Templates(TemplatesArgs { storage: None }),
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
        vmid: None,
        template: None,
        storage: None,
        memory: None,
        cores: None,
        rootfs_gb: None,
        bridge: None,
        dry_run: true,
        bootstrap: false,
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
        PvectlError::InvalidInput(_)
    ));

    // ct start/stop/shutdown/restart/status + error on QEMU VM
    for cmd in [
        CtCommands::Start {
            target: "101".into(),
        },
        CtCommands::Stop {
            target: "101".into(),
        },
        CtCommands::Shutdown {
            target: "101".into(),
        },
        CtCommands::Restart {
            target: "101".into(),
        },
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
        CtCommands::Start {
            target: "k3s-node1".into(),
        },
        CtCommands::Shutdown {
            target: "k3s-node1".into(),
        },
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
            VmCommands::Start {
                target: "k3s-node1".into(),
            },
            "start",
        ),
        (
            VmCommands::Stop {
                target: "201".into(),
            },
            "stop",
        ),
        (
            VmCommands::Shutdown {
                target: "k3s-node1".into(),
            },
            "shutdown",
        ),
        (
            VmCommands::Restart {
                target: "201".into(),
            },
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
        VmCommands::Start {
            target: "101".into(),
        },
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
    for args in [
        ExecArgs {
            target: None,
            all: false,
            match_glob: None,
            running: false,
            cmd: vec!["uptime".into()],
        },
        ExecArgs {
            target: None,
            all: false,
            match_glob: Some("[bad".into()),
            running: false,
            cmd: vec!["uptime".into()],
        },
        ExecArgs {
            target: None,
            all: false,
            match_glob: Some("no-match-*".into()),
            running: true,
            cmd: vec!["uptime".into()],
        },
    ] {
        let mut out = Vec::new();
        assert!(pvectl::run(
            sample_cli(Commands::Exec(args), cfg_path.clone(), None, None),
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

    for fmt in [OutputFormat::Json, OutputFormat::Plain, OutputFormat::Table] {
        let mut out = Vec::new();
        pvectl::run(
            sample_cli(
                Commands::Exec(ExecArgs {
                    target: None,
                    all: false,
                    match_glob: Some("k3s-*".into()),
                    running: true,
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
                cmd: vec!["false".into()],
            }),
            err_cfg_path,
            Some(OutputFormat::Table),
            None,
        ),
        &mut out,
    )
    .await
    .unwrap_err();
    assert_eq!(exec_err.exit_code(), 7);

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

    let mut zero_to = wake_cfg;
    zero_to.timeout_secs = 0;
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
            &zero_to,
            &mut out,
        )
        .await
        .unwrap_err(),
        PvectlError::Timeout { .. }
    ));
}
