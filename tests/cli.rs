use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command as StdCommand;

use assert_cmd::Command;
use predicates::prelude::*;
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
    ] {
        cmd.env_remove(var);
    }
    cmd.env("XDG_CONFIG_HOME", xdg_dir);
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
if [ -n "${MOCK_SSH_STDERR:-}" ]; then
  printf '%s\n' "$MOCK_SSH_STDERR" >&2
fi
if [ -n "${MOCK_SSH_STDOUT:-}" ]; then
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
