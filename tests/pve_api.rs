use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use pvectl::error::PvectlError;
use pvectl::pve::client::{
    CloneOptions, CreateVmOptions, DownloadUrlOptions, ProxmoxClient, RestoreLxcOptions,
    RestoreVmOptions, VzdumpOptions,
};
use pvectl::pve::models::GuestKind;
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param, query_param_is_missing};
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

    let logs = client
        .get_syslog("pve04", 50, None, None, None)
        .await
        .unwrap();
    assert_eq!(logs.len(), 3);

    let logs_since = client
        .get_syslog("pve04", 10, Some("2026-12-05 22:00:00"), None, None)
        .await
        .unwrap();
    assert_eq!(logs_since.len(), 3);

    let storages = client.get_storages("pve04").await.unwrap();
    assert_eq!(storages.len(), 3);
    assert_eq!(storages[0].node, "pve04");
    assert_eq!(storages[0].storage, "local");
    assert_eq!(storages[0].storage_type.as_deref(), Some("dir"));
    assert_eq!(storages[0].used, Some(10_737_418_240));
    assert_eq!(storages[0].avail, Some(96_636_764_160));
    assert_eq!(storages[0].total, Some(107_374_182_400));
    assert_eq!(storages[0].used_fraction, Some(0.1));
    assert_eq!(storages[0].shared, Some(0));
    assert_eq!(storages[0].display_status(), "active");
    assert!((storages[0].usage_percent().unwrap() - 10.0).abs() < 1e-6);

    assert_eq!(storages[1].storage, "local-lvm");
    assert!((storages[1].usage_percent().unwrap() - 50.0).abs() < 1e-6);

    assert_eq!(storages[2].storage, "nfs-backup");
    assert_eq!(storages[2].display_status(), "inactive");
    assert_eq!(storages[2].shared, Some(1));
    assert_eq!(storages[2].usage_percent(), None);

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

#[tokio::test]
async fn test_tasks_status_list_and_wait_polling() {
    let server = MockServer::start().await;
    let upid_ok = "UPID:pve04:00001234:000ABCDE:67521000:vzstart:101:root@pam!pvectl:";
    let upid_poll = "UPID:pve04:00001235:000ABCDF:67521001:vzstop:101:root@pam!pvectl:";
    let upid_fail = "UPID:pve04:00001236:000ABCE0:67521002:vzstart:102:root@pam:";
    let upid_timeout = "UPID:pve04:00001237:000ABCE1:67521003:vzstart:103:root@pam:";

    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_ok}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "upid": upid_ok,
                "node": "pve04",
                "type": "vzstart",
                "id": "101",
                "user": "root@pam!pvectl",
                "status": "stopped",
                "exitstatus": "OK",
                "pid": 1234,
                "starttime": 1764972000
            }
        })))
        .mount(&server)
        .await;

    // Multi-poll: first request returns running, second returns stopped + OK.
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_poll}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "pid": 1235 }
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_poll}/status"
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
            "data": {
                "status": "stopped",
                "exitstatus": "command 'lxc-start -n 102' failed: exit code 1"
            }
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
        .and(query_param("errors", "1"))
        .and(query_param("source", "archive"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "20"))
        .and(query_param("statusfilter", "ok"))
        .and(query_param("source", "archive"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "5"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let st_ok = client.get_task_status("pve04", upid_ok).await.unwrap();
    assert!(st_ok.is_stopped());
    assert!(st_ok.is_ok());

    let st_fail = client.get_task_status("pve04", upid_fail).await.unwrap();
    assert!(st_fail.is_stopped());
    assert!(!st_fail.is_ok());

    let polled = client
        .wait_for_task_with_interval("pve04", upid_poll, 5, Duration::from_millis(10))
        .await
        .unwrap();
    assert!(polled.is_stopped() && polled.is_ok());

    let immediate = client
        .wait_for_upid_value("pve04", &json!(upid_ok), 5)
        .await
        .unwrap();
    assert!(immediate.is_ok());

    let fail_err = client
        .wait_for_task_with_interval("pve04", upid_fail, 5, Duration::from_millis(10))
        .await
        .unwrap_err();
    assert!(matches!(fail_err, PvectlError::TaskFailed { .. }));
    assert_eq!(fail_err.exit_code(), 1);

    let unbounded = client
        .wait_for_task_with_interval("pve04", upid_ok, 0, Duration::from_millis(10))
        .await
        .unwrap();
    assert!(unbounded.is_ok());

    let to_err = client
        .wait_for_task_with_interval("pve04", upid_timeout, 1, Duration::from_millis(10))
        .await
        .unwrap_err();
    assert!(matches!(to_err, PvectlError::Timeout { secs: 1, .. }));
    assert_eq!(to_err.exit_code(), 1);

    let bad_upid = client
        .wait_for_upid_value("pve04", &json!("  "), 5)
        .await
        .unwrap_err();
    assert!(matches!(bad_upid, PvectlError::Other(_)));
    let non_str_upid = client
        .wait_for_upid_value("pve04", &json!(123), 5)
        .await
        .unwrap_err();
    assert!(matches!(non_str_upid, PvectlError::Other(_)));

    let all_tasks = client
        .get_tasks("pve04", 50, false, None, Some("all"))
        .await
        .unwrap();
    assert_eq!(all_tasks.len(), 3);
    assert_eq!(all_tasks[0].display_status(), "running");
    assert_eq!(all_tasks[1].display_status(), "OK");
    assert!(all_tasks[2].is_error());

    let err_tasks = client
        .get_tasks("pve04", 10, true, None, Some("archive"))
        .await
        .unwrap();
    assert_eq!(err_tasks.len(), 3);

    let ok_tasks = client
        .get_tasks("pve04", 20, false, Some("ok"), Some("archive"))
        .await
        .unwrap();
    assert_eq!(ok_tasks.len(), 3);

    let active_tasks = client
        .get_tasks("pve04", 5, false, None, Some("active"))
        .await
        .unwrap();
    assert_eq!(active_tasks.len(), 3);
}

#[tokio::test]
async fn test_clone_nextid_and_destroy_guest() {
    let server = MockServer::start().await;

    // get_next_vmid: string, numeric, and invalid
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "105"})))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": 106})))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "abc"})))
        .mount(&server)
        .await;

    // clone_guest (LXC): uses `hostname` and optional target/storage/full
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/clone"))
        .and(body_json(json!({
            "newid": 150,
            "hostname": "web01",
            "target": "pve05",
            "storage": "local-lvm",
            "full": 1
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00002001:000ABCDE:67521000:vzclone:101:root@pam!pvectl:"
        })))
        .mount(&server)
        .await;

    // clone_guest (QEMU): uses `name` and omits unset optional fields
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/clone"))
        .and(body_json(json!({
            "newid": 250,
            "name": "k3s-02"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00002002:000ABCDF:67521001:qmclone:201:root@pam!pvectl:"
        })))
        .mount(&server)
        .await;

    // destroy_guest (LXC, purge = false): no purge query param
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00002003:000ABCE0:67521002:vzdestroy:101:root@pam!pvectl:"
        })))
        .mount(&server)
        .await;

    // destroy_guest (QEMU, purge = true): ?purge=1
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/qemu/201"))
        .and(query_param("purge", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00002004:000ABCE1:67521003:qmdestroy:201:root@pam!pvectl:"
        })))
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    assert_eq!(client.get_next_vmid().await.unwrap(), 105);
    assert_eq!(client.get_next_vmid().await.unwrap(), 106);
    assert!(matches!(
        client.get_next_vmid().await.unwrap_err(),
        PvectlError::Other(_)
    ));

    let lxc_upid = client
        .clone_guest(
            "pve04",
            GuestKind::Lxc,
            101,
            &CloneOptions {
                newid: 150,
                name: Some("web01"),
                target: Some("pve05"),
                storage: Some("local-lvm"),
                full: true,
            },
        )
        .await
        .unwrap();
    assert!(lxc_upid.as_str().unwrap().contains("vzclone"));

    let qemu_upid = client
        .clone_guest(
            "pve04",
            GuestKind::Qemu,
            201,
            &CloneOptions {
                newid: 250,
                name: Some("k3s-02"),
                target: None,
                storage: None,
                full: false,
            },
        )
        .await
        .unwrap();
    assert!(qemu_upid.as_str().unwrap().contains("qmclone"));

    let lxc_del = client
        .destroy_guest("pve04", GuestKind::Lxc, 101, false)
        .await
        .unwrap();
    assert!(lxc_del.as_str().unwrap().contains("vzdestroy"));

    let qemu_del = client
        .destroy_guest("pve04", GuestKind::Qemu, 201, true)
        .await
        .unwrap();
    assert!(qemu_del.as_str().unwrap().contains("qmdestroy"));

    // Verify LXC DELETE had no query parameters at all
    let requests = server.received_requests().await.unwrap();
    let lxc_del_req = requests
        .iter()
        .find(|r| r.method == "DELETE" && r.url.path() == "/api2/json/nodes/pve04/lxc/101")
        .expect("expected LXC DELETE request");
    assert!(
        lxc_del_req.url.query().is_none(),
        "unexpected query on LXC DELETE without purge: {:?}",
        lxc_del_req.url.query()
    );
}

#[tokio::test]
async fn test_syslog_tail_first_pagination() {
    // 1. Numeric `total` > `limit` with `since` fetches tail page `start = total - limit`.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param("since", "2026-12-05 22:00:00"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 100,
            "data": [
                {"n": 1, "t": "head entry 1"},
                {"n": 2, "t": "head entry 2"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "95"))
        .and(query_param("limit", "5"))
        .and(query_param("since", "2026-12-05 22:00:00"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 100,
            "data": [
                {"n": 96, "t": "tail entry 96"},
                {"n": 100, "t": "tail entry 100"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let tail = client
        .get_syslog("pve04", 5, Some("2026-12-05 22:00:00"), None, None)
        .await
        .unwrap();
    assert_eq!(tail.len(), 2);
    assert_eq!(tail[0].n, 96);
    assert_eq!(tail[1].t, "tail entry 100");

    // 2. Stringified `total` ("20") > `limit` (5) also triggers tail page `start = 15`.
    let server_str = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("start"))
        .and(query_param_is_missing("since"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": "20",
            "data": [{"n": 1, "t": "head"}]
        })))
        .expect(1)
        .mount(&server_str)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "15"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("since"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": "20",
            "data": [{"n": 20, "t": "latest string total"}]
        })))
        .expect(1)
        .mount(&server_str)
        .await;

    let client_str = ProxmoxClient::new("pve04", &server_str.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let tail_str = client_str
        .get_syslog("pve04", 5, None, None, None)
        .await
        .unwrap();
    assert_eq!(tail_str.len(), 1);
    assert_eq!(tail_str[0].n, 20);
    assert_eq!(tail_str[0].t, "latest string total");

    // 3. `total` <= `limit` performs only 1 request.
    let server_small = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "50"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 3,
            "data": [
                {"n": 1, "t": "only 1"},
                {"n": 2, "t": "only 2"},
                {"n": 3, "t": "only 3"}
            ]
        })))
        .expect(1)
        .mount(&server_small)
        .await;

    let client_small = ProxmoxClient::new("pve04", &server_small.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let small = client_small
        .get_syslog("pve04", 50, None, None, None)
        .await
        .unwrap();
    assert_eq!(small.len(), 3);

    // 4. `limit == 0` performs only 1 request even when `total > 0`.
    let server_zero = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "0"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 100,
            "data": [{"n": 1, "t": "all line"}]
        })))
        .expect(1)
        .mount(&server_zero)
        .await;

    let client_zero = ProxmoxClient::new("pve04", &server_zero.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let zero_limit = client_zero
        .get_syslog("pve04", 0, None, None, None)
        .await
        .unwrap();
    assert_eq!(zero_limit.len(), 1);
}

#[tokio::test]
async fn test_get_node_status() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "kversion": "Linux 6.8.12-8-pve #1 SMP PREEMPT_DYNAMIC aarch64 GNU/Linux",
                "cpuinfo": {
                    "model": "ARMv8 Processor rev 1 (v8l)",
                    "cpus": 4
                }
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let status = client.get_node_status("pve04").await.unwrap();
    assert!(status["kversion"].as_str().unwrap().contains("aarch64"));
    assert_eq!(status["cpuinfo"]["cpus"], 4);
}

#[tokio::test]
async fn test_get_and_set_guest_config() {
    use std::collections::BTreeMap;

    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "name": "k3s-node1",
                "memory": 4096,
                "cores": 4,
                "usb0": "host=0bc2:ab31"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "hostname": "caddy",
                "memory": 512,
                "unprivileged": 1
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/config"))
        .and(body_json(json!({ "usb0": "host=0bc2:ab31" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .and(body_json(json!({ "cores": "2", "memory": "1024" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let vm_cfg = client
        .get_guest_config("pve04", GuestKind::Qemu, 201)
        .await
        .unwrap();
    assert_eq!(vm_cfg["name"], "k3s-node1");
    assert_eq!(vm_cfg["usb0"], "host=0bc2:ab31");

    let ct_cfg = client
        .get_guest_config("pve04", GuestKind::Lxc, 101)
        .await
        .unwrap();
    assert_eq!(ct_cfg["hostname"], "caddy");
    assert_eq!(ct_cfg["memory"], 512);

    let mut vm_params = BTreeMap::new();
    vm_params.insert("usb0".to_string(), "host=0bc2:ab31".to_string());
    client
        .set_guest_config("pve04", GuestKind::Qemu, 201, &vm_params)
        .await
        .unwrap();

    let mut ct_params = BTreeMap::new();
    ct_params.insert("memory".to_string(), "1024".to_string());
    ct_params.insert("cores".to_string(), "2".to_string());
    client
        .set_guest_config("pve04", GuestKind::Lxc, 101, &ct_params)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_cluster_status_endpoint() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("cluster_status.json")))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve01", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let entries = client.get_cluster_status().await.unwrap();
    let status = pvectl::pve::models::ClusterStatus::from_entries(&entries);
    assert!(status.clustered);
    assert_eq!(status.cluster_name.as_deref(), Some("homelab"));
    assert_eq!(status.quorate, Some(true));
    assert_eq!(status.version, Some(5));
    assert_eq!(status.nodes_total, 3);
    assert_eq!(status.nodes_online, 2);
    assert_eq!(status.total_votes, 3);
    assert_eq!(status.online_votes, 2);
    assert_eq!(status.members.len(), 3);
    assert_eq!(status.members[0].name, "pve01");
    assert!(status.members[0].local);
    assert!(!status.members[2].online);
}

#[tokio::test]
async fn test_get_usb_devices() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/hardware/usb"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("usb.json")))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let devices = client.get_usb_devices("pve04").await.unwrap();
    assert_eq!(devices.len(), 2);

    assert_eq!(devices[0].node, "pve04");
    assert_eq!(devices[0].busnum, Some(2));
    assert_eq!(devices[0].devnum, Some(3));
    assert_eq!(devices[0].usb_id(), "0bc2:ab31");
    assert_eq!(devices[0].manufacturer.as_deref(), Some("Seagate"));
    assert_eq!(devices[0].product.as_deref(), Some("Backup Plus Portable"));
    assert_eq!(devices[0].serial.as_deref(), Some("NA8XYZ12"));
    assert_eq!(devices[0].usbpath.as_deref(), Some("2-1"));
    assert_eq!(devices[0].speed.as_deref(), Some("5000"));

    assert_eq!(devices[1].node, "pve04");
    assert_eq!(devices[1].usb_id(), "1d6b:0002");
    assert_eq!(devices[1].speed.as_deref(), Some("480"));
    assert_eq!(devices[1].serial, None);
}

#[tokio::test]
async fn test_upload_delete_backup_and_restore_endpoints() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/storage/local/upload"))
        .and(wiremock::matchers::body_string_contains("vztmpl"))
        .and(wiremock::matchers::body_string_contains(
            "custom-trixie.tar.zst",
        ))
        .and(wiremock::matchers::body_string_contains("payload-bytes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00001234:000ABCDE:67521099:imgcopy::root@pam:"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path(
            "/api2/json/nodes/pve04/storage/local/content/local:vztmpl%2Fold.tar.zst",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00001235:000ABCDF:6752109A:imgdel::root@pam:"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/vzdump"))
        .and(body_json(json!({
            "vmid": 101,
            "compress": "zstd",
            "mode": "snapshot",
            "storage": "nas-backup"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00001236:000ABCE0:6752109B:vzdump:101:root@pam:"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .and(body_json(json!({
            "vmid": 101,
            "ostemplate": "local:backup/vzdump-lxc-101.tar.zst",
            "restore": 1,
            "storage": "local-lvm",
            "unprivileged": 0,
            "force": 1
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": "UPID:pve04:00001237:000ABCE1:6752109C:vzrestore:101:root@pam:"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let dir = tempfile::tempdir().unwrap();
    let tpl_path = dir.path().join("custom-trixie.tar.zst");
    fs::write(&tpl_path, b"payload-bytes").unwrap();

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let up = client
        .upload_template("pve04", "local", &tpl_path, "custom-trixie.tar.zst", 30)
        .await
        .unwrap();
    assert_eq!(
        up.as_str(),
        Some("UPID:pve04:00001234:000ABCDE:67521099:imgcopy::root@pam:")
    );

    let del = client
        .delete_storage_content("pve04", "local", "local:vztmpl/old.tar.zst")
        .await
        .unwrap();
    assert_eq!(
        del.as_str(),
        Some("UPID:pve04:00001235:000ABCDF:6752109A:imgdel::root@pam:")
    );

    let bkp = client
        .backup_guest(
            "pve04",
            &VzdumpOptions {
                vmid: 101,
                storage: Some("nas-backup"),
                compress: "zstd",
                mode: "snapshot",
            },
        )
        .await
        .unwrap();
    assert_eq!(
        bkp.as_str(),
        Some("UPID:pve04:00001236:000ABCE0:6752109B:vzdump:101:root@pam:")
    );

    let rst = client
        .restore_lxc(
            "pve04",
            &RestoreLxcOptions {
                vmid: 101,
                archive: "local:backup/vzdump-lxc-101.tar.zst",
                storage: Some("local-lvm"),
                unprivileged: Some(false),
                force: true,
            },
        )
        .await
        .unwrap();
    assert_eq!(
        rst.as_str(),
        Some("UPID:pve04:00001237:000ABCE1:6752109C:vzrestore:101:root@pam:")
    );
}

#[tokio::test]
async fn test_agent_ping_endpoint() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/ping"))
        .respond_with(ResponseTemplate::new(500).set_body_string("QEMU guest agent is not running"))
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    client.agent_ping("pve04", 201).await.unwrap();
    let err = client.agent_ping("pve04", 201).await.unwrap_err();
    assert!(
        matches!(err, PvectlError::Api { status: 500, .. }),
        "{err:?}"
    );
}

#[tokio::test]
async fn test_lxc_interfaces_ip_addresses_slaac_ula_ipv6() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc/108/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "name": "lo",
                    "inet": "127.0.0.1/8",
                    "inet6": "::1/128",
                    "ip-addresses": [
                        { "ip-address": "127.0.0.1", "ip-address-type": "inet", "prefix": 8 },
                        { "ip-address": "::1", "ip-address-type": "inet6", "prefix": 128 }
                    ]
                },
                {
                    "name": "eth0",
                    "inet": "192.168.1.108/24",
                    "inet6": "fe80::be24:11ff:fedf:eea6/64",
                    "hwaddr": "bc:24:11:df:ee:a6",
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

    let client = ProxmoxClient::new("pve03", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let ifaces = client.get_lxc_interfaces("pve03", 108).await.unwrap();
    assert_eq!(ifaces.len(), 2);
    assert_eq!(ifaces[1].ipv4, vec!["192.168.1.108"]);
    assert_eq!(
        ifaces[1].ipv6,
        vec![
            "fe80::be24:11ff:fedf:eea6",
            "fd8b:71d0:5c06:46c5:be24:11ff:fedf:eea6",
        ]
    );
}

#[tokio::test]
async fn test_permanent_500_errors_do_not_retry_and_transient_500_retries() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/ping"))
        .respond_with(ResponseTemplate::new(500).set_body_string("QEMU guest agent is not running"))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/102/interfaces"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "CT is not running\n"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(500).set_body_string("temporary cluster error"))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let err_agent = client.agent_ping("pve04", 201).await.unwrap_err();
    assert!(
        matches!(err_agent, PvectlError::Api { status: 500, .. }),
        "{err_agent:?}"
    );

    let err_ct = client.get_lxc_interfaces("pve04", 102).await.unwrap_err();
    assert!(
        matches!(err_ct, PvectlError::Api { status: 500, .. }),
        "{err_ct:?}"
    );

    let ver = client.get_version().await.unwrap();
    assert_eq!(ver.version, "8.3");
}

#[tokio::test]
async fn test_tier1_pve_client_endpoints() {
    let server = MockServer::start().await;
    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    // create_vm
    let mut extra = BTreeMap::new();
    extra.insert("balloon".to_string(), "0".to_string());
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .and(body_json(json!({
            "vmid": 301,
            "name": "web-vm",
            "memory": 2048,
            "cores": 2,
            "sockets": 1,
            "ostype": "l26",
            "scsihw": "virtio-scsi-single",
            "scsi0": "local-lvm:32",
            "net0": "virtio,bridge=vmbr0",
            "ide2": "local:iso/debian.iso,media=cdrom",
            "agent": "1",
            "start": 1,
            "balloon": "0"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:vmcreate" })))
        .mount(&server)
        .await;

    let upid = client
        .create_vm(
            "pve04",
            &CreateVmOptions {
                vmid: 301,
                name: "web-vm",
                memory: 2048,
                cores: 2,
                sockets: 1,
                ostype: "l26",
                scsihw: "virtio-scsi-single",
                disk: Some("local-lvm:32"),
                net0: Some("virtio,bridge=vmbr0"),
                iso: Some("local:iso/debian.iso,media=cdrom"),
                agent: true,
                start: true,
                extra: &extra,
            },
        )
        .await
        .unwrap();
    assert_eq!(upid, json!("UPID:vmcreate"));

    // restore_vm
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .and(body_json(json!({
            "vmid": 302,
            "archive": "local:backup/vzdump-qemu-201.vma.zst",
            "storage": "local-lvm",
            "force": 1,
            "start": 1
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:vmrestore" })))
        .mount(&server)
        .await;

    let res_upid = client
        .restore_vm(
            "pve04",
            &RestoreVmOptions {
                vmid: 302,
                archive: "local:backup/vzdump-qemu-201.vma.zst",
                storage: Some("local-lvm"),
                force: true,
                start: true,
            },
        )
        .await
        .unwrap();
    assert_eq!(res_upid, json!("UPID:vmrestore"));

    // migrate_guest (QEMU online=1, LXC restart=1)
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/migrate"))
        .and(body_json(json!({ "target": "pve02", "online": 1 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:mig-vm" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/migrate"))
        .and(body_json(json!({ "target": "pve02", "restart": 1 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:mig-ct" })))
        .mount(&server)
        .await;

    assert_eq!(
        client
            .migrate_guest("pve04", GuestKind::Qemu, 201, "pve02", true)
            .await
            .unwrap(),
        json!("UPID:mig-vm")
    );
    assert_eq!(
        client
            .migrate_guest("pve04", GuestKind::Lxc, 101, "pve02", true)
            .await
            .unwrap(),
        json!("UPID:mig-ct")
    );

    // template_guest & resize_guest_disk
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/template"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/lxc/101/resize"))
        .and(body_json(json!({ "disk": "rootfs", "size": "+10G" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    assert!(client
        .template_guest("pve04", GuestKind::Qemu, 201)
        .await
        .is_ok());
    assert!(client
        .resize_guest_disk("pve04", GuestKind::Lxc, 101, "rootfs", "+10G")
        .await
        .is_ok());

    // get_task_log
    let upid_str = "UPID:pve04:00001001:00000001:67521000:vzdump:101:root@pam:";
    Mock::given(method("GET"))
        .and(path(format!("/api2/json/nodes/pve04/tasks/{upid_str}/log")))
        .and(query_param("limit", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "n": 1, "t": "INFO: starting backup" }, { "n": 2, "t": "TASK OK" }]
        })))
        .mount(&server)
        .await;
    let logs = client
        .get_task_log("pve04", upid_str, Some(5))
        .await
        .unwrap();
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[1].t, "TASK OK");

    // get_storage_content & download_storage_url
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage/local/content"))
        .and(query_param("content", "iso"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "volid": "local:iso/debian.iso",
                "content": "iso",
                "format": "iso",
                "size": 629145600
            }]
        })))
        .mount(&server)
        .await;
    let items = client
        .get_storage_content("pve04", "local", Some("iso"))
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].node, "pve04");
    assert_eq!(items[0].storage, "local");

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/storage/local/download-url"))
        .and(body_json(json!({
            "url": "https://example.com/debian.iso",
            "filename": "debian.iso",
            "content": "iso",
            "checksum": "deadbeef",
            "checksum-algorithm": "sha256"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:dl" })))
        .mount(&server)
        .await;
    let dl_upid = client
        .download_storage_url(
            "pve04",
            "local",
            &DownloadUrlOptions {
                url: "https://example.com/debian.iso",
                filename: "debian.iso",
                content: "iso",
                checksum: Some("deadbeef"),
                checksum_algorithm: Some("sha256"),
            },
        )
        .await
        .unwrap();
    assert_eq!(dl_upid, json!("UPID:dl"));

    // agent_file_read & agent_file_write
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/file-read"))
        .and(query_param("file", "/etc/hostname"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "content": "k3s-node1\n", "truncated": 0 }
        })))
        .mount(&server)
        .await;
    let rd = client
        .agent_file_read("pve04", 201, "/etc/hostname")
        .await
        .unwrap();
    assert_eq!(rd.content, "k3s-node1\n");
    assert_eq!(rd.truncated, Some(false));

    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/file-write"))
        .and(body_json(json!({
            "file": "/tmp/hello.txt",
            "content": "hello\n",
            "encode": 1
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    client
        .agent_file_write("pve04", 201, "/tmp/hello.txt", "hello\n", Some(true))
        .await
        .unwrap();

    // get_node_rrddata & get_guest_rrddata
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/rrddata"))
        .and(query_param("timeframe", "day"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "time": 1000, "cpu": 0.12, "memused": 1024, "memtotal": 4096 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/rrddata"))
        .and(query_param("timeframe", "week"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "time": 2000, "cpu": 0.5, "mem": 2048, "maxmem": 8192 }]
        })))
        .mount(&server)
        .await;

    let n_rrd = client.get_node_rrddata("pve04", "day").await.unwrap();
    assert_eq!(n_rrd.len(), 1);
    assert_eq!(n_rrd[0].cpu, Some(0.12));

    let g_rrd = client
        .get_guest_rrddata("pve04", GuestKind::Qemu, 201, "week")
        .await
        .unwrap();
    assert_eq!(g_rrd.len(), 1);
    assert_eq!(g_rrd[0].mem, Some(2048.0));
}

#[tokio::test]
async fn test_tier2_api_methods() {
    let server = MockServer::start().await;
    let client = ProxmoxClient::new("pve04", &server.uri(), true, 5)
        .unwrap()
        .with_api_token("root@pam!pvectl=tok".to_string());

    // #58 PCI devices & cluster mappings
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/hardware/pci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "0000:01:00.0", "class": "0x030000", "vendor": "0x10de", "device": "0x2684", "iommugroup": 12 }]
        })))
        .mount(&server)
        .await;
    let pcis = client.get_pci_devices("pve04").await.unwrap();
    assert_eq!(pcis[0].node, "pve04");
    assert_eq!(pcis[0].id, "0000:01:00.0");

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/mapping/pci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "gpu0", "map": ["node=pve04,path=0000:01:00.0"] }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/mapping/pci"))
        .and(body_json(
            json!({"id":"gpu1","map":["node=pve04,path=0000:02:00.0"]}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/mapping/usb/key0"))
        .and(body_json(json!({"map":["node=pve04,id=1d6b:0002"]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/mapping/usb/key0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    assert_eq!(client.get_cluster_mappings("pci").await.unwrap().len(), 1);
    client
        .create_cluster_mapping(
            "pci",
            &json!({"id":"gpu1","map":["node=pve04,path=0000:02:00.0"]}),
        )
        .await
        .unwrap();
    client
        .update_cluster_mapping("usb", "key0", &json!({"map":["node=pve04,id=1d6b:0002"]}))
        .await
        .unwrap();
    client.delete_cluster_mapping("usb", "key0").await.unwrap();

    // #59 Services, APT, Repos, Certs, Subscription
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/services"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "service": "pveproxy", "state": "running", "active-state": "active" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/services/pveproxy/restart"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1" })))
        .mount(&server)
        .await;
    assert_eq!(
        client.get_node_services("pve04").await.unwrap()[0].service,
        "pveproxy"
    );
    assert_eq!(
        client
            .manage_node_service("pve04", "pveproxy", "restart")
            .await
            .unwrap(),
        json!("UPID:pve04:1")
    );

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
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:2" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/apt/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "Package": "proxmox-ve", "Version": "8.2.0" }]
        })))
        .mount(&server)
        .await;
    assert_eq!(
        client.get_apt_updates("pve04").await.unwrap()[0].package,
        "pve-manager"
    );
    assert_eq!(
        client.run_apt_update("pve04", true).await.unwrap(),
        json!("UPID:pve04:2")
    );
    assert_eq!(
        client.get_apt_versions("pve04").await.unwrap()[0].package,
        "proxmox-ve"
    );

    // APT repositories: PUT adds handle, POST toggles enabled
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/apt/repositories"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "files": [], "standard-repos": [{ "handle": "no-subscription", "status": 0 }] }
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
        .and(body_json(json!({"path": "/etc/apt/sources.list.d/pve-enterprise.list", "index": 0, "enabled": 0})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    assert_eq!(
        client
            .get_apt_repositories("pve04")
            .await
            .unwrap()
            .standard_repos
            .len(),
        1
    );
    client
        .add_apt_repository("pve04", "no-subscription")
        .await
        .unwrap();
    client
        .change_apt_repository_state(
            "pve04",
            "/etc/apt/sources.list.d/pve-enterprise.list",
            0,
            false,
        )
        .await
        .unwrap();

    // Certs & subscription
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/certificates/info"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "filename": "pve-ssl.pem", "subject": "/CN=pve04.lan" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/certificates/acme/certificate"))
        .and(body_json(json!({"force": 1})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:3" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/certificates/acme/certificate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:4" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/certificates/custom"))
        .and(body_json(
            json!({"certificates": "CERT", "key": "KEY", "force": 1, "restart": 0}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/subscription"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "NotFound" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/subscription"))
        .and(body_json(json!({"key": "pve1c-test"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    assert_eq!(
        client.get_node_certificates("pve04").await.unwrap().len(),
        1
    );
    assert_eq!(
        client
            .renew_acme_certificate("pve04", true, false)
            .await
            .unwrap(),
        json!("UPID:pve04:3")
    );
    assert_eq!(
        client
            .renew_acme_certificate("pve04", false, true)
            .await
            .unwrap(),
        json!("UPID:pve04:4")
    );
    client
        .upload_custom_certificate("pve04", "CERT", "KEY", true, false)
        .await
        .unwrap();
    assert_eq!(
        client.get_node_subscription("pve04").await.unwrap().status,
        "NotFound"
    );
    client
        .set_node_subscription("pve04", "pve1c-test")
        .await
        .unwrap();

    // #60 Node networking
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/network"))
        .and(query_param("type", "bridge"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "iface": "vmbr0", "type": "bridge", "active": 1, "autostart": 1, "cidr": "192.0.2.10/24" }]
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
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/network"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    assert_eq!(
        client
            .get_node_network("pve04", Some("bridge"))
            .await
            .unwrap()[0]
            .iface,
        "vmbr0"
    );
    client
        .create_node_network("pve04", &json!({"iface": "vmbr1", "type": "bridge"}))
        .await
        .unwrap();
    client
        .update_node_network("pve04", "vmbr1", &json!({"type": "bridge"}))
        .await
        .unwrap();
    client.delete_node_network("pve04", "vmbr1").await.unwrap();
    client.apply_node_network("pve04").await.unwrap();
    client.revert_node_network("pve04").await.unwrap();

    // #61 Cluster log, backup-schedule, HA, pool, replication
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/log"))
        .and(query_param("max", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "time": 1700000000, "node": "pve04", "user": "root@pam", "tag": "pvedaemon", "pri": 6, "msg": "ok" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/backup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": "backup-1", "schedule": "daily", "storage": "pbs" }]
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
            "data": [{ "sid": "vm:201", "state": "started" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "group": "prod", "nodes": "pve04,pve02" }]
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
            "data": [{ "poolid": "prod" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/pools/prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "comment": "prod", "members": [] }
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
            "data": [{ "id": "101-0", "guest": 101, "target": "pve02" }]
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
        .and(query_param("force", "1"))
        .and(query_param("keep", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    assert_eq!(client.get_cluster_log(Some(10)).await.unwrap().len(), 1);
    assert_eq!(
        client.get_backup_schedules().await.unwrap()[0].id,
        "backup-1"
    );
    client
        .create_backup_schedule(&json!({"schedule":"daily","storage":"pbs"}))
        .await
        .unwrap();
    client
        .update_backup_schedule("backup-1", &json!({"enabled":0}))
        .await
        .unwrap();
    client.delete_backup_schedule("backup-1").await.unwrap();

    assert_eq!(client.get_ha_resources().await.unwrap()[0].sid, "vm:201");
    assert_eq!(client.get_ha_groups().await.unwrap()[0].group, "prod");
    client
        .add_ha_resource(&json!({"sid":"vm:201"}))
        .await
        .unwrap();
    client
        .update_ha_resource("vm:201", &json!({"state":"stopped"}))
        .await
        .unwrap();
    client.delete_ha_resource("vm:201").await.unwrap();

    assert_eq!(client.get_pools().await.unwrap()[0].poolid, "prod");
    assert_eq!(client.get_pool("prod").await.unwrap().poolid, "prod");
    client.create_pool("dev", Some("dev")).await.unwrap();
    client
        .update_pool("prod", &json!({"vms":"101"}))
        .await
        .unwrap();
    client.delete_pool("prod").await.unwrap();

    assert_eq!(client.get_replication_jobs().await.unwrap()[0].id, "101-0");
    client
        .create_replication_job(&json!({"id":"101-0","target":"pve02","type":"local"}))
        .await
        .unwrap();
    client
        .update_replication_job("101-0", &json!({"rate":20}))
        .await
        .unwrap();
    client
        .delete_replication_job("101-0", true, true)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_tier3_ceph_firewall_sdn_access_and_infra_api() {
    let server = MockServer::start().await;
    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    // --- #62 Ceph ---
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/status"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "health": { "status": "HEALTH_OK" } } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ceph/status"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "health": { "status": "HEALTH_WARN" } } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/pool"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "pool_name": "rbd", "pool": 1, "size": 3 }] })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/ceph/pool"))
        .and(body_json(json!({ "name": "fast-rbd", "size": 3 })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:ceph:0:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/ceph/pool/fast-rbd"))
        .and(query_param("remove_storages", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/ceph/pool/keep-storage"))
        .and(query_param("remove_storages", "0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/osd"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "flags": "noout", "root": { "children": [] } } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/ceph/mon"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "name": "pve04", "quorum": 1, "rank": 0 }] })),
        )
        .mount(&server)
        .await;

    assert_eq!(
        client.get_ceph_status("pve04").await.unwrap()["health"]["status"],
        "HEALTH_OK"
    );
    assert_eq!(
        client.get_cluster_ceph_status().await.unwrap()["health"]["status"],
        "HEALTH_WARN"
    );
    let pools = client.get_ceph_pools("pve04").await.unwrap();
    assert_eq!(pools[0].node, "pve04");
    assert_eq!(pools[0].pool_name, "rbd");
    client
        .create_ceph_pool("pve04", &json!({ "name": "fast-rbd", "size": 3 }))
        .await
        .unwrap();
    client
        .delete_ceph_pool("pve04", "fast-rbd", true)
        .await
        .unwrap();
    client
        .delete_ceph_pool("pve04", "keep-storage", false)
        .await
        .unwrap();
    assert_eq!(
        client.get_ceph_osds("pve04").await.unwrap()["flags"],
        "noout"
    );
    let mons = client.get_ceph_monitors("pve04").await.unwrap();
    assert_eq!(mons[0].quorum, Some(true));

    // --- #63 Firewall ---
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/rules"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({ "data": [{ "pos": 0, "type": "in", "action": "ACCEPT", "enable": 1 }] }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/firewall/rules"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/rules/0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/firewall/aliases"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "name": "lan", "cidr": "192.168.1.0/24" }] })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/firewall/aliases"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/firewall/aliases/lan"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/firewall/aliases/lan"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/groups"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "group": "web", "comment": "web ports" }] })),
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

    assert_eq!(
        client.get_firewall_rules("cluster/firewall").await.unwrap()[0].enable,
        Some(true)
    );
    client
        .add_firewall_rule(
            "cluster/firewall",
            &json!({ "type": "in", "action": "ACCEPT" }),
        )
        .await
        .unwrap();
    client
        .delete_firewall_rule("cluster/firewall", 0)
        .await
        .unwrap();
    assert_eq!(
        client
            .get_firewall_aliases("nodes/pve04/firewall")
            .await
            .unwrap()[0]
            .name,
        "lan"
    );
    client
        .create_firewall_alias(
            "nodes/pve04/firewall",
            &json!({ "name": "lan", "cidr": "192.168.1.0/24" }),
        )
        .await
        .unwrap();
    client
        .update_firewall_alias(
            "nodes/pve04/firewall",
            "lan",
            &json!({ "cidr": "10.0.0.0/8" }),
        )
        .await
        .unwrap();
    client
        .delete_firewall_alias("nodes/pve04/firewall", "lan")
        .await
        .unwrap();
    assert_eq!(client.get_security_groups().await.unwrap()[0].group, "web");
    client
        .create_security_group("web", Some("web ports"))
        .await
        .unwrap();
    assert_eq!(
        client.get_security_group_rules("web").await.unwrap().len(),
        1
    );
    client
        .add_security_group_rule("web", &json!({ "type": "in", "action": "ACCEPT" }))
        .await
        .unwrap();
    client.delete_security_group_rule("web", 0).await.unwrap();
    client.delete_security_group("web").await.unwrap();

    // --- #64 SDN ---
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
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": "UPID:pve04:1:2:3:sdnreload:0:" })),
        )
        .mount(&server)
        .await;

    assert_eq!(client.get_sdn_zones().await.unwrap()[0].zone, "z1");
    client
        .create_sdn_zone(&json!({ "zone": "z1", "type": "vlan" }))
        .await
        .unwrap();
    client.delete_sdn_zone("z1").await.unwrap();
    assert_eq!(
        client.get_sdn_vnets().await.unwrap()[0].vlanaware,
        Some(true)
    );
    client
        .create_sdn_vnet(&json!({ "vnet": "vn10", "zone": "z1" }))
        .await
        .unwrap();
    client.delete_sdn_vnet("vn10").await.unwrap();
    assert!(client
        .apply_sdn()
        .await
        .unwrap()
        .as_str()
        .unwrap()
        .starts_with("UPID:"));

    // --- #65 Access ---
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
        .and(body_json(
            json!({ "privs": "Datastore.Audit", "append": 1 }),
        ))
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
        .respond_with(
            ResponseTemplate::new(200).set_body_json(
                json!({ "data": [{ "path": "/", "type": "user", "ugid": "alice@pve", "roleid": "PVEAuditor", "propagate": 1 }] }),
            ),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/access/acl"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    assert_eq!(client.get_users().await.unwrap()[0].userid, "alice@pve");
    client
        .create_user(&json!({ "userid": "alice@pve" }))
        .await
        .unwrap();
    client.delete_user("alice@pve").await.unwrap();
    assert_eq!(client.get_roles().await.unwrap()[0].roleid, "AuditorPlus");
    client.create_role("AuditorPlus", "VM.Audit").await.unwrap();
    client
        .update_role("AuditorPlus", "Datastore.Audit", true)
        .await
        .unwrap();
    client.delete_role("AuditorPlus").await.unwrap();
    assert_eq!(client.get_acls().await.unwrap()[0].roleid, "PVEAuditor");
    client
        .update_acl(&json!({ "path": "/", "roles": "PVEAuditor", "users": "alice@pve" }))
        .await
        .unwrap();

    // --- #66 Infra Utilities ---
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/metrics/server"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "id": "influx1", "type": "influxdb", "server": "10.0.0.5", "port": 8086, "disable": 0 }] })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/metrics/server/influx1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "id": "influx1", "type": "influxdb" } })),
        )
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
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/config"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": "UPID:pve04:1:2:3:clustercreate:0:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/config/join"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "preferred_node": "pve04", "nodelist": [] } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/config/join"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": "UPID:pve04:1:2:3:clusterjoin:0:" })),
        )
        .mount(&server)
        .await;

    assert_eq!(client.get_metric_servers().await.unwrap()[0].id, "influx1");
    assert_eq!(
        client.get_metric_server("influx1").await.unwrap()["id"],
        "influx1"
    );
    client
        .create_metric_server(
            &json!({ "id": "influx1", "type": "influxdb", "server": "10.0.0.5", "port": 8086 }),
        )
        .await
        .unwrap();
    client
        .update_metric_server("influx1", &json!({ "port": 8087 }))
        .await
        .unwrap();
    client.delete_metric_server("influx1").await.unwrap();
    client
        .add_storage_definition(&json!({ "storage": "nfs-bak", "type": "nfs" }))
        .await
        .unwrap();
    client
        .update_storage_definition("nfs-bak", &json!({ "content": "backup" }))
        .await
        .unwrap();
    client.delete_storage_definition("nfs-bak").await.unwrap();
    client
        .create_cluster(&json!({ "clustername": "homelab" }))
        .await
        .unwrap();
    assert_eq!(
        client.get_cluster_join_info().await.unwrap()["preferred_node"],
        "pve04"
    );
    client
        .join_cluster(&json!({ "hostname": "pve01", "fingerprint": "AA:BB", "password": "pw" }))
        .await
        .unwrap();
}

#[tokio::test]
async fn test_tier4_proxmox_client_apis() {
    let server = MockServer::start().await;
    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    // #67: storage defs, info, scan, upload, prunebackups, subscription update, tasks stop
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
            "data": { "volid": "local:iso/debian.iso", "size": 1024, "format": "iso" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/scan/nfs"))
        .and(query_param("server", "10.0.0.10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "path": "/exports/pve", "options": "10.0.0.0/24" }]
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
        .and(body_json(json!({ "force": 1 })))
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

    assert_eq!(
        client.get_storage_definitions().await.unwrap()[0].storage,
        "local"
    );
    assert_eq!(
        client
            .get_storage_volume_info("pve04", "local", "local:iso/debian.iso")
            .await
            .unwrap()["format"],
        "iso"
    );
    assert_eq!(
        client
            .scan_storage("pve04", "nfs", &[("server", "10.0.0.10".to_string())])
            .await
            .unwrap()[0]["path"],
        "/exports/pve"
    );
    let tmp_iso = tempfile::NamedTempFile::new().unwrap();
    fs::write(tmp_iso.path(), b"iso-bytes").unwrap();
    assert_eq!(
        client
            .upload_storage_content("pve04", "local", "iso", tmp_iso.path(), "test.iso", 10)
            .await
            .unwrap(),
        "UPID:pve04:1:2:3:imgcopy:"
    );
    assert_eq!(
        client
            .dry_run_prune_backups(
                "pve04",
                "local",
                &[("prune-backups", "keep-last=2".to_string())],
            )
            .await
            .unwrap()[0]
            .mark
            .as_deref(),
        Some("keep")
    );
    assert_eq!(
        client
            .prune_backups(
                "pve04",
                "local",
                &[("prune-backups", "keep-last=2".to_string())],
            )
            .await
            .unwrap(),
        "UPID:pve04:1:2:3:prune:"
    );
    client
        .update_node_subscription("pve04", true)
        .await
        .unwrap();
    client
        .stop_task("pve04", "UPID:pve04:1:2:3:backup:101:root@pam:")
        .await
        .unwrap();

    // #68: node disks, smart, zfs, lvm, lvmthin, dir, wipe
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/list"))
        .and(query_param("include-partitions", "1"))
        .and(query_param("skipsmart", "1"))
        .and(query_param("type", "unused"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "devpath": "/dev/sdb", "type": "ssd", "size": 500000000000u64, "health": "PASSED" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/smart"))
        .and(query_param("disk", "/dev/sdb"))
        .and(query_param("healthonly", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "health": "PASSED", "type": "sat" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/zfs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "name": "tank", "size": 1000, "alloc": 200, "free": 800, "health": "ONLINE" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/zfs/tank"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "name": "tank", "state": "ONLINE" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/disks/zfs"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": "UPID:pve04:1:2:3:zfscreate:" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/disks/lvm"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "children": [{ "name": "pve", "size": 1024, "free": 128, "lvcount": 3 }] }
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
        .and(body_json(json!({ "disk": "/dev/sdb" })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": "UPID:pve04:1:2:3:wipe:" })),
        )
        .mount(&server)
        .await;

    assert_eq!(
        client
            .get_node_disks("pve04", true, true, Some("unused"))
            .await
            .unwrap()[0]
            .devpath,
        "/dev/sdb"
    );
    assert_eq!(
        client
            .get_node_disk_smart("pve04", "/dev/sdb", true)
            .await
            .unwrap()
            .health
            .as_deref(),
        Some("PASSED")
    );
    assert_eq!(
        client.get_node_zfs_pools("pve04").await.unwrap()[0].name,
        "tank"
    );
    assert_eq!(
        client.get_node_zfs_pool("pve04", "tank").await.unwrap()["state"],
        "ONLINE"
    );
    client
        .create_node_zfs_pool("pve04", &json!({ "name": "tank", "devices": "/dev/sdb" }))
        .await
        .unwrap();
    assert_eq!(client.get_node_lvm("pve04").await.unwrap()[0].name, "pve");
    assert_eq!(
        client.get_node_lvmthin("pve04").await.unwrap()[0].lv,
        "data"
    );
    assert_eq!(
        client.get_node_directory_storages("pve04").await.unwrap()[0].path,
        "/mnt/pve/nvme"
    );
    client.wipe_node_disk("pve04", "/dev/sdb").await.unwrap();

    // #69: node power, dns, hosts, time, journal
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/status"))
        .and(body_json(json!({ "command": "reboot" })))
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
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/dns"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/hosts"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "data": "127.0.0.1 localhost\n", "digest": "abc123" }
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
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/time"))
        .and(body_json(json!({ "timezone": "America/Los_Angeles" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .and(query_param("lastentries", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": ["line one", "line two"]
        })))
        .mount(&server)
        .await;

    client.set_node_power("pve04", "reboot").await.unwrap();
    assert_eq!(
        client.get_node_dns("pve04").await.unwrap().dns1.as_deref(),
        Some("1.1.1.1")
    );
    client
        .set_node_dns("pve04", &json!({ "dns1": "9.9.9.9" }))
        .await
        .unwrap();
    assert_eq!(
        client
            .get_node_hosts("pve04")
            .await
            .unwrap()
            .digest
            .as_deref(),
        Some("abc123")
    );
    client
        .set_node_hosts("pve04", &json!({ "data": "127.0.0.1 localhost\n" }))
        .await
        .unwrap();
    assert_eq!(
        client
            .get_node_time("pve04")
            .await
            .unwrap()
            .timezone
            .as_deref(),
        Some("UTC")
    );
    client
        .set_node_time("pve04", "America/Los_Angeles")
        .await
        .unwrap();
    assert_eq!(
        client
            .get_node_journal("pve04", &[("lastentries", "10".to_string())])
            .await
            .unwrap()
            .len(),
        2
    );

    // #70: move_disk, move_volume, pending, cloudinit dump/regen, agent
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
            "data": [{ "key": "memory", "value": 2048, "pending": 4096 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/cloudinit/dump"))
        .and(query_param("type", "user"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": "#cloud-config\nhostname: vm" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/nodes/pve04/qemu/201/cloudinit"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/info"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "result": { "version": "8.2.0", "supported_commands": [] } }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/get-osinfo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "result": { "id": "debian", "pretty-name": "Debian 13" } }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/get-fsinfo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "result": [{ "mountpoint": "/", "name": "vda1", "type": "ext4" }] }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/shutdown"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/set-user-password",
        ))
        .and(body_json(json!({ "username": "ops", "password": "pw1" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/set-user-password",
        ))
        .and(body_json(
            json!({ "username": "ops", "password": "$6$hashed", "crypted": 1 }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    client
        .move_vm_disk("pve04", 201, &json!({ "disk": "scsi0", "storage": "ceph" }))
        .await
        .unwrap();
    client
        .move_ct_volume(
            "pve04",
            101,
            &json!({ "volume": "rootfs", "storage": "ceph" }),
        )
        .await
        .unwrap();
    assert_eq!(
        client
            .get_guest_pending("pve04", GuestKind::Qemu, 201)
            .await
            .unwrap()[0]
            .key,
        "memory"
    );
    assert!(client
        .get_vm_cloudinit_dump("pve04", 201, "user")
        .await
        .unwrap()
        .contains("#cloud-config"));
    client.regenerate_vm_cloudinit("pve04", 201).await.unwrap();
    assert_eq!(
        client.agent_info("pve04", 201).await.unwrap()["result"]["version"],
        "8.2.0"
    );
    assert_eq!(
        client.agent_get_osinfo("pve04", 201).await.unwrap()["result"]["id"],
        "debian"
    );
    assert_eq!(
        client.agent_get_fsinfo("pve04", 201).await.unwrap()["result"][0]["mountpoint"],
        "/"
    );
    client.agent_shutdown("pve04", 201).await.unwrap();
    client
        .agent_set_user_password("pve04", 201, "ops", "pw1", false)
        .await
        .unwrap();
    client
        .agent_set_user_password("pve04", 201, "ops", "$6$hashed", true)
        .await
        .unwrap();

    // #71: firewall options & ipset (verifying CIDR %2F path encoding)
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
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .and(query_param("force", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/firewall/ipset/allowlist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "cidr": "10.0.0.0/24", "nomatch": 0 }]
        })))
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

    assert_eq!(
        client
            .get_firewall_options("cluster/firewall")
            .await
            .unwrap()["policy_in"],
        "DROP"
    );
    client
        .set_firewall_options("cluster/firewall", &json!({ "enable": 1 }))
        .await
        .unwrap();
    assert_eq!(
        client
            .get_firewall_ipsets("cluster/firewall")
            .await
            .unwrap()[0]
            .name,
        "allowlist"
    );
    client
        .create_firewall_ipset("cluster/firewall", &json!({ "name": "allowlist" }))
        .await
        .unwrap();
    assert_eq!(
        client
            .get_firewall_ipset_entries("cluster/firewall", "allowlist")
            .await
            .unwrap()[0]
            .cidr,
        "10.0.0.0/24"
    );
    client
        .add_firewall_ipset_entry(
            "cluster/firewall",
            "allowlist",
            &json!({ "cidr": "10.0.0.0/24" }),
        )
        .await
        .unwrap();
    client
        .delete_firewall_ipset_entry("cluster/firewall", "allowlist", "10.0.0.0/24")
        .await
        .unwrap();
    client
        .delete_firewall_ipset("cluster/firewall", "allowlist", true)
        .await
        .unwrap();

    // #91: node firewall log
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "20"))
        .and(query_param("start", "10"))
        .and(query_param("since", "1700000000"))
        .and(query_param("until", "1700003600"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "n": 10, "t": "0 5 - 10/Dec/2026:10:00:00 +0000 policy DROP: IN=vmbr0" },
                { "n": 11, "t": "0 5 - 10/Dec/2026:10:00:01 +0000 policy ACCEPT: IN=vmbr0" }
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;
    let fw_log = client
        .get_firewall_log(
            "pve01",
            &[
                ("limit", "20".to_string()),
                ("start", "10".to_string()),
                ("since", "1700000000".to_string()),
                ("until", "1700003600".to_string()),
            ],
        )
        .await
        .unwrap();
    assert_eq!(fw_log.len(), 2);
    assert_eq!(fw_log[0].n, 10);
    assert!(fw_log[0].t.contains("policy DROP"));

    // #72: access token/groups/domains & cluster resources/options/notifications
    Mock::given(method("GET"))
        .and(path("/api2/json/access/users/ops@pve/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "tokenid": "ci", "privsep": 0 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/users/ops@pve/token/ci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "full-tokenid": "ops@pve!ci", "value": "secret-uuid", "info": { "tokenid": "ci", "privsep": 0 } }
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/access/users/ops@pve/token/ci"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/access/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "groupid": "admins", "comment": "Administrators" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/access/groups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/access/groups/admins"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/access/groups/admins"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/access/domains"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "realm": "pam", "type": "pam", "default": 1 }]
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
            "data": [{ "id": "qemu/201", "type": "qemu", "node": "pve04", "vmid": 201, "status": "running" }]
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
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/notifications/targets"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "name": "mail-default", "type": "sendmail", "origin": "builtin" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/notifications/matchers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "name": "default-matcher", "mode": "all", "target": ["mail-default"] }]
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

    assert_eq!(
        client.get_user_tokens("ops@pve").await.unwrap()[0].tokenid,
        "ci"
    );
    assert_eq!(
        client
            .create_user_token("ops@pve", "ci", &json!({ "privsep": 0 }))
            .await
            .unwrap()
            .value,
        "secret-uuid"
    );
    client.delete_user_token("ops@pve", "ci").await.unwrap();
    assert_eq!(client.get_groups().await.unwrap()[0].groupid, "admins");
    client
        .create_group(&json!({ "groupid": "admins" }))
        .await
        .unwrap();
    client
        .update_group("admins", &json!({ "comment": "updated" }))
        .await
        .unwrap();
    client.delete_group("admins").await.unwrap();
    assert_eq!(client.get_domains().await.unwrap()[0].realm, "pam");
    client
        .sync_domain("ldap", &json!({ "dry-run": 1 }))
        .await
        .unwrap();
    assert_eq!(
        client.get_cluster_resources(Some("vm")).await.unwrap()[0].id,
        "qemu/201"
    );
    assert_eq!(
        client.get_cluster_options().await.unwrap()["keyboard"],
        "en-us"
    );
    client
        .set_cluster_options(&json!({ "keyboard": "en-us" }))
        .await
        .unwrap();
    assert_eq!(
        client.get_notification_targets().await.unwrap()[0].name,
        "mail-default"
    );
    assert_eq!(
        client.get_notification_matchers().await.unwrap()[0].name,
        "default-matcher"
    );
    client
        .test_notification_target("mail-default")
        .await
        .unwrap();
}

#[tokio::test]
async fn test_firewall_log_tail_first_pagination() {
    // 1. Numeric `total` > `limit` with `since`/`until` and omitted `start` fetches tail page `start = total - limit`.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "5"))
        .and(query_param("since", "1700000000"))
        .and(query_param("until", "1700003600"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 100,
            "data": [
                {"n": 1, "t": "head entry 1"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "5"))
        .and(query_param("since", "1700000000"))
        .and(query_param("until", "1700003600"))
        .and(query_param("start", "95"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 100,
            "data": [
                {"n": 96, "t": "tail entry 96"},
                {"n": 100, "t": "tail entry 100"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;
    let client = ProxmoxClient::new("pve01", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let tail = client
        .get_firewall_log(
            "pve01",
            &[
                ("limit", "5".to_string()),
                ("since", "1700000000".to_string()),
                ("until", "1700003600".to_string()),
            ],
        )
        .await
        .unwrap();
    assert_eq!(tail.len(), 2);
    assert_eq!(tail[0].n, 96);
    assert_eq!(tail[1].t, "tail entry 100");

    // 2. Stringified `total` ("120") > `limit` (5) triggers tail page `start = 115`.
    let server_str = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": "120",
            "data": [{"n": 1, "t": "head"}]
        })))
        .expect(1)
        .mount(&server_str)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "5"))
        .and(query_param("start", "115"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": "120",
            "data": [{"n": 116, "t": "tail str"}]
        })))
        .expect(1)
        .mount(&server_str)
        .await;
    let client_str = ProxmoxClient::new("pve01", &server_str.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let tail_str = client_str
        .get_firewall_log("pve01", &[("limit", "5".to_string())])
        .await
        .unwrap();
    assert_eq!(tail_str.len(), 1);
    assert_eq!(tail_str[0].n, 116);

    // 3. Explicit `start` makes only 1 GET even when `total > limit`.
    let server_explicit = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "5"))
        .and(query_param("start", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 100,
            "data": [{"n": 10, "t": "explicit"}]
        })))
        .expect(1)
        .mount(&server_explicit)
        .await;
    let client_explicit = ProxmoxClient::new("pve01", &server_explicit.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let explicit = client_explicit
        .get_firewall_log(
            "pve01",
            &[("limit", "5".to_string()), ("start", "10".to_string())],
        )
        .await
        .unwrap();
    assert_eq!(explicit.len(), 1);
    assert_eq!(explicit[0].n, 10);

    // 4. `total <= limit` makes only 1 GET.
    let server_small = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "50"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2,
            "data": [{"n": 1, "t": "a"}, {"n": 2, "t": "b"}]
        })))
        .expect(1)
        .mount(&server_small)
        .await;
    let client_small = ProxmoxClient::new("pve01", &server_small.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let small = client_small
        .get_firewall_log("pve01", &[("limit", "50".to_string())])
        .await
        .unwrap();
    assert_eq!(small.len(), 2);

    // 5. `limit == 0` makes only 1 GET.
    let server_zero = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/firewall/log"))
        .and(query_param("limit", "0"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 50,
            "data": []
        })))
        .expect(1)
        .mount(&server_zero)
        .await;
    let client_zero = ProxmoxClient::new("pve01", &server_zero.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let zero = client_zero
        .get_firewall_log("pve01", &[("limit", "0".to_string())])
        .await
        .unwrap();
    assert!(zero.is_empty());
}

fn gzip_stored(data: &[u8]) -> Vec<u8> {
    assert!(data.len() <= u16::MAX as usize);
    let mut crc: u32 = 0xffff_ffff;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc = !crc;

    let len = data.len() as u16;
    let mut out = Vec::with_capacity(10 + 5 + data.len() + 8);
    // RFC 1952 gzip header (ID1, ID2, CM=deflate, FLG=0, MTIME=0, XFL=0, OS=unknown)
    out.extend_from_slice(&[0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff]);
    // Uncompressed DEFLATE final block (BFINAL=1, BTYPE=00)
    out.push(0x01);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&(!len).to_le_bytes());
    out.extend_from_slice(data);
    // RFC 1952 trailer: CRC32 and ISIZE (little-endian u32)
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

#[tokio::test]
async fn test_node_journal_gzip_response() {
    let server = MockServer::start().await;
    let body = serde_json::to_vec(&json!({
        "data": ["cursor-a", "line 1", "line 2", "cursor-b"]
    }))
    .unwrap();
    let gz = gzip_stored(&body);

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .and(query_param("lastentries", "10"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("Content-Encoding", "gzip")
                .insert_header("Content-Type", "application/json")
                .set_body_bytes(gz),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let lines = client
        .get_node_journal("pve04", &[("lastentries", "10".to_string())])
        .await
        .unwrap();
    assert_eq!(lines, vec!["cursor-a", "line 1", "line 2", "cursor-b"]);
}

#[tokio::test]
async fn test_firewall_log_filters_no_content_sentinel() {
    // 1. total=1 with single sentinel row -> empty
    let s1 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/firewall/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{"n": 1, "t": "no content"}]
        })))
        .mount(&s1)
        .await;
    let c1 = ProxmoxClient::new("pve04", &s1.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    assert!(c1
        .get_firewall_log("pve04", &[("limit", "10".to_string())])
        .await
        .unwrap()
        .is_empty());

    // 2. missing total with single sentinel row -> empty
    let s2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/firewall/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"n": 1, "t": "no content"}]
        })))
        .mount(&s2)
        .await;
    let c2 = ProxmoxClient::new("pve04", &s2.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    assert!(c2
        .get_firewall_log("pve04", &[("limit", "10".to_string())])
        .await
        .unwrap()
        .is_empty());

    // 3. total=2 with sentinel + real entry -> both preserved untouched
    let s3 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/firewall/log"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2,
            "data": [
                {"n": 1, "t": "no content"},
                {"n": 2, "t": "real"}
            ]
        })))
        .mount(&s3)
        .await;
    let c3 = ProxmoxClient::new("pve04", &s3.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let both = c3
        .get_firewall_log("pve04", &[("limit", "10".to_string())])
        .await
        .unwrap();
    assert_eq!(both.len(), 2);
    assert_eq!(both[0].t, "no content");
    assert_eq!(both[1].t, "real");
}

#[tokio::test]
async fn test_ha_rules_and_migrated_groups_no_retry() {
    // 1. get_ha_rules success
    let s_ok = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/rules"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "rule": "pin-prod",
                    "type": "node-affinity",
                    "resources": "vm:101,ct:200",
                    "nodes": "pve01:2,pve02:1",
                    "strict": 1,
                    "disable": 0,
                    "comment": "preferred nodes"
                }
            ]
        })))
        .expect(1)
        .mount(&s_ok)
        .await;
    let c_ok = ProxmoxClient::new("pve01", &s_ok.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let rules = c_ok.get_ha_rules().await.unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].rule, "pin-prod");
    assert_eq!(rules[0].strict, Some(true));
    assert_eq!(rules[0].disable, Some(false));

    // 2. get_ha_rules HTTP 501 does not retry
    let s_501 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/rules"))
        .respond_with(
            ResponseTemplate::new(501)
                .set_body_json(json!({"data": null, "message": "not implemented\n"})),
        )
        .expect(1)
        .mount(&s_501)
        .await;
    let c_501 = ProxmoxClient::new("pve04", &s_501.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let err = c_501.get_ha_rules().await.unwrap_err();
    assert!(matches!(err, PvectlError::Api { status: 501, .. }));

    // 3. get_ha_groups HTTP 500 migrated error does not retry
    let s_mig = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/ha/groups"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "data": null,
            "message": "cannot index groups: ha groups have been migrated to rules\n"
        })))
        .expect(1)
        .mount(&s_mig)
        .await;
    let c_mig = ProxmoxClient::new("pve01", &s_mig.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let err = c_mig.get_ha_groups().await.unwrap_err();
    assert!(matches!(
        err,
        PvectlError::Api { status: 500, ref message, .. }
            if message.contains("ha groups have been migrated to rules")
    ));
}

#[tokio::test]
async fn test_node_journal_pve8_truncated_and_pve9_errors() {
    // 1. PVE 8 truncated empty window (plain) -> empty Vec
    let s_plain = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"data\":["))
        .mount(&s_plain)
        .await;
    let c_plain = ProxmoxClient::new("pve04", &s_plain.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    assert!(c_plain
        .get_node_journal("pve04", &[("since", "2099-01-01".to_string())])
        .await
        .unwrap()
        .is_empty());

    // 2. PVE 8 truncated empty window (gzip) -> empty Vec
    let s_gz = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("Content-Encoding", "gzip")
                .insert_header("Content-Type", "application/json")
                .set_body_bytes(gzip_stored(b"{\"data\":[")),
        )
        .mount(&s_gz)
        .await;
    let c_gz = ProxmoxClient::new("pve04", &s_gz.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    assert!(c_gz
        .get_node_journal("pve04", &[("since", "2099-01-01".to_string())])
        .await
        .unwrap()
        .is_empty());

    // 3. PVE 9 future window ("Cannot assign requested address") -> empty Vec
    let s_future = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [],
            "error": "Failed to get cursor: Cannot assign requested address\n",
            "success": 0
        })))
        .mount(&s_future)
        .await;
    let c_future = ProxmoxClient::new("pve01", &s_future.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    assert!(c_future
        .get_node_journal("pve01", &[("since", "4070908800".to_string())])
        .await
        .unwrap()
        .is_empty());

    // 4. PVE 9 invalid cursor -> PvectlError::Api { status: 200, .. }
    let s_err = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [],
            "error": "Failed to seek to begin/cursor: Invalid argument\n",
            "success": 0
        })))
        .mount(&s_err)
        .await;
    let c_err = ProxmoxClient::new("pve01", &s_err.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let err = c_err
        .get_node_journal(
            "pve01",
            &[("startcursor", "invalid-cursor-xyz".to_string())],
        )
        .await
        .unwrap_err();
    assert_eq!(err.exit_code(), 1);
    assert!(matches!(
        err,
        PvectlError::Api { ref node, status: 200, ref message }
            if node == "pve01" && message == "Failed to seek to begin/cursor: Invalid argument"
    ));

    // 5. PVE 9 success: 0 without error field -> PvectlError::Api { status: 200, .. }
    let s_no_msg = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [],
            "success": 0
        })))
        .mount(&s_no_msg)
        .await;
    let c_no_msg = ProxmoxClient::new("pve01", &s_no_msg.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let err = c_no_msg.get_node_journal("pve01", &[]).await.unwrap_err();
    assert!(matches!(err, PvectlError::Api { status: 200, .. }));

    // 6. Malformed non-truncated JSON -> PvectlError::Json
    let s_bad = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/journal"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"data\":"))
        .mount(&s_bad)
        .await;
    let c_bad = ProxmoxClient::new("pve04", &s_bad.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let err = c_bad.get_node_journal("pve04", &[]).await.unwrap_err();
    assert!(matches!(err, PvectlError::Json(_)));
}

#[tokio::test]
async fn test_syslog_filters_no_entries_sentinel() {
    // 1. total=1 with single "-- No entries --" sentinel -> empty
    let s1 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 1,
            "data": [{"n": 1, "t": "-- No entries --"}]
        })))
        .mount(&s1)
        .await;
    let c1 = ProxmoxClient::new("pve04", &s1.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    assert!(c1
        .get_syslog("pve04", 50, None, None, None)
        .await
        .unwrap()
        .is_empty());

    // 2. missing total with single "-- No entries --" sentinel -> empty
    let s2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"n": 1, "t": "-- No entries --"}]
        })))
        .mount(&s2)
        .await;
    let c2 = ProxmoxClient::new("pve04", &s2.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    assert!(c2
        .get_syslog("pve04", 50, None, None, None)
        .await
        .unwrap()
        .is_empty());

    // 3. total=2 with sentinel + real entry -> both preserved untouched
    let s3 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2,
            "data": [
                {"n": 1, "t": "-- No entries --"},
                {"n": 2, "t": "real"}
            ]
        })))
        .mount(&s3)
        .await;
    let c3 = ProxmoxClient::new("pve04", &s3.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let both = c3.get_syslog("pve04", 50, None, None, None).await.unwrap();
    assert_eq!(both.len(), 2);
    assert_eq!(both[0].t, "-- No entries --");
    assert_eq!(both[1].t, "real");
}

#[tokio::test]
async fn test_syslog_until_and_tail_pagination() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "3"))
        .and(query_param("limit", "2"))
        .and(query_param("since", "2026-12-05 20:00:00"))
        .and(query_param("until", "2026-12-05 21:00:00"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 5,
            "data": [
                {"n": 4, "t": "tail1"},
                {"n": 5, "t": "tail2"}
            ]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "2"))
        .and(query_param("since", "2026-12-05 20:00:00"))
        .and(query_param("until", "2026-12-05 21:00:00"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 5,
            "data": [
                {"n": 1, "t": "old1"},
                {"n": 2, "t": "old2"}
            ]
        })))
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    let entries = client
        .get_syslog(
            "pve04",
            2,
            Some("2026-12-05 20:00:00"),
            Some("2026-12-05 21:00:00"),
            None,
        )
        .await
        .unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].t, "tail1");
    assert_eq!(entries[1].t, "tail2");
}

#[tokio::test]
async fn test_ha_rules_crud_endpoints() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api2/json/cluster/ha/rules"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": null})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api2/json/cluster/ha/rules/pin-prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": null})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/cluster/ha/rules/pin-prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": null})))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve01", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");
    client
        .add_ha_rule(&json!({
            "rule": "pin-prod",
            "type": "node-affinity",
            "resources": "vm:100",
            "nodes": "pve01:2"
        }))
        .await
        .unwrap();
    client
        .update_ha_rule(
            "pin-prod",
            &json!({
                "type": "node-affinity",
                "comment": "updated"
            }),
        )
        .await
        .unwrap();
    client.delete_ha_rule("pin-prod").await.unwrap();
}

#[tokio::test]
async fn test_get_syslog_forwards_and_encodes_service_on_tail_pagination() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "2"))
        .and(query_param("service", "user@1000.service"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 5,
            "data": [
                {"n": 1, "t": "old 1"},
                {"n": 2, "t": "old 2"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "3"))
        .and(query_param("limit", "2"))
        .and(query_param("service", "user@1000.service"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 5,
            "data": [
                {"n": 4, "t": "tail 4"},
                {"n": 5, "t": "tail 5"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProxmoxClient::new("pve04", &server.uri(), true, 10)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=tok123");

    let entries = client
        .get_syslog("pve04", 2, None, None, Some("user@1000.service"))
        .await
        .unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].n, 4);
    assert_eq!(entries[1].t, "tail 5");
}

#[tokio::test]
async fn test_get_syslog_filtered_paginates_backward_and_preserves_order() {
    let client_for = |uri: &str| {
        ProxmoxClient::new("pve04", uri, true, 10)
            .unwrap()
            .with_api_token("PVEAPIToken=root@pam!pvectl=tok123")
    };

    // 1. Multi-chunk backward scan (total=2500, limit=2) collects WARN from middle chunk + head
    //    without re-fetching start=0, forwarding since/until/service on tail pages.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "2"))
        .and(query_param("since", "2026-12-22 00:00:00"))
        .and(query_param("until", "2026-12-22 23:59:59"))
        .and(query_param("service", "user@1000.service"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2500,
            "data": [
                {"n": 1, "t": "INFO: head 1"},
                {"n": 2, "t": "WARNING: head warn 2"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "1500"))
        .and(query_param("limit", "1000"))
        .and(query_param("since", "2026-12-22 00:00:00"))
        .and(query_param("until", "2026-12-22 23:59:59"))
        .and(query_param("service", "user@1000.service"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2500,
            "data": [
                {"n": 2499, "t": "INFO: recent 1"},
                {"n": 2500, "t": "INFO: recent 2"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "500"))
        .and(query_param("limit", "1000"))
        .and(query_param("since", "2026-12-22 00:00:00"))
        .and(query_param("until", "2026-12-22 23:59:59"))
        .and(query_param("service", "user@1000.service"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2500,
            "data": [
                {"n": 900, "t": "WARNING: mid warn 900"},
                {"n": 901, "t": "INFO: mid info 901"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "2"))
        .and(query_param("limit", "498"))
        .and(query_param("since", "2026-12-22 00:00:00"))
        .and(query_param("until", "2026-12-22 23:59:59"))
        .and(query_param("service", "user@1000.service"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2500,
            "data": [
                {"n": 100, "t": "INFO: early info"}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let res = client_for(&server.uri())
        .get_syslog_filtered(
            "pve04",
            2,
            Some("2026-12-22 00:00:00"),
            Some("2026-12-22 23:59:59"),
            Some("user@1000.service"),
            |e| e.t.contains("WARNING"),
        )
        .await
        .unwrap();
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].n, 2);
    assert_eq!(res[1].n, 900);

    // 2. Early termination when newest tail chunk already satisfies `limit`.
    let server_early = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "2"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2500,
            "data": [
                {"n": 1, "t": "WARNING: old head"},
                {"n": 2, "t": "INFO: head"}
            ]
        })))
        .expect(1)
        .mount(&server_early)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "1500"))
        .and(query_param("limit", "1000"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2500,
            "data": [
                {"n": 1800, "t": "WARNING: w1"},
                {"n": 1900, "t": "WARNING: w2"},
                {"n": 2000, "t": "WARNING: w3"}
            ]
        })))
        .expect(1)
        .mount(&server_early)
        .await;

    let res_early = client_for(&server_early.uri())
        .get_syslog_filtered("pve04", 2, None, None, None, |e| e.t.contains("WARNING"))
        .await
        .unwrap();
    assert_eq!(res_early.len(), 2);
    assert_eq!(res_early[0].n, 1900);
    assert_eq!(res_early[1].n, 2000);

    // 3. Single-page fast path when total <= head_entries.len().
    let server_single = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 2,
            "data": [
                {"n": 1, "t": "INFO: ok"},
                {"n": 2, "t": "WARNING: single"}
            ]
        })))
        .expect(1)
        .mount(&server_single)
        .await;

    let res_single = client_for(&server_single.uri())
        .get_syslog_filtered("pve04", 5, None, None, None, |e| e.t.contains("WARNING"))
        .await
        .unwrap();
    assert_eq!(res_single.len(), 1);
    assert_eq!(res_single[0].n, 2);
}

#[tokio::test]
async fn test_issue_120_get_tasks_with_params() {
    use pvectl::pve::client::TaskListParams;

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "10"))
        .and(query_param("start", "50"))
        .and(query_param("errors", "1"))
        .and(query_param("source", "archive"))
        .and(query_param("since", "1700000000"))
        .and(query_param("until", "1700003600"))
        .and(query_param("typefilter", "vzdump"))
        .and(query_param("vmid", "101"))
        .and(query_param("userfilter", "root@pam"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "upid": "UPID:pve04:00001001:00000001:67521000:vzdump:101:root@pam:",
                "type": "vzdump",
                "id": "101",
                "user": "root@pam",
                "status": "WARNINGS: 1",
                "starttime": 1700001000,
                "endtime": 1700001060
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let tasks = ProxmoxClient::new("pve04", &server.uri(), true, 5)
        .unwrap()
        .with_api_token("PVEAPIToken=root@pam!pvectl=secret")
        .get_tasks_with_params(
            "pve04",
            &TaskListParams {
                limit: 10,
                start: Some(50),
                errors: true,
                status_filter: None,
                source: Some("archive"),
                since: Some(1700000000),
                until: Some(1700003600),
                type_filter: Some("vzdump"),
                vmid: Some(101),
                user_filter: Some("root@pam"),
            },
        )
        .await
        .unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].node, "pve04");
    assert_eq!(tasks[0].task_type, "vzdump");
}
