use std::fs;
use std::path::PathBuf;

use pvectl::error::PvectlError;
use pvectl::pve::client::ProxmoxClient;
use pvectl::pve::models::GuestKind;
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn fixture(name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("failed reading fixture {name}: {e}"))
}

#[tokio::test]
async fn test_nodes_lxc_qemu_and_interfaces() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .and(header(
            "Authorization",
            "PVEAPIToken=root@pam!pvectl=tok123",
        ))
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
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu_interfaces.json")))
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let nodes = client.get_nodes().await.unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].node, "pve04");

    let lxc = client.get_lxc_list("pve04").await.unwrap();
    assert_eq!(lxc.len(), 2);
    assert_eq!(lxc[0].name.as_deref(), Some("caddy"));

    let qemu = client.get_qemu_list("pve04").await.unwrap();
    assert_eq!(qemu.len(), 1);
    assert_eq!(qemu[0].vmid, 201);

    let lxc_ifaces = client.get_lxc_interfaces("pve04", 101).await.unwrap();
    assert_eq!(lxc_ifaces[1].ipv4, vec!["192.168.1.101"]);

    let qemu_ifaces = client.get_qemu_interfaces("pve04", 201).await.unwrap();
    assert_eq!(qemu_ifaces[1].ipv4, vec!["192.168.1.201"]);
    assert_eq!(qemu_ifaces[1].ipv6, vec!["2001:db8::201"]);
}

#[tokio::test]
async fn test_snapshots_syslog_templates_and_agent_exec() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("snapshots.json")))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:pve04:snap"})))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(
            "/api2/json/nodes/pve04/lxc/101/snapshot/pre-upgrade/rollback",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:pve04:rb"})))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot/pre-upgrade"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "UPID:pve04:del"})))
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
        .and(query_param("limit", "10"))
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

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let snaps = client
        .get_snapshots("pve04", GuestKind::Lxc, 101)
        .await
        .unwrap();
    assert_eq!(snaps.len(), 2);
    assert_eq!(snaps[0].name, "pre-upgrade");

    client
        .create_snapshot("pve04", GuestKind::Lxc, 101, "snap1", Some("desc"), false)
        .await
        .unwrap();
    client
        .rollback_snapshot("pve04", GuestKind::Lxc, 101, "pre-upgrade")
        .await
        .unwrap();
    client
        .delete_snapshot("pve04", GuestKind::Lxc, 101, "pre-upgrade")
        .await
        .unwrap();

    let logs = client.get_syslog("pve04", 50, None).await.unwrap();
    assert_eq!(logs.len(), 3);

    let logs_since = client
        .get_syslog("pve04", 10, Some("2026-12-05 22:00:00"))
        .await
        .unwrap();
    assert_eq!(logs_since.len(), 3);

    let storages = client.get_storages("pve04").await.unwrap();
    assert_eq!(storages[0].storage, "local");

    let tpls = client.get_templates("pve04", "local").await.unwrap();
    assert_eq!(tpls.len(), 1);
    assert!(tpls[0].volid.contains("debian-13-standard"));

    let exec = client
        .agent_exec("pve04", 201, &["uname".into(), "-a".into()])
        .await
        .unwrap();
    assert_eq!(exec.pid, 4242);

    let st = client
        .agent_exec_status("pve04", 201, exec.pid)
        .await
        .unwrap();
    assert_eq!(st.exited, 1);
    assert_eq!(st.exitcode, Some(0));
    assert_eq!(st.out_data.as_deref(), Some("Linux k3s-node1 6.8.12\n"));
}

#[tokio::test]
async fn test_auth_and_api_error_responses() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(401).set_body_string("invalid ticket"))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(500).set_body_string("internal error"))
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=bad");

    let auth_err = client.get_nodes().await.unwrap_err();
    assert!(matches!(auth_err, PvectlError::Auth { .. }));

    let api_err = client.get_version().await.unwrap_err();
    assert!(matches!(api_err, PvectlError::Api { status: 500, .. }));
}

#[tokio::test]
async fn test_ticket_login_and_error_paths() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api2/json/access/ticket"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "ticket": "PVE:root@pam:tok", "CSRFPreventionToken": "csrf123" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .and(header("CSRFPreventionToken", "csrf123"))
        .and(header("Cookie", "PVEAuthCookie=PVE:root@pam:tok"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .mount(&server)
        .await;

    let mut client = ProxmoxClient::new("pve04", &server.uri(), true, 10).unwrap();
    client.login("root@pam", "secret").await.unwrap();
    assert_eq!(client.get_version().await.unwrap().version, "8.3");

    // 401 -> Auth
    let srv_auth = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/ticket"))
        .respond_with(ResponseTemplate::new(401).set_body_string("bad creds"))
        .mount(&srv_auth)
        .await;
    let mut c_auth = ProxmoxClient::new("pve04", &srv_auth.uri(), true, 10).unwrap();
    assert!(matches!(
        c_auth.login("root@pam", "bad").await.unwrap_err(),
        PvectlError::Auth { .. }
    ));

    // 500 -> Api
    let srv_api = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/ticket"))
        .respond_with(ResponseTemplate::new(500).set_body_string("server err"))
        .mount(&srv_api)
        .await;
    let mut c_api = ProxmoxClient::new("pve04", &srv_api.uri(), true, 10).unwrap();
    assert!(matches!(
        c_api.login("root@pam", "bad").await.unwrap_err(),
        PvectlError::Api { status: 500, .. }
    ));

    // 200 invalid JSON -> Network
    let srv_bad = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/ticket"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not-json"))
        .mount(&srv_bad)
        .await;
    let mut c_bad = ProxmoxClient::new("pve04", &srv_bad.uri(), true, 10).unwrap();
    assert!(matches!(
        c_bad.login("root@pam", "bad").await.unwrap_err(),
        PvectlError::Network { .. }
    ));
}
