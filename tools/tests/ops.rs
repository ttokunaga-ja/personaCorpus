use std::{
    fs,
    path::Path,
    process::{Command, Output, Stdio},
    thread,
    time::Duration,
};
struct Ops {
    root: tempfile::TempDir,
    socket: String,
}
impl Ops {
    fn command(&self, name: &str) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_personaCorpus"));
        let home = self.root.path().join("home");
        fs::create_dir_all(home.join("dev/github.com/ttokunaga-ja/personaCorpus")).unwrap();
        c.arg(name)
            .env("HOME", home)
            .env("AGENT_OPS_HOME", self.root.path())
            .env("AGENT_WATCH_INTERVAL", "0.1")
            .env("AGENT_ALERT_INTERVAL", "0.1")
            .env("AGENT_STALL_SECONDS", "1")
            .env("AGENT_TMUX_SOCKET", &self.socket);
        c
    }
    fn run(&self, name: &str, args: &[&str]) -> Output {
        let out = self.command(name).args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }
    fn tmux(&self, args: &[&str]) {
        assert!(
            Command::new("tmux")
                .args(["-L", &self.socket])
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
}
impl Drop for Ops {
    fn drop(&mut self) {
        let _ = Command::new("tmux")
            .args(["-L", &self.socket, "kill-server"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}
#[test]
fn job_states_alert_cursor_and_recovery() {
    let ops = Ops {
        root: tempfile::tempdir().unwrap(),
        socket: format!("corpus-test-{}", std::process::id()),
    };
    let mut wait = ops
        .command("agent-alert")
        .args(["wait", "--repo", "personaCorpus"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(200));
    assert!(wait.try_wait().unwrap().is_none());
    ops.run(
        "codex-job",
        &[
            "start",
            "--repo",
            "personaCorpus",
            "--name",
            "success",
            "--command",
            "echo success",
        ],
    );
    let output = wait.wait_with_output().unwrap();
    assert!(output.status.success());
    let first = String::from_utf8_lossy(&output.stdout);
    assert!(
        first.contains("success") && first.contains("done"),
        "{first}"
    );
    assert!(
        ops.run("agent-alert", &["list", "--repo", "personaCorpus"])
            .stdout
            .is_empty()
    );
    for (name, command) in [
        ("failure", "exit 4"),
        ("stalled", "sleep 15"),
        ("limit", "echo 'rate limit exceeded'; sleep 15"),
        (
            "stdin",
            "echo 'Reading additional input from stdin...'; sleep 15",
        ),
        ("vanished", "sleep 15"),
    ] {
        ops.run(
            "codex-job",
            &[
                "start",
                "--repo",
                "personaCorpus",
                "--name",
                name,
                "--command",
                command,
            ],
        );
    }
    ops.tmux(&["kill-session", "-t", "cj-personaCorpus-vanished"]);
    thread::sleep(Duration::from_secs(3));
    let output = ops.run("agent-alert", &["wait", "--repo", "personaCorpus"]);
    let rows = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    for (job, event) in [
        ("failure", "failed"),
        ("stalled", "stalled"),
        ("limit", "limit"),
        ("stdin", "stdin-wait"),
        ("vanished", "failed"),
    ] {
        assert!(
            rows.iter()
                .any(|row| row["job"] == job && row["event"] == event),
            "{rows:?}"
        );
    }
    assert!(
        ops.run("agent-alert", &["list", "--repo", "personaCorpus"])
            .stdout
            .is_empty()
    );
    let all = ops.run("agent-alert", &["list", "--repo", "personaCorpus", "--all"]);
    assert!(!all.stdout.is_empty());
    ops.tmux(&["kill-session", "-t", "agent-watchd"]);
    ops.run("codex-job", &["status", "--repo", "personaCorpus"]);
    ops.tmux(&["has-session", "-t", "agent-watchd"]);
    for job in ["stalled", "limit", "stdin"] {
        ops.run("codex-job", &["stop", "personaCorpus", job]);
    }
    let data = fs::read_to_string(
        ops.root
            .path()
            .join(Path::new("alerts/personaCorpus.jsonl")),
    )
    .unwrap();
    let mut seen = std::collections::HashSet::new();
    for line in data.lines() {
        let value: serde_json::Value = serde_json::from_str(line).unwrap();
        assert!(seen.insert((value["job"].to_string(), value["event"].to_string())));
    }
}
#[test]
fn invalid_job_invocations_do_not_start() {
    let ops = Ops {
        root: tempfile::tempdir().unwrap(),
        socket: format!("corpus-invalid-{}", std::process::id()),
    };
    for args in [
        vec!["start", "--repo", "personaCorpus", "--name", "missing"],
        vec![
            "start",
            "--repo",
            "invalid",
            "--name",
            "valid",
            "--command",
            "true",
        ],
        vec!["status", "--repo", "invalid"],
        vec!["tail", "invalid", "valid"],
        vec!["stop", "invalid", "valid"],
        vec!["tail", "personaCorpus", "bad/name"],
        vec!["stop", "personaCorpus", "bad/name"],
        vec![
            "start",
            "--repo",
            "personaCorpus",
            "--name",
            "bad/name",
            "--command",
            "true",
        ],
        vec![
            "start",
            "--repo",
            "personaCorpus",
            "--name",
            "both",
            "--brief",
            "brief",
            "--command",
            "true",
        ],
        vec![
            "start",
            "--repo",
            "personaCorpus",
            "--name",
            "retired",
            "--test-command",
            "true",
        ],
    ] {
        let result = ops.command("codex-job").args(&args).output().unwrap();
        assert_eq!(
            result.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    for action in ["wait", "list"] {
        let result = ops
            .command("agent-alert")
            .args([action, "--repo", "invalid"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
    }
    assert!(!ops.root.path().join("jobs").exists());
    assert!(!ops.root.path().join("alerts").exists());
}

#[test]
fn pause_blocks_new_tmux_jobs_and_status_uses_the_jobs_socket() {
    let ops = Ops {
        root: tempfile::tempdir().unwrap(),
        socket: format!("corpus-pause-{}", std::process::id()),
    };
    let pause = ops
        .root
        .path()
        .join("home/dev/github.com/ttokunaga-ja/personaCorpus/scratch/autopilot/pause");
    fs::create_dir_all(pause.parent().unwrap()).unwrap();
    fs::write(&pause, "force").unwrap();
    let args = [
        "start",
        "--repo",
        "personaCorpus",
        "--name",
        "pause-test",
        "--command",
        "sleep 15",
    ];
    let output = ops.command("codex-job").args(args).output().unwrap();
    assert!(!output.status.success());
    assert!(
        !ops.root
            .path()
            .join("jobs/personaCorpus/pause-test")
            .exists()
    );
    fs::remove_file(&pause).unwrap();
    ops.run("codex-job", &args);
    let other = Ops {
        root: tempfile::tempdir().unwrap(),
        socket: format!("corpus-other-{}", std::process::id()),
    };
    let status = ops
        .command("codex-job")
        .env("AGENT_TMUX_SOCKET", &other.socket)
        .args(["status", "--repo", "personaCorpus"])
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    assert!(String::from_utf8_lossy(&status.stdout).contains("pause-test\trunning"));
}

#[test]
fn tmux_query_errors_and_missing_socket_are_reported_for_each_job() {
    use std::os::unix::fs::PermissionsExt;

    for missing_socket in [false, true] {
        let ops = Ops {
            root: tempfile::tempdir().unwrap(),
            socket: "test-override".into(),
        };
        let fake_bin = ops.root.path().join("bin");
        fs::create_dir(&fake_bin).unwrap();
        let tmux = fake_bin.join("tmux");
        fs::write(
            &tmux,
            r#"#!/bin/sh
case "$*" in
    *agent-watchd*) exit "${FAKE_WATCH_EXIT:-0}" ;;
    '-S inaccessible '*) echo 'permission denied' >&2; exit 1 ;;
    '-L default has-session -t =probe') exit 0 ;;
    *) echo "unexpected socket: $*" >&2; exit 2 ;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(tmux, fs::Permissions::from_mode(0o755)).unwrap();
        for name in ["probe", "completed"] {
            let job = ops.root.path().join("jobs/personaCorpus").join(name);
            fs::create_dir_all(&job).unwrap();
            fs::write(job.join(".ready"), "").unwrap();
            let mut meta = serde_json::json!({"session":"probe"});
            if !missing_socket {
                meta["tmux_socket"] = serde_json::json!("inaccessible");
            }
            fs::write(job.join("meta.json"), meta.to_string()).unwrap();
            if name == "completed" {
                fs::write(job.join("exit.json"), r#"{"code":0}"#).unwrap();
            }
        }
        let path = std::env::join_paths(
            std::iter::once(fake_bin)
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
        )
        .unwrap();
        let output = ops
            .command("codex-job")
            .env("PATH", path)
            .env("FAKE_WATCH_EXIT", if missing_socket { "0" } else { "1" })
            .args(["status", "--repo", "personaCorpus"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains("completed\tdone"), "{stdout}");
        let expected = if missing_socket {
            "probe\tfailed\tsession disappeared without exit.json"
        } else {
            "probe\tunknown\ttmux has-session: permission denied"
        };
        assert!(stdout.contains(expected), "{stdout}");
    }
}

#[test]
fn job_status_docs_describe_missing_socket_as_disappeared() {
    for (path, text) in [
        ("ops/README.md", include_str!("../../ops/README.md")),
        (
            "runbooks/PRODUCTION.md",
            include_str!("../../runbooks/PRODUCTION.md"),
        ),
    ] {
        assert!(
            text.contains("ソケットの記録も終了情報もない旧ジョブは、セッション消失として扱う。"),
            "{path}"
        );
    }
}
