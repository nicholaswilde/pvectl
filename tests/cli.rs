use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command as StdCommand, Stdio};

use assert_cmd::Command;
use predicates::prelude::*;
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

/// Preflight guard for `cross`/QEMU environments without binfmt_misc sysroot.
fn can_execute_binary() -> bool {
    let bin = env!("CARGO_BIN_EXE_pvectl");
    matches!(
        StdCommand::new(bin).arg("--version").output(),
        Ok(o) if o.status.success()
    )
}

fn pvectl_bare(xdg_dir: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_pvectl"));
    for var in [
        "PVECTL_CONFIG",
        "PVECTL_NODE",
        "PVECTL_OUTPUT",
        "PVECTL_CONCURRENCY",
        "PVECTL_TIMEOUT",
        "PVECTL_INSECURE",
        "PVECTL_SSH_CONTROL_MASTER",
        "PVECTL_SSH_CONTROL_PERSIST",
        "PVECTL_GUEST_CACHE_TTL",
        "PVECTL_TOKEN_ID",
    ] {
        cmd.env_remove(var);
    }
    cmd.env("XDG_CONFIG_HOME", xdg_dir);
    cmd.env("XDG_CACHE_HOME", xdg_dir);
    cmd
}

fn write_mock_config(dir: &Path, uri: &str) -> PathBuf {
    let cfg_path = dir.join("pvectl.toml");
    let content = format!(
        r#"[defaults]
output = "json"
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
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#
    );
    fs::write(&cfg_path, content).unwrap();
    cfg_path
}

#[test]
fn cli_help_and_version() {
    if !can_execute_binary() {
        return;
    }
    let xdg = tempdir().unwrap();
    pvectl_bare(xdg.path())
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Proxmox VE"));

    pvectl_bare(xdg.path())
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("pvectl"));
}

#[test]
fn cli_init_completions_and_ct_dry_run() {
    if !can_execute_binary() {
        return;
    }
    let dir = tempdir().unwrap();
    pvectl_bare(dir.path())
        .current_dir(dir.path())
        .arg("init")
        .assert()
        .success()
        .stdout(predicate::str::contains(".pvectl.toml"));

    assert!(dir.path().join(".pvectl.toml").exists());

    // Second init without --force fails with exit code 1
    pvectl_bare(dir.path())
        .current_dir(dir.path())
        .arg("init")
        .assert()
        .failure()
        .code(1);

    // Completions
    pvectl_bare(dir.path())
        .args(["completions", "bash"])
        .assert()
        .success()
        .stdout(predicate::str::contains("pvectl"));

    // ct create --dry-run --bootstrap
    pvectl_bare(dir.path())
        .current_dir(dir.path())
        .args([
            "--node",
            "pve04",
            "ct",
            "create",
            "app01",
            "--vmid",
            "210",
            "--dry-run",
            "--bootstrap",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("pct create 210"))
        .stdout(predicate::str::contains("openssh-server"));
}

#[tokio::test]
async fn cli_wiremock_ls_ip_snap_logs_templates() {
    if !can_execute_binary() {
        return;
    }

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
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("snapshots.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "50"))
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

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());

    // ls --output json
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("caddy"))
        .stdout(predicate::str::contains("k3s-node1"));

    // ip caddy --output plain
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "--output",
            "plain",
            "ip",
            "caddy",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("192.168.1.101"));

    // snap ls 101
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "snap", "ls", "101"])
        .assert()
        .success()
        .stdout(predicate::str::contains("pre-upgrade"));

    // logs --level err
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "logs", "--level", "err"])
        .assert()
        .success()
        .stdout(predicate::str::contains("authentication failure"));

    // templates
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "templates"])
        .assert()
        .success()
        .stdout(predicate::str::contains("debian-13-standard"));

    // missing target exits 1
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "ip", "does-not-exist"])
        .assert()
        .failure()
        .code(1);

    // man subcommand
    pvectl_bare(dir.path())
        .arg("man")
        .assert()
        .success()
        .stdout(predicate::str::contains(".TH pvectl"));
}

#[cfg(unix)]
fn install_mock_ssh(dir: &Path) -> std::ffi::OsString {
    use std::os::unix::fs::PermissionsExt;

    let bin_dir = dir.join("mock-bin");
    fs::create_dir_all(&bin_dir).unwrap();
    let ssh_path = bin_dir.join("ssh");
    let script = r#"#!/bin/sh
if [ -n "${MOCK_SSH_SLEEP:-}" ]; then
  sleep "$MOCK_SSH_SLEEP"
fi
if [ -n "${MOCK_SSH_CAPTURE_ARGS:-}" ]; then
  printf '%s\n' "$@" > "$MOCK_SSH_CAPTURE_ARGS"
fi
if [ -n "${MOCK_SSH_APPEND_ARGS:-}" ]; then
  printf '%s\n' "$*" >> "$MOCK_SSH_APPEND_ARGS"
fi
if [ -n "${MOCK_SSH_CAPTURE_STDIN:-}" ]; then
  cat > "$MOCK_SSH_CAPTURE_STDIN"
fi
if [ -n "${MOCK_SSH_FAIL_SUBSTR:-}" ]; then
  case "$*" in
    *"$MOCK_SSH_FAIL_SUBSTR"*)
      if [ -n "${MOCK_SSH_STDERR:-}" ]; then
        printf '%s\n' "$MOCK_SSH_STDERR" >&2
      fi
      exit "${MOCK_SSH_EXIT:-1}"
      ;;
  esac
fi
if [ -n "${MOCK_SSH_STDERR:-}" ]; then
  printf '%s\n' "$MOCK_SSH_STDERR" >&2
fi
if [ -n "${MOCK_SSH_STDOUT_FILE:-}" ]; then
  cat "$MOCK_SSH_STDOUT_FILE"
elif [ -n "${MOCK_SSH_ECHO_STDIN:-}" ]; then
  cat
elif [ -n "${MOCK_SSH_STDOUT:-}" ]; then
  printf '%s\n' "$MOCK_SSH_STDOUT"
fi
exit "${MOCK_SSH_EXIT:-0}"
"#;
    fs::write(&ssh_path, script).unwrap();
    let mut perms = fs::metadata(&ssh_path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&ssh_path, perms).unwrap();

    let existing = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![bin_dir];
    paths.extend(std::env::split_paths(&existing));
    std::env::join_paths(paths).unwrap()
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_exec_ct_doctor_wake() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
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
        .and(path("/api2/json/nodes/pve04/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"kversion": "Linux 6.8.12-8-pve #1 SMP x86_64 GNU/Linux"}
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
    // Force QEMU agent/exec to fail so exec falls back to SSH
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(500).set_body_string("agent disabled"))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            r#"[defaults]
output = "table"
concurrency = 4
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "pve04"
token_env = "PVECTL_TEST_TOKEN"
mac = "aa:bb:cc:dd:ee:ff"
broadcast = "127.0.0.1"
insecure = true
"#,
            server.uri()
        ),
    )
    .unwrap();

    let mock_path = install_mock_ssh(dir.path());

    // exec single LXC success
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT", "Linux caddy 6.8.12")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "exec",
            "caddy",
            "--",
            "uname",
            "-a",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Linux caddy"));

    // exec single LXC non-zero exit code propagation
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "23")
        .env("MOCK_SSH_STDERR", "failed inside ct")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "exec",
            "101",
            "--",
            "false",
        ])
        .assert()
        .failure()
        .code(23);

    // exec --all --running fanout across LXC + QEMU (QEMU falls back to SSH)
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT", "ok-host")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "exec",
            "--all",
            "--running",
            "--",
            "hostname",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("[pve04/caddy]"))
        .stdout(predicate::str::contains("[pve04/k3s-node1]"));

    // exec fanout failure exits 1
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "2")
        .env("MOCK_SSH_STDERR", "err-line")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "exec",
            "--all",
            "--running",
            "--",
            "false",
        ])
        .assert()
        .failure()
        .code(1);

    // ct create non-dry-run with --bootstrap (success & failure)
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "--node",
            "pve04",
            "ct",
            "create",
            "app01",
            "--vmid",
            "210",
            "--bootstrap",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("created"));

    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "1")
        .env("MOCK_SSH_STDERR", "pct create failed")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "--node",
            "pve04",
            "ct",
            "create",
            "app01",
            "--vmid",
            "210",
        ])
        .assert()
        .failure()
        .code(1);

    // doctor passing (Table & Json)
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "doctor"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Proxmox VE 8.3"));

    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "--output",
            "json",
            "doctor",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("pve04:ssh"));

    // doctor failing (missing token + failing ssh)
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env_remove("PVECTL_TEST_TOKEN")
        .env("MOCK_SSH_EXIT", "255")
        .env("MOCK_SSH_STDERR", "conn refused")
        .args(["--config", cfg.to_str().unwrap(), "doctor"])
        .assert()
        .failure()
        .code(1);

    // wake --via relay success & failure
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "wake",
            "pve04",
            "--via",
            "pve03",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("sent"));

    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "1")
        .env("MOCK_SSH_STDERR", "relay error")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "wake",
            "pve04",
            "--via",
            "pve03",
        ])
        .assert()
        .failure()
        .code(1);
}

#[cfg(unix)]
#[tokio::test]
async fn cli_extended_coverage_edge_cases() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "data": [
                {"node": "pve04", "status": "online", "maxcpu": 8, "mem": 1024, "maxmem": 2048, "uptime": 60},
                {"node": "pve05", "status": "offline"}
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "data": [
                {"vmid": 101, "name": "caddy", "status": "running", "cpus": 2, "mem": 1024, "maxmem": 2048, "uptime": 60},
                {"vmid": 102, "name": "bare", "status": "stopped"}
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({"data": {"status": "running"}})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/shutdown"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": "UPID:ct-down"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({"data": {"status": "running"}})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "data": [
                {"name": "lo", "inet": "127.0.0.1/8", "inet6": "::1/128"},
                {
                    "name": "eth0",
                    "inet": "127.0.0.1/8",
                    "inet6": "fe80::1/64",
                    "ips": [{"inet": "192.0.2.20/24"}]
                },
                {"name": "eth1", "inet6": "2001:db8::101/64"}
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/snapshot"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": "UPID:vmsnap"})),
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
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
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

    let dir = tempdir().unwrap();
    let mock_path = install_mock_ssh(dir.path());
    let empty_bin = dir.path().join("empty-bin");
    fs::create_dir_all(&empty_bin).unwrap();

    // Closed localhost port for fast connection-refused errors
    let dead_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_port = dead_listener.local_addr().unwrap().port();
    drop(dead_listener);
    let dead_uri = format!("http://127.0.0.1:{dead_port}");

    // 1. Config discovery without --config (user XDG + project-local .pvectl.toml)
    let xdg = dir.path().join("xdg");
    fs::create_dir_all(xdg.join("pvectl")).unwrap();
    fs::write(
        xdg.join("pvectl").join("config.toml"),
        r#"[defaults]
output = "plain"
concurrency = 2
timeout_secs = 5
insecure = false

[[nodes]]
name = "pve04"
api_url = "https://192.0.2.99:8006"
token_env = "PVECTL_TEST_TOKEN"
"#,
    )
    .unwrap();
    let work = dir.path().join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(
        work.join(".pvectl.toml"),
        format!(
            r#"[defaults]
output = "table"
concurrency = 4
timeout_secs = 8
insecure = true

[lxc_defaults]
nesting = false

[[nodes]]
name = "pve04"
api_url = "{}/api2/json"
ssh_host = "pve04"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
            server.uri()
        ),
    )
    .unwrap();

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["ls", "--type", "node", "--status", "stopped"])
        .assert()
        .success()
        .stdout(predicate::str::contains("pve05"));

    // Unreadable --config (directory path) + whitespace-only token env
    pvectl_bare(&xdg)
        .args(["--config", work.to_str().unwrap(), "ls"])
        .assert()
        .failure()
        .code(1);

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PVECTL_TEST_TOKEN", "   ")
        .args(["ls"])
        .assert()
        .failure()
        .code(1);

    // 2. doctor edge cases: no config present, missing ssh binary, API 500, bad URL, plain format
    let clean_dir = dir.path().join("clean");
    fs::create_dir_all(&clean_dir).unwrap();
    pvectl_bare(&clean_dir)
        .current_dir(&clean_dir)
        .env("PATH", &mock_path)
        .args(["--output", "plain", "doctor"])
        .assert()
        .success()
        .stdout(predicate::str::contains("no config file found"));

    pvectl_bare(&clean_dir)
        .current_dir(&clean_dir)
        .env("PATH", &empty_bin)
        .args(["doctor"])
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("ssh binary not found"));

    // doctor check_ssh empty stderr branch ("ssh exited with 2")
    let cfg_ok = dir.path().join("cfg_ok.toml");
    fs::write(
        &cfg_ok,
        format!(
            "[defaults]\noutput = \"plain\"\nconcurrency = 2\ntimeout_secs = 5\ninsecure = true\n[[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\nssh_host = \"pve04\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            server.uri()
        ),
    )
    .unwrap();
    let srv_ver_ok = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .mount(&srv_ver_ok)
        .await;
    let cfg_ver_ok = dir.path().join("cfg_ver_ok.toml");
    fs::write(
        &cfg_ver_ok,
        format!(
            "[defaults]\noutput = \"plain\"\n[[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            srv_ver_ok.uri()
        ),
    )
    .unwrap();
    pvectl_bare(&clean_dir)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "2")
        .env_remove("MOCK_SSH_STDERR")
        .args(["--config", cfg_ver_ok.to_str().unwrap(), "doctor"])
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("ssh exited with 2"));

    // doctor API 500 + invalid URL
    let srv_err = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
        .mount(&srv_err)
        .await;
    let cfg_api_err = dir.path().join("cfg_api_err.toml");
    fs::write(
        &cfg_api_err,
        format!(
            "[defaults]\noutput = \"plain\"\n[[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n[[nodes]]\nname = \"bad\"\napi_url = \"not-a-url\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\n",
            srv_err.uri()
        ),
    )
    .unwrap();
    pvectl_bare(&clean_dir)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg_api_err.to_str().unwrap(), "doctor"])
        .assert()
        .failure()
        .code(1);

    // 3. ct edge cases: dry-run with bootstrap + nesting=false (Table), pct start fail, pct exec fail, ct status json
    pvectl_bare(&xdg)
        .current_dir(&work)
        .args([
            "--node",
            "pve04",
            "ct",
            "create",
            "app01",
            "--dry-run",
            "--bootstrap",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("dry-run bootstrap"));

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PATH", &mock_path)
        .env("MOCK_SSH_FAIL_SUBSTR", "pct start")
        .env("MOCK_SSH_EXIT", "1")
        .env("MOCK_SSH_STDERR", "start failed")
        .args([
            "--node",
            "pve04",
            "ct",
            "create",
            "app01",
            "--vmid",
            "210",
            "--bootstrap",
        ])
        .assert()
        .failure()
        .code(1);

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PATH", &mock_path)
        .env("MOCK_SSH_FAIL_SUBSTR", "pct exec")
        .env("MOCK_SSH_EXIT", "1")
        .env("MOCK_SSH_STDERR", "bootstrap failed")
        .args([
            "--node",
            "pve04",
            "ct",
            "create",
            "app01",
            "--vmid",
            "210",
            "--bootstrap",
        ])
        .assert()
        .failure()
        .code(1);

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--output", "json", "ct", "status", "101"])
        .assert()
        .success()
        .stdout(predicate::str::contains("running"));

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--output", "json", "ct", "shutdown", "101"])
        .assert()
        .success()
        .stdout(predicate::str::contains("UPID:ct-down"));

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--output", "json", "vm", "status", "k3s-node1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("running"));

    // 4. exec + ssh edge cases: QEMU single json, fanout empty stdout/stderr, ssh timeout, ssh spawn failure
    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--output", "json", "exec", "201", "--", "uname", "-a"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Linux k3s-node1"));

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env_remove("MOCK_SSH_STDOUT")
        .env_remove("MOCK_SSH_STDERR")
        .args(["exec", "--match", "caddy", "--", "true"])
        .assert()
        .success()
        .stdout(predicate::str::contains("(exit 0)"));

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_SLEEP", "2")
        .args(["--timeout", "1", "exec", "101", "--", "sleep"])
        .assert()
        .failure()
        .code(1);

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PATH", &empty_bin)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["exec", "101", "--", "true"])
        .assert()
        .failure()
        .code(1);

    // QEMU agent/exec polling timeout (exited: 0)
    let srv_hang = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": []})))
        .mount(&srv_hang)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&srv_hang)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("agent_exec.json")))
        .mount(&srv_hang)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec-status"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": {"exited": 0}})),
        )
        .mount(&srv_hang)
        .await;
    let cfg_hang = dir.path().join("cfg_hang.toml");
    fs::write(
        &cfg_hang,
        format!(
            "[defaults]\ntimeout_secs = 1\ninsecure = true\n[[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            srv_hang.uri()
        ),
    )
    .unwrap();
    pvectl_bare(&clean_dir)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg_hang.to_str().unwrap(),
            "exec",
            "201",
            "--",
            "sleep",
        ])
        .assert()
        .failure()
        .code(1);

    // Streaming exec (--stream) and unbounded timeout (--timeout 0)
    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT", "live-out")
        .env("MOCK_SSH_STDERR", "live-err")
        .args(["exec", "101", "--stream", "--", "uname", "-a"])
        .assert()
        .success()
        .stdout(predicate::str::contains("live-out"))
        .stderr(predicate::str::contains("live-err"));

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "42")
        .args(["exec", "101", "--stream", "--", "false"])
        .assert()
        .failure()
        .code(42);

    let cfg_short_to = dir.path().join("cfg_short_to.toml");
    fs::write(
        &cfg_short_to,
        format!(
            "[defaults]\noutput = \"plain\"\ntimeout_secs = 1\ninsecure = true\n[[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\nssh_host = \"pve04\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            server.uri()
        ),
    )
    .unwrap();

    pvectl_bare(&clean_dir)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_SLEEP", "2")
        .args([
            "--config",
            cfg_short_to.to_str().unwrap(),
            "--timeout",
            "0",
            "exec",
            "101",
            "--stream",
            "--",
            "sleep",
        ])
        .assert()
        .success();

    pvectl_bare(&clean_dir)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_SLEEP", "2")
        .args([
            "--config",
            cfg_short_to.to_str().unwrap(),
            "--timeout",
            "0",
            "exec",
            "101",
            "--",
            "sleep",
        ])
        .assert()
        .success();

    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_SLEEP", "2")
        .args(["--timeout", "1", "exec", "101", "--stream", "--", "sleep"])
        .assert()
        .failure()
        .code(1);

    for bad_args in [
        vec!["exec", "--all", "--stream", "--", "true"],
        vec!["exec", "--match", "caddy", "--stream", "--", "true"],
        vec!["-o", "json", "exec", "101", "--stream", "--", "true"],
    ] {
        pvectl_bare(&xdg)
            .current_dir(&work)
            .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
            .args(&bad_args)
            .assert()
            .failure()
            .code(1)
            .stderr(predicate::str::contains("--stream"));
    }

    // 5. Multi-node partial failure warnings & all-fail error paths + ip/snap/wake/json-err
    let cfg_multi = dir.path().join("cfg_multi.toml");
    fs::write(
        &cfg_multi,
        format!(
            "[defaults]\noutput = \"plain\"\ntimeout_secs = 2\ninsecure = true\n[[nodes]]\nname = \"pve04\"\napi_url = \"{}/api2/json\"\nssh_host = \"pve04\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n[[nodes]]\nname = \"pve-dead\"\napi_url = \"{dead_uri}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            server.uri()
        ),
    )
    .unwrap();
    let cfg_dead = dir.path().join("cfg_dead.toml");
    fs::write(
        &cfg_dead,
        format!(
            "[defaults]\noutput = \"plain\"\ntimeout_secs = 2\ninsecure = true\n[[nodes]]\nname = \"pve-dead\"\napi_url = \"{dead_uri}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n"
        ),
    )
    .unwrap();

    pvectl_bare(&clean_dir)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg_multi.to_str().unwrap(), "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("bare"));

    pvectl_bare(&clean_dir)
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg_multi.to_str().unwrap(),
            "exec",
            "101",
            "--",
            "true",
        ])
        .assert()
        .success();

    pvectl_bare(&clean_dir)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg_multi.to_str().unwrap(),
            "logs",
            "--since",
            "1h",
        ])
        .assert()
        .success();

    pvectl_bare(&clean_dir)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg_multi.to_str().unwrap(), "templates"])
        .assert()
        .success();

    for cmd in [
        vec!["ls", "--type", "node"],
        vec!["ls", "--type", "lxc"],
        vec!["logs"],
        vec!["templates"],
    ] {
        pvectl_bare(&clean_dir)
            .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
            .arg("--config")
            .arg(cfg_dead.to_str().unwrap())
            .args(&cmd)
            .assert()
            .failure()
            .code(1);
    }

    for bad_since in ["", "5x", "2026-99-99"] {
        pvectl_bare(&clean_dir)
            .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
            .args([
                "--config",
                cfg_ok.to_str().unwrap(),
                "logs",
                "--since",
                bad_since,
            ])
            .assert()
            .failure()
            .code(1);
    }

    // ip --ipv6 --output json (hits ips array, skips loopback + link-local fe80::)
    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--output", "json", "ip", "101", "--ipv6"])
        .assert()
        .success()
        .stdout(predicate::str::contains("2001:db8::101"));

    // snap create on QEMU VM with --description and --vmstate
    pvectl_bare(&xdg)
        .current_dir(&work)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "snap",
            "create",
            "201",
            "vm-snap",
            "--description",
            "with ram",
            "--vmstate",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("vm-snap"));

    // HTTP 200 invalid JSON response
    let srv_bad_json = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not-json"))
        .mount(&srv_bad_json)
        .await;
    let cfg_bad_json = dir.path().join("cfg_bad_json.toml");
    fs::write(
        &cfg_bad_json,
        format!(
            "[[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\n",
            srv_bad_json.uri()
        ),
    )
    .unwrap();
    pvectl_bare(&clean_dir)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg_bad_json.to_str().unwrap(),
            "ls",
            "--type",
            "node",
        ])
        .assert()
        .failure()
        .code(1);

    // wake with hostless URL (mailto:)
    let cfg_no_host = dir.path().join("cfg_no_host.toml");
    fs::write(
        &cfg_no_host,
        "[[nodes]]\nname = \"pve04\"\napi_url = \"mailto:admin@example.com\"\nmac = \"aa:bb:cc:dd:ee:ff\"\n",
    )
    .unwrap();
    pvectl_bare(&clean_dir)
        .args(["--config", cfg_no_host.to_str().unwrap(), "wake", "pve04"])
        .assert()
        .failure()
        .code(1);
}

#[tokio::test]
async fn cli_wiremock_wait_and_tasks() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    let upid_ok = "UPID:pve04:00001001:000ABC01:67521000:vzstart:101:root@pam:";
    let upid_fail = "UPID:pve04:00001002:000ABC02:67521001:vzstop:101:root@pam:";
    let upid_snap = "UPID:pve04:00001003:000ABC03:67521002:vzsnapshot:101:root@pam:";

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
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/start"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": upid_ok})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/stop"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": upid_fail})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/lxc/101/snapshot"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": upid_snap})),
        )
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_ok}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_fail}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "data": { "status": "stopped", "exitstatus": "TASK ERROR: stop failed" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api2/json/nodes/pve04/tasks/{upid_snap}/status"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "data": { "status": "stopped", "exitstatus": "OK" }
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
        .and(query_param("limit", "50"))
        .and(query_param("errors", "1"))
        .and(query_param("source", "archive"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("limit", "50"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("tasks.json")))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "start",
            "101",
            "--wait",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("OK"));

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "stop",
            "101",
            "--wait",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("stop failed"));

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "snap",
            "create",
            "101",
            "snap-wait",
            "--wait",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("snap-wait"))
        .stdout(predicate::str::contains("OK"));

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "tasks"])
        .assert()
        .success()
        .stdout(predicate::str::contains("vzsnapshot"));

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "tasks", "--errors"])
        .assert()
        .success()
        .stdout(predicate::str::contains("00001003"));

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "tasks",
            "--status",
            "running",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("00001001"));

    // storage subcommand
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/storage"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("storages.json")))
        .mount(&server)
        .await;

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "storage"])
        .assert()
        .success()
        .stdout(predicate::str::contains("local"))
        .stdout(predicate::str::contains("local-lvm"))
        .stdout(predicate::str::contains("nfs-backup"));

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "storage", "--active"])
        .assert()
        .success()
        .stdout(predicate::str::contains("local-lvm"))
        .stdout(predicate::str::contains("nfs-backup").not());

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "storage",
            "--content",
            "iso",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("nfs-backup"))
        .stdout(predicate::str::contains("local-lvm").not());

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "-o", "plain", "storage"])
        .assert()
        .success()
        .stdout(predicate::str::contains("10.0G"))
        .stdout(predicate::str::contains("10.0%"));

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "-o", "json", "storage"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"used_fraction\": 0.5"));

    // auth subcommand CLI surface & secret safety
    pvectl_bare(dir.path())
        .args(["auth", "set", "pve04", "root@pam!id=secret"])
        .assert()
        .failure();

    pvectl_bare(dir.path())
        .args(["auth", "set", "pve04", "--stdin"])
        .write_stdin("not-a-valid-secret-xyz\n")
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("not-a-valid-secret-xyz").not())
        .stderr(predicate::str::contains("not-a-valid-secret-xyz").not());

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=supersecret999")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-o",
            "json",
            "auth",
            "status",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("pve04"))
        .stdout(predicate::str::contains("\"source\": \"env\""))
        .stdout(predicate::str::contains("supersecret999").not())
        .stderr(predicate::str::contains("supersecret999").not());
}

#[tokio::test]
async fn cli_guest_clone_and_rm() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    let upid_vm_clone = "UPID:pve04:00004001:000ABCDE:67521000:qmclone:201:root@pam!pvectl:";
    let upid_ct_rm = "UPID:pve04:00004002:000ABCDF:67521001:vzdestroy:101:root@pam!pvectl:";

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
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": "255"})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/clone"))
        .and(body_json(serde_json::json!({
            "newid": 255,
            "name": "k3s-node2"
        })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": upid_vm_clone})),
        )
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api2/json/nodes/pve04/lxc/101"))
        .and(query_param("purge", "1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": upid_ct_rm})),
        )
        .mount(&server)
        .await;
    for upid in [upid_vm_clone, upid_ct_rm] {
        Mock::given(method("GET"))
            .and(path(format!("/api2/json/nodes/pve04/tasks/{upid}/status")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": { "status": "stopped", "exitstatus": "OK" }
            })))
            .mount(&server)
            .await;
    }

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());

    // Refuses ct rm without --force / --yes
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "ct", "rm", "101"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("--force"));

    // vm clone with auto-allocated VMID and --wait
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "vm",
            "clone",
            "201",
            "--name",
            "k3s-node2",
            "--wait",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("255"))
        .stdout(predicate::str::contains("k3s-node2"))
        .stdout(predicate::str::contains("OK"));

    // ct rm --yes --purge --wait
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "rm",
            "101",
            "--yes",
            "--purge",
            "--wait",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("destroy"))
        .stdout(predicate::str::contains("OK"));
}

#[cfg(unix)]
#[tokio::test]
async fn cli_exec_stdin_push_and_pull() {
    use std::os::unix::fs::PermissionsExt;

    if !can_execute_binary() {
        return;
    }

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

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());
    let mock_path = install_mock_ssh(dir.path());

    // 1. exec --stdin forwards stdin to single target
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_ECHO_STDIN", "1")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-o",
            "plain",
            "exec",
            "--stdin",
            "caddy",
            "--",
            "tee",
            "/etc/foo",
        ])
        .write_stdin("hello-from-stdin\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("hello-from-stdin"));

    // 2. exec --stdin --stream forwards stdin in streaming mode
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_ECHO_STDIN", "1")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-o",
            "plain",
            "exec",
            "--stdin",
            "--stream",
            "caddy",
            "--",
            "cat",
        ])
        .write_stdin("streamed-stdin\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("streamed-stdin"));

    // 3. exec --stdin --all fails
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "exec",
            "--stdin",
            "--all",
            "--",
            "cat",
        ])
        .assert()
        .failure()
        .code(1);

    // 4. push executable file to LXC preserves 0755 and transfers exact bytes
    let local_script = dir.path().join("update.sh");
    let script_bytes = b"#!/bin/sh\necho updated\n";
    fs::write(&local_script, script_bytes).unwrap();
    fs::set_permissions(&local_script, fs::Permissions::from_mode(0o755)).unwrap();

    let captured_stdin = dir.path().join("captured_stdin.bin");
    let captured_args = dir.path().join("captured_args.txt");

    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_STDIN", &captured_stdin)
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            local_script.to_str().unwrap(),
            "caddy:/usr/local/bin/update.sh",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"direction\": \"push\""))
        .stdout(predicate::str::contains("\"mode\": \"0755\""));

    assert_eq!(fs::read(&captured_stdin).unwrap(), script_bytes);
    let args_text = fs::read_to_string(&captured_args).unwrap();
    assert!(
        args_text.contains("pct push 101 \"$tmp\" /usr/local/bin/update.sh --perms 0755"),
        "unexpected ssh args: {args_text}"
    );

    // 5. push --mode / --perms overrides local permissions
    for (flag, raw_mode, expected_mode) in [("--mode", "0600", "0600"), ("--perms", "644", "0644")]
    {
        pvectl_bare(dir.path())
            .env("PATH", &mock_path)
            .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
            .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
            .args([
                "--config",
                cfg.to_str().unwrap(),
                "-o",
                "table",
                "push",
                local_script.to_str().unwrap(),
                "caddy:/etc/webhook/hooks.json",
                flag,
                raw_mode,
            ])
            .assert()
            .success()
            .stdout(predicate::str::contains(expected_mode));

        let args_text = fs::read_to_string(&captured_args).unwrap();
        assert!(
            args_text.contains(&format!("--perms {expected_mode}")),
            "expected --perms {expected_mode} in {args_text}"
        );
    }

    // 6. push to QEMU VM invokes direct SSH with cat > ... && chmod ...
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            local_script.to_str().unwrap(),
            "k3s-node1:/tmp/app.conf",
            "-m",
            "600",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"name\": \"k3s-node1\""));

    let qemu_push_args = fs::read_to_string(&captured_args).unwrap();
    assert!(qemu_push_args.contains("k3s-node1"));
    assert!(qemu_push_args.contains("cat > /tmp/app.conf && chmod 0600 /tmp/app.conf"));

    // 7. push failure propagates non-zero exit code
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "5")
        .env("MOCK_SSH_STDERR", "pct push failed")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            local_script.to_str().unwrap(),
            "caddy:/tmp/fail.sh",
        ])
        .assert()
        .failure()
        .code(5);

    // 8. pull binary bytes from LXC
    let binary_payload = vec![0x00, 0x01, 0x7f, b'P', b'V', b'E', 0xff, 0xfe, b'\n'];
    let source_bin = dir.path().join("remote_source.bin");
    fs::write(&source_bin, &binary_payload).unwrap();
    let pulled_file = dir.path().join("pulled.bin");

    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT_FILE", &source_bin)
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "caddy:/etc/webhook/hooks.json",
            pulled_file.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"direction\": \"pull\""))
        .stdout(predicate::str::contains("\"bytes\": 9"));

    assert_eq!(fs::read(&pulled_file).unwrap(), binary_payload);
    let pull_args = fs::read_to_string(&captured_args).unwrap();
    assert!(
        pull_args.contains("pct pull 101 /etc/webhook/hooks.json \"$tmp\" >&2 && cat \"$tmp\""),
        "unexpected pull args: {pull_args}"
    );

    // 9. pull into existing directory resolves filename
    let pull_dir = dir.path().join("out-dir");
    fs::create_dir_all(&pull_dir).unwrap();
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT_FILE", &source_bin)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "caddy:/etc/webhook/hooks.json",
            pull_dir.to_str().unwrap(),
        ])
        .assert()
        .success();
    assert_eq!(
        fs::read(pull_dir.join("hooks.json")).unwrap(),
        binary_payload
    );

    // 10. pull from QEMU VM runs cat <remote>
    let qemu_pulled = dir.path().join("qemu.out");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT_FILE", &source_bin)
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "k3s-node1:/etc/hosts",
            qemu_pulled.to_str().unwrap(),
        ])
        .assert()
        .success();
    let qemu_pull_args = fs::read_to_string(&captured_args).unwrap();
    assert!(qemu_pull_args.contains("k3s-node1"));
    assert!(qemu_pull_args.contains("cat"));
    assert!(qemu_pull_args.contains("/etc/hosts"));

    // 11. pull failure does not create destination file
    let failed_dest = dir.path().join("should-not-exist.bin");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "2")
        .env("MOCK_SSH_STDERR", "no such file")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "caddy:/missing",
            failed_dest.to_str().unwrap(),
        ])
        .assert()
        .failure()
        .code(2);
    assert!(!failed_dest.exists());
}

#[cfg(unix)]
#[tokio::test]
async fn cli_push_mkdir_multi_recursive_and_pull_recursive() {
    use std::os::unix::fs::PermissionsExt;

    if !can_execute_binary() {
        return;
    }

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

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());
    let mock_path = install_mock_ssh(dir.path());

    let hooks = dir.path().join("hooks.json");
    let update = dir.path().join("update.sh");
    fs::write(&hooks, "{\"id\": 1}\n").unwrap();
    fs::write(&update, "#!/bin/sh\necho ok\n").unwrap();
    fs::set_permissions(&hooks, fs::Permissions::from_mode(0o644)).unwrap();
    fs::set_permissions(&update, fs::Permissions::from_mode(0o755)).unwrap();

    // 1. Single-file push --mkdir to LXC
    let captured_args = dir.path().join("single_lxc_mkdir.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            "--mkdir",
            hooks.to_str().unwrap(),
            "caddy:/etc/webhook/hooks.json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"direction\": \"push\""));
    let lxc_single = fs::read_to_string(&captured_args).unwrap();
    assert!(
        lxc_single.contains("pct exec 101 -- mkdir -p /etc/webhook &&")
            && lxc_single.contains("pct push 101 \"$tmp\" /etc/webhook/hooks.json --perms 0644"),
        "unexpected single LXC --mkdir args: {lxc_single}"
    );

    // 2. Single-file push --mkdir to QEMU
    let qemu_single_args = dir.path().join("single_qemu_mkdir.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &qemu_single_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            "--mkdir",
            "-m",
            "0640",
            hooks.to_str().unwrap(),
            "k3s-node1:/etc/app/app.conf",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"name\": \"k3s-node1\""));
    let qemu_single = fs::read_to_string(&qemu_single_args).unwrap();
    assert!(
        qemu_single.contains(
            "mkdir -p /etc/app && cat > /etc/app/app.conf && chmod 0640 /etc/app/app.conf"
        ),
        "unexpected single QEMU --mkdir args: {qemu_single}"
    );

    // 3. Multi-file push --mkdir to LXC
    let multi_calls = dir.path().join("multi_calls.txt");
    let multi_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_APPEND_ARGS", &multi_calls)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            "--mkdir",
            hooks.to_str().unwrap(),
            update.to_str().unwrap(),
            "caddy:/etc/webhook/",
        ])
        .output()
        .unwrap();
    assert!(multi_out.status.success());
    let multi_json: serde_json::Value = serde_json::from_slice(&multi_out.stdout).unwrap();
    assert_eq!(multi_json.as_array().unwrap().len(), 2);
    assert_eq!(multi_json[0]["remote"], "caddy:/etc/webhook/hooks.json");
    assert_eq!(multi_json[0]["mode"], "0644");
    assert_eq!(multi_json[1]["remote"], "caddy:/etc/webhook/update.sh");
    assert_eq!(multi_json[1]["mode"], "0755");
    let multi_lines: Vec<String> = fs::read_to_string(&multi_calls)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(multi_lines.len(), 3);
    assert!(multi_lines[0].contains("pct exec 101 -- mkdir -p /etc/webhook"));
    assert!(multi_lines[1].contains("pct push 101 \"$tmp\" /etc/webhook/hooks.json --perms 0644"));
    assert!(multi_lines[2].contains("pct push 101 \"$tmp\" /etc/webhook/update.sh --perms 0755"));

    // 4. Recursive push -r --mkdir -m 0644 to LXC
    let conf_dir = dir.path().join("conf.d");
    let sub_dir = conf_dir.join("sub");
    fs::create_dir_all(&sub_dir).unwrap();
    fs::write(conf_dir.join("a.yml"), "a: 1\n").unwrap();
    fs::write(sub_dir.join("b.yml"), "b: 2\n").unwrap();
    let rec_lxc_calls = dir.path().join("rec_lxc_calls.txt");
    let rec_lxc_src = format!("{}/", conf_dir.display());
    let rec_lxc_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_APPEND_ARGS", &rec_lxc_calls)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            "-r",
            "--mkdir",
            "-m",
            "0644",
            &rec_lxc_src,
            "caddy:/etc/traefik/conf.d/",
        ])
        .output()
        .unwrap();
    assert!(rec_lxc_out.status.success());
    let rec_lxc_json: serde_json::Value = serde_json::from_slice(&rec_lxc_out.stdout).unwrap();
    assert_eq!(rec_lxc_json.as_array().unwrap().len(), 2);
    let rec_lxc_lines: Vec<String> = fs::read_to_string(&rec_lxc_calls)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(rec_lxc_lines.len(), 3);
    assert!(
        rec_lxc_lines[0]
            .contains("pct exec 101 -- mkdir -p /etc/traefik/conf.d /etc/traefik/conf.d/sub"),
        "unexpected mkdir line: {}",
        rec_lxc_lines[0]
    );
    assert!(
        rec_lxc_lines[1].contains("pct push 101 \"$tmp\" /etc/traefik/conf.d/a.yml --perms 0644")
    );
    assert!(rec_lxc_lines[2]
        .contains("pct push 101 \"$tmp\" /etc/traefik/conf.d/sub/b.yml --perms 0644"));

    // 5. Recursive push -r to QEMU VM
    let rec_qemu_calls = dir.path().join("rec_qemu_calls.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_APPEND_ARGS", &rec_qemu_calls)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            "-r",
            "-m",
            "0640",
            &rec_lxc_src,
            "k3s-node1:/etc/myapp/",
        ])
        .assert()
        .success();
    let rec_qemu_lines: Vec<String> = fs::read_to_string(&rec_qemu_calls)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(rec_qemu_lines.len(), 3);
    assert!(rec_qemu_lines[0].contains("mkdir -p /etc/myapp /etc/myapp/sub"));
    assert!(rec_qemu_lines[1].contains("cat > /etc/myapp/a.yml && chmod 0640 /etc/myapp/a.yml"));
    assert!(
        rec_qemu_lines[2].contains("cat > /etc/myapp/sub/b.yml && chmod 0640 /etc/myapp/sub/b.yml")
    );

    // 6. Recursive pull -r from LXC
    let tar_fixture = dir.path().join("remote.tar");
    {
        let f = fs::File::create(&tar_fixture).unwrap();
        let mut builder = tar::Builder::new(f);
        let payload1 = b"port: 8080\n";
        let mut h1 = tar::Header::new_gnu();
        h1.set_mode(0o644);
        h1.set_size(payload1.len() as u64);
        h1.set_cksum();
        builder
            .append_data(&mut h1, "./config.yml", &payload1[..])
            .unwrap();
        let payload2 = b"nested: true\n";
        let mut h2 = tar::Header::new_gnu();
        h2.set_mode(0o640);
        h2.set_size(payload2.len() as u64);
        h2.set_cksum();
        builder
            .append_data(&mut h2, "./sub/extra.yml", &payload2[..])
            .unwrap();
        builder.finish().unwrap();
    }
    let lxc_pull_dest = dir.path().join("pulled-lxc");
    let lxc_pull_args = dir.path().join("lxc_pull_rec.txt");
    let lxc_pull_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT_FILE", &tar_fixture)
        .env("MOCK_SSH_CAPTURE_ARGS", &lxc_pull_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "-r",
            "caddy:/etc/traefik/conf.d",
            lxc_pull_dest.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(lxc_pull_out.status.success());
    let lxc_pull_json: serde_json::Value = serde_json::from_slice(&lxc_pull_out.stdout).unwrap();
    assert_eq!(lxc_pull_json.as_array().unwrap().len(), 2);
    assert_eq!(
        fs::read(lxc_pull_dest.join("config.yml")).unwrap(),
        b"port: 8080\n"
    );
    assert_eq!(
        fs::read(lxc_pull_dest.join("sub/extra.yml")).unwrap(),
        b"nested: true\n"
    );
    let lxc_pull_cmd = fs::read_to_string(&lxc_pull_args).unwrap();
    assert!(lxc_pull_cmd.contains("pct\nexec\n101\n--\ntar\n-cf\n-\n-C\n/etc/traefik/conf.d\n."));

    // 7. Recursive pull -r from QEMU
    let qemu_pull_dest = dir.path().join("pulled-qemu");
    let qemu_pull_args = dir.path().join("qemu_pull_rec.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT_FILE", &tar_fixture)
        .env("MOCK_SSH_CAPTURE_ARGS", &qemu_pull_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "-r",
            "k3s-node1:/etc/myapp/",
            qemu_pull_dest.to_str().unwrap(),
        ])
        .assert()
        .success();
    assert_eq!(
        fs::read(qemu_pull_dest.join("config.yml")).unwrap(),
        b"port: 8080\n"
    );
    let qemu_pull_cmd = fs::read_to_string(&qemu_pull_args).unwrap();
    assert!(
        qemu_pull_cmd.contains("k3s-node1")
            && qemu_pull_cmd.contains("tar\n-cf\n-\n-C\n/etc/myapp\n.")
    );

    // 8. Recursive pull -r failure does not create local destination directory
    let failed_rec_dest = dir.path().join("should-not-create-dir");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_EXIT", "4")
        .env("MOCK_SSH_STDERR", "tar failed")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "-r",
            "caddy:/missing-dir",
            failed_rec_dest.to_str().unwrap(),
        ])
        .assert()
        .failure()
        .code(4);
    assert!(!failed_rec_dest.exists());
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_qemu_push_pull_resolves_agent_ip_and_fuzzy_running() {
    if !can_execute_binary() {
        return;
    }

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
                { "vmid": 201, "name": "k3s-node1", "status": "running" },
                { "vmid": 202, "name": "k3s_node2", "status": "stopped" },
                { "vmid": 203, "name": "k3s_node2", "status": "running" }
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
                        "name": "lo",
                        "ip-addresses": [{ "ip-address": "127.0.0.1", "ip-address-type": "ipv4" }]
                    },
                    {
                        "name": "eth0",
                        "ip-addresses": [{ "ip-address": "10.0.0.42", "ip-address-type": "ipv4" }]
                    }
                ]
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/203/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(500).set_body_string("guest agent unavailable"))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());
    let mock_path = install_mock_ssh(dir.path());

    let local_file = dir.path().join("app.conf");
    fs::write(&local_file, b"key=val\n").unwrap();
    let batch_dir = dir.path().join("conf.d");
    fs::create_dir_all(&batch_dir).unwrap();
    fs::write(batch_dir.join("a.conf"), b"a=1\n").unwrap();

    let captured_args = dir.path().join("qemu_ip_args.txt");

    // 1. Single-file QEMU push uses resolved Guest Agent IP (10.0.0.42)
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            local_file.to_str().unwrap(),
            "k3s-node1:/tmp/app.conf",
        ])
        .assert()
        .success();
    let push_args = fs::read_to_string(&captured_args).unwrap();
    assert!(push_args.contains("10.0.0.42"), "{push_args}");
    assert!(!push_args.contains("k3s-node1"), "{push_args}");

    // 2. Recursive QEMU push uses resolved Guest Agent IP for mkdir + upload
    let append_args = dir.path().join("qemu_rec_args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_APPEND_ARGS", &append_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            "-r",
            batch_dir.to_str().unwrap(),
            "k3s-node1:/etc/myapp/",
        ])
        .assert()
        .success();
    let rec_push_args = fs::read_to_string(&append_args).unwrap();
    assert!(
        rec_push_args.lines().all(|l| l.contains("10.0.0.42")),
        "{rec_push_args}"
    );

    // 3. Single-file QEMU pull uses resolved Guest Agent IP
    let pulled = dir.path().join("pulled.conf");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .env("MOCK_SSH_STDOUT", "pulled-ok")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "k3s-node1:/tmp/app.conf",
            pulled.to_str().unwrap(),
        ])
        .assert()
        .success();
    let pull_args = fs::read_to_string(&captured_args).unwrap();
    assert!(pull_args.contains("10.0.0.42"), "{pull_args}");

    // 4. Recursive QEMU pull uses resolved Guest Agent IP
    let mut tar_buf = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_buf);
        let data = b"port: 8080\n";
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, "config.yml", &data[..])
            .unwrap();
        builder.finish().unwrap();
    }
    let tar_fixture = dir.path().join("qemu.tar");
    fs::write(&tar_fixture, &tar_buf).unwrap();

    let rec_pull_dir = dir.path().join("pulled-dir");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT_FILE", &tar_fixture)
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "-r",
            "k3s-node1:/etc/myapp/",
            rec_pull_dir.to_str().unwrap(),
        ])
        .assert()
        .success();
    let rec_pull_args = fs::read_to_string(&captured_args).unwrap();
    assert!(rec_pull_args.contains("10.0.0.42"), "{rec_pull_args}");

    // 5. --fuzzy + --running resolves running k3s_node2 (vmid 203) and falls back to guest.name on agent error
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "push",
            "--fuzzy",
            "--running",
            local_file.to_str().unwrap(),
            "k3s-node2:/tmp/app.conf",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"vmid\": 203"));
    let fallback_args = fs::read_to_string(&captured_args).unwrap();
    assert!(fallback_args.contains("k3s_node2"), "{fallback_args}");

    let pulled2 = dir.path().join("pulled2.conf");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &captured_args)
        .env("MOCK_SSH_STDOUT", "ok2")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pull",
            "--fuzzy",
            "--running",
            "k3s-node2:/tmp/app.conf",
            pulled2.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"vmid\": 203"));
    let pull_fallback_args = fs::read_to_string(&captured_args).unwrap();
    assert!(
        pull_fallback_args.contains("k3s_node2"),
        "{pull_fallback_args}"
    );
}

#[tokio::test]
async fn cli_logs_default_since_and_tail_first() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 25,
            "data": [{"n": 1, "t": "old head line"}]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "20"))
        .and(query_param("limit", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 25,
            "data": [{"n": 25, "t": "latest tail line"}]
        })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());

    // Bare `pvectl logs --limit 5` sends default `since` and returns tail entries
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "logs", "--limit", "5"])
        .assert()
        .success()
        .stdout(predicate::str::contains("latest tail line"))
        .stdout(predicate::str::contains("old head line").not());

    let reqs = server.received_requests().await.unwrap();
    assert_eq!(reqs.len(), 2);
    for req in &reqs {
        let q = req.url.query().unwrap_or_default();
        assert!(q.contains("since="), "expected default since in query: {q}");
    }

    // `pvectl logs --since all --limit 5` omits `since`
    let server_all = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("start"))
        .and(query_param_is_missing("since"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 25,
            "data": [{"n": 1, "t": "old head line"}]
        })))
        .mount(&server_all)
        .await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/syslog"))
        .and(query_param("start", "20"))
        .and(query_param("limit", "5"))
        .and(query_param_is_missing("since"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 25,
            "data": [{"n": 25, "t": "tail from all"}]
        })))
        .mount(&server_all)
        .await;

    let cfg_all = write_mock_config(dir.path(), &server_all.uri());
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg_all.to_str().unwrap(),
            "logs",
            "--since",
            "all",
            "--limit",
            "5",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("tail from all"));
}

#[cfg(unix)]
fn install_stateful_ct_mock_ssh(dir: &Path) -> std::ffi::OsString {
    use std::os::unix::fs::PermissionsExt;

    let bin_dir = dir.join("ct-mock-bin");
    fs::create_dir_all(&bin_dir).unwrap();
    let ssh_path = bin_dir.join("ssh");
    let script = r#"#!/bin/sh
if [ -n "${MOCK_CT_SSH_LOG:-}" ]; then
  printf '%s\n' "$*" >> "$MOCK_CT_SSH_LOG"
fi
if [ -n "${MOCK_CT_SSH_STDIN:-}" ]; then
  case "$*" in
    *"mktemp /tmp/pvectl-sshkeys"*)
      cat > "$MOCK_CT_SSH_STDIN"
      ;;
  esac
fi
if [ -n "${MOCK_CT_FAIL_SUBSTR:-}" ]; then
  case "$*" in
    *"$MOCK_CT_FAIL_SUBSTR"*)
      printf '%s\n' "simulated failure for: $MOCK_CT_FAIL_SUBSTR" >&2
      exit 42
      ;;
  esac
fi
case "$*" in
  *"ip -4 -o addr show dev eth0 scope global"*)
    printf '2: eth0    inet 192.168.1.77/24 brd 192.168.1.255 scope global dynamic eth0\n'
    ;;
  *"ip -4 route show default"*)
    printf 'default via 192.168.1.1 dev eth0\n'
    ;;
esac
exit 0
"#;
    fs::write(&ssh_path, script).unwrap();
    let mut perms = fs::metadata(&ssh_path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&ssh_path, perms).unwrap();

    let existing_path = std::env::var_os("PATH").unwrap_or_default();
    let mut joined = vec![bin_dir];
    joined.extend(std::env::split_paths(&existing_path));
    std::env::join_paths(joined).unwrap()
}

#[cfg(unix)]
#[tokio::test]
async fn cli_ct_create_parity() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/nextid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": 107})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "kversion": "Linux 6.8.12-8-pve #1 SMP PREEMPT_DYNAMIC aarch64 GNU/Linux"
            }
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
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {"volid": "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst", "size": 100},
                {"volid": "local:vztmpl/debian-13-standard_13.1-2_arm64.tar.zst", "size": 100},
                {"volid": "local:vztmpl/debian-13-standard_13.4-1_arm64.tar.zst", "size": 100},
                {"volid": "local:vztmpl/debian-13-standard_13.10-1_arm64.tar.zst", "size": 100}
            ]
        })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());
    let pubkey_file = dir.path().join("id_ed25519.pub");
    fs::write(
        &pubkey_file,
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAItest user@host\n",
    )
    .unwrap();
    let mock_path = install_stateful_ct_mock_ssh(dir.path());

    // 1. Full end-to-end ct create (auto-nextid, arm64 newest template, nameserver, pin-dhcp, password-cmd, pubkey, packages)
    let log_ok = dir.path().join("ssh_ok.log");
    let stdin_ok = dir.path().join("ssh_ok.stdin");
    let assert_ok = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_CT_SSH_LOG", &log_ok)
        .env("MOCK_CT_SSH_STDIN", &stdin_ok)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "--node",
            "pve04",
            "ct",
            "create",
            "web01",
            "--pin-dhcp",
            "--nameserver",
            "192.168.1.88 192.168.1.250",
            "--password-cmd",
            "printf 's3cr3t-pw\\nignored-second-line\\n'",
            "--ssh-public-keys",
            pubkey_file.to_str().unwrap(),
            "--packages",
            "openssh-server micro",
        ])
        .assert()
        .success();

    let out_ok = String::from_utf8_lossy(&assert_ok.get_output().stdout);
    let err_ok = String::from_utf8_lossy(&assert_ok.get_output().stderr);
    assert!(!out_ok.contains("s3cr3t-pw"), "password leaked to stdout");
    assert!(!err_ok.contains("s3cr3t-pw"), "password leaked to stderr");
    let parsed_ok: serde_json::Value = serde_json::from_str(&out_ok).unwrap();
    assert_eq!(parsed_ok["vmid"], "107");
    assert_eq!(
        parsed_ok["template"],
        "local:vztmpl/debian-13-standard_13.10-1_arm64.tar.zst"
    );
    assert_eq!(parsed_ok["ip"], "192.168.1.77/24");
    assert!(parsed_ok["pct_create"]
        .as_str()
        .unwrap()
        .contains("<redacted>"));

    let ssh_log = fs::read_to_string(&log_ok).unwrap();
    assert!(ssh_log.contains("local:vztmpl/debian-13-standard_13.10-1_arm64.tar.zst"));
    assert!(ssh_log.contains("--nameserver"));
    assert!(ssh_log.contains("pct start 107"));
    assert!(ssh_log.contains(
        "pct set 107 --net0 name=eth0,bridge=vmbr0,ip=192.168.1.77/24,gw=192.168.1.1,ip6=slaac"
    ));
    assert!(ssh_log.contains("apt-get install -y openssh-server micro"));
    assert_eq!(
        fs::read_to_string(&stdin_ok).unwrap(),
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAItest user@host\n"
    );

    // 2. Bootstrap failure triggers rollback (pct status -> pct stop -> pct destroy --purge)
    let log_rb = dir.path().join("ssh_rb.log");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_CT_SSH_LOG", &log_rb)
        .env("MOCK_CT_FAIL_SUBSTR", "apt-get install")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "--node",
            "pve04",
            "ct",
            "create",
            "web02",
            "--bootstrap",
        ])
        .assert()
        .failure()
        .code(42);
    let rb_log = fs::read_to_string(&log_rb).unwrap();
    assert!(rb_log.contains("pct status 107"));
    assert!(rb_log.contains("pct stop 107"));
    assert!(rb_log.contains("pct destroy 107 --purge"));

    // 3. --no-rollback preserves partial container on bootstrap failure
    let log_no_rb = dir.path().join("ssh_no_rb.log");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_CT_SSH_LOG", &log_no_rb)
        .env("MOCK_CT_FAIL_SUBSTR", "apt-get install")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "--node",
            "pve04",
            "ct",
            "create",
            "web03",
            "--bootstrap",
            "--no-rollback",
        ])
        .assert()
        .failure()
        .code(42);
    let no_rb_log = fs::read_to_string(&log_no_rb).unwrap();
    assert!(!no_rb_log.contains("pct destroy"));
}

#[tokio::test]
async fn cli_wiremock_vm_ct_config_and_set() {
    if !can_execute_binary() {
        return;
    }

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
                "memory": 512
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
        .and(body_json(json!({ "memory": "2048" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());

    // pvectl vm config 201 -o json
    let out = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "vm",
            "config",
            "201",
            "-o",
            "json",
        ])
        .assert()
        .success();
    let parsed: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(parsed["name"], "k3s-node1");
    assert_eq!(parsed["usb0"], "host=0bc2:ab31");

    // pvectl vm config 201 -o plain
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "vm",
            "config",
            "201",
            "-o",
            "plain",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("usb0\thost=0bc2:ab31"));

    // pvectl ct config 101 -o table
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "config",
            "101",
            "-o",
            "table",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("hostname"))
        .stdout(predicate::str::contains("caddy"));

    // pvectl vm set 201 usb0=host=0bc2:ab31
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "vm",
            "set",
            "201",
            "usb0=host=0bc2:ab31",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"usb0\": \"host=0bc2:ab31\""));

    // pvectl ct set 101 memory=2048
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "set",
            "101",
            "memory=2048",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"memory\": \"2048\""));
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_node_exec() {
    if !can_execute_binary() {
        return;
    }

    let dir = tempdir().unwrap();
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        r#"[defaults]
output = "table"
concurrency = 4
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve01"
api_url = "https://192.0.2.10:8006"
ssh_host = "root@pve01.lan"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
    )
    .unwrap();

    let mock_path = install_mock_ssh(dir.path());
    let args_file = dir.path().join("ssh_args.txt");

    // 1. Success in table/plain mode using custom ssh_host
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_CAPTURE_ARGS", &args_file)
        .env(
            "MOCK_SSH_STDOUT",
            "Bus 002 Device 003: ID 0bc2:ab31 Seagate RSS LLC",
        )
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "node",
            "exec",
            "pve01",
            "--",
            "lsusb",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("0bc2:ab31"));

    let captured_args = fs::read_to_string(&args_file).unwrap();
    assert!(captured_args.contains("root@pve01.lan\n"));
    assert!(captured_args.contains("lsusb\n"));

    // 2. JSON output + non-zero exit code propagation (stdout still emitted)
    let fail_assert = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT", "partial out")
        .env("MOCK_SSH_STDERR", "usb reset failed")
        .env("MOCK_SSH_EXIT", "42")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-o",
            "json",
            "node",
            "exec",
            "pve01",
            "--",
            "usbreset",
            "0bc2:ab31",
        ])
        .assert()
        .failure()
        .code(42);
    let parsed: serde_json::Value =
        serde_json::from_slice(&fail_assert.get_output().stdout).unwrap();
    assert_eq!(parsed["node"], "pve01");
    assert_eq!(parsed["ssh_host"], "root@pve01.lan");
    assert_eq!(parsed["exit_code"], 42);
    assert_eq!(parsed["stdout"], "partial out\n");
    assert_eq!(parsed["stderr"], "usb reset failed\n");

    // 3. --stream mode (success & failure)
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT", "streamed host line")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "node",
            "exec",
            "pve01",
            "--stream",
            "--",
            "uname",
            "-a",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("streamed host line"));

    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_EXIT", "7")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "node",
            "exec",
            "pve01",
            "--stream",
            "--",
            "false",
        ])
        .assert()
        .failure()
        .code(7);

    // 4. --stdin mode
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_ECHO_STDIN", "1")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "node",
            "exec",
            "pve01",
            "--stdin",
            "--",
            "cat",
        ])
        .write_stdin("hello node stdin\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("hello node stdin"));

    // 5. Unknown node fails with exit code 1
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "node",
            "exec",
            "unknown-node",
            "--",
            "uptime",
        ])
        .assert()
        .failure()
        .code(1);
}

#[cfg(unix)]
fn install_template_mock_ssh(dir: &Path) -> std::ffi::OsString {
    use std::os::unix::fs::PermissionsExt;

    let bin_dir = dir.join("tpl-mock-bin");
    fs::create_dir_all(&bin_dir).unwrap();
    let ssh_path = bin_dir.join("ssh");
    let script = r#"#!/bin/sh
if [ -n "${MOCK_TPL_SSH_LOG:-}" ]; then
  printf '%s\n' "$*" >> "$MOCK_TPL_SSH_LOG"
fi
if [ -n "${MOCK_TPL_FAIL_SUBSTR:-}" ]; then
  case "$*" in
    *"$MOCK_TPL_FAIL_SUBSTR"*)
      printf '%s\n' "simulated failure for: $MOCK_TPL_FAIL_SUBSTR" >&2
      exit 42
      ;;
  esac
fi
case "$*" in
  *"ip -4 -o addr show dev eth0 scope global"*)
    printf '2: eth0    inet 192.168.1.77/24 brd 192.168.1.255 scope global dynamic eth0\n'
    ;;
  *"VERSION_ID"*)
    printf 'debian 13.4 amd64\n'
    ;;
  *"ls -1 --"*)
    printf 'debian-13-standard_13.4-1_amd64.tar.zst\n'
    ;;
  *vzdump*)
    printf "INFO: creating vzdump archive '/var/lib/vz/dump/vzdump-lxc-101-mock.tar.zst'\n"
    ;;
esac
exit 0
"#;
    fs::write(&ssh_path, script).unwrap();
    let mut perms = fs::metadata(&ssh_path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&ssh_path, perms).unwrap();

    let existing_path = std::env::var_os("PATH").unwrap_or_default();
    let mut joined = vec![bin_dir];
    joined.extend(std::env::split_paths(&existing_path));
    std::env::join_paths(joined).unwrap()
}

#[tokio::test]
async fn cli_templates_refresh_and_ct_export_vzdump_guards() {
    if !can_execute_binary() {
        return;
    }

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

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());

    // 1. templates refresh --dry-run
    let dry_assert = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "templates",
            "refresh",
            "--node",
            "pve04",
            "--dry-run",
        ])
        .assert()
        .success();
    let dry_json: serde_json::Value =
        serde_json::from_slice(&dry_assert.get_output().stdout).unwrap();
    assert_eq!(dry_json["status"], "dry-run");
    assert_eq!(dry_json["builder_vmid"], "999");

    // 2. templates refresh skips cleanly when vzdump active
    let skip_refresh = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "templates",
            "refresh",
            "--node",
            "pve04",
            "-o",
            "json",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("active vzdump task"));
    let skip_json: serde_json::Value =
        serde_json::from_slice(&skip_refresh.get_output().stdout).unwrap();
    assert_eq!(skip_json["status"], "skipped");

    // 3. ct export skips cleanly when vzdump active
    let skip_export = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "export",
            "101",
            "--dest",
            "custom-debian",
            "-o",
            "json",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("active vzdump task"));
    let export_json: serde_json::Value =
        serde_json::from_slice(&skip_export.get_output().stdout).unwrap();
    assert_eq!(export_json["status"], "skipped");
    assert_eq!(export_json["dest"], "custom-debian.tar.zst");
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_ct_export_and_templates_refresh_e2e() {
    if !can_execute_binary() {
        return;
    }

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
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());
    let mock_path = install_template_mock_ssh(dir.path());

    // 1. ct export happy path
    let export_log = dir.path().join("export_ssh.log");
    let export_assert = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_TPL_SSH_LOG", &export_log)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "export",
            "101",
            "--dest",
            "custom-debian",
            "-o",
            "json",
        ])
        .assert()
        .success();
    let export_json: serde_json::Value =
        serde_json::from_slice(&export_assert.get_output().stdout).unwrap();
    assert_eq!(export_json["status"], "exported");
    assert_eq!(export_json["dest"], "custom-debian.tar.zst");
    assert_eq!(export_json["volid"], "local:vztmpl/custom-debian.tar.zst");
    let export_log_txt = fs::read_to_string(&export_log).unwrap();
    assert!(export_log_txt.contains("vzdump"));
    assert!(export_log_txt.contains("custom-debian.tar.zst"));

    // 2. templates refresh happy path (auto OS metadata + collision increment -> -2_)
    let refresh_log = dir.path().join("refresh_ssh.log");
    let refresh_assert = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_TPL_SSH_LOG", &refresh_log)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "templates",
            "refresh",
            "--node",
            "pve04",
            "-o",
            "json",
        ])
        .assert()
        .success();
    let refresh_json: serde_json::Value =
        serde_json::from_slice(&refresh_assert.get_output().stdout).unwrap();
    assert_eq!(refresh_json["status"], "refreshed");
    assert_eq!(refresh_json["builder_vmid"], "999");
    assert_eq!(
        refresh_json["dest"],
        "debian-13-standard_13.4-2_amd64.tar.zst"
    );
    let refresh_log_txt = fs::read_to_string(&refresh_log).unwrap();
    assert!(refresh_log_txt.contains("pct create 999"));
    assert!(refresh_log_txt.contains("pct start 999"));
    assert!(refresh_log_txt.contains("apt-get update"));
    assert!(refresh_log_txt.contains("pct stop 999"));
    assert!(refresh_log_txt.contains("vzdump"));
    assert!(refresh_log_txt.contains("pct destroy 999 --purge"));

    // 3. templates refresh failure path -> stops & purges builder CT
    let fail_log = dir.path().join("refresh_fail_ssh.log");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_TPL_SSH_LOG", &fail_log)
        .env("MOCK_TPL_FAIL_SUBSTR", "apt-get update")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "templates",
            "refresh",
            "--node",
            "pve04",
        ])
        .assert()
        .failure();
    let fail_log_txt = fs::read_to_string(&fail_log).unwrap();
    assert!(fail_log_txt.contains("pct create 999"));
    assert!(fail_log_txt.contains("pct stop 999"));
    assert!(fail_log_txt.contains("pct destroy 999 --purge"));
}

#[tokio::test]
async fn cli_cluster_status_and_ip_running_fuzzy() {
    if !can_execute_binary() {
        return;
    }

    let srv3 = MockServer::start().await;
    let srv4 = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("cluster_status.json")))
        .mount(&srv4)
        .await;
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
    Mock::given(method("GET"))
        .and(path("/api2/json/cluster/status"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("cluster_status.json")))
        .mount(&srv3)
        .await;

    let dir = tempdir().unwrap();
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            r#"[defaults]
output = "table"
concurrency = 4
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve03"
api_url = "{}"
token_env = "PVECTL_TEST_TOKEN"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
            srv3.uri(),
            srv4.uri()
        ),
    )
    .unwrap();

    // cluster status table
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg.to_str().unwrap(), "cluster", "status"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Cluster: homelab"))
        .stdout(predicate::str::contains("quorate"))
        .stdout(predicate::str::contains("pve01"));

    // cluster status json
    let json_assert = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-o",
            "json",
            "cluster",
            "status",
        ])
        .assert()
        .success();
    let v: serde_json::Value = serde_json::from_slice(&json_assert.get_output().stdout).unwrap();
    assert_eq!(v["cluster_name"], "homelab");
    assert_eq!(v["quorate"], true);
    assert_eq!(v["online_votes"], 2);
    assert_eq!(v["total_votes"], 3);

    // cluster status plain
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-o",
            "plain",
            "cluster",
            "status",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "homelab\tquorate\tpve01\t1\tonline\t1\tyes\t192.0.2.11",
        ));

    // ip --running --fuzzy
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-o",
            "plain",
            "ip",
            "--running",
            "homepage",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("10.0.0.110"));

    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-o",
            "plain",
            "ip",
            "--running",
            "--fuzzy",
            "home_assistant",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("10.0.0.112"));
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_exec_running_and_fuzzy() {
    if !can_execute_binary() {
        return;
    }

    let srv3 = MockServer::start().await;
    let srv4 = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 117, "name": "homepage", "status": "stopped" }
            ]
        })))
        .mount(&srv3)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv3)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 110, "name": "homepage", "status": "running" },
                { "vmid": 112, "name": "home-assistant", "status": "running" }
            ]
        })))
        .mount(&srv4)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&srv4)
        .await;

    let dir = tempdir().unwrap();
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            r#"[defaults]
output = "plain"
concurrency = 4
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve03"
api_url = "{}"
ssh_host = "pve03"
token_env = "PVECTL_TEST_TOKEN"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "pve04"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
            srv3.uri(),
            srv4.uri()
        ),
    )
    .unwrap();

    let mock_path = install_mock_ssh(dir.path());

    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT", "running-homepage-ok")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "exec",
            "--running",
            "homepage",
            "--",
            "uname",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("running-homepage-ok"));

    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT", "fuzzy-homeassistant-ok")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "exec",
            "--running",
            "--fuzzy",
            "home_assistant",
            "--",
            "uname",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("fuzzy-homeassistant-ok"));
}

fn spawn_pvectl_bare_piped(xdg_dir: &Path, args: &[&str]) -> std::process::Child {
    let mut cmd = StdCommand::new(env!("CARGO_BIN_EXE_pvectl"));
    for var in [
        "PVECTL_CONFIG",
        "PVECTL_NODE",
        "PVECTL_OUTPUT",
        "PVECTL_CONCURRENCY",
        "PVECTL_TIMEOUT",
        "PVECTL_INSECURE",
        "PVECTL_SSH_CONTROL_MASTER",
        "PVECTL_SSH_CONTROL_PERSIST",
        "PVECTL_GUEST_CACHE_TTL",
        "PVECTL_TOKEN_ID",
    ] {
        cmd.env_remove(var);
    }
    cmd.env("XDG_CONFIG_HOME", xdg_dir)
        .env("XDG_CACHE_HOME", xdg_dir)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed spawning pvectl")
}

fn assert_clean_broken_pipe(xdg_dir: &Path, args: &[&str], lines_to_read: usize) {
    let mut child = spawn_pvectl_bare_piped(xdg_dir, args);
    let stdout = child.stdout.take().expect("stdout piped");
    let mut reader = BufReader::new(stdout);
    let mut read_lines = Vec::with_capacity(lines_to_read);
    for _ in 0..lines_to_read {
        let mut line = String::new();
        let n = reader.read_line(&mut line).expect("read stdout line");
        assert!(
            n > 0,
            "expected {lines_to_read} lines, got {}",
            read_lines.len()
        );
        assert!(!line.trim().is_empty());
        read_lines.push(line);
    }
    drop(reader);

    let output = child.wait_with_output().expect("wait pvectl");
    assert!(
        output.status.success(),
        "expected exit code 0 on BrokenPipe for {args:?}, got {:?}; stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "expected empty stderr on BrokenPipe for {args:?}, got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[tokio::test]
async fn cli_broken_pipe_exits_cleanly() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    let lxc_items: Vec<_> = (100..2100)
        .map(|vmid| {
            json!({
                "vmid": vmid,
                "name": format!("ct-{vmid:04}"),
                "status": "running",
                "cpus": 2,
                "mem": 268435456_u64,
                "maxmem": 1073741824_u64,
                "uptime": 86400_u64,
            })
        })
        .collect();

    Mock::given(method("GET"))
        .and(path("/api2/json/nodes"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("nodes.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": lxc_items })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            r#"[defaults]
output = "table"
concurrency = 4
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "pve04"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
            server.uri()
        ),
    )
    .unwrap();
    let cfg_str = cfg.to_str().unwrap();

    assert_clean_broken_pipe(
        dir.path(),
        &["--config", cfg_str, "ls", "--type", "lxc", "-o", "json"],
        5,
    );
    assert_clean_broken_pipe(dir.path(), &["--config", cfg_str, "ls", "-o", "plain"], 1);
    assert_clean_broken_pipe(dir.path(), &["--config", cfg_str, "ls"], 5);
}

#[tokio::test]
async fn cli_resolve_command() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 101, "name": "homepage", "status": "stopped" },
                { "vmid": 102, "name": "homepage", "status": "running" },
                { "vmid": 112, "name": "home-assistant", "status": "running" },
                { "vmid": 113, "name": "dup-ct", "status": "running" },
                { "vmid": 114, "name": "dup-ct", "status": "running" },
                { "vmid": 115, "name": "v6only", "status": "running" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": []
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/112/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "name": "eth0",
                    "inet": "10.0.0.112/24",
                    "ip-addresses": [
                        { "ip-address": "10.0.0.112", "ip-address-type": "inet", "prefix": 24 },
                        { "ip-address": "2001:db8::112", "ip-address-type": "inet6", "prefix": 64 }
                    ]
                }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/115/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "name": "eth0",
                    "inet6": "fe80::115/64",
                    "ip-addresses": [
                        { "ip-address": "fe80::115", "ip-address-type": "inet6", "prefix": 64 },
                        { "ip-address": "2001:db8::115", "ip-address-type": "inet6", "prefix": 64 }
                    ]
                }
            ]
        })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());
    let cfg_str = cfg.to_str().unwrap();

    // JSON output with --type, --running, --fuzzy, --with-ip
    let out = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args([
            "--config",
            cfg_str,
            "resolve",
            "--type",
            "lxc",
            "--running",
            "--fuzzy",
            "--with-ip",
            "-o",
            "json",
            "home_assistant",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["kind"], "lxc");
    assert_eq!(v["node"], "pve04");
    assert_eq!(v["vmid"], 112);
    assert_eq!(v["name"], "home-assistant");
    assert_eq!(v["status"], "running");
    assert_eq!(v["ip"], "10.0.0.112");

    // Plain output
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args([
            "--config",
            cfg_str,
            "resolve",
            "--running",
            "-o",
            "plain",
            "homepage",
        ])
        .assert()
        .success()
        .stdout("lxc\tpve04\t102\thomepage\trunning\n");

    // Table output
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args([
            "--config",
            cfg_str,
            "resolve",
            "--running",
            "-o",
            "table",
            "homepage",
        ])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("TYPE")
                .and(predicate::str::contains("pve04"))
                .and(predicate::str::contains("homepage")),
        );

    // Missing target exits non-zero (1)
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args(["--config", cfg_str, "resolve", "does-not-exist"])
        .assert()
        .failure()
        .code(1);

    // Ambiguous target exits non-zero (1)
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args(["--config", cfg_str, "resolve", "dup-ct"])
        .assert()
        .failure()
        .code(1);

    // --with-ip --ipv6 returns IPv6 address
    let out_v6 = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args([
            "--config",
            cfg_str,
            "resolve",
            "--with-ip",
            "--ipv6",
            "-o",
            "json",
            "home-assistant",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v_v6: serde_json::Value = serde_json::from_slice(&out_v6).unwrap();
    assert_eq!(v_v6["ip"], "2001:db8::112");

    // --with-ip on IPv6-only guest omits "ip" (no silent IPv6 fallback)
    let out_no_fallback = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args([
            "--config",
            cfg_str,
            "resolve",
            "--with-ip",
            "-o",
            "json",
            "v6only",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v_no_fallback: serde_json::Value = serde_json::from_slice(&out_no_fallback).unwrap();
    assert!(v_no_fallback.get("ip").is_none());

    // --with-ip --ipv6 on IPv6-only guest returns IPv6
    let out_v6_only = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args([
            "--config",
            cfg_str,
            "resolve",
            "--with-ip",
            "--ipv6",
            "-o",
            "json",
            "v6only",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v_v6_only: serde_json::Value = serde_json::from_slice(&out_v6_only).unwrap();
    assert_eq!(v_v6_only["ip"], "2001:db8::115");

    // --ipv4 and --ipv6 together fail with clap conflict error
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args([
            "--config",
            cfg_str,
            "resolve",
            "--with-ip",
            "--ipv4",
            "--ipv6",
            "home-assistant",
        ])
        .assert()
        .failure();
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_exec_cwd_env_script_and_stream_timeout() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "vmid": 101, "name": "caddy", "status": "running" }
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
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            "[defaults]\noutput = \"plain\"\nconcurrency = 4\ntimeout_secs = 1\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\nssh_host = \"pve04\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            server.uri()
        ),
    )
    .unwrap();
    let cfg_str = cfg.to_str().unwrap();
    let mock_path = install_mock_ssh(dir.path());

    // 1. --cwd + repeatable --env capture args
    let args_capture = dir.path().join("ssh_args_cwd_env.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &args_capture)
        .env("MOCK_SSH_STDOUT", "cwd-env-ok")
        .args([
            "--config", cfg_str, "exec", "--cwd", "/opt/app", "--env", "K1=v1", "--env", "K2=a b",
            "caddy", "--", "ls", "-la",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("cwd-env-ok"));
    let captured = fs::read_to_string(&args_capture).unwrap();
    assert!(captured.contains("pct"));
    assert!(captured.contains("101"));
    assert!(captured.contains("sh"));
    assert!(captured.contains("-c"));
    assert!(captured.contains("cd -- /opt/app && export K1=v1 K2="));
    assert!(captured.contains("a b"));

    // 2. --script without `-- <cmd>` streams normalized script via stdin, not argv
    let script_path = dir.path().join("run.sh");
    fs::write(&script_path, "#!/bin/sh\r\necho script-ran\r\n").unwrap();
    let script_capture = dir.path().join("ssh_args_script.txt");
    let script_stdin_capture = dir.path().join("ssh_stdin_script.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &script_capture)
        .env("MOCK_SSH_CAPTURE_STDIN", &script_stdin_capture)
        .env("MOCK_SSH_STDOUT", "script-ok")
        .args([
            "--config",
            cfg_str,
            "exec",
            "--script",
            script_path.to_str().unwrap(),
            "caddy",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("script-ok"));
    let script_captured = fs::read_to_string(&script_capture).unwrap();
    let script_stdin = fs::read_to_string(&script_stdin_capture).unwrap();
    assert!(script_captured.contains("pct"));
    assert!(
        !script_captured.contains("echo script-ran"),
        "{script_captured}"
    );
    assert_eq!(script_stdin, "#!/bin/sh\necho script-ran\n");

    // 3. --stream defaults timeout to 0 (unbounded), bypassing config timeout_secs = 1
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .env("MOCK_SSH_SLEEP", "2")
        .env("MOCK_SSH_STDOUT", "stream-unbounded-ok")
        .args([
            "--config", cfg_str, "exec", "--stream", "caddy", "--", "sleep", "2",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("stream-unbounded-ok"));

    // 4. Explicit -t 1 with --stream enforces the 1s timeout
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .env("MOCK_SSH_SLEEP", "2")
        .args([
            "--config", cfg_str, "-t", "1", "exec", "--stream", "caddy", "--", "sleep", "2",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("timed out after 1s"));
}

#[tokio::test]
async fn cli_node_usb_api_without_ssh() {
    if !can_execute_binary() {
        return;
    }

    let srv1 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve01/hardware/usb"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("usb.json")))
        .mount(&srv1)
        .await;

    let srv2 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/hardware/usb"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "busnum": 1,
                    "devnum": 4,
                    "vendid": "10c4",
                    "prodid": "ea60",
                    "manufacturer": "Silicon Labs",
                    "product": "Sonoff Zigbee 3.0",
                    "serial": "0001",
                    "usbpath": "1-4",
                    "speed": "12"
                }
            ]
        })))
        .mount(&srv2)
        .await;

    let dir = tempdir().unwrap();
    let empty_bin = dir.path().join("empty-bin");
    fs::create_dir_all(&empty_bin).unwrap();
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            r#"[defaults]
output = "table"
concurrency = 2
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve01"
api_url = "{}"
ssh_host = "root@pve01.lan"
token_env = "PVECTL_TEST_TOKEN"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "root@pve04.lan"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
            srv1.uri(),
            srv2.uri()
        ),
    )
    .unwrap();
    let cfg_str = cfg.to_str().unwrap();

    // JSON across all configured nodes without ssh on PATH
    let out = pvectl_bare(dir.path())
        .env("PATH", &empty_bin)
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args(["--config", cfg_str, "node", "usb", "-o", "json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let arr: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(arr.as_array().unwrap().len(), 3);
    assert_eq!(arr[0]["node"], "pve01");
    assert_eq!(arr[2]["node"], "pve04");
    assert_eq!(arr[2]["vendid"], "10c4");

    // -n pve04 -o plain
    pvectl_bare(dir.path())
        .env("PATH", &empty_bin)
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args([
            "--config", cfg_str, "node", "usb", "-n", "pve04", "-o", "plain",
        ])
        .assert()
        .success()
        .stdout("pve04\t001:004\t10c4:ea60\t1-4\t12\tSilicon Labs Sonoff Zigbee 3.0\t0001\n");

    // Table output
    pvectl_bare(dir.path())
        .env("PATH", &empty_bin)
        .env("PVECTL_TEST_TOKEN", "user@pam!tok=secret")
        .args(["--config", cfg_str, "node", "usb", "-o", "table"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("NODE")
                .and(predicate::str::contains("0bc2:ab31"))
                .and(predicate::str::contains("10c4:ea60")),
        );
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_node_exec_all_push_pull() {
    if !can_execute_binary() {
        return;
    }

    let dir = tempdir().unwrap();
    let mock_path = install_mock_ssh(dir.path());
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        r#"[defaults]
output = "json"
concurrency = 2
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve01"
api_url = "https://192.0.2.11:8006"
ssh_host = "root@pve01.lan"
token_env = "PVECTL_TEST_TOKEN"
insecure = true

[[nodes]]
name = "pve02"
api_url = "https://192.0.2.12:8006"
ssh_host = "root@pve02.lan"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
    )
    .unwrap();
    let cfg_str = cfg.to_str().unwrap();

    // 1. node exec --all --concurrency 2 -o json
    let exec_append = dir.path().join("node_exec_all.txt");
    let exec_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_APPEND_ARGS", &exec_append)
        .env("MOCK_SSH_STDOUT", "Linux node")
        .args([
            "--config",
            cfg_str,
            "--concurrency",
            "2",
            "node",
            "exec",
            "--all",
            "-o",
            "json",
            "--",
            "uname",
            "-a",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let exec_arr: serde_json::Value = serde_json::from_slice(&exec_out).unwrap();
    let exec_items = exec_arr.as_array().unwrap();
    assert_eq!(exec_items.len(), 2);
    assert_eq!(exec_items[0]["node"], "pve01");
    assert_eq!(exec_items[0]["ssh_host"], "root@pve01.lan");
    assert_eq!(exec_items[1]["node"], "pve02");
    assert_eq!(exec_items[1]["ssh_host"], "root@pve02.lan");
    let exec_log = fs::read_to_string(&exec_append).unwrap();
    assert!(exec_log.contains("root@pve01.lan"));
    assert!(exec_log.contains("root@pve02.lan"));

    // 2. node exec --all returns non-zero when one node fails
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_FAIL_SUBSTR", "pve02.lan")
        .env("MOCK_SSH_EXIT", "2")
        .args(["--config", cfg_str, "node", "exec", "--all", "--", "false"])
        .assert()
        .failure()
        .code(1);

    // 3. node push single file with -m 0755 --mkdir
    let src_dir = dir.path().join("src");
    fs::create_dir_all(&src_dir).unwrap();
    let f1 = src_dir.join("setup.sh");
    let f2 = src_dir.join("extra.conf");
    fs::write(&f1, b"#!/bin/sh\necho hi\n").unwrap();
    fs::write(&f2, b"k=v\n").unwrap();

    let push_args = dir.path().join("node_push_single.txt");
    let push_stdin = dir.path().join("node_push_stdin.txt");
    let push_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_CAPTURE_ARGS", &push_args)
        .env("MOCK_SSH_CAPTURE_STDIN", &push_stdin)
        .args([
            "--config",
            cfg_str,
            "node",
            "push",
            "-m",
            "0755",
            "--mkdir",
            f1.to_str().unwrap(),
            "pve01:/opt/scripts/setup.sh",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let push_val: serde_json::Value = serde_json::from_slice(&push_out).unwrap();
    assert_eq!(push_val["direction"], "push");
    assert_eq!(push_val["node"], "pve01");
    assert_eq!(push_val["ssh_host"], "root@pve01.lan");
    assert_eq!(push_val["mode"], "0755");
    assert_eq!(push_val["remote"], "pve01:/opt/scripts/setup.sh");
    assert_eq!(fs::read(&push_stdin).unwrap(), b"#!/bin/sh\necho hi\n");
    let push_cmd = fs::read_to_string(&push_args).unwrap();
    assert!(push_cmd.contains("root@pve01.lan"));
    assert!(push_cmd.contains("mkdir -p /opt/scripts"));
    assert!(push_cmd.contains("chmod 0755 /opt/scripts/setup.sh"));

    // 4. node push multi-file & -r directory & --all
    let nested_dir = src_dir.join("tree");
    fs::create_dir_all(nested_dir.join("sub")).unwrap();
    fs::write(nested_dir.join("a.txt"), b"alpha").unwrap();
    fs::write(nested_dir.join("sub/b.txt"), b"beta").unwrap();

    let multi_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .args([
            "--config",
            cfg_str,
            "node",
            "push",
            f1.to_str().unwrap(),
            f2.to_str().unwrap(),
            "pve01:/etc/custom/",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let multi_arr: serde_json::Value = serde_json::from_slice(&multi_out).unwrap();
    assert_eq!(multi_arr.as_array().unwrap().len(), 2);

    let rec_append = dir.path().join("node_push_rec.txt");
    let rec_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_APPEND_ARGS", &rec_append)
        .args([
            "--config",
            cfg_str,
            "node",
            "push",
            "-r",
            nested_dir.to_str().unwrap(),
            "pve01:/etc/tree",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let rec_arr: serde_json::Value = serde_json::from_slice(&rec_out).unwrap();
    assert_eq!(rec_arr.as_array().unwrap().len(), 2);
    let rec_log = fs::read_to_string(&rec_append).unwrap();
    assert!(rec_log.contains("mkdir -p"));

    let all_append = dir.path().join("node_push_all.txt");
    let all_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_APPEND_ARGS", &all_append)
        .args([
            "--config",
            cfg_str,
            "node",
            "push",
            "--all",
            f1.to_str().unwrap(),
            "/tmp/setup.sh",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let all_arr: serde_json::Value = serde_json::from_slice(&all_out).unwrap();
    assert_eq!(all_arr.as_array().unwrap().len(), 2);
    let all_log = fs::read_to_string(&all_append).unwrap();
    assert!(all_log.contains("root@pve01.lan"));
    assert!(all_log.contains("root@pve02.lan"));

    // 5. node pull single file
    let raw_payload = vec![0x00, 0x01, 0x7f, b'N', b'O', b'D', b'E', 0xff, b'\n'];
    let remote_src = dir.path().join("node_src.bin");
    fs::write(&remote_src, &raw_payload).unwrap();
    let pulled_single = dir.path().join("pulled_node.bin");
    let pull_args = dir.path().join("node_pull_args.txt");

    let pull_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT_FILE", &remote_src)
        .env("MOCK_SSH_CAPTURE_ARGS", &pull_args)
        .args([
            "--config",
            cfg_str,
            "node",
            "pull",
            "pve02:/etc/pve/storage.cfg",
            pulled_single.to_str().unwrap(),
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let pull_val: serde_json::Value = serde_json::from_slice(&pull_out).unwrap();
    assert_eq!(pull_val["direction"], "pull");
    assert_eq!(pull_val["node"], "pve02");
    assert_eq!(pull_val["ssh_host"], "root@pve02.lan");
    assert_eq!(pull_val["bytes"], raw_payload.len());
    assert_eq!(fs::read(&pulled_single).unwrap(), raw_payload);
    let pull_cmd = fs::read_to_string(&pull_args).unwrap();
    assert!(pull_cmd.contains("root@pve02.lan"));
    assert!(pull_cmd.contains("cat\n/etc/pve/storage.cfg"));

    // 6. node pull -r tar extraction
    let tar_fixture = dir.path().join("node_pull.tar");
    {
        let tar_file = fs::File::create(&tar_fixture).unwrap();
        let mut builder = tar::Builder::new(tar_file);
        let p1 = b"cluster: ok\n";
        let mut h1 = tar::Header::new_gnu();
        h1.set_mode(0o644);
        h1.set_size(p1.len() as u64);
        h1.set_cksum();
        builder
            .append_data(&mut h1, "./corosync.conf", &p1[..])
            .unwrap();
        builder.finish().unwrap();
    }
    let pull_rec_dest = dir.path().join("pulled-node-dir");
    let pull_rec_args = dir.path().join("node_pull_rec.txt");
    let pull_rec_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT_FILE", &tar_fixture)
        .env("MOCK_SSH_CAPTURE_ARGS", &pull_rec_args)
        .args([
            "--config",
            cfg_str,
            "node",
            "pull",
            "-r",
            "pve01:/etc/pve",
            pull_rec_dest.to_str().unwrap(),
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let pull_rec_arr: serde_json::Value = serde_json::from_slice(&pull_rec_out).unwrap();
    assert_eq!(pull_rec_arr.as_array().unwrap().len(), 1);
    assert_eq!(
        fs::read(pull_rec_dest.join("corosync.conf")).unwrap(),
        b"cluster: ok\n"
    );
    let pull_rec_cmd = fs::read_to_string(&pull_rec_args).unwrap();
    assert!(pull_rec_cmd.contains("tar\n-cf\n-\n-C\n/etc/pve\n."));
}

#[cfg(unix)]
#[tokio::test]
async fn cli_exec_probe_contract_and_control_master() {
    if !can_execute_binary() {
        return;
    }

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

    let dir = tempdir().unwrap();
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            r#"[defaults]
output = "table"
concurrency = 4
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "pve04"
token_env = "PVECTL_TEST_TOKEN"
insecure = true

[aliases]
web = "pve04/101"
"#,
            server.uri()
        ),
    )
    .unwrap();

    let mock_path = install_mock_ssh(dir.path());
    let cap_on = dir.path().join("ssh_args_on.txt");

    // 1. Exit 0 via alias -> exact raw stdout, zero framing, ControlMaster enabled
    let out_ok = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT", "ok")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_on)
        .args([
            "-C",
            cfg.to_str().unwrap(),
            "-t",
            "10",
            "exec",
            "web",
            "--",
            "echo",
            "ok",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(String::from_utf8(out_ok).unwrap(), "ok\n");
    let args_on = fs::read_to_string(&cap_on).unwrap();
    assert!(args_on.contains("ControlMaster=auto"), "{args_on}");
    assert!(args_on.contains("ControlPersist=60"), "{args_on}");
    assert!(
        args_on
            .lines()
            .any(|l| l.starts_with("ControlPath=") && l.ends_with("/%C")),
        "{args_on}"
    );

    // 2. PVECTL_SSH_CONTROL_MASTER=false disables ControlMaster flags
    let cap_off = dir.path().join("ssh_args_off.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("PVECTL_SSH_CONTROL_MASTER", "false")
        .env("MOCK_SSH_STDOUT", "ok")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_off)
        .args([
            "-C",
            cfg.to_str().unwrap(),
            "-n",
            "pve04",
            "-t",
            "10",
            "exec",
            "101",
            "--",
            "echo",
            "ok",
        ])
        .assert()
        .success();
    let args_off = fs::read_to_string(&cap_off).unwrap();
    assert!(!args_off.contains("ControlMaster="), "{args_off}");
    assert!(!args_off.contains("ControlPersist="), "{args_off}");
    assert!(!args_off.contains("ControlPath="), "{args_off}");

    // 3. Non-zero exit code preserves guest exit code and flushes piped stdout
    let out_err = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_STDOUT", "partial-probe-out")
        .env("MOCK_SSH_EXIT", "42")
        .args([
            "-C",
            cfg.to_str().unwrap(),
            "-n",
            "pve04",
            "-t",
            "10",
            "exec",
            "101",
            "--",
            "false",
        ])
        .assert()
        .failure()
        .code(42)
        .get_output()
        .stdout
        .clone();
    assert_eq!(String::from_utf8(out_err).unwrap(), "partial-probe-out\n");
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_ct_convert_happy_and_failure_preservation() {
    if !can_execute_binary() {
        return;
    }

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
        .and(path("/api2/json/nodes/pve04/lxc/101/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "hostname": "caddy", "unprivileged": 1 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/tasks"))
        .and(query_param("source", "active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg = write_mock_config(dir.path(), &server.uri());
    let mock_path = install_template_mock_ssh(dir.path());

    // 1. Happy path ct convert 101 --privileged
    let ok_log = dir.path().join("convert_ok.log");
    let ok_assert = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_TPL_SSH_LOG", &ok_log)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "convert",
            "101",
            "--privileged",
            "-o",
            "json",
        ])
        .assert()
        .success();
    let ok_json: serde_json::Value =
        serde_json::from_slice(&ok_assert.get_output().stdout).unwrap();
    assert_eq!(ok_json["status"], "converted");
    assert_eq!(ok_json["from_mode"], "unprivileged");
    assert_eq!(ok_json["to_mode"], "privileged");
    assert_eq!(
        ok_json["backup_archive"],
        "/var/lib/vz/dump/vzdump-lxc-101-mock.tar.zst"
    );
    assert_eq!(ok_json["temp_backup_cleaned"], true);
    let ok_log_txt = fs::read_to_string(&ok_log).unwrap();
    assert!(ok_log_txt.contains("pct stop 101"));
    assert!(ok_log_txt.contains("vzdump 101"));
    assert!(ok_log_txt.contains("pct destroy 101"));
    assert!(!ok_log_txt.contains("pct destroy 101 --purge"));
    assert!(ok_log_txt.contains("pct restore 101"));
    assert!(ok_log_txt.contains("pct start 101"));
    assert!(ok_log_txt.contains("rm -f -- /var/lib/vz/dump/vzdump-lxc-101-mock.tar.zst"));

    // 2. Restore failure preserves temp backup archive (zero rm invocations)
    let fail_log = dir.path().join("convert_fail.log");
    let fail_assert = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_TPL_SSH_LOG", &fail_log)
        .env("MOCK_TPL_FAIL_SUBSTR", "pct restore")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "ct",
            "convert",
            "101",
            "--privileged",
        ])
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&fail_assert.get_output().stderr);
    assert!(stderr.contains("preserved"), "{stderr}");
    assert!(
        stderr.contains("/var/lib/vz/dump/vzdump-lxc-101-mock.tar.zst"),
        "{stderr}"
    );
    let fail_log_txt = fs::read_to_string(&fail_log).unwrap();
    assert!(fail_log_txt.contains("pct restore 101"));
    assert!(!fail_log_txt.contains("rm -f"), "{fail_log_txt}");
}

#[tokio::test]
async fn cli_templates_upload_all_partial_failure_warns_and_node_conflict() {
    if !can_execute_binary() {
        return;
    }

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
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 2\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n\
             [[nodes]]\nname = \"pve03\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            srv_ok.uri(),
            srv_fail.uri()
        ),
    )
    .unwrap();

    let tpl = dir.path().join("debian-13-custom_13.4-1_amd64.tar.xz");
    fs::write(&tpl, b"xz-archive-bytes").unwrap();

    // 1. templates upload --all with 1 failing node exits non-zero, outputs succeeded node, and warns on stderr
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "templates",
            "upload",
            tpl.to_str().unwrap(),
            "--all",
        ])
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("\"node\": \"pve04\""))
        .stderr(predicate::str::contains(
            "warning: upload to 'pve03' failed:",
        ));

    // 2. -n pve04 templates upload --all fails cleanly
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-n",
            "pve04",
            "templates",
            "upload",
            tpl.to_str().unwrap(),
            "--all",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "cannot specify both --node and --all",
        ));
}

#[cfg(unix)]
#[tokio::test]
async fn cli_token_cmd_doctor_and_exec_fast_path() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/version"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .expect(0)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let mock_path = install_mock_ssh(dir.path());
    let cfg_ok = dir.path().join("token-cmd-ok.toml");
    fs::write(
        &cfg_ok,
        format!(
            r#"[defaults]
output = "table"
concurrency = 2
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "pve04"
token_cmd = "printf 'root@pam!pvectl=from-token-cmd\\n'"
insecure = true
"#,
            server.uri()
        ),
    )
    .unwrap();

    // 1. doctor resolves token via token_cmd without token_env or keyring
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .args(["--config", cfg_ok.to_str().unwrap(), "doctor"])
        .assert()
        .success()
        .stdout(predicate::str::contains("API token resolved (token_cmd)"))
        .stdout(predicate::str::contains("Proxmox VE 8.3"));

    // 2. doctor reports failing token_cmd clearly and exits 1
    let cfg_bad = dir.path().join("token-cmd-fail.toml");
    fs::write(
        &cfg_bad,
        format!(
            r#"[defaults]
output = "table"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "pve04"
token_cmd = "printf 'keyring locked\\n' >&2; exit 2"
insecure = true
"#,
            server.uri()
        ),
    )
    .unwrap();
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .args(["--config", cfg_bad.to_str().unwrap(), "doctor"])
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains(
            "token_cmd failed with exit code 2",
        ));

    // 3. Zero-API LXC fast-path on exec, push, and pull (no token configured on node at all)
    let cfg_no_tok = dir.path().join("no-token.toml");
    fs::write(
        &cfg_no_tok,
        format!(
            r#"[defaults]
output = "plain"
concurrency = 2
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "pve04"
insecure = true

[aliases]
homepage = "pve04/110"
"#,
            server.uri()
        ),
    )
    .unwrap();

    let cap_exec = dir.path().join("exec-args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT", "ok")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_exec)
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "-n",
            "pve04",
            "exec",
            "--type",
            "lxc",
            "101",
            "--",
            "echo",
            "ok",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("ok"));
    let exec_args_txt = fs::read_to_string(&cap_exec).unwrap();
    assert!(
        exec_args_txt.contains("pct\nexec\n101\n--\necho\nok"),
        "{exec_args_txt}"
    );

    let cap_alias = dir.path().join("alias-args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT", "alias-ok")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_alias)
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "exec",
            "--type",
            "lxc",
            "homepage",
            "--",
            "echo",
            "ok",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("alias-ok"));
    let alias_args_txt = fs::read_to_string(&cap_alias).unwrap();
    assert!(
        alias_args_txt.contains("pct\nexec\n110\n--\necho\nok"),
        "{alias_args_txt}"
    );

    let src_file = dir.path().join("upload.txt");
    fs::write(&src_file, "hello fast-path\n").unwrap();
    let cap_push_in = dir.path().join("push-stdin.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_CAPTURE_STDIN", &cap_push_in)
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "-n",
            "pve04",
            "push",
            "--type",
            "lxc",
            src_file.to_str().unwrap(),
            "101:/tmp/f.txt",
        ])
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(&cap_push_in).unwrap(),
        "hello fast-path\n"
    );

    let pulled_file = dir.path().join("pulled.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT", "pulled-fast-path")
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "-n",
            "pve04",
            "pull",
            "--type",
            "lxc",
            "101:/tmp/f.txt",
            pulled_file.to_str().unwrap(),
        ])
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(&pulled_file).unwrap(),
        "pulled-fast-path\n"
    );

    // Explicitly drop `server` so its expect(0) assertions on /lxc and /qemu are verified now.
    drop(server);

    // 4. PVECTL_GUEST_CACHE_TTL=30 caches across sequential CLI resolve calls
    let cache_srv = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .expect(1)
        .mount(&cache_srv)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .expect(1)
        .mount(&cache_srv)
        .await;

    let cache_cfg = dir.path().join("cache.toml");
    fs::write(
        &cache_cfg,
        format!(
            r#"[defaults]
output = "json"
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
            cache_srv.uri()
        ),
    )
    .unwrap();

    for _ in 0..2 {
        pvectl_bare(dir.path())
            .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
            .env("PVECTL_GUEST_CACHE_TTL", "30")
            .args([
                "--config",
                cache_cfg.to_str().unwrap(),
                "-n",
                "pve04",
                "resolve",
                "caddy",
            ])
            .assert()
            .success()
            .stdout(predicate::str::contains("\"vmid\": 101"));
    }
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_node_exec_cwd_env_script_parity() {
    if !can_execute_binary() {
        return;
    }

    let dir = tempdir().unwrap();
    let mock_path = install_mock_ssh(dir.path());
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        r#"[defaults]
output = "json"
concurrency = 2
timeout_secs = 5
insecure = true

[[nodes]]
name = "pve01"
api_url = "https://192.0.2.11:8006"
ssh_host = "root@pve01.lan"
token_env = "PVECTL_TEST_TOKEN"
insecure = true

[[nodes]]
name = "pve02"
api_url = "https://192.0.2.12:8006"
ssh_host = "root@pve02.lan"
token_env = "PVECTL_TEST_TOKEN"
insecure = true
"#,
    )
    .unwrap();
    let cfg_str = cfg.to_str().unwrap();

    // 1. single-node --cwd + --env wraps command in sh -c with cd and export
    let args_cap = dir.path().join("node_cwd_env.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_CAPTURE_ARGS", &args_cap)
        .env("MOCK_SSH_STDOUT", "/var/log")
        .args([
            "--config", cfg_str, "node", "exec", "pve01", "--cwd", "/var/log", "--env", "FOO=bar",
            "--", "pwd",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"stdout\": \"/var/log\\n\""));
    let args_txt = fs::read_to_string(&args_cap).unwrap();
    assert!(args_txt.contains("sh"), "{args_txt}");
    assert!(args_txt.contains("-c"), "{args_txt}");
    assert!(
        args_txt.contains("cd -- /var/log && export FOO=bar"),
        "{args_txt}"
    );

    // 2. --all --script <path> -- arg1 fans out across all nodes with stdin script & positional arg
    let script_path = dir.path().join("host-check.sh");
    fs::write(&script_path, "#!/bin/sh\r\necho \"$1\"\r\n").unwrap();
    let all_args_append = dir.path().join("node_all_script_args.txt");
    let all_stdin_cap = dir.path().join("node_all_script_stdin.txt");
    let all_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_APPEND_ARGS", &all_args_append)
        .env("MOCK_SSH_CAPTURE_STDIN", &all_stdin_cap)
        .env("MOCK_SSH_STDOUT", "script-node-ok")
        .args([
            "--config",
            cfg_str,
            "node",
            "exec",
            "--all",
            "--script",
            script_path.to_str().unwrap(),
            "--",
            "arg1",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let all_arr: serde_json::Value = serde_json::from_slice(&all_out).unwrap();
    assert_eq!(all_arr.as_array().unwrap().len(), 2);
    let all_args_txt = fs::read_to_string(&all_args_append).unwrap();
    assert!(all_args_txt.contains("root@pve01.lan"));
    assert!(all_args_txt.contains("root@pve02.lan"));
    assert!(all_args_txt.contains("arg1"));
    assert_eq!(
        fs::read_to_string(&all_stdin_cap).unwrap(),
        "#!/bin/sh\necho \"$1\"\n"
    );

    // 3. single-node --script --stdin stages script in call 1 and executes staged temp path in call 2
    let staged_append = dir.path().join("node_staged_args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_APPEND_ARGS", &staged_append)
        .env("MOCK_SSH_STDOUT", "/tmp/pvectl-script.staged")
        .args([
            "--config",
            cfg_str,
            "node",
            "exec",
            "pve01",
            "--script",
            script_path.to_str().unwrap(),
            "--stdin",
            "--",
            "arg1",
        ])
        .assert()
        .success();
    let staged_txt = fs::read_to_string(&staged_append).unwrap();
    let stage_pos = staged_txt
        .find("mktemp /tmp/pvectl-script.XXXXXX")
        .expect("stage call missing");
    let exec_pos = staged_txt
        .find("_pvectl_tmp=/tmp/pvectl-script.staged")
        .expect("staged exec call missing");
    assert!(stage_pos < exec_pos, "{staged_txt}");
    assert!(staged_txt.contains("trap "), "{staged_txt}");
    assert!(
        staged_txt.contains("rm -f \"$_pvectl_tmp\""),
        "{staged_txt}"
    );
    assert!(staged_txt.contains("EXIT"), "{staged_txt}");
    assert!(staged_txt.contains("arg1"), "{staged_txt}");

    // 4. single-node --script --stream delivers normalized script via stdin in stream mode
    let stream_stdin = dir.path().join("node_stream_stdin.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_CAPTURE_STDIN", &stream_stdin)
        .env("MOCK_SSH_STDOUT", "streamed-script-ok")
        .args([
            "--config",
            cfg_str,
            "-o",
            "plain",
            "node",
            "exec",
            "pve01",
            "--script",
            script_path.to_str().unwrap(),
            "--stream",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("streamed-script-ok"));
    assert_eq!(
        fs::read_to_string(&stream_stdin).unwrap(),
        "#!/bin/sh\necho \"$1\"\n"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_templates_refresh_all_and_prune_keep() {
    if !can_execute_binary() {
        return;
    }

    let srv_a = MockServer::start().await;
    let srv_b = MockServer::start().await;
    let del_upid_a = "UPID:pve04:0000D001:00000001:67521300:imgdel::root@pam:";
    let del_upid_b = "UPID:pve03:0000D002:00000001:67521301:imgdel::root@pam:";

    for (srv, node, del_upid) in [(&srv_a, "pve04", del_upid_a), (&srv_b, "pve03", del_upid_b)] {
        Mock::given(method("GET"))
            .and(path("/api2/json/cluster/nextid"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": 995 })))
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
            .and(path(format!(
                "/api2/json/nodes/{node}/storage/local/content"
            )))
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
                        "volid": "local:vztmpl/debian-13-standard_13.4-3_amd64.tar.zst",
                        "format": "tzst",
                        "size": 3000,
                        "ctime": 300
                    },
                    {
                        "volid": "local:vztmpl/ubuntu-24.04-standard_24.04-1_amd64.tar.zst",
                        "format": "tzst",
                        "size": 2500,
                        "ctime": 50
                    }
                ]
            })))
            .mount(srv)
            .await;
        Mock::given(method("DELETE"))
            .and(path(format!(
                "/api2/json/nodes/{node}/storage/local/content/local:vztmpl%2Fdebian-13-standard_13.4-1_amd64.tar.zst"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": del_upid })))
            .mount(srv)
            .await;
        Mock::given(method("GET"))
            .and(path(format!(
                "/api2/json/nodes/{node}/tasks/{del_upid}/status"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "status": "stopped", "exitstatus": "OK" }
            })))
            .mount(srv)
            .await;
    }

    let dir = tempdir().unwrap();
    let mock_path = install_template_mock_ssh(dir.path());
    let cfg = dir.path().join("pvectl.toml");
    fs::write(
        &cfg,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 2\ntimeout_secs = 10\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n\
             [[nodes]]\nname = \"pve03\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            srv_a.uri(),
            srv_b.uri()
        ),
    )
    .unwrap();
    let cfg_str = cfg.to_str().unwrap();

    // 1. single-node templates refresh -n pve04 --prune-keep 1 deletes old matching template and returns object with pruned[]
    let single_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg_str,
            "-n",
            "pve04",
            "templates",
            "refresh",
            "--prune-keep",
            "1",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let single_json: serde_json::Value = serde_json::from_slice(&single_out).unwrap();
    assert_eq!(single_json["node"], "pve04");
    assert_eq!(single_json["status"], "refreshed");
    assert_eq!(
        single_json["dest"],
        "debian-13-standard_13.4-2_amd64.tar.zst"
    );
    let single_pruned = single_json["pruned"].as_array().unwrap();
    assert_eq!(single_pruned.len(), 1);
    assert_eq!(
        single_pruned[0]["volid"],
        "local:vztmpl/debian-13-standard_13.4-1_amd64.tar.zst"
    );
    assert_eq!(single_pruned[0]["status"], "deleted");

    // 2. multi-node templates refresh --all --prune-keep 1 refreshes & prunes both nodes
    let multi_out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg_str,
            "templates",
            "refresh",
            "--all",
            "--prune-keep",
            "1",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let multi_json: serde_json::Value = serde_json::from_slice(&multi_out).unwrap();
    let arr = multi_json.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["node"], "pve03");
    assert_eq!(arr[1]["node"], "pve04");
    assert_eq!(arr[0]["pruned"].as_array().unwrap().len(), 1);
    assert_eq!(arr[1]["pruned"].as_array().unwrap().len(), 1);

    // 3. partial-failure: 1 failing node warns on stderr, outputs succeeded node JSON array, and exits non-zero
    let srv_fail = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve03/tasks"))
        .respond_with(ResponseTemplate::new(500).set_body_string("node unreachable"))
        .mount(&srv_fail)
        .await;
    let cfg_partial = dir.path().join("pvectl-partial.toml");
    fs::write(
        &cfg_partial,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 2\ntimeout_secs = 10\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n\
             [[nodes]]\nname = \"pve03\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            srv_a.uri(),
            srv_fail.uri()
        ),
    )
    .unwrap();
    let partial_assert = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config",
            cfg_partial.to_str().unwrap(),
            "templates",
            "refresh",
            "--all",
            "--prune-keep",
            "1",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(
            "warning: refresh on 'pve03' failed:",
        ));
    let partial_json: serde_json::Value =
        serde_json::from_slice(&partial_assert.get_output().stdout).unwrap();
    let partial_arr = partial_json.as_array().unwrap();
    assert_eq!(partial_arr.len(), 1);
    assert_eq!(partial_arr[0]["node"], "pve04");
}

#[tokio::test]
async fn cli_wiremock_ct_vm_wait_and_ls_aliases() {
    if !can_execute_binary() {
        return;
    }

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
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc_interfaces.json")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 4\ntimeout_secs = 10\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n\
             [aliases]\n\
             web = \"pve04/101\"\n",
            server.uri()
        ),
    )
    .unwrap();
    let cfg_str = cfg_path.to_str().unwrap();

    // Help subcommands
    pvectl_bare(dir.path())
        .args(["ct", "wait", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--status"))
        .stdout(predicate::str::contains("--ip"))
        .stdout(predicate::str::contains("--ready"))
        .stdout(predicate::str::contains("--port"));
    pvectl_bare(dir.path())
        .args(["vm", "wait", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--status"))
        .stdout(predicate::str::contains("--ip"))
        .stdout(predicate::str::contains("--ready"))
        .stdout(predicate::str::contains("--port"));

    // ct wait web --ip
    let ct_out = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg_str, "ct", "wait", "web", "--ip"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let ct_json: serde_json::Value = serde_json::from_slice(&ct_out).unwrap();
    assert_eq!(ct_json["vmid"], 101);
    assert_eq!(ct_json["ip"], "192.168.1.101");

    // vm wait k3s-node1 --ready
    let vm_out = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg_str, "vm", "wait", "k3s-node1", "--ready"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let vm_json: serde_json::Value = serde_json::from_slice(&vm_out).unwrap();
    assert_eq!(vm_json["vmid"], 201);
    assert_eq!(vm_json["ready"], true);
    assert_eq!(vm_json["probe"], "agent");

    // ls includes ALIASES column in table mode
    pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args(["--config", cfg_str, "-o", "table", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ALIASES"))
        .stdout(predicate::str::contains("web"));
}

#[cfg(unix)]
#[tokio::test]
async fn cli_mock_ssh_qemu_exec_uses_guest_agent_ip() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api2/json/nodes/pve04/qemu/201/agent/exec"))
        .respond_with(ResponseTemplate::new(500).set_body_string("agent exec disabled"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu_interfaces.json")))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 2\ntimeout_secs = 10\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            server.uri()
        ),
    )
    .unwrap();
    let mock_path = install_mock_ssh(dir.path());
    let cfg_str = cfg_path.to_str().unwrap();

    // 1. Non-stream exec falls back to SSH against 192.168.1.201 (not k3s-node1)
    let args_non_stream = dir.path().join("args-non-stream.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &args_non_stream)
        .env("MOCK_SSH_STDOUT", "Linux k3s-node1")
        .args(["--config", cfg_str, "exec", "201", "--", "uname", "-a"])
        .assert()
        .success();
    let captured = fs::read_to_string(&args_non_stream).unwrap();
    assert!(
        captured.lines().any(|l| l == "192.168.1.201"),
        "expected SSH host 192.168.1.201 in args:\n{captured}"
    );
    assert!(
        !captured.lines().any(|l| l == "k3s-node1"),
        "did not expect guest.name k3s-node1 in args:\n{captured}"
    );

    // 2. --stream exec falls back to SSH against 192.168.1.201
    let args_stream = dir.path().join("args-stream.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &args_stream)
        .env("MOCK_SSH_STDOUT", "stream-ok")
        .args([
            "--config", cfg_str, "-o", "plain", "exec", "--stream", "201", "--", "uname", "-a",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("stream-ok"));
    let captured_stream = fs::read_to_string(&args_stream).unwrap();
    assert!(
        captured_stream.lines().any(|l| l == "192.168.1.201"),
        "expected SSH host 192.168.1.201 in stream args:\n{captured_stream}"
    );

    // 3. --stdin --script stages script on 192.168.1.201 and executes on 192.168.1.201
    let script_file = dir.path().join("check.sh");
    fs::write(&script_file, "#!/bin/sh\necho hi\n").unwrap();
    let args_stdin = dir.path().join("args-stdin.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .env("MOCK_SSH_APPEND_ARGS", &args_stdin)
        .env("MOCK_SSH_STDOUT", "/tmp/pvectl-staged.sh")
        .args([
            "--config",
            cfg_str,
            "exec",
            "--stdin",
            "--script",
            script_file.to_str().unwrap(),
            "201",
        ])
        .assert()
        .success();
    let captured_stdin = fs::read_to_string(&args_stdin).unwrap();
    let invocations: Vec<&str> = captured_stdin
        .lines()
        .filter(|l| l.contains("BatchMode=yes"))
        .collect();
    assert_eq!(
        invocations.len(),
        2,
        "expected stage + exec calls, got:\n{captured_stdin}"
    );
    assert!(
        invocations
            .iter()
            .all(|l| l.contains("192.168.1.201") && !l.contains("k3s-node1")),
        "expected both stage and exec calls to target 192.168.1.201:\n{captured_stdin}"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn cli_ip_lxc_zero_api_fast_path() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc.json")))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu.json")))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/interfaces"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("lxc_interfaces.json")))
        .expect(0)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let mock_path = install_mock_ssh(dir.path());
    let cfg_no_tok = dir.path().join("no-token.toml");
    fs::write(
        &cfg_no_tok,
        format!(
            r#"[defaults]
output = "plain"
concurrency = 2
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{}"
ssh_host = "pve04"
insecure = true

[aliases]
homepage = "pve04/110"
"#,
            server.uri()
        ),
    )
    .unwrap();

    let ip_addr_file = dir.path().join("ip-addr.txt");
    fs::write(
        &ip_addr_file,
        "\
1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536 qdisc noqueue state UNKNOWN qlen 1000
    link/loopback 00:00:00:00:00:00 brd 00:00:00:00:00:00
    inet 127.0.0.1/8 scope host lo
    inet6 ::1/128 scope host
12: eth0@if13: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 qdisc noqueue state UP qlen 1000
    link/ether bc:24:11:aa:bb:cc brd ff:ff:ff:ff:ff:ff
    inet 192.168.1.50/24 brd 192.168.1.255 scope global eth0
    inet6 fe80::1/64 scope link
    inet6 2001:db8::50/64 scope global
",
    )
    .unwrap();

    // 1. -n pve04 ip --type lxc 101 resolves IPv4 via pct exec with zero API calls
    let cap_args = dir.path().join("ip-args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT_FILE", &ip_addr_file)
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_args)
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "-n",
            "pve04",
            "ip",
            "--type",
            "lxc",
            "101",
        ])
        .assert()
        .success()
        .stdout("192.168.1.50\n");
    let args_txt = fs::read_to_string(&cap_args).unwrap();
    assert!(
        args_txt.contains("pct\nexec\n101\n--\nip\naddr\nshow"),
        "{args_txt}"
    );

    // 2. -n pve04 -o json ip --type lxc 101 --ipv6 emits JSON with synthetic ct-101 name
    let out = pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT_FILE", &ip_addr_file)
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "-n",
            "pve04",
            "-o",
            "json",
            "ip",
            "--type",
            "lxc",
            "101",
            "--ipv6",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json_res: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json_res["node"], "pve04");
    assert_eq!(json_res["vmid"], 101);
    assert_eq!(json_res["name"], "ct-101");
    assert_eq!(json_res["ip"], "2001:db8::50");
    assert_eq!(json_res["family"], "ipv6");

    // 3. Alias homepage = "pve04/110" also hits the zero-API LXC fast-path
    let cap_alias = dir.path().join("ip-alias-args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT_FILE", &ip_addr_file)
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_alias)
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "ip",
            "--type",
            "lxc",
            "homepage",
        ])
        .assert()
        .success()
        .stdout("192.168.1.50\n");
    let alias_args_txt = fs::read_to_string(&cap_alias).unwrap();
    assert!(
        alias_args_txt.contains("pct\nexec\n110\n--\nip\naddr\nshow"),
        "{alias_args_txt}"
    );

    // 4. Non-zero pct exec exit surfaces SSH error message
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_EXIT", "1")
        .env("MOCK_SSH_STDERR", "Container '101' is not running")
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "-n",
            "pve04",
            "ip",
            "--type",
            "lxc",
            "101",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Container '101' is not running"));

    // 5. Loopback-only output returns target not found
    let lo_only_file = dir.path().join("ip-lo-only.txt");
    fs::write(
        &lo_only_file,
        "1: lo: <LOOPBACK,UP>\n    inet 127.0.0.1/8 scope host lo\n    inet6 ::1/128 scope host\n",
    )
    .unwrap();
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("MOCK_SSH_STDOUT_FILE", &lo_only_file)
        .args([
            "--config",
            cfg_no_tok.to_str().unwrap(),
            "-n",
            "pve04",
            "ip",
            "--type",
            "lxc",
            "101",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("target not found"));
}

#[tokio::test]
async fn cli_wiremock_ct_vm_wait_stopped_and_port() {
    if !can_execute_binary() {
        return;
    }

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/lxc/101/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "stopped", "name": "caddy" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api2/json/nodes/pve04/qemu/201/status/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "status": "running", "name": "127.0.0.1" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(500).set_body_string("no agent"))
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            "[defaults]\noutput = \"json\"\nconcurrency = 4\ntimeout_secs = 10\ninsecure = true\n\
             [[nodes]]\nname = \"pve04\"\napi_url = \"{}\"\ntoken_env = \"PVECTL_TEST_TOKEN\"\ninsecure = true\n",
            server.uri()
        ),
    )
    .unwrap();
    let cfg_str = cfg_path.to_str().unwrap();

    // ct wait -n pve04 101 --status stopped
    let ct_out = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config", cfg_str, "-n", "pve04", "ct", "wait", "101", "--status", "stopped",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let ct_json: serde_json::Value = serde_json::from_slice(&ct_out).unwrap();
    assert_eq!(ct_json["status"], "stopped");

    // vm wait -n pve04 201 --port <ephemeral_port>
    let port_str = port.to_string();
    let vm_out = pvectl_bare(dir.path())
        .env("PVECTL_TEST_TOKEN", "root@pam!pvectl=secret")
        .args([
            "--config", cfg_str, "-n", "pve04", "vm", "wait", "201", "--port", &port_str,
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let vm_json: serde_json::Value = serde_json::from_slice(&vm_out).unwrap();
    assert_eq!(vm_json["status"], "running");
    assert_eq!(vm_json["ports"], json!([port]));
}

#[cfg(unix)]
#[tokio::test]
async fn test_cli_defaults_token_id_and_env_override_precedence() {
    if !can_execute_binary() {
        return;
    }

    let server = MockServer::start().await;
    let uuid1 = "11111111-1111-1111-1111-111111111111";
    let uuid2 = "22222222-2222-2222-2222-222222222222";

    Mock::given(method("GET"))
        .and(path("/pve01/api2/json/version"))
        .and(wiremock::matchers::header(
            "authorization",
            format!("PVEAPIToken=root@pam!default={uuid1}").as_str(),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .expect(2)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/pve01/api2/json/version"))
        .and(wiremock::matchers::header(
            "authorization",
            format!("PVEAPIToken=ops@pve!env={uuid1}").as_str(),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/pve02/api2/json/version"))
        .and(wiremock::matchers::header(
            "authorization",
            format!("PVEAPIToken=admin@pve!override={uuid2}").as_str(),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("version.json")))
        .expect(3)
        .mount(&server)
        .await;

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("pvectl.toml");
    fs::write(
        &cfg_path,
        format!(
            r#"[defaults]
output = "json"
concurrency = 2
timeout_secs = 5
insecure = true
token_id = "root@pam!default"

[[nodes]]
name = "pve01"
api_url = "{uri}/pve01"
token_env = "PVE01_BARE"
insecure = true

[[nodes]]
name = "pve02"
api_url = "{uri}/pve02"
token_id = "admin@pve!override"
token_env = "PVE02_BARE"
insecure = true
"#,
            uri = server.uri()
        ),
    )
    .unwrap();
    let cfg_str = cfg_path.to_str().unwrap();
    let mock_path = install_mock_ssh(dir.path());

    // 1. [defaults].token_id applies to pve01; per-node token_id applies to pve02
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVE01_BARE", uuid1)
        .env("PVE02_BARE", uuid2)
        .args(["--config", cfg_str, "doctor"])
        .assert()
        .success();

    // 2. PVECTL_TOKEN_ID overrides [defaults].token_id for pve01; pve02 keeps per-node override
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVE01_BARE", uuid1)
        .env("PVE02_BARE", uuid2)
        .env("PVECTL_TOKEN_ID", "ops@pve!env")
        .args(["--config", cfg_str, "doctor"])
        .assert()
        .success();

    // 3. Blank PVECTL_TOKEN_ID is ignored and falls back to [defaults].token_id
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVE01_BARE", uuid1)
        .env("PVE02_BARE", uuid2)
        .env("PVECTL_TOKEN_ID", "   ")
        .args(["--config", cfg_str, "doctor"])
        .assert()
        .success();
}

#[cfg(unix)]
#[tokio::test]
async fn cli_qemu_vm_zero_discovery_fast_path() {
    if !can_execute_binary() {
        return;
    }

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
        .respond_with(ResponseTemplate::new(500).set_body_string("agent exec disabled"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/api2/json/nodes/pve04/qemu/201/agent/network-get-interfaces",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture("qemu_interfaces.json")))
        .expect(5)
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
timeout_secs = 10
insecure = true

[[nodes]]
name = "pve04"
api_url = "{uri}"
ssh_host = "pve04"
token_env = "PVECTL_TEST_CLI_VM_FAST_PATH_TOK"
insecure = true

[[nodes]]
name = "pve03"
api_url = "http://127.0.0.1:1"
ssh_host = "pve03"
token_env = "PVECTL_TEST_CLI_VM_FAST_PATH_TOK"
insecure = true

[aliases]
k3s = "pve04/201"
"#,
            uri = server.uri()
        ),
    )
    .unwrap();
    let cfg_str = cfg_path.to_str().unwrap();
    let mock_path = install_mock_ssh(dir.path());

    // 1. -n pve04 exec --type vm 201 -- uname -a
    let cap_exec = dir.path().join("vm-exec-args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_CLI_VM_FAST_PATH_TOK", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_exec)
        .env("MOCK_SSH_STDOUT", "vm-exec-ok")
        .args([
            "--config", cfg_str, "-n", "pve04", "exec", "--type", "vm", "201", "--", "uname", "-a",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("vm-exec-ok"));
    let exec_args = fs::read_to_string(&cap_exec).unwrap();
    assert!(
        exec_args.lines().any(|l| l == "192.168.1.201"),
        "expected SSH host 192.168.1.201 in args:\n{exec_args}"
    );

    // 2. exec --type vm k3s -- uname -a (alias)
    let cap_alias = dir.path().join("vm-alias-args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_CLI_VM_FAST_PATH_TOK", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_alias)
        .env("MOCK_SSH_STDOUT", "vm-alias-ok")
        .args([
            "--config", cfg_str, "exec", "--type", "vm", "k3s", "--", "uname", "-a",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("vm-alias-ok"));
    let alias_args = fs::read_to_string(&cap_alias).unwrap();
    assert!(
        alias_args.lines().any(|l| l == "192.168.1.201"),
        "expected SSH host 192.168.1.201 in alias args:\n{alias_args}"
    );

    // 3. -n pve04 push --type vm <src> 201:/tmp/f.txt
    let src_file = dir.path().join("upload.txt");
    fs::write(&src_file, "hello vm fast-path\n").unwrap();
    let cap_push_args = dir.path().join("vm-push-args.txt");
    let cap_push_in = dir.path().join("vm-push-stdin.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_CLI_VM_FAST_PATH_TOK", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_push_args)
        .env("MOCK_SSH_CAPTURE_STDIN", &cap_push_in)
        .args([
            "--config",
            cfg_str,
            "-n",
            "pve04",
            "push",
            "--type",
            "vm",
            src_file.to_str().unwrap(),
            "201:/tmp/f.txt",
        ])
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(&cap_push_in).unwrap(),
        "hello vm fast-path\n"
    );
    let push_args = fs::read_to_string(&cap_push_args).unwrap();
    assert!(
        push_args.lines().any(|l| l == "192.168.1.201"),
        "expected SSH host 192.168.1.201 in push args:\n{push_args}"
    );

    // 4. push --type vm <src> k3s:/tmp/f.txt (alias)
    let cap_push_alias = dir.path().join("vm-push-alias-args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_CLI_VM_FAST_PATH_TOK", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_push_alias)
        .args([
            "--config",
            cfg_str,
            "push",
            "--type",
            "vm",
            src_file.to_str().unwrap(),
            "k3s:/tmp/f.txt",
        ])
        .assert()
        .success();
    let push_alias_args = fs::read_to_string(&cap_push_alias).unwrap();
    assert!(
        push_alias_args.lines().any(|l| l == "192.168.1.201"),
        "expected SSH host 192.168.1.201 in push alias args:\n{push_alias_args}"
    );

    // 5. -n pve04 pull --type vm 201:/tmp/f.txt <dest>
    let pulled_file = dir.path().join("pulled.txt");
    let cap_pull_args = dir.path().join("vm-pull-args.txt");
    pvectl_bare(dir.path())
        .env("PATH", &mock_path)
        .env("PVECTL_TEST_CLI_VM_FAST_PATH_TOK", "root@pam!pvectl=secret")
        .env("MOCK_SSH_CAPTURE_ARGS", &cap_pull_args)
        .env("MOCK_SSH_STDOUT", "pulled-vm-fast-path")
        .args([
            "--config",
            cfg_str,
            "-n",
            "pve04",
            "pull",
            "--type",
            "vm",
            "201:/tmp/f.txt",
            pulled_file.to_str().unwrap(),
        ])
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(&pulled_file).unwrap(),
        "pulled-vm-fast-path\n"
    );
    let pull_args = fs::read_to_string(&cap_pull_args).unwrap();
    assert!(
        pull_args.lines().any(|l| l == "192.168.1.201"),
        "expected SSH host 192.168.1.201 in pull args:\n{pull_args}"
    );
}
