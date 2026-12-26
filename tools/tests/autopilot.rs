use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    time::{Duration, Instant},
};
const P: &str = "p01-test";
const HEADER: &str = "| batch | 範囲 | 件数の目安 | 重点 | 含めたいもの | 避けるもの | 状態 |\n|---|---|---|---|---|---|---|\n";
const PLAN: &str =
    "| パス | 日付 | 作り方 | 内容 | 関連 | 先に要るもの |\n|---|---|---|---|---|---|\n";
fn atomic(p: &Path, v: &Value) {
    let t = p.with_extension("tmp");
    fs::write(&t, serde_json::to_vec(v).unwrap()).unwrap();
    fs::rename(t, p).unwrap();
}
#[test]
#[ignore]
fn fake_service() {
    let Some(file) = std::env::var_os("CORPUS_FAKE_ARGS") else {
        return;
    };
    let raw = fs::read(file).unwrap();
    let args = raw
        .split(|b| *b == 0)
        .filter(|b| !b.is_empty())
        .map(|b| String::from_utf8(b.to_vec()).unwrap())
        .collect::<Vec<_>>();
    let tool = std::env::var("CORPUS_FAKE_TOOL").unwrap();
    let r = std::env::current_dir().unwrap();
    let mut calls = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(r.join("calls"))
        .unwrap();
    let mut row = vec![tool.clone()];
    row.extend(args.clone());
    writeln!(calls, "{}", serde_json::to_string(&row).unwrap()).unwrap();
    let jp = r.join("jobs.json");
    let mut jobs: Value = serde_json::from_slice(&fs::read(&jp).unwrap()).unwrap();
    if tool == "codex-job" {
        match args[0].as_str() {
            "status" => {
                if r.join("fail-first-enabled").exists() && !r.join("fail-first").exists() {
                    fs::write(r.join("fail-first"), "").unwrap();
                    std::process::exit(4)
                }
                if r.join("launch-during-status").exists()
                    && !r.join("scratch/autopilot/pause").exists()
                {
                    jobs["p01-b003"] = json!("running");
                    atomic(&jp, &jobs);
                }
                println!("REPO\tJOB\tSTATE\tDETAIL");
                for (n, s) in jobs.as_object().unwrap() {
                    if s == "vanished" {
                        println!(
                            "personaCorpus\t{n}\tfailed\tsession disappeared without exit.json"
                        );
                    } else if s == "quota-exit" {
                        println!("personaCorpus\t{n}\tfailed\texit code 76");
                    } else {
                        println!("personaCorpus\t{n}\t{}\tdetail", s.as_str().unwrap());
                    }
                }
            }
            "start" => {
                let n = &args[args.iter().position(|s| s == "--name").unwrap() + 1];
                jobs[n] = json!("running");
                atomic(&jp, &jobs)
            }
            "stop" => {
                let job = args.last().unwrap();
                if fs::read_to_string(r.join("finish-during-stop")).is_ok_and(|s| s == *job) {
                    jobs[job] = json!("done");
                    atomic(&jp, &jobs);
                    eprintln!("session not running");
                    std::process::exit(1);
                }
                jobs[job] = json!("failed");
                atomic(&jp, &jobs)
            }
            _ => panic!("bad job action"),
        }
    } else {
        match args[0].as_str() {
            "start" | "resume" => {
                let base = format!("{}-{}", args[1].split('-').next().unwrap(), args[2]);
                let mut n = base.clone();
                let mut i = 1;
                while jobs.get(&n).is_some() {
                    i += 1;
                    n = format!("{base}-r{i}")
                }
                jobs[&n] = json!("running");
                atomic(&jp, &jobs)
            }
            "accept" | "discard" => {
                if r.join("persona-busy").exists() {
                    assert!(std::env::var_os("CORPUS_ACCEPT_TRY_LOCK").is_some());
                    std::process::exit(75);
                }
                if args[0] == "accept" && r.join("accept-fails").exists() {
                    eprintln!("batch: --drop はこの batch の相対パスを指定する");
                    std::process::exit(1)
                }
                let mut file = fs::OpenOptions::new()
                    .append(true)
                    .open(r.join("progress/batches.tsv"))
                    .unwrap();
                let status = if args[0] == "accept" {
                    "accepted"
                } else {
                    "discarded"
                };
                writeln!(file, "{}\t{}\t{status}", args[1], args[2]).unwrap();
                let mut paths = vec!["progress/batches.tsv".to_string()];
                let road = format!("progress/{}/roadmap.md", args[1]);
                if r.join(&road).exists() {
                    paths.push(road)
                }
                let status = Command::new("git")
                    .args(["add", "--"])
                    .args(paths)
                    .stdout(Stdio::null())
                    .status()
                    .unwrap();
                assert!(status.success());
                assert!(
                    Command::new("git")
                        .args(["commit", "-qm", "Accept fake batch"])
                        .stdout(Stdio::null())
                        .status()
                        .unwrap()
                        .success()
                );
                let head = Command::new("git")
                    .args(["rev-parse", "HEAD"])
                    .output()
                    .unwrap();
                good(&head);
                println!(
                    "batch-commit: {}",
                    String::from_utf8(head.stdout).unwrap().trim()
                );
            }
            _ => panic!("bad batch action"),
        }
    }
}
struct Fixture {
    _tmp: tempfile::TempDir,
    r: PathBuf,
    remote: PathBuf,
    env: Vec<(String, String)>,
}
impl Fixture {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let r = tmp.path().join("repo");
        for d in [
            "bin",
            "ops/bin",
            "personas",
            "progress/p01-test",
            "prompts",
            "manifests",
            "scratch",
        ] {
            fs::create_dir_all(r.join(d)).unwrap();
        }
        for t in ["batch", "codex-job"] {
            let p = r.join(if t == "batch" {
                "bin/batch"
            } else {
                "ops/bin/codex-job"
            });
            let exe = shell_words::quote(&std::env::current_exe().unwrap().to_string_lossy())
                .into_owned();
            let script = format!(
                "#!/bin/sh\nargs=$(mktemp \"$PWD/scratch/fake-args.XXXXXX\")\nprintf '%s\\0' \"$@\" > \"$args\"\nCORPUS_FAKE_ARGS=\"$args\" CORPUS_FAKE_TOOL={t} exec {exe} --ignored --exact fake_service --nocapture\n"
            );
            fs::write(&p, script).unwrap();
            fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
        }
        for k in ["audit", "roadmap", "coordinator"] {
            fs::write(
                r.join(format!("prompts/{k}.md")),
                format!("{k} instructions"),
            )
            .unwrap();
        }
        fs::write(r.join("personas/p01-test.md"), "# test").unwrap();
        fs::write(r.join("jobs.json"), "{}").unwrap();
        fs::write(r.join("progress/batches.tsv"), "persona\tbatch\tstatus\n").unwrap();
        let remote = tmp.path().join("remote.git");
        let sessions = r
            .join("scratch/codex-sessions")
            .to_string_lossy()
            .into_owned();
        let f = Self {
            _tmp: tmp,
            r,
            remote,
            env: vec![
                ("AUTOPILOT_MIN_FREE_BYTES".into(), "0".into()),
                // Never read the real Codex session logs in tests.
                ("AUTOPILOT_CODEX_SESSIONS".into(), sessions),
            ],
        };
        f.git(&["init", "-qb", "main"]);
        f.git(&["config", "user.name", "Test"]);
        f.git(&["config", "user.email", "test@example.invalid"]);
        f.git(&["add", "."]);
        f.git(&["commit", "-qm", "fixture"]);
        assert!(
            Command::new("git")
                .args(["init", "--bare", "-q"])
                .arg(&f.remote)
                .status()
                .unwrap()
                .success()
        );
        f.git(&["remote", "add", "origin", f.remote.to_str().unwrap()]);
        f.git(&["push", "-q", "origin", "main"]);
        f
    }
    fn git(&self, a: &[&str]) -> String {
        let o = Command::new("git")
            .args(a)
            .current_dir(&self.r)
            .output()
            .unwrap();
        good(&o);
        String::from_utf8(o.stdout).unwrap()
    }
    fn command(&self, a: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_personaCorpus"));
        c.arg("autopilot")
            .args(a)
            .current_dir(&self.r)
            .env_remove("CORPUS_JOB")
            .env("CORPUS_BASE", &self.r)
            .envs(self.env.iter().cloned())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    }
    fn cli(&self, a: &[&str]) -> String {
        let o = self.command(a).output().unwrap();
        good(&o);
        String::from_utf8(o.stdout).unwrap()
    }
    fn once(&self) {
        self.cli(&["once", "--target", "30"]);
    }
    fn jobs(&self) -> Value {
        serde_json::from_slice(&fs::read(self.r.join("jobs.json")).unwrap()).unwrap()
    }
    fn job(&self, n: &str, s: &str) {
        let mut jobs = self.jobs();
        jobs[n] = json!(s);
        atomic(&self.r.join("jobs.json"), &jobs);
    }
    fn calls(&self) -> Vec<Vec<String>> {
        fs::read_to_string(self.r.join("calls"))
            .unwrap_or_default()
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect()
    }
    fn called(&self, tool: &str, action: &str) -> usize {
        self.calls()
            .iter()
            .filter(|c| c[0] == tool && c[1] == action)
            .count()
    }
    fn roadmap(&self, row: Option<&str>) {
        fs::write(
            self.r.join("progress/p01-test/roadmap.md"),
            format!(
                "{HEADER}{}",
                row.unwrap_or("| b001 | 月次締め | 30 | 差異調査 | 表とメール | 重複 | |\n")
            ),
        )
        .unwrap();
    }
    fn batch(&self, status: &str, reason: &str, pending: usize, dropped: usize) {
        let d = self.r.join("scratch/p01-test/b001");
        fs::create_dir_all(&d).unwrap();
        let failures = (0..dropped)
            .map(|i| (format!("d{i}.txt"), json!("原稿不合格")))
            .collect::<serde_json::Map<_, _>>();
        atomic(
            &d.join("state.json"),
            &json!({"status":status,"stage":"draft","reason":reason,"draft_failures":failures}),
        );
        let mut rows = PLAN.to_string();
        for (prefix, count, content) in [
            ("d", dropped, "破棄：原稿不合格。内容"),
            ("w", pending, "成形待ち：失敗。内容"),
        ] {
            for i in 0..count {
                rows.push_str(&format!(
                    "| {prefix}{i}.txt | 2026-01-01 | text | {content} | | |\n"
                ));
            }
        }
        rows.push_str("| ok.txt | 2026-01-01 | text | 内容 | | |\n");
        fs::write(self.r.join("progress/p01-test/b001.md"), rows).unwrap();
        for (base, ext) in [("people", ""), ("sources", ".md")] {
            let p = self.r.join(format!("{base}/p01-test/ok.txt{ext}"));
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "original").unwrap();
        }
    }
    fn done(&self) {
        self.batch("done", "", 0, 0);
    }
    fn audit(&self, verdict: &str, drops: &str) {
        self.job("p01-b001-audit", "done");
        let judgment = if drops == "[]" { "合格" } else { "破棄" };
        fs::write(self.r.join("progress/p01-test/b001.audit.md"),format!("verdict: {verdict}\ndrop: {drops}\n\n| パス | 判定 | 理由 |\n|---|---|---|\n| ok.txt | {judgment} | 確認 |\n\n所見：確認\n")).unwrap();
    }
    fn holds(&self) -> String {
        fs::read_to_string(self.r.join("progress/holds.md")).unwrap_or_default()
    }
    fn state(&self) -> Value {
        serde_json::from_slice(&fs::read(self.r.join("scratch/autopilot/state.json")).unwrap())
            .unwrap()
    }
    fn save_state(&self, v: &Value) {
        atomic(&self.r.join("scratch/autopilot/state.json"), v)
    }
}
fn good(o: &Output) {
    assert!(
        o.status.success(),
        "code={:?}\n{}\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}
#[test]
fn roadmap_retry_then_hold() {
    let f = Fixture::new();
    f.once();
    assert!(f.jobs().get("p01-roadmap").is_some());
    f.job("p01-roadmap", "done");
    f.once();
    assert!(f.jobs().get("p01-roadmap-r2").is_some());
    f.job("p01-roadmap-r2", "done");
    f.once();
    assert!(f.holds().contains("roadmap"));
}
#[test]
fn request_is_unique_and_target_prevents_admission() {
    let f = Fixture::new();
    f.roadmap(None);
    f.once();
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
    assert!(
        fs::read_to_string(f.r.join("progress/p01-test/b001.request.md"))
            .unwrap()
            .contains("範囲：月次締め")
    );
    assert!(
        fs::read_to_string(f.r.join("progress/p01-test/roadmap.md"))
            .unwrap()
            .contains("b001")
    );
    let g = Fixture::new();
    g.roadmap(None);
    fs::write(
        g.r.join("manifests/p01-test.tsv"),
        "x\thash\t1\tdate\n".repeat(30),
    )
    .unwrap();
    g.once();
    assert_eq!(g.called("batch", "start"), 0);
}
#[test]
fn low_space_defers_batch_retries_until_recovery() {
    for (status, pending, discarded) in [("failed", 0, 0), ("done", 1, 0), ("done", 0, 3)] {
        let mut f = Fixture::new();
        f.batch(status, "", pending, discarded);
        f.env
            .push(("AUTOPILOT_MIN_FREE_BYTES".into(), "1e30".into()));
        f.once();
        assert_eq!(f.called("batch", "resume"), 0, "{status}");
        f.env.pop();
        f.once();
        assert_eq!(f.called("batch", "resume"), 1, "{status}");
    }
}
#[test]
fn redraft_then_two_rebuilds_then_audit() {
    let f = Fixture::new();
    f.batch("done", "", 1, 3);
    f.once();
    assert!(f.calls().iter().any(|c| c.contains(&"--redraft".into())));
    for n in ["p01-b001", "p01-b001-r2"] {
        f.job(n, "done");
        f.once();
        assert!(f.calls().iter().any(|c| c.contains(&"--rebuild".into())));
    }
    f.job("p01-b001-r3", "done");
    f.once();
    assert!(f.jobs().get("p01-b001-audit").is_some());
    assert_eq!(
        f.calls()
            .iter()
            .filter(|c| c.contains(&"--rebuild".into()))
            .count(),
        2
    );
}
#[test]
fn accept_drop_pushes_roadmap() {
    let f = Fixture::new();
    f.roadmap(Some(
        "| b001 | 月次 | 30 | 表 | メール | 重複 | 進行中 b001 |\n",
    ));
    f.done();
    f.once();
    f.audit("accept", "[\"ok.txt\"]");
    f.once();
    assert!(f.calls().iter().any(|c| c[0] == "batch"
        && c[1] == "accept"
        && c.ends_with(&["--drop".into(), "ok.txt".into()])));
    assert!(
        fs::read_to_string(f.r.join("progress/p01-test/roadmap.md"))
            .unwrap()
            .contains("受入済み")
    );
    assert_eq!(
        f.git(&["rev-parse", "main"]).trim(),
        f.git(&["ls-remote", "origin", "refs/heads/main"])
            .split_whitespace()
            .next()
            .unwrap()
    );
}
#[test]
fn overall_audit_findings_can_contain_a_separate_table() {
    let f = Fixture::new();
    f.done();
    f.once();
    f.audit("accept", "[]");
    fs::write(
        f.r.join("progress/p01-test/b001.audit.md"),
        "verdict: accept
drop: []

| パス | 判定 | 理由 |
|---|---|---|
| ok.txt | 合格 | 確認 |

## 全体の所見

| 欠品パス | 状態・理由と影響 |
|---|---|
| missing.txt | 計画で破棄 |
",
    )
    .unwrap();
    f.once();
    assert_eq!(f.called("batch", "accept"), 1);
}

#[test]
fn failed_accept_holds_instead_of_retrying() {
    let f = Fixture::new();
    f.done();
    f.once();
    f.audit("accept", "[\"ok.txt\"]");
    fs::write(f.r.join("accept-fails"), "").unwrap();
    f.once();
    assert!(f.holds().contains("受入に失敗"), "{}", f.holds());
    f.once();
    assert_eq!(f.called("batch", "accept"), 1);
}
#[test]
fn holds_and_both_hash_trees_protect_acceptance() {
    for mode in ["hold", "people", "sources"] {
        let f = Fixture::new();
        f.done();
        f.once();
        f.audit(if mode == "hold" { "hold" } else { "accept" }, "[]");
        if mode == "people" {
            fs::write(f.r.join("people/p01-test/ok.txt"), "changed").unwrap()
        } else if mode == "sources" {
            fs::remove_file(f.r.join("sources/p01-test/ok.txt.md")).unwrap()
        }
        f.once();
        assert!(
            f.holds()
                .contains(if mode == "hold" { "監査" } else { "sha256" }),
            "{}",
            f.holds()
        );
        assert_eq!(f.called("batch", "accept"), 0);
    }
}
#[test]
fn bad_audit_retries_once_and_bad_drop_never_accepts() {
    for mode in ["missing", "bad-drop"] {
        let f = Fixture::new();
        f.done();
        f.once();
        f.job("p01-b001-audit", "done");
        if mode == "bad-drop" {
            f.audit("accept", "[\"../outside.txt\"]")
        }
        f.once();
        assert!(f.jobs().get("p01-b001-audit-r2").is_some());
        assert_eq!(f.called("batch", "accept"), 0);
        f.job("p01-b001-audit-r2", "done");
        f.once();
        assert!(f.holds().contains("監査"));
    }
}
#[test]
fn failed_resume_once_with_or_without_scratch() {
    for scratch in [false, true] {
        let f = Fixture::new();
        if scratch {
            f.batch("failed", "error", 0, 0)
        } else {
            f.job("p01-b001", "failed")
        }
        f.once();
        assert_eq!(f.called("batch", "resume"), 1);
        let latest = if scratch { "p01-b001" } else { "p01-b001-r2" };
        f.job(latest, "failed");
        f.once();
        assert!(f.holds().contains("再失敗"));
    }
}
#[test]
fn batches_reported_discarded_or_accepted_before_the_ledger_are_finished() {
    for state in ["破棄", "受入済み"] {
        let f = Fixture::new();
        fs::create_dir_all(f.r.join("progress/p01-test")).unwrap();
        fs::write(
            f.r.join("progress/p01-test/b001.result.md"),
            format!("# p01-test b001\n\n状態：{state}\n"),
        )
        .unwrap();
        f.job("p01-b001", "failed");
        f.once();
        assert_eq!(f.called("batch", "resume"), 0, "{state}");
        assert!(!f.holds().contains("b001"), "{state}");
    }
}
#[test]
fn usage_limit_wait_and_live_limit_preserved() {
    let f = Fixture::new();
    f.batch("failed", "Codex stopped", 0, 0);
    f.job("p01-b001", "quota-exit");
    f.once();
    assert_eq!(f.called("batch", "resume"), 0);
    let mut s = f.state();
    s["batches"]["p01-test/b001"]["limit_since"] = json!(
        s["batches"]["p01-test/b001"]["limit_since"]
            .as_f64()
            .unwrap()
            - 1801.
    );
    f.save_state(&s);
    f.once();
    assert_eq!(f.called("batch", "resume"), 1);
    let g = Fixture::new();
    g.batch("failed", "利用上限", 0, 0);
    g.job("p01-b001", "limit");
    g.once();
    assert_eq!(g.called("batch", "resume"), 0);
    assert_eq!(g.called("codex-job", "stop"), 0);
}
#[test]
fn graceful_stop_drains_existing_audits_and_accepts() {
    for before in [false, true] {
        let f = Fixture::new();
        f.done();
        if !before {
            f.once();
            f.audit("accept", "[]");
        }
        f.cli(&["stop"]);
        f.once();
        if before {
            assert!(f.jobs().get("p01-b001-audit").is_some());
            f.audit("accept", "[]");
            f.once();
        }
        assert_eq!(f.called("batch", "accept"), 1);
        assert_eq!(f.called("batch", "start"), 0);
        if before {
            assert!(f.jobs().get("p01-roadmap").is_none());
        }
    }
}
#[test]
fn low_space_and_five_holds_stop_new_admission_but_accept_completed() {
    let mut f = Fixture::new();
    f.roadmap(None);
    f.env.push((
        "AUTOPILOT_MIN_FREE_BYTES".into(),
        "1000000000000000000000000000000".into(),
    ));
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    f.env.pop();
    fs::write(
        f.r.join("progress/holds.md"),
        "| persona | batch | 理由 | 日時 |\n|---|---|---|---|\n".to_string()
            + &(2..7)
                .map(|i| format!("| p{i:02}-test | b001 | 失敗 | now |\n"))
                .collect::<String>(),
    )
    .unwrap();
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    let mut g = Fixture::new();
    g.done();
    g.once();
    g.audit("accept", "[]");
    g.env.push((
        "AUTOPILOT_MIN_FREE_BYTES".into(),
        "1000000000000000000000000000000".into(),
    ));
    g.once();
    assert_eq!(g.called("batch", "accept"), 1);
}
#[test]
fn start_deduplication_and_stop_now_preserves_batches() {
    let f = Fixture::new();
    f.cli(&["start"]);
    f.cli(&["start"]);
    assert_eq!(f.called("codex-job", "start"), 1);
    f.job("p01-b001", "running");
    f.roadmap(None);
    f.cli(&["stop", "--now"]);
    assert!(f.calls().contains(&vec![
        "codex-job".into(),
        "stop".into(),
        "personaCorpus".into(),
        "autopilot".into()
    ]));
    f.once();
    assert_eq!(f.jobs()["p01-b001"], "running");
    assert_eq!(f.called("batch", "start"), 0);
}
#[test]
fn status_counts_slots_with_a_wait_queue() {
    let f = Fixture::new();
    let slots = f.r.join("scratch/.slots");
    fs::create_dir_all(slots.join("wait")).unwrap();
    let slot = fs::File::create(slots.join("0")).unwrap();
    fs2::FileExt::lock_exclusive(&slot).unwrap();
    assert!(f.cli(&["status"]).contains("Codex 使用中: 1 /"));
}

#[test]
fn corrupt_state_is_isolated_and_status_keeps_configuration() {
    let f = Fixture::new();
    fs::create_dir_all(f.r.join("scratch/p01-test/b001")).unwrap();
    fs::write(f.r.join("scratch/p01-test/b001/state.json"), "broken").unwrap();
    fs::write(f.r.join("personas/p02-other.md"), "# persona").unwrap();
    f.once();
    assert!(f.jobs().get("p02-roadmap").is_some());
    assert!(
        fs::read_to_string(f.r.join("scratch/autopilot/log.tsv"))
            .unwrap()
            .contains("error")
    );
    let out = f.cli(&["status"]);
    assert!(out.contains("Codex") && out.contains(P) && out.contains("30"));
}
#[test]
fn push_failure_blocks_after_three_then_recovers_without_reaccept() {
    let f = Fixture::new();
    let hook = f.remote.join("hooks/pre-receive");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    f.done();
    f.once();
    f.audit("accept", "[]");
    for _ in 0..3 {
        f.once();
    }
    assert!(f.holds().contains("push"));
    assert!(f.state()["push_failures"].as_i64().unwrap() >= 3);
    fs::remove_file(hook).unwrap();
    f.once();
    assert!(!f.holds().contains("| 全体 | push |"));
    f.once();
    assert_eq!(f.called("batch", "accept"), 1);
    assert_eq!(
        f.git(&["rev-parse", "main"]).trim(),
        f.git(&["ls-remote", "origin", "refs/heads/main"])
            .split_whitespace()
            .next()
            .unwrap()
    );
}
#[test]
fn small_reproduction_row_starts_with_its_actual_count() {
    let f = Fixture::new();
    f.roadmap(Some(
        "| b001 | 再制作：欠品5件 | 5 | 回収条件 | 表と返信 | 既受入分 | |\n| b002 | 次の仕事 | 30 | 重点 | 内容 | 回避 | |\n",
    ));
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
    let request = fs::read_to_string(f.r.join("progress/p01-test/b001.request.md")).unwrap();
    assert!(request.contains("件数の目安：5"));
}

#[test]
fn invalid_roadmap_fields_retry_and_generated_roadmap_uses_next_number() {
    let f = Fixture::new();
    f.roadmap(Some("| b001 | | 30 | 重点 | 内容 | 回避 | |\n"));
    f.once();
    assert!(f.jobs().get("p01-roadmap").is_some());
    f.roadmap(Some(
        "| b001 | 月次 | 5 | 重点 | 内容 | 回避 | |\n| b002 | 次の仕事 | 30 | 重点 | 内容 | 回避 | |\n",
    ));
    f.job("p01-roadmap", "done");
    f.once();
    assert!(f.jobs().get("p01-roadmap-r2").is_some());
    let g = Fixture::new();
    g.once();
    g.job("p01-roadmap", "done");
    fs::write(
        g.r.join("progress/p01-test/b012.request.md"),
        "# 過去の依頼",
    )
    .unwrap();
    g.roadmap(None);
    g.once();
    assert!(g.r.join("progress/p01-test/b013.request.md").exists());
    assert!(g.calls().iter().any(|c| c.starts_with(&[
        "batch".into(),
        "start".into(),
        P.into(),
        "b013".into()
    ])));
}
#[test]
fn persistent_loop_recovers_after_refresh_failure() {
    let f = Fixture::new();
    fs::write(f.r.join("fail-first-enabled"), "").unwrap();
    let mut c = f.command(&["run"]);
    c.env("AUTOPILOT_INTERVAL_SECONDS", "0.02");
    let mut child = c.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut found = false;
    while Instant::now() < deadline {
        if f.jobs().get("p01-roadmap").is_some() {
            found = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    if !found {
        let _ = child.kill();
        let o = child.wait_with_output().unwrap();
        panic!(
            "roadmap was never launched: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
    f.cli(&["start"]);
    assert!(f.jobs().get("autopilot").is_none());
    fs::write(f.r.join("scratch/autopilot/stop-now"), "").unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Some(s) = child.try_wait().unwrap() {
            assert!(s.success());
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    child.kill().unwrap();
    panic!("persistent loop failed to stop");
}

#[test]
fn unreadable_manifest_and_runtime_lock_fail_closed() {
    let f = Fixture::new();
    f.roadmap(None);
    fs::write(f.r.join("manifests/p01-test.tsv"), [0xff, 0xfe]).unwrap();
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    assert!(
        fs::read_to_string(f.r.join("scratch/autopilot/log.tsv"))
            .unwrap()
            .contains("error")
    );
    let g = Fixture::new();
    g.done();
    fs::create_dir_all(g.r.join("scratch/p01-test/.runtime-locks/b001.lock")).unwrap();
    g.once();
    assert!(g.jobs().get("p01-b001-audit").is_none());
    assert!(
        fs::read_to_string(g.r.join("scratch/autopilot/log.tsv"))
            .unwrap()
            .contains("error")
    );
}

fn coordinator_briefs(f: &Fixture) -> Vec<String> {
    f.calls()
        .iter()
        .filter(|c| c[0] == "codex-job" && c[1] == "start")
        .filter_map(|c| {
            let n = &c[c.iter().position(|s| s == "--name").unwrap() + 1];
            n.starts_with("coordinator").then(|| {
                fs::read_to_string(f.r.join(format!("scratch/autopilot/jobs/{n}/brief.md")))
                    .unwrap()
            })
        })
        .collect()
}
fn log_lines(f: &Fixture, lines: &[(&str, &str)]) {
    fs::create_dir_all(f.r.join("scratch/autopilot")).unwrap();
    let mut text = fs::read_to_string(f.r.join("scratch/autopilot/log.tsv")).unwrap_or_default();
    for (action, b) in lines {
        text.push_str(&format!(
            "2026-11-18T00:00:00+00:00\t{action}\tp01-test\t{b}\tdetail\n"
        ));
    }
    fs::write(f.r.join("scratch/autopilot/log.tsv"), text).unwrap();
}
fn checks(f: &Fixture, rows: &[(&str, &str)]) {
    let mut text = "persona\tbatch\t判定\t日時\t件数\tメモ\n".to_string();
    for (b, verdict) in rows {
        text.push_str(&format!("p01-test\t{b}\t{verdict}\t2026-11-18\t8\t確認\n"));
    }
    fs::write(f.r.join("progress/checks.tsv"), text).unwrap();
}
#[test]
fn hold_launches_one_coordinator_and_stops_retrying_after_three() {
    let f = Fixture::new();
    fs::write(
        f.r.join("progress/holds.md"),
        "# 保留\n\n| persona | batch | 理由 | 日時 |\n|---|---|---|---|\n| p01-test | b001 | 監査 hold | 2026-11-18 |\n",
    )
    .unwrap();
    f.once();
    f.once();
    let briefs = coordinator_briefs(&f);
    assert_eq!(briefs.len(), 1);
    assert!(briefs[0].starts_with("coordinator instructions"));
    assert!(briefs[0].contains("hold:p01-test/b001"));
    for n in ["coordinator", "coordinator-r2", "coordinator-r3"] {
        f.job(n, "done");
        f.once();
    }
    assert_eq!(coordinator_briefs(&f).len(), 3);
    let log = fs::read_to_string(f.r.join("scratch/autopilot/log.tsv")).unwrap();
    assert!(log.contains("coordinator-stuck"), "{log}");
    assert!(f.cli(&["status"]).contains("hold:p01-test/b001"));
}
#[test]
fn every_accept_is_checked_until_ten_agreements_then_one_in_ten() {
    let f = Fixture::new();
    checks(&f, &[("b000", "一致"), ("b001", "監査前")]);
    assert!(f.cli(&["status"]).contains("一致: 1"));
    log_lines(&f, &[("accept", "b001")]);
    f.once();
    assert!(coordinator_briefs(&f)[0].contains("check:p01-test/b001"));
    let f = Fixture::new();
    let agreed: Vec<String> = (1..=10).map(|i| format!("b{i:03}")).collect();
    checks(
        &f,
        &agreed
            .iter()
            .map(|b| (b.as_str(), "一致"))
            .collect::<Vec<_>>(),
    );
    let later: Vec<String> = (11..=19).map(|i| format!("b{i:03}")).collect();
    log_lines(
        &f,
        &agreed
            .iter()
            .chain(&later)
            .map(|b| ("accept", b.as_str()))
            .collect::<Vec<_>>(),
    );
    f.once();
    assert!(coordinator_briefs(&f).is_empty());
    log_lines(&f, &[("accept", "b020")]);
    f.once();
    let brief = &coordinator_briefs(&f)[0];
    assert!(brief.contains("check:p01-test/b020") && brief.contains("check:p01-test/b011"));
    let f = Fixture::new();
    let mut rows: Vec<(&str, &str)> = agreed.iter().map(|b| (b.as_str(), "一致")).collect();
    rows.push(("b011", "不一致"));
    checks(&f, &rows);
    log_lines(&f, &[("accept", "b011"), ("accept", "b012")]);
    f.once();
    let brief = &coordinator_briefs(&f)[0];
    assert!(brief.contains("check:p01-test/b012") && !brief.contains("check:p01-test/b011"));
}
#[test]
fn repeated_errors_launch_the_coordinator() {
    let f = Fixture::new();
    log_lines(&f, &[("error", "b001"), ("error", "b001")]);
    f.once();
    assert!(coordinator_briefs(&f).is_empty());
    log_lines(&f, &[("error", "b001")]);
    f.once();
    assert!(coordinator_briefs(&f)[0].contains("errors:p01-test/b001"));
}
#[test]
fn start_clears_a_graceful_stop_of_a_running_loop() {
    let f = Fixture::new();
    f.job("autopilot", "running");
    fs::create_dir_all(f.r.join("scratch/autopilot")).unwrap();
    fs::write(f.r.join("scratch/autopilot/stop"), "").unwrap();
    f.cli(&["start"]);
    assert!(!f.r.join("scratch/autopilot/stop").exists());
    assert_eq!(f.called("codex-job", "start"), 0);
}
fn finish_coordinator(f: &Fixture, actions: Value) -> String {
    let job = f.state()["coordinator"]["job"]
        .as_str()
        .unwrap()
        .to_string();
    fs::write(
        f.r.join(format!("scratch/autopilot/jobs/{job}/actions.json")),
        serde_json::to_string(&actions).unwrap(),
    )
    .unwrap();
    f.job(&job, "done");
    job
}
fn hold_row(f: &Fixture) {
    fs::write(
        f.r.join("progress/holds.md"),
        "# 保留\n\n| persona | batch | 理由 | 日時 |\n|---|---|---|---|\n| p01-test | b001 | 監査 hold | 2026-11-18 |\n",
    )
    .unwrap();
    f.git(&["add", "progress/holds.md"]);
    f.git(&["commit", "-qm", "hold"]);
}
#[test]
fn coordinator_unholds_roadmap_and_keeps_batch_hold() {
    let f = Fixture::new();
    hold_row(&f);
    let holds = f.r.join("progress/holds.md");
    fs::write(
        &holds,
        format!("{}| p01-test | roadmap | 規模 | 2026-11-19 |\n", f.holds()),
    )
    .unwrap();
    f.once();
    finish_coordinator(
        &f,
        json!({"actions":[{"do":"unhold","persona":"p01-test","batch":"roadmap"}]}),
    );
    f.once();
    assert!(!f.holds().contains("| roadmap |"));
    assert!(f.holds().contains("| b001 |"));
}
#[test]
fn coordinator_actions_accept_unhold_and_merge_its_worktree() {
    let f = Fixture::new();
    hold_row(&f);
    f.git(&["push", "-q", "origin", "main"]);
    f.once();
    let wt = f.r.join("scratch/autopilot/wt");
    assert_eq!(
        f.git(&["-C", wt.to_str().unwrap(), "rev-parse", "HEAD"]),
        f.git(&["rev-parse", "main"])
    );
    fs::write(wt.join("prompts/audit.md"), "audit instructions, stricter").unwrap();
    fs::write(
        wt.join("progress/checks.tsv"),
        "persona\tbatch\t判定\t日時\t件数\tメモ\np01-test\tb001\t一致\t2026-11-18\t8\t確認\n",
    )
    .unwrap();
    finish_coordinator(
        &f,
        json!({"actions":[
            {"do":"accept","persona":"p01-test","batch":"b001","drop":["ok.txt"]},
            {"do":"unhold","persona":"p01-test","batch":"b001"},
            {"do":"merge","message":"Tighten the audit"},
            {"do":"start"}
        ]}),
    );
    fs::write(f.r.join("scratch/autopilot/stop"), "").unwrap();
    f.once();
    assert!(!f.r.join("scratch/autopilot/stop").exists());
    assert!(f.calls().iter().any(|c| c[0] == "batch"
        && c[1] == "accept"
        && c.ends_with(&["--drop".into(), "ok.txt".into()])));
    assert!(!f.holds().contains("| b001 |"));
    assert_eq!(
        fs::read_to_string(f.r.join("prompts/audit.md")).unwrap(),
        "audit instructions, stricter"
    );
    assert!(f.git(&["log", "--format=%s"]).contains("Tighten the audit"));
    assert_eq!(
        f.git(&["rev-parse", "main"]).trim(),
        f.git(&["ls-remote", "origin", "refs/heads/main"])
            .split_whitespace()
            .next()
            .unwrap()
    );
    assert!(f.cli(&["status"]).contains("一致: 1"));
}
#[test]
fn failed_coordinator_accept_preserves_the_roadmap_hold_and_push_state() {
    for push_pending in [false, true] {
        let f = Fixture::new();
        hold_row(&f);
        f.git(&["push", "-q", "origin", "main"]);
        f.roadmap(Some(
            "| b001 | 月次 | 30 | 表 | メール | 重複 | 進行中 b001 |\n",
        ));
        f.done();
        f.once();
        let roadmap = f.r.join("progress/p01-test/roadmap.md");
        let original = fs::read_to_string(&roadmap).unwrap();
        if push_pending {
            f.git(&["commit", "--allow-empty", "-qm", "Existing pending commit"]);
            let mut state = f.state();
            state["push_pending"] = json!(true);
            f.save_state(&state);
        }
        f.git(&[
            "remote",
            "set-url",
            "origin",
            f.r.join("missing").to_str().unwrap(),
        ]);
        fs::write(f.r.join("accept-fails"), "").unwrap();
        finish_coordinator(
            &f,
            json!({"actions":[
                {"do":"accept","persona":"p01-test","batch":"b001","drop":["ok.txt"]},
                {"do":"unhold","persona":"p01-test","batch":"b001"},
            ]}),
        );
        f.once();

        assert_eq!(f.called("batch", "accept"), 1);
        assert_eq!(fs::read_to_string(&roadmap).unwrap(), original);
        assert!(f.holds().contains("| p01-test | b001 | 監査 hold |"));
        let state = f.state();
        assert_ne!(state["batches"]["p01-test/b001"]["accepted"], true);
        assert_eq!(
            state["push_pending"].as_bool().unwrap_or(false),
            push_pending
        );
        let results = state["coordinator"]["last_result"].as_array().unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].as_str().unwrap().contains("後続の操作を中止"));
    }
}

#[test]
fn coordinator_merge_refuses_protected_paths_and_failing_tests() {
    for case in ["spec", "tests"] {
        let f = Fixture::new();
        hold_row(&f);
        f.once();
        let wt = f.r.join("scratch/autopilot/wt");
        if case == "spec" {
            fs::write(wt.join("SPEC.md"), "changed").unwrap();
        } else {
            fs::create_dir_all(wt.join("tests")).unwrap();
            fs::create_dir_all(wt.join("tools/src")).unwrap();
            fs::write(wt.join("tools/src/x.rs"), "// change").unwrap();
            fs::write(wt.join("tests/run.sh"), "#!/bin/sh\nexit 1\n").unwrap();
            fs::set_permissions(wt.join("tests/run.sh"), fs::Permissions::from_mode(0o755))
                .unwrap();
        }
        finish_coordinator(
            &f,
            json!({"actions":[{"do":"merge","message":"bad"},{"do":"unhold","persona":"p01-test","batch":"b001"}]}),
        );
        let before = f.git(&["rev-parse", "main"]);
        f.once();
        assert_eq!(f.git(&["rev-parse", "main"]), before, "{case}");
        let state = f.state();
        assert!(f.holds().contains("| b001 |"));
        let result = state["coordinator"]["last_result"].to_string();
        assert!(
            result.contains(if case == "spec" {
                "SPEC.md"
            } else {
                "tests/run.sh"
            }),
            "{result}"
        );
        let brief = coordinator_briefs(&f).pop().unwrap();
        assert!(brief.contains("\"previous\""), "{brief}");
    }
}
#[test]
fn coordinator_can_leave_an_item_for_the_user_and_gets_the_answer() {
    let f = Fixture::new();
    hold_row(&f);
    f.once();
    assert_eq!(coordinator_briefs(&f).len(), 1);
    finish_coordinator(
        &f,
        json!({"actions":[
            {"do":"ask","item":"hold:p01-test/b001","question":"14 件を撤回して 22,000 枚で作り直すか"}
        ]}),
    );
    for _ in 0..4 {
        f.once();
    }
    assert_eq!(
        coordinator_briefs(&f).len(),
        1,
        "an item waiting for the user is not relaunched"
    );
    let status = f.cli(&["status"]);
    assert!(status.contains("ユーザーの判断待ち"), "{status}");
    assert!(status.contains("22,000 枚で作り直すか"), "{status}");
    assert!(
        !status.contains("3 回で片付かず手が要るもの: hold"),
        "{status}"
    );
    f.cli(&["answer", "hold:p01-test/b001", "22,000 枚で作り直す"]);
    f.once();
    let briefs = coordinator_briefs(&f);
    assert_eq!(briefs.len(), 2);
    let brief = briefs.last().unwrap();
    assert!(brief.contains("\"answers\""), "{brief}");
    assert!(brief.contains("22,000 枚で作り直す"), "{brief}");
    assert!(!f.cli(&["status"]).contains("ユーザーの判断待ち"));
}
#[test]
fn an_answer_can_allow_the_next_merge_to_delete_more_than_three_files() {
    let f = Fixture::new();
    fs::create_dir_all(f.r.join("people/p01-test")).unwrap();
    for i in 0..5 {
        fs::write(f.r.join(format!("people/p01-test/old{i}.txt")), "x").unwrap();
    }
    f.git(&["add", "people"]);
    f.git(&["commit", "-qm", "files"]);
    hold_row(&f);
    f.once();
    finish_coordinator(
        &f,
        json!({"actions":[{"do":"ask","item":"hold:p01-test/b001","question":"5 件を撤回するか"}]}),
    );
    f.once();
    f.cli(&[
        "answer",
        "hold:p01-test/b001",
        "撤回する",
        "--allow-delete",
        "5",
    ]);
    f.once();
    let wt = f.r.join("scratch/autopilot/wt");
    for i in 0..5 {
        fs::remove_file(wt.join(format!("people/p01-test/old{i}.txt"))).unwrap();
    }
    finish_coordinator(
        &f,
        json!({"actions":[{"do":"merge","message":"Withdraw five"}]}),
    );
    f.once();
    let result = f.state()["coordinator"]["last_result"].to_string();
    assert!(!result.contains("取り込めない変更"), "{result}");
    assert!(
        result.contains("manifest"),
        "the next gate is reached: {result}"
    );
    assert!(
        f.r.join("scratch/autopilot/allow-delete").exists(),
        "kept until a merge succeeds"
    );
}
fn limit_failure(f: &Fixture, job: &str) {
    f.job(job, "quota-exit");
}
fn expire_limit(f: &Fixture) {
    let mut s = f.state();
    s["limit_until"] = json!(0.0);
    atomic(&f.r.join("scratch/autopilot/state.json"), &s);
}
#[test]
fn usage_limit_pauses_the_coordinator_without_using_its_attempts() {
    let f = Fixture::new();
    hold_row(&f);
    f.once();
    for round in 0..4 {
        let job = f.state()["coordinator"]["job"]
            .as_str()
            .unwrap()
            .to_string();
        limit_failure(&f, &job);
        f.once();
        f.once();
        assert_eq!(
            coordinator_briefs(&f).len(),
            round + 1,
            "paused while limited"
        );
        assert!(f.cli(&["status"]).contains("利用上限"));
        expire_limit(&f);
        f.once();
    }
    assert_eq!(coordinator_briefs(&f).len(), 5);
    assert!(!f.cli(&["status"]).contains("手が要るもの: hold"));
}
#[test]
fn usage_limit_does_not_turn_a_failed_audit_into_a_hold() {
    let f = Fixture::new();
    f.done();
    f.once();
    for _ in 0..3 {
        let job = f.state()["batches"]["p01-test/b001"]["audit"]["job"]
            .as_str()
            .unwrap()
            .to_string();
        limit_failure(&f, &job);
        f.once();
        let until = f.state()["limit_until"].clone();
        f.once();
        assert_eq!(
            f.state()["limit_until"],
            until,
            "one cooldown per failed job"
        );
        expire_limit(&f);
        f.once();
        assert_ne!(
            f.state()["batches"]["p01-test/b001"]["audit"]["job"],
            json!(job)
        );
    }
    assert!(!f.holds().contains("| b001 |"), "{}", f.holds());
}
#[test]
fn a_stale_limit_message_in_the_tail_does_not_hide_a_plan_failure() {
    let f = Fixture::new();
    f.batch(
        "failed",
        "計画不合格: 進行中の batch と重複パス: a.txt",
        0,
        0,
    );
    let p = f.r.join("scratch/p01-test/b001/state.json");
    let mut s: Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    s["failure_tail"] = json!("ERROR: You've hit your usage limit. try again at 8:35 PM.");
    atomic(&p, &s);
    f.once();
    assert_eq!(
        f.called("batch", "resume"),
        1,
        "a plan failure is resumed once"
    );
    f.job("p01-b001", "failed");
    f.once();
    assert!(
        f.holds().contains("再失敗"),
        "then held for the coordinator: {}",
        f.holds()
    );
}

#[test]
fn coordinator_revalidates_when_main_advances_during_validation() {
    for second_check_succeeds in [true, false] {
        let f = Fixture::new();
        hold_row(&f);
        f.once();
        let wt = f.r.join("scratch/autopilot/wt");
        fs::create_dir_all(wt.join("tests")).unwrap();
        let script = wt.join("tests/run.sh");
        let second_exit = u8::from(!second_check_succeeds);
        fs::write(
            &script,
            format!(
                "#!/bin/sh\nset -eu\n\
                 if [ -f advance-marker ]; then\n\
                   touch \"$CORPUS_BASE/validated-new-main\"\n\
                   exit {second_exit}\n\
                 fi\n\
                 touch \"$CORPUS_BASE/advance-marker\"\n\
                 git -C \"$CORPUS_BASE\" add advance-marker\n\
                 git -C \"$CORPUS_BASE\" commit -qm 'Advance main during validation'\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        finish_coordinator(
            &f,
            json!({"actions":[
                {"do":"merge","message":"Coordinator change"},
                {"do":"unhold","persona":"p01-test","batch":"b001"}
            ]}),
        );
        f.once();

        let result = f.state()["coordinator"]["last_result"].to_string();
        assert!(f.r.join("validated-new-main").exists(), "{result}");
        assert!(
            f.git(&["log", "--format=%s"])
                .contains("Advance main during validation")
        );
        assert_eq!(
            f.r.join("tests/run.sh").exists(),
            second_check_succeeds,
            "{result}"
        );
        assert_eq!(
            f.holds().contains("| b001 |"),
            !second_check_succeeds,
            "{result}"
        );
        if !second_check_succeeds {
            assert!(result.contains("tests/run.sh が失敗した"), "{result}");
        }
    }
}

#[test]
fn coordinator_verifies_candidate_manifest_against_retained_accepted_files() {
    for update_manifest in [false, true] {
        let f = Fixture::new();
        let people = f.r.join("people/p01-test");
        fs::create_dir_all(&people).unwrap();
        for name in ["remove.txt", "keep.txt"] {
            let file = people.join(name);
            fs::write(&file, name).unwrap();
            filetime::set_file_mtime(&file, filetime::FileTime::from_unix_time(1_700_000_000, 0))
                .unwrap();
        }
        fs::write(f.r.join("bin/manifest"), include_str!("../../bin/manifest")).unwrap();
        fs::set_permissions(f.r.join("bin/manifest"), fs::Permissions::from_mode(0o755)).unwrap();
        let release = f.r.join("tools/target/release");
        fs::create_dir_all(&release).unwrap();
        std::os::unix::fs::symlink(
            env!("CARGO_BIN_EXE_personaCorpus"),
            release.join("personaCorpus"),
        )
        .unwrap();
        f.git(&["add", "people", "bin/manifest"]);
        f.git(&["commit", "-qm", "Add accepted files"]);
        good(
            &Command::new(f.r.join("bin/manifest"))
                .arg(P)
                .output()
                .unwrap(),
        );
        let manifest = "manifests/p01-test.tsv";
        f.git(&["add", manifest]);
        f.git(&["commit", "-qm", "Add valid manifest"]);
        hold_row(&f);
        f.once();

        let wt = f.r.join("scratch/autopilot/wt");
        fs::remove_file(wt.join("people/p01-test/remove.txt")).unwrap();
        let original = fs::read_to_string(f.r.join(manifest)).unwrap();
        let reduced = original
            .lines()
            .find(|l| l.starts_with("keep.txt\t"))
            .unwrap();
        if update_manifest {
            fs::write(wt.join(manifest), format!("{reduced}\n")).unwrap();
        }
        finish_coordinator(
            &f,
            json!({"actions":[{"do":"merge","message":"Remove an accepted file"}]}),
        );
        f.once();

        let result = f.state()["coordinator"]["last_result"].to_string();
        assert_eq!(
            !people.join("remove.txt").exists(),
            update_manifest,
            "{result}"
        );
        if !update_manifest {
            assert!(result.contains("manifest の照合に通らない"), "{result}");
        }
        good(
            &Command::new(f.r.join("bin/manifest"))
                .args([P, "--verify"])
                .output()
                .unwrap(),
        );
    }
}

#[test]
fn rebuild_after_audit_requires_a_new_audit() {
    let f = Fixture::new();
    f.done();
    f.once();
    f.audit("hold", "[]");
    let mut log = fs::OpenOptions::new()
        .append(true)
        .open(f.r.join("scratch/autopilot/log.tsv"))
        .unwrap();
    // A partial global error was followed by a usage-stop on the same line.
    writeln!(
        log,
        "2026-11-18T23:00:00Z\terror\t\t\tstatus interrupted2026-11-19T01:00:00Z\tusage-stop\t\t\t解除"
    )
    .unwrap();
    write!(log, "2026-11-19T01:00:59Z\terror\t\t\tpartial status").unwrap();
    writeln!(
        log,
        "2026-11-19T01:01:00Z\tresume\tp01-test\tb001\t--rebuild"
    )
    .unwrap();
    fs::write(f.r.join("people/p01-test/ok.txt"), "rebuilt").unwrap();
    f.once();
    assert!(f.jobs().get("p01-b001-audit-r2").is_some());
    assert_eq!(f.called("batch", "accept"), 0);
}

fn brief_context(f: &Fixture, job: &str) -> Value {
    let brief =
        fs::read_to_string(f.r.join(format!("scratch/autopilot/jobs/{job}/brief.md"))).unwrap();
    serde_json::from_str(brief.rsplit("AUTOPILOT_CONTEXT\n").next().unwrap().trim()).unwrap()
}

#[test]
fn a_finished_roadmap_with_279_of_300_files_needs_no_new_batch() {
    let f = Fixture::new();
    f.roadmap(Some(
        "| b009 | 研究会 | 30 | 重点 | 内容 | 回避 | 受入済み b009 |\n",
    ));
    fs::write(
        f.r.join("manifests/p01-test.tsv"),
        "x\thash\t1\tdate\n".repeat(279),
    )
    .unwrap();
    f.cli(&["once", "--target", "300"]);
    assert!(f.jobs().get("p01-roadmap").is_none(), "{:?}", f.jobs());
    assert_eq!(f.called("batch", "start"), 0);
}

#[test]
fn a_used_up_roadmap_is_extended_and_must_keep_its_rows() {
    let f = Fixture::new();
    f.roadmap(Some(
        "| b001 | 月次締め | 30 | 重点 | 内容 | 回避 | 受入済み b001 |\n",
    ));
    fs::write(
        f.r.join("manifests/p01-test.tsv"),
        "x\thash\t1\tdate\n".repeat(10),
    )
    .unwrap();
    f.cli(&["once", "--target", "40"]);
    assert!(f.jobs().get("p01-roadmap").is_some(), "{:?}", f.jobs());
    let context = brief_context(&f, "p01-roadmap");
    assert_eq!(context["target"], 40);
    assert_eq!(context["accepted"], 10);
    assert!(
        f.r.join("scratch/autopilot/jobs/p01-roadmap/previous.md")
            .exists()
    );
    // A rewrite that loses the finished row is rejected.
    f.roadmap(Some("| b002 | 四半期締め | 30 | 重点 | 内容 | 回避 | |\n"));
    f.job("p01-roadmap", "done");
    f.cli(&["once", "--target", "40"]);
    assert!(f.jobs().get("p01-roadmap-r2").is_some());
    assert_eq!(f.called("batch", "start"), 0);
    f.roadmap(Some(
        "| b001 | 月次締め | 30 | 重点 | 内容 | 回避 | 受入済み b001 |\n| b002 | 四半期締め | 30 | 重点 | 内容 | 回避 | |\n",
    ));
    f.job("p01-roadmap-r2", "done");
    f.cli(&["once", "--target", "40"]);
    assert_eq!(f.called("batch", "start"), 1);
}

#[test]
fn every_persona_works_at_once_and_plans_ahead_in_large_chunks() {
    let f = Fixture::new();
    fs::create_dir_all(f.r.join("config")).unwrap();
    fs::write(f.r.join("config/limits.json"), r#"{"roadmap_chunk":50}"#).unwrap();
    for (p, n) in [
        ("p01-test", 30),
        ("p02-test", 0),
        ("p03-test", 5),
        ("p04-test", 0),
    ] {
        fs::write(f.r.join(format!("personas/{p}.md")), "# test").unwrap();
        fs::create_dir_all(f.r.join(format!("progress/{p}"))).unwrap();
        fs::write(
            f.r.join(format!("manifests/{p}.tsv")),
            "x\thash\t1\tdate\n".repeat(n),
        )
        .unwrap();
    }
    f.cli(&["once", "--target", "200"]);
    let jobs = f.jobs();
    for p in ["p01", "p02", "p03", "p04"] {
        assert!(
            jobs.get(format!("{p}-roadmap").as_str()).is_some(),
            "{jobs:?}"
        );
    }
    // The roadmap plans the next chunk, not the whole scale, and personas are not
    // held back to the slowest one.
    assert_eq!(brief_context(&f, "p01-roadmap")["target"], 80);
    assert_eq!(brief_context(&f, "p02-roadmap")["target"], 50);
    assert_eq!(brief_context(&f, "p01-roadmap")["final_target"], 200);
    // A roadmap whose open rows cover the chunk is valid even far below the scale.
    fs::write(
        f.r.join("progress/p01-test/roadmap.md"),
        format!("{HEADER}| b001 | 月次締め | 30 | 重点 | 内容 | 回避 | 受入済み b001 |\n| b002 | 四半期 | 30 | 重点 | 内容 | 回避 | |\n| b003 | 年度 | 30 | 重点 | 内容 | 回避 | |\n"),
    )
    .unwrap();
    f.job("p01-roadmap", "done");
    f.cli(&["once", "--target", "200"]);
    assert!(f.jobs().get("p01-roadmap-r2").is_none(), "{:?}", f.jobs());
    assert!(f.calls().iter().any(|c| c.starts_with(&[
        "batch".into(),
        "start".into(),
        "p01-test".into()
    ])));
    assert!(
        f.cli(&["status", "--target", "200"])
            .contains("p02-test\t0/200")
    );
}

#[test]
fn each_persona_stops_at_the_scale_in_its_definition() {
    let f = Fixture::new();
    fs::write(
        f.r.join("personas/p01-test.md"),
        "# test\n\n## 規模の目安\n\n全体で 40 件。最初の区切りは 30 件で、月次締めを中心にする。\n\n## 書かないもの\n",
    )
    .unwrap();
    fs::write(f.r.join("personas/p02-test.md"), "# test").unwrap();
    fs::create_dir_all(f.r.join("progress/p02-test")).unwrap();
    for p in ["p01-test", "p02-test"] {
        fs::write(
            f.r.join(format!("manifests/{p}.tsv")),
            "x\thash\t1\tdate\n".repeat(31),
        )
        .unwrap();
    }
    let status = f.cli(&["status", "--target", "90"]);
    assert!(status.contains("p01-test\t31/40"), "{status}");
    assert!(status.contains("p02-test\t31/90"), "{status}");
    fs::write(
        f.r.join("manifests/p01-test.tsv"),
        "x\thash\t1\tdate\n".repeat(40),
    )
    .unwrap();
    f.cli(&["once", "--target", "90"]);
    assert!(f.jobs().get("p01-roadmap").is_none());
    assert!(f.jobs().get("p02-roadmap").is_some());
}

#[test]
fn a_roadmap_that_asks_to_review_the_scale_is_held_at_once() {
    let f = Fixture::new();
    f.once();
    f.roadmap(Some("| b001 | 月次締め | 30 | 重点 | 内容 | 回避 | |\n"));
    let path = f.r.join("progress/p01-test/roadmap.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        format!("{text}\n規模の見直し：定義の出来事で固有に作れるのは残り 10 件\n"),
    )
    .unwrap();
    f.job("p01-roadmap", "done");
    f.cli(&["once", "--target", "100"]);
    assert!(f.holds().contains("規模の見直し"), "{}", f.holds());
    assert!(f.jobs().get("p01-roadmap-r2").is_none());
    assert_eq!(f.called("batch", "start"), 0);
}

#[test]
fn a_stop_left_by_a_coordinator_is_cleared_when_its_actions_are_applied() {
    let f = Fixture::new();
    hold_row(&f);
    f.once();
    fs::write(f.r.join("scratch/autopilot/stop"), "").unwrap();
    finish_coordinator(&f, json!({"actions":[]}));
    f.once();
    assert!(!f.r.join("scratch/autopilot/stop").exists());
    let log = fs::read_to_string(f.r.join("scratch/autopilot/log.tsv")).unwrap();
    assert!(log.contains("coordinator-stop-cleared"), "{log}");
    // A stop made before the coordinator started (by the user) is kept.
    let g = Fixture::new();
    hold_row(&g);
    fs::create_dir_all(g.r.join("scratch/autopilot")).unwrap();
    fs::write(g.r.join("scratch/autopilot/stop"), "").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    g.once();
    if g.state()["coordinator"]["job"].as_str().is_some() {
        finish_coordinator(&g, json!({"actions":[]}));
        g.once();
    }
    assert!(g.r.join("scratch/autopilot/stop").exists());
    // A stop the user makes with `stop` while a coordinator runs is kept too,
    // and the coordinator's `start` action does not lift it.
    let h = Fixture::new();
    hold_row(&h);
    h.once();
    h.cli(&["stop"]);
    finish_coordinator(&h, json!({"actions":[{"do":"start"}]}));
    h.once();
    assert!(h.r.join("scratch/autopilot/stop").exists());
    assert_eq!(h.called("batch", "start"), 0);
}

#[test]
fn a_gap_smaller_than_one_batch_ends_the_goal_instead_of_holding() {
    // 297 of 300 planned: the remaining 3 cannot fill a batch, so the roadmap is
    // complete for this goal, with or without a scale-review note.
    let f = Fixture::new();
    fs::write(
        f.r.join("manifests/p01-test.tsv"),
        "x\thash\t1\tdate\n".repeat(36),
    )
    .unwrap();
    f.roadmap(Some("| b001 | 月次締め | 30 | 重点 | 内容 | 回避 | 受入済み b001 |\n| b002 | 四半期 | 31 | 重点 | 内容 | 回避 | |\n"));
    let path = f.r.join("progress/p01-test/roadmap.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        format!("{text}\n規模の見直し：残り 3 件のために組める仕事が尽きた\n"),
    )
    .unwrap();
    f.cli(&["once", "--target", "70"]);
    assert!(!f.holds().contains("規模の見直し"), "{}", f.holds());
    assert_eq!(f.called("batch", "start"), 1);
    // A large gap is still held for the coordinator.
    let g = Fixture::new();
    g.roadmap(Some("| b001 | 月次締め | 30 | 重点 | 内容 | 回避 | |\n"));
    let path = g.r.join("progress/p01-test/roadmap.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        format!("{text}\n規模の見直し：残り 70 件分の仕事が尽きた\n"),
    )
    .unwrap();
    g.cli(&["once", "--target", "100"]);
    assert!(g.holds().contains("規模の見直し"), "{}", g.holds());
}

#[test]
fn a_shortfall_under_one_batch_does_not_invalidate_a_roadmap_with_open_rows() {
    let f = Fixture::new();
    f.roadmap(Some("| b001 | 月次締め | 30 | 重点 | 内容 | 回避 | |\n| b002 | 四半期 | 35 | 重点 | 内容 | 回避 | |\n"));
    f.cli(&["once", "--target", "70"]);
    assert!(f.jobs().get("p01-roadmap").is_none(), "{:?}", f.jobs());
    assert_eq!(f.called("batch", "start"), 1);
}

#[test]
fn rows_of_a_running_batch_count_toward_the_goal() {
    let f = Fixture::new();
    f.roadmap(Some("| b001 | 月次 | 35 | 重点 | 内容 | 回避 | 進行中 b001 |\n| b002 | 四半期 | 30 | 重点 | 内容 | 回避 | |\n"));
    let path = f.r.join("progress/p01-test/roadmap.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        format!("{text}\n規模の見直し：残り 5 件のための行は足さない\n"),
    )
    .unwrap();
    f.batch("running", "", 0, 0);
    f.cli(&["once", "--target", "70"]);
    assert!(!f.holds().contains("規模の見直し"), "{}", f.holds());
}

#[test]
fn the_hold_limit_scales_with_the_number_of_personas() {
    let f = Fixture::new();
    for i in 2..=12 {
        fs::write(f.r.join(format!("personas/p{i:02}-test.md")), "# test").unwrap();
    }
    let rows: String = (1..=5)
        .map(|i| format!("| p{i:02}-test | b001 | 監査 hold | 2026-11-19 |\n"))
        .collect();
    fs::write(
        f.r.join("progress/holds.md"),
        format!("# 保留\n\n| persona | batch | 理由 | 日時 |\n|---|---|---|---|\n{rows}"),
    )
    .unwrap();
    let status = f.cli(&["status", "--target", "30"]);
    assert!(status.contains("止める条件: なし"), "{status}");
    let rows: String = (1..=6)
        .map(|i| format!("| p{i:02}-test | b001 | 監査 hold | 2026-11-19 |\n"))
        .collect();
    fs::write(
        f.r.join("progress/holds.md"),
        format!("# 保留\n\n| persona | batch | 理由 | 日時 |\n|---|---|---|---|\n{rows}"),
    )
    .unwrap();
    let status = f.cli(&["status", "--target", "30"]);
    assert!(status.contains("保留6件以上"), "{status}");
}

fn codex_usage(f: &Fixture, used: f64, resets_at: i64) -> PathBuf {
    let dir = f.r.join("scratch/codex-sessions/2026/11/19");
    fs::create_dir_all(&dir).unwrap();
    let line = json!({"timestamp":"2026-11-19T12:00:00.000Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":used,"window_minutes":10080,"resets_at":resets_at},"secondary":null}}});
    fs::write(
        dir.join("rollout-test.jsonl"),
        format!("{{\"timestamp\":\"2026-11-19T11:00:00.000Z\",\"type\":\"other\"}}\n{line}\n"),
    )
    .unwrap();
    f.r.join("scratch/codex-sessions")
}

#[test]
fn usage_stops_exit_the_loop_and_only_start_can_restart_it() {
    for percent in [95.0, 99.0] {
        let f = Fixture::new();
        codex_usage(&f, percent, 4_000_000_000);
        f.roadmap(None);
        f.job("autopilot-r2", "running");
        f.job("p01-roadmap", "running");
        f.cli(&["once", "--soft-limit", "95", "--hard-limit", "99"]);
        if percent == 95.0 {
            assert!(!f.r.join("scratch/autopilot/stop-now").exists());
            assert_eq!(f.called("codex-job", "stop"), 0);
            f.job("p01-roadmap", "done");
        } else {
            assert_eq!(f.jobs()["p01-roadmap"], "failed");
        }
        let mut child = f
            .command(&["run"])
            .env("AUTOPILOT_INTERVAL_SECONDS", "0.02")
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("loop still running at {percent}%: {:?}", f.jobs());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        good(&child.wait_with_output().unwrap());
        assert!(f.r.join("scratch/autopilot/stop-now").exists());
        f.job("autopilot-r2", "done");
        codex_usage(&f, 1.0, 4_000_000_000);
        let calls = f.calls();
        f.once();
        assert_eq!(f.calls(), calls);
        f.cli(&["start"]);
        assert!(!f.r.join("scratch/autopilot/stop-now").exists());
        assert_eq!(f.called("codex-job", "start"), 1);
    }
}

#[test]
fn soft_stop_survives_reset_until_explicit_start() {
    let mut f = Fixture::new();
    let sessions = codex_usage(&f, 92.0, 4_000_000_000);
    f.env.push((
        "AUTOPILOT_CODEX_SESSIONS".into(),
        sessions.to_string_lossy().into_owned(),
    ));
    f.cli(&["usage", "--stop-at", "90"]);
    f.roadmap(None);
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    let status = f.cli(&["status", "--target", "30"]);
    assert!(
        status.contains("利用枠") && status.contains("92"),
        "{status}"
    );
    // The reading expires, but the soft stop persists across loop restarts.
    codex_usage(&f, 95.0, 1_000);
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    assert!(f.cli(&["status"]).contains("安全停止中"));
    f.cli(&["usage", "--off"]);
    assert!(!f.r.join("scratch/autopilot/usage-stop").exists());
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    f.cli(&["start"]);
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
}

#[test]
fn the_next_stage_starts_when_every_persona_is_within_a_batch_of_its_goal() {
    let f = Fixture::new();
    fs::write(f.r.join("personas/p02-test.md"), "# test").unwrap();
    fs::create_dir_all(f.r.join("progress/p02-test")).unwrap();
    fs::write(
        f.r.join("manifests/p01-test.tsv"),
        "x\thash\t1\tdate\n".repeat(100),
    )
    .unwrap();
    fs::write(
        f.r.join("manifests/p02-test.tsv"),
        "x\thash\t1\tdate\n".repeat(60),
    )
    .unwrap();
    f.cli(&["next", "200"]);
    f.cli(&["once", "--target", "100"]);
    assert_eq!(f.state()["configuration"]["target"], 100);
    fs::write(
        f.r.join("manifests/p02-test.tsv"),
        "x\thash\t1\tdate\n".repeat(75),
    )
    .unwrap();
    f.cli(&["once", "--target", "100"]);
    assert_eq!(f.state()["configuration"]["target"], 200);
    assert!(!f.r.join("scratch/autopilot/next-target").exists());
    let log = fs::read_to_string(f.r.join("scratch/autopilot/log.tsv")).unwrap();
    assert!(log.contains("phase-advance"), "{log}");
    // Starting again without --target keeps the advanced target.
    f.cli(&["start"]);
    assert!(
        f.calls()
            .iter()
            .any(|c| c[0] == "codex-job" && c.iter().any(|a| a.contains("--target 200"))),
        "{:?}",
        f.calls()
    );
}

#[test]
fn clearing_the_next_stage_survives_a_running_loop_state() {
    let f = Fixture::new();
    fs::write(
        f.r.join("manifests/p01-test.tsv"),
        "x\thash\t1\tdate\n".repeat(100),
    )
    .unwrap();
    f.cli(&["next", "200"]);
    f.cli(&["next", "--clear"]);
    // A loop that started before the clear still holds the old value.
    f.save_state(&json!({"next_target": 200}));
    f.cli(&["once", "--target", "100"]);
    assert_eq!(f.state()["configuration"]["target"], 100);
    assert!(!f.cli(&["status"]).contains("次の段階"));
}

fn old_usage(f: &Fixture, used: f64) -> PathBuf {
    let dir = f.r.join("scratch/codex-sessions/2026/01/01");
    fs::create_dir_all(&dir).unwrap();
    let line = json!({"timestamp":"2026-01-01T00:00:00.000Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":used,"window_minutes":10080,"resets_at":4_000_000_000i64}}}});
    fs::write(dir.join("rollout-old.jsonl"), format!("{line}\n")).unwrap();
    f.r.join("scratch/codex-sessions")
}

#[test]
fn switching_the_codex_account_ignores_the_old_accounts_usage() {
    let f = Fixture::new();
    old_usage(&f, 95.0);
    f.cli(&["usage", "--stop-at", "90"]);
    f.roadmap(None);
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    // Logging in to another account rewrites auth.json next to the sessions.
    fs::write(f.r.join("scratch/auth.json"), "{}").unwrap();
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    assert!(f.cli(&["status"]).contains("安全停止中"));
    f.cli(&["start"]);
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
}

#[test]
fn a_recheck_ignores_usage_recorded_before_it() {
    let f = Fixture::new();
    old_usage(&f, 95.0);
    f.cli(&["usage", "--stop-at", "90"]);
    f.roadmap(None);
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    let out = f.cli(&["usage", "--recheck"]);
    assert!(out.contains("記録待ち"), "{out}");
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    assert!(f.cli(&["status"]).contains("安全停止中"));
    f.cli(&["start"]);
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
}

#[test]
fn sessions_started_under_the_old_login_are_ignored_even_when_they_write_later() {
    let f = Fixture::new();
    f.cli(&["usage", "--stop-at", "90"]);
    f.roadmap(None);
    fs::write(f.r.join("scratch/auth.json"), "{}").unwrap();
    let dir = f.r.join("scratch/codex-sessions/2026/11/19");
    fs::create_dir_all(&dir).unwrap();
    let limits = |at: &str, used: f64| json!({"timestamp":at,"type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":used,"window_minutes":10080,"resets_at":4_000_000_000i64}}}});
    // A session that began before the login change keeps reporting the old account.
    fs::write(
        dir.join("rollout-old.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"timestamp":"2026-01-01T00:00:00.000Z","type":"session_meta"}),
            limits("2031-01-01T00:00:00.000Z", 95.0)
        ),
    )
    .unwrap();
    fs::write(
        dir.join("rollout-new.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"timestamp":"2030-01-01T00:00:00.000Z","type":"session_meta"}),
            limits("2030-01-01T00:01:00.000Z", 1.0)
        ),
    )
    .unwrap();
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
    assert!(f.cli(&["usage"]).contains("週 1%"));
}

#[test]
fn an_account_switch_ends_the_usage_limit_wait_and_drops_old_readings() {
    let f = Fixture::new();
    f.roadmap(None);
    fs::write(f.r.join("scratch/auth.json"), "{}").unwrap();
    f.once();
    // The first account hit its limit: new Codex jobs wait.
    let mut state = f.state();
    state["limit_until"] = json!(4_000_000_000.0);
    f.save_state(&state);
    f.cli(&["usage", "--recheck"]);
    assert!(f.cli(&["status", "--target", "30"]).contains("利用上限"));
    // Logging in to another account resumes at once.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(f.r.join("scratch/auth.json"), "{\"other\":1}").unwrap();
    f.once();
    assert!(f.state()["limit_until"].as_f64().unwrap_or(0.0) < 1.0);
    assert!(!f.r.join("scratch/autopilot/usage-since").exists());
    let log = fs::read_to_string(f.r.join("scratch/autopilot/log.tsv")).unwrap();
    assert!(log.contains("account-switch"), "{log}");
    assert!(!f.cli(&["status", "--target", "30"]).contains("利用上限"));
}

#[test]
fn a_coordinator_merge_leaves_files_a_running_batch_is_editing() {
    let f = Fixture::new();
    hold_row(&f);
    f.once();
    let wt = f.r.join("scratch/autopilot/wt");
    // A running batch has an uncommitted edit in main.
    fs::write(f.r.join("prompts/roadmap.md"), "batch edit in progress").unwrap();
    fs::write(wt.join("prompts/roadmap.md"), "coordinator edit").unwrap();
    fs::write(wt.join("prompts/audit.md"), "audit instructions, stricter").unwrap();
    finish_coordinator(
        &f,
        json!({"actions":[{"do":"merge","message":"Tighten the audit"},{"do":"unhold","persona":"p01-test","batch":"b001"}]}),
    );
    f.once();
    assert_eq!(
        fs::read_to_string(f.r.join("prompts/audit.md")).unwrap(),
        "audit instructions, stricter"
    );
    assert_eq!(
        fs::read_to_string(f.r.join("prompts/roadmap.md")).unwrap(),
        "batch edit in progress"
    );
    let result = f.state()["coordinator"]["last_result"].to_string();
    assert!(
        result.contains("prompts/roadmap.md") && !result.contains("失敗"),
        "{result}"
    );
    assert!(!f.holds().contains("p01-test"), "{}", f.holds());
}

#[test]
fn sessions_without_a_reading_do_not_hide_the_latest_usage() {
    let f = Fixture::new();
    let dir = f.r.join("scratch/codex-sessions/2026/11/20");
    fs::create_dir_all(&dir).unwrap();
    let start = |i: usize| json!({"timestamp":format!("2026-11-20T06:{i:02}:00.000Z"),"type":"session_meta"});
    let limits = json!({"timestamp":"2026-11-20T06:00:30.000Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":100.0,"window_minutes":10080,"resets_at":4_000_000_000i64}}}});
    // Codex also reports a second limit kind without any window; it must not
    // replace the reading that has one.
    let empty = json!({"timestamp":"2026-11-20T06:00:40.000Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"limit_id":"premium","primary":null,"secondary":null}}});
    fs::write(
        dir.join("rollout-00.jsonl"),
        format!("{}\n{limits}\n{empty}\n", start(0)),
    )
    .unwrap();
    // Many later sessions failed at the limit before recording any usage.
    for i in 1..=15 {
        fs::write(
            dir.join(format!("rollout-{i:02}.jsonl")),
            format!("{}\n", start(i)),
        )
        .unwrap();
    }
    assert!(
        f.cli(&["usage"]).contains("週 100%"),
        "{}",
        f.cli(&["usage"])
    );
}

#[test]
fn a_recheck_after_a_reset_ticket_ends_the_usage_limit_wait() {
    let f = Fixture::new();
    f.roadmap(None);
    f.once();
    let mut state = f.state();
    state["limit_until"] = json!(4_000_000_000.0);
    f.save_state(&state);
    assert!(f.cli(&["status", "--target", "30"]).contains("利用上限"));
    std::thread::sleep(std::time::Duration::from_millis(1100));
    f.cli(&["usage", "--recheck"]);
    f.once();
    assert!(!f.cli(&["status", "--target", "30"]).contains("利用上限"));
}

#[test]
fn a_coordinator_unhold_uses_the_repaired_roadmap_after_a_failed_job() {
    let f = Fixture::new();
    f.once();
    f.job("p01-roadmap", "failed");
    f.once();
    f.job("p01-roadmap-r2", "failed");
    f.roadmap(None);
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    assert!(f.holds().contains("| roadmap |"));
    finish_coordinator(
        &f,
        json!({"actions":[{"do":"unhold","persona":"p01-test","batch":"roadmap"}]}),
    );
    f.once();
    assert!(!f.holds().contains("| roadmap |"));
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
}

#[test]
fn a_roadmap_usage_limit_waits_without_using_attempts_or_accepting_partial_output() {
    let f = Fixture::new();
    f.roadmap(Some(
        "| b001 | 月次締め | 30 | 重点 | 内容 | 回避 | 受入済み b001 |\n",
    ));
    let original = fs::read(f.r.join("progress/p01-test/roadmap.md")).unwrap();
    f.once();
    for _ in 0..3 {
        let job = f.state()["roadmaps"]["p01-test"]["job"]
            .as_str()
            .unwrap()
            .to_string();
        f.roadmap(None);
        limit_failure(&f, &job);
        f.once();
        assert!(f.cli(&["status"]).contains("利用上限"));
        assert_eq!(f.called("batch", "start"), 0);
        let until = f.state()["limit_until"].clone();
        f.once();
        assert_eq!(f.state()["limit_until"], until);
        expire_limit(&f);
        f.once();
        assert_ne!(f.state()["roadmaps"]["p01-test"]["job"], json!(job));
        let retry = f.state()["roadmaps"]["p01-test"]["job"]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(
            fs::read(f.r.join(format!("scratch/autopilot/jobs/{retry}/previous.md"))).unwrap(),
            original
        );
        assert_eq!(f.state()["roadmaps"]["p01-test"]["attempts"], 1);
    }
    assert!(!f.holds().contains("| roadmap |"));
}

#[test]
fn accepted_short_reproduction_does_not_block_the_next_roadmap_row() {
    let f = Fixture::new();
    f.roadmap(Some(
        "| b001 | 予算14件の再制作 | 14 | 旧予算 | 修正表 | 重複 | 受入済み b015 |\n| b002 | 次の仕事 | 30 | 調査 | 台帳 | 重複 | |\n",
    ));
    fs::write(
        f.r.join("progress/batches.tsv"),
        "persona\tbatch\tplanned\tstatus\np01-test\tb015\t14\taccepted\n",
    )
    .unwrap();
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
}

#[test]
fn a_short_roadmap_row_needs_the_prefix_or_a_matching_accepted_reproduction() {
    for (scope, state, count) in [
        ("予算14件の再制作", "", "14"),
        ("予算14件の再制作", "進行中 b015", "14"),
        ("予算14件の再制作", "受入済み b015", "13"),
        ("予算14件の再制作", "受入済み b016", "14"),
        ("通常の予算", "受入済み b015", "14"),
    ] {
        let f = Fixture::new();
        f.roadmap(Some(&format!(
            "| b001 | {scope} | 14 | 旧予算 | 修正表 | 重複 | {state} |\n| b002 | 次の仕事 | 30 | 調査 | 台帳 | 重複 | |\n"
        )));
        fs::write(
            f.r.join("progress/batches.tsv"),
            format!("persona\tbatch\tplanned\tstatus\np01-test\tb015\t{count}\taccepted\n"),
        )
        .unwrap();
        f.once();
        assert!(
            f.jobs().get("p01-roadmap").is_some(),
            "{scope} {state} {count}"
        );
    }
}

#[test]
fn a_pause_stops_the_loop_until_start_and_a_reserved_pause_outlives_the_reset() {
    let f = Fixture::new();
    f.roadmap(None);
    f.cli(&["pause"]);
    f.once();
    assert_eq!(f.called("batch", "start"), 0);
    let status = f.cli(&["status", "--target", "30"]);
    assert!(status.contains("一時停止"), "{status}");
    f.cli(&["start"]);
    assert!(!f.r.join("scratch/autopilot/pause").exists());
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
    // Reserved at a usage: the loop pauses itself when the usage is reached,
    // and the pause stays after the window resets.
    let mut g = Fixture::new();
    let sessions = codex_usage(&g, 50.0, 4_000_000_000);
    g.env.push((
        "AUTOPILOT_CODEX_SESSIONS".into(),
        sessions.to_string_lossy().into_owned(),
    ));
    g.roadmap(None);
    g.cli(&["pause", "--at-usage", "90"]);
    g.once();
    let log = fs::read_to_string(g.r.join("scratch/autopilot/log.tsv")).unwrap_or_default();
    assert_eq!(g.called("batch", "start"), 1, "{log}");
    assert!(!g.r.join("scratch/autopilot/pause").exists());
    codex_usage(&g, 100.0, 4_000_000_000);
    g.once();
    assert!(g.r.join("scratch/autopilot/pause").exists());
    codex_usage(&g, 2.0, 1_000);
    g.once();
    assert!(g.r.join("scratch/autopilot/pause").exists());
    let log = fs::read_to_string(g.r.join("scratch/autopilot/log.tsv")).unwrap();
    assert!(log.contains("pause"), "{log}");
}

#[test]
fn the_force_stop_line_cuts_off_running_jobs_and_their_redo_is_not_a_failure() {
    let mut f = Fixture::new();
    let sessions = codex_usage(&f, 50.0, 4_000_000_000);
    f.env.push((
        "AUTOPILOT_CODEX_SESSIONS".into(),
        sessions.to_string_lossy().into_owned(),
    ));
    f.cli(&["usage", "--stop-at", "80", "--kill-at", "95"]);
    f.roadmap(None);
    f.once();
    assert_eq!(f.called("batch", "start"), 1);
    f.job("p01-b001", "running");
    // Past the safe line only: nothing is cut off.
    codex_usage(&f, 85.0, 4_000_000_000);
    f.once();
    assert_eq!(f.called("codex-job", "stop"), 0);
    // The force line: the running job is cut off and the autopilot pauses.
    codex_usage(&f, 96.0, 4_000_000_000);
    f.once();
    assert!(f.calls().contains(&vec![
        "codex-job".into(),
        "stop".into(),
        "personaCorpus".into(),
        "p01-b001".into()
    ]));
    assert!(f.r.join("scratch/autopilot/pause").exists());
    let log = fs::read_to_string(f.r.join("scratch/autopilot/log.tsv")).unwrap();
    assert!(log.contains("force-stop"), "{log}");
    // After the reset and `start`, the cut-off batch is redone without counting
    // a failure.
    f.job("p01-b001", "failed");
    codex_usage(&f, 1.0, 4_000_000_000);
    f.cli(&["start"]);
    f.once();
    assert_eq!(f.called("batch", "resume"), 1);
    assert!(
        f.holds().is_empty() || !f.holds().contains("p01"),
        "{}",
        f.holds()
    );
    assert_eq!(
        f.state()["batches"]["p01-test/b001"]["resumes"]
            .as_i64()
            .unwrap_or(0),
        0
    );
}
#[test]
fn a_cut_off_batch_that_was_redone_before_is_redone_again_not_held() {
    let mut f = Fixture::new();
    let sessions = codex_usage(&f, 50.0, 4_000_000_000);
    f.env.push((
        "AUTOPILOT_CODEX_SESSIONS".into(),
        sessions.to_string_lossy().into_owned(),
    ));
    f.cli(&["usage", "--kill-at", "95"]);
    f.roadmap(None);
    f.once();
    // A real failure: the batch is redone once.
    f.job("p01-b001", "failed");
    f.once();
    assert_eq!(f.called("batch", "resume"), 1);
    assert_eq!(
        f.state()["batches"]["p01-test/b001"]["resumes"].as_i64(),
        Some(1)
    );
    // The redo is cut off by the force line.
    f.job("p01-b001-r2", "running");
    codex_usage(&f, 96.0, 4_000_000_000);
    f.once();
    assert!(f.r.join("scratch/autopilot/pause").exists());
    // After `start`, the cut-off redo is not a second failure: it is redone, not held.
    f.job("p01-b001-r2", "failed");
    codex_usage(&f, 1.0, 4_000_000_000);
    f.cli(&["start"]);
    f.once();
    assert!(!f.holds().contains("p01"), "{}", f.holds());
    assert_eq!(f.called("batch", "resume"), 2);
}

#[test]
fn start_limits_are_shared_and_invalid_updates_do_not_launch() {
    let f = Fixture::new();
    f.cli(&[
        "start",
        "--soft-limit",
        "95",
        "--hard-limit",
        "99",
        "--max-parallel",
        "8",
    ]);
    let status = f.cli(&["status"]);
    assert!(status.contains("95% 以上") && status.contains("99% 以上"));
    assert!(status.contains("並列上限: 8"), "{status}");
    for args in [
        ["--soft-limit", "99"],
        ["--max-parallel", "0"],
        ["--hard-limit", "101"],
    ] {
        assert!(
            !f.command(&["start", args[0], args[1]])
                .status()
                .unwrap()
                .success()
        );
    }
    assert!(f.cli(&["status"]).contains("並列上限: 8"));
    assert_eq!(f.called("codex-job", "start"), 1);
    f.cli(&["limits", "--min-memory-mib", "999999999"]);
    assert!(f.cli(&["status"]).contains("メモリ不足"));
    f.cli(&["limits", "--reset"]);
    assert!(!f.cli(&["status"]).contains("メモリ不足"));
}

#[test]
fn failed_coordinator_does_not_apply_actions() {
    let f = Fixture::new();
    hold_row(&f);
    f.once();
    let job = finish_coordinator(
        &f,
        json!({"actions":[{"do":"unhold","persona":P,"batch":"b001"}]}),
    );
    f.job(&job, "failed");
    f.once();
    assert!(f.holds().contains("| b001 |"));
    assert!(
        f.r.join(format!("scratch/autopilot/jobs/{job}/actions.json"))
            .exists()
    );
}

#[test]
fn vanished_sessions_do_not_consume_retry_attempts() {
    let f = Fixture::new();
    f.roadmap(None);
    f.once();
    f.job("p01-b001", "failed");
    f.once();
    f.job("p01-b001-r2", "vanished");
    f.once();
    assert_eq!(f.called("batch", "resume"), 2);
    assert_eq!(f.state()["batches"]["p01-test/b001"]["resumes"], 1);

    for kind in ["audit", "roadmap", "coordinator"] {
        let f = Fixture::new();
        match kind {
            "audit" => f.done(),
            "coordinator" => hold_row(&f),
            _ => {}
        }
        f.once();
        let record = |state: Value| match kind {
            "audit" => state["batches"]["p01-test/b001"]["audit"].clone(),
            "roadmap" => state["roadmaps"][P].clone(),
            _ => state["coordinator"].clone(),
        };
        for _ in 0..4 {
            let old = record(f.state());
            let job = old["job"].as_str().unwrap();
            f.job(job, "vanished");
            f.once();
            f.once();
            let new = record(f.state());
            assert_ne!(new["job"], old["job"], "{kind}");
            assert_eq!(new["attempts"], old["attempts"], "{kind}");
        }
    }
}

#[test]
fn review2_removing_a_hold_retries_the_batch_or_audit() {
    for kind in ["batch", "audit", "roadmap"] {
        let f = Fixture::new();
        match kind {
            "batch" => {
                f.roadmap(None);
                f.once();
                f.job("p01-b001", "failed");
                f.once();
                f.job("p01-b001-r2", "failed");
            }
            "audit" => {
                f.done();
                f.once();
                f.audit("hold", "[]");
            }
            _ => {
                f.once();
                f.job("p01-roadmap", "failed");
                f.once();
                f.job("p01-roadmap-r2", "failed");
            }
        }
        f.once();
        assert!(f.holds().contains(P), "{kind}");
        fs::remove_file(f.r.join("progress/holds.md")).unwrap();
        if kind == "roadmap" {
            f.roadmap(None);
        }
        f.once();
        assert!(!f.holds().contains(P), "{kind}: {}", f.holds());
        match kind {
            "batch" => assert_eq!(f.jobs()["p01-b001-r3"], "running"),
            "audit" => assert_eq!(f.jobs()["p01-b001-audit-r2"], "running"),
            _ => assert_eq!(f.called("batch", "start"), 1),
        }
    }
}

#[test]
fn force_stop_closes_admission_before_enumerating_and_continues_after_a_job_finishes() {
    let f = Fixture::new();
    f.job("p01-b001", "running");
    f.job("p01-b002", "running");
    fs::write(f.r.join("finish-during-stop"), "p01-b001").unwrap();
    fs::write(f.r.join("launch-during-status"), "").unwrap();
    f.cli(&["pause", "--kill"]);
    assert_eq!(f.jobs()["p01-b001"], "done");
    assert_eq!(f.jobs()["p01-b002"], "failed");
    assert!(f.jobs().get("p01-b003").is_none());
    assert!(f.r.join("scratch/autopilot/stop-now").exists());
}

#[test]
fn soft_stop_waits_for_an_audit_cooldown_and_accepts() {
    let f = Fixture::new();
    f.done();
    f.once();
    limit_failure(&f, "p01-b001-audit");
    f.job("p01-roadmap", "done");
    fs::write(f.r.join("scratch/autopilot/soft-stop"), "draining").unwrap();
    f.once();
    assert!(
        !f.r.join("scratch/autopilot/stop-now").exists(),
        "the audit is waiting to retry"
    );
    expire_limit(&f);
    f.once();
    f.audit("accept", "[]");
    f.job("p01-b001-audit-r2", "done");
    f.once();
    assert_eq!(f.called("batch", "accept"), 1);
    if let Some(job) = f.state()["coordinator"]["job"].as_str() {
        f.job(job, "done");
    }
    checks(&f, &[("b001", "一致")]);
    f.once();
    assert!(f.r.join("scratch/autopilot/stop-now").exists());
}

#[test]
fn push_holds_when_a_personal_commit_precedes_an_autopilot_commit() {
    let f = Fixture::new();
    let remote = f.git(&["rev-parse", "origin/main"]);
    f.git(&["commit", "--allow-empty", "-qm", "Personal work"]);
    let personal = f.git(&["rev-parse", "HEAD"]);
    f.done();
    f.once();
    f.audit("accept", "[]");
    f.once();
    assert_eq!(f.git(&["rev-parse", "origin/main"]), remote);
    assert!(f.cli(&["status"]).contains("自動運転の管理外"));
    f.git(&[
        "push",
        "-q",
        "origin",
        &format!("{}:refs/heads/main", personal.trim()),
    ]);
    f.once();
    assert_eq!(
        f.git(&["rev-parse", "origin/main"]),
        f.git(&["rev-parse", "HEAD"])
    );
    assert!(!f.cli(&["status"]).contains("自動運転の管理外"));
}

#[test]
fn cut_off_coordinator_reuses_the_users_answer() {
    let f = Fixture::new();
    hold_row(&f);
    f.once();
    finish_coordinator(
        &f,
        json!({"actions":[{"do":"ask","item":"hold:p01-test/b001","question":"続けますか"}]}),
    );
    f.once();
    f.cli(&["answer", "hold:p01-test/b001", "続ける"]);
    f.once();
    let first = f.state()["coordinator"]["job"]
        .as_str()
        .unwrap()
        .to_string();
    f.cli(&["pause", "--kill"]);
    f.cli(&["start"]);
    f.once();
    let second = f.state()["coordinator"]["job"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(first, second);
    assert_eq!(
        brief_context(&f, &second)["answers"]["hold:p01-test/b001"],
        "続ける"
    );
}

#[test]
fn ordinary_production_exit_ignores_quota_words_in_state() {
    let f = Fixture::new();
    f.batch("failed", "利用上限", 0, 0);
    f.job("p01-b001", "failed");
    f.once();
    assert_eq!(f.called("batch", "resume"), 1);
}

#[test]
fn usage_recheck_releases_batch_cooldown() {
    let f = Fixture::new();
    f.batch("failed", "Codex stopped", 0, 0);
    f.job("p01-b001", "quota-exit");
    f.once();
    assert_eq!(f.called("batch", "resume"), 0);
    f.cli(&["usage", "--recheck"]);
    f.once();
    assert_eq!(f.called("batch", "resume"), 1);
}

#[test]
fn soft_stop_waits_for_an_acceptance_deferred_by_a_persona_lock() {
    let f = Fixture::new();
    f.done();
    f.once();
    f.job("p01-roadmap", "done");
    f.audit("accept", "[]");
    let busy = f.r.join("persona-busy");
    fs::write(&busy, "").unwrap();
    fs::write(f.r.join("scratch/autopilot/soft-stop"), "draining").unwrap();
    f.once();
    assert!(!f.holds().contains(P));
    assert!(!f.r.join("scratch/autopilot/stop-now").exists());
    fs::remove_file(busy).unwrap();
    checks(&f, &[("b001", "一致")]);
    f.once();
    assert_eq!(f.called("batch", "accept"), 2);
    assert!(f.r.join("scratch/autopilot/stop-now").exists());
}

#[test]
fn review2_reports_untracked_commits_before_the_first_accept() {
    let f = Fixture::new();
    f.git(&["commit", "--allow-empty", "-qm", "Personal work"]);
    let personal = f.git(&["rev-parse", "HEAD"]);
    f.once();
    let status = f.cli(&["status"]);
    assert!(status.lines().any(|line| line.contains("push 保留")
        && line.contains("自動運転の管理外")
        && line.contains(personal.trim())
        && line.contains("統括が送信範囲を確認し、承認済みの先端まで手動で origin/main に push")));
    f.git(&["push", "-q", f.remote.to_str().unwrap(), "main"]);
    assert_ne!(
        f.git(&["rev-parse", "origin/main"]),
        f.git(&["rev-parse", "HEAD"])
    );
    f.once();
    assert!(!f.cli(&["status"]).contains("push 保留"));
}

#[test]
fn review2_deferred_coordinator_finish_resumes_after_completed_actions() {
    for action in ["accept", "discard"] {
        let f = Fixture::new();
        hold_row(&f);
        f.done();
        f.once();
        let job = finish_coordinator(
            &f,
            json!({"actions":[
                {"do":"ask","item":"test","question":"recorded once"},
                {"do":action,"persona":P,"batch":"b001","drop":["ok.txt"],"reason":"test"},
                {"do":"unhold","persona":P,"batch":"b001"},
            ]}),
        );
        let busy = f.r.join("persona-busy");
        fs::write(&busy, "").unwrap();
        fs::write(f.r.join("scratch/autopilot/soft-stop"), "draining").unwrap();
        f.once();
        assert!(!f.r.join("scratch/autopilot/stop-now").exists());
        assert_eq!(f.state()["coordinator"]["applied"], false);
        assert_eq!(f.state()["coordinator"]["job"], job);
        assert!(f.holds().contains("| b001 |"));
        fs::write(f.r.join("scratch/autopilot/stop"), "user").unwrap();
        fs::remove_file(busy).unwrap();
        f.once();
        assert_eq!(f.called("batch", action), 2);
        assert!(!f.holds().contains("| b001 |"));
        assert_eq!(
            fs::read_to_string(f.r.join("scratch/autopilot/log.tsv"))
                .unwrap()
                .lines()
                .filter(|line| line.contains("coordinator-ask"))
                .count(),
            1
        );
    }
}

#[test]
fn review2_status_lists_accepted_batches_missing_from_head() {
    let f = Fixture::new();
    let path = f.r.join("progress/batches.tsv");
    fs::write(
        &path,
        format!("persona\tbatch\tstatus\n{P}\tb001\taccepted\n"),
    )
    .unwrap();
    f.git(&["add", "progress/batches.tsv"]);
    f.git(&["commit", "-qm", "Accept recorded batch"]);
    fs::OpenOptions::new()
        .append(true)
        .open(path)
        .unwrap()
        .write_all(format!("{P}\tb002\taccepted\n").as_bytes())
        .unwrap();
    let head = f.git(&["rev-parse", "HEAD"]);
    let ledger = fs::read(f.r.join("progress/batches.tsv")).unwrap();
    let status = f.cli(&["status"]);
    assert_eq!(f.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(fs::read(f.r.join("progress/batches.tsv")).unwrap(), ledger);
    assert!(
        status
            .lines()
            .any(|line| line.contains("受入 commit") && line.contains("p01-test/b002"))
    );
    assert!(
        !status
            .lines()
            .any(|line| line.contains("受入 commit") && line.contains("p01-test/b001"))
    );
}

#[test]
fn review2_ordinary_rate_limit_log_does_not_refund_auxiliary_attempts() {
    for kind in ["roadmap", "audit", "coordinator"] {
        let f = Fixture::new();
        match kind {
            "audit" => f.done(),
            "coordinator" => hold_row(&f),
            _ => {}
        }
        f.once();
        let state = f.state();
        let name = match kind {
            "roadmap" => "p01-roadmap",
            "audit" => "p01-b001-audit",
            _ => state["coordinator"]["job"].as_str().unwrap(),
        };
        let dir = f.r.join(format!("ops/jobs/personaCorpus/{name}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("log"),
            "ERROR: could not validate the rate limit documentation\n",
        )
        .unwrap();
        f.job(name, "failed");
        f.once();
        assert!(!f.cli(&["status"]).contains("利用上限（30 分"), "{kind}");
        match kind {
            "roadmap" => assert_eq!(f.state()["roadmaps"][P]["attempts"], 2),
            "audit" => assert_eq!(
                f.state()["batches"]["p01-test/b001"]["audit"]["attempts"],
                2
            ),
            _ => assert_eq!(
                f.state()["coordinator"]["attempts"]["hold:p01-test/b001"],
                2
            ),
        }
    }
}

#[test]
fn review2_push_hold_releases_failure_gate_and_drains_acceptance() {
    let f = Fixture::new();
    f.done();
    f.once();
    f.job("p01-roadmap", "done");
    f.audit("accept", "[]");
    f.git(&["commit", "--allow-empty", "-qm", "Personal work"]);
    let mut state = f.state();
    state["push_pending"] = json!(true);
    state["push_failures"] = json!(3);
    f.save_state(&state);
    fs::write(f.r.join("scratch/autopilot/soft-stop"), "draining").unwrap();
    checks(&f, &[("b001", "一致")]);
    f.once();
    assert_eq!(f.state()["push_failures"], 0);
    assert_eq!(f.called("batch", "accept"), 1);
    assert!(f.r.join("scratch/autopilot/stop-now").exists());
}

#[test]
fn review2_coordinator_retains_answer_after_invalid_or_failed_actions() {
    for failure in ["missing", "malformed", "operation"] {
        let f = Fixture::new();
        hold_row(&f);
        f.once();
        let item = "hold:p01-test/b001";
        finish_coordinator(
            &f,
            json!({"actions":[{"do":"ask","item":item,"question":"続けますか"}]}),
        );
        f.once();
        f.cli(&["answer", item, "続ける"]);
        f.once();
        let job = finish_coordinator(&f, json!({"actions":[{"do":"invalid"}]}));
        let path =
            f.r.join(format!("scratch/autopilot/jobs/{job}/actions.json"));
        match failure {
            "missing" => fs::remove_file(&path).unwrap(),
            "malformed" => fs::write(&path, "{}").unwrap(),
            _ => {}
        }
        f.once();
        let next = f.state()["coordinator"]["job"]
            .as_str()
            .unwrap()
            .to_string();
        assert_ne!(next, job);
        assert_eq!(
            brief_context(&f, &next)["answers"][item],
            "続ける",
            "{failure}"
        );
        finish_coordinator(
            &f,
            json!({"actions":[{"do":"unhold","persona":P,"batch":"b001"}]}),
        );
        f.once();
        assert!(!f.holds().contains("| b001 |"));
        assert!(f.state()["coordinator"]["answers"][item].is_null());
    }
}

#[test]
fn review2_unknown_jobs_are_not_replaced_and_other_jobs_can_be_stopped() {
    let f = Fixture::new();
    f.done();
    f.once();
    f.job("p01-b001-audit", "unknown");
    f.job("p01-roadmap", "unknown");
    f.once();
    assert!(
        !f.jobs()
            .as_object()
            .unwrap()
            .keys()
            .any(|job| job.ends_with("-r2"))
    );
    assert!(!f.holds().contains(P));
    f.job("p01-b002", "running");
    f.cli(&["pause", "--kill"]);
    assert_eq!(f.jobs()["p01-b002"], "failed");
}

#[test]
fn failed_or_timed_out_fetch_leaves_records_unlocked_and_acceptance_running() {
    for mode in ["fail", "stall"] {
        let f = Fixture::new();
        f.done();
        f.once();
        f.audit("accept", "[]");
        f.git(&["commit", "--allow-empty", "-qm", "Personal work"]);
        let fake_bin = f.r.join("scratch/test-bin");
        fs::create_dir(&fake_bin).unwrap();
        let git = fake_bin.join("git");
        fs::write(
            &git,
            r#"#!/bin/sh
if [ "$1" = fetch ]; then
    echo fetch >>fetch-calls
    flock -n scratch/.locks/records.lock true && touch fetch-unlocked
    if [ "$FETCH_MODE" = stall ]; then exec sleep 4; fi
    exit 1
fi
exec /usr/bin/git "$@"
"#,
        )
        .unwrap();
        fs::set_permissions(git, fs::Permissions::from_mode(0o755)).unwrap();
        let timeout = fake_bin.join("timeout");
        fs::write(
            &timeout,
            r#"#!/bin/sh
case "$1" in --kill-after=*) shift ;; *) exit 2 ;; esac
shift
exec /usr/bin/timeout --kill-after=1s 0.2s "$@"
"#,
        )
        .unwrap();
        fs::set_permissions(timeout, fs::Permissions::from_mode(0o755)).unwrap();
        let path = std::env::join_paths(
            std::iter::once(fake_bin)
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
        )
        .unwrap();
        let start = Instant::now();
        let output = f
            .command(&["once", "--target", "30"])
            .env("PATH", path)
            .env("FETCH_MODE", mode)
            .output()
            .unwrap();
        good(&output);
        assert!(start.elapsed() < Duration::from_secs(4), "{mode}");
        assert!(f.r.join("fetch-unlocked").exists(), "{mode}");
        assert_eq!(
            fs::read_to_string(f.r.join("fetch-calls")).unwrap(),
            "fetch\n"
        );
        assert_eq!(f.called("batch", "accept"), 1);
        assert_eq!(f.state()["push_failures"], 0);
        let exit = if mode == "stall" { 124 } else { 1 };
        let log = fs::read_to_string(f.r.join("scratch/autopilot/log.tsv")).unwrap();
        assert!(log.contains(&format!("git fetch exit {exit}\n")), "{log}");
        assert!(f.called("codex-job", "status") >= 2);
        f.once();
        assert!(f.cli(&["status"]).contains("push 保留"));
    }
}

#[test]
fn coordinator_consumes_only_answers_for_resolved_items() {
    for actions in [
        json!([]),
        json!([{"do":"unhold","persona":P,"batch":"roadmap"}]),
    ] {
        let f = Fixture::new();
        hold_row(&f);
        let mut holds = fs::OpenOptions::new()
            .append(true)
            .open(f.r.join("progress/holds.md"))
            .unwrap();
        writeln!(holds, "| {P} | roadmap | 保留 | 2026-11-18 |").unwrap();
        f.once();
        let item = "hold:p01-test/b001";
        let other = "hold:p01-test/roadmap";
        f.cli(&["answer", item, "続ける"]);
        f.cli(&["answer", other, "解除する"]);
        finish_coordinator(&f, json!({"actions":[]}));
        f.once();
        finish_coordinator(&f, json!({"actions":actions}));
        f.once();
        assert_eq!(f.state()["coordinator"]["answers"][item], "続ける");
        if actions.as_array().unwrap().is_empty() {
            assert_eq!(f.state()["coordinator"]["answers"][other], "解除する");
        } else {
            assert!(f.state()["coordinator"]["answers"][other].is_null());
        }
    }
}

#[test]
fn timed_out_push_releases_records_and_retries_next_round() {
    let f = Fixture::new();
    f.git(&["commit", "--allow-empty", "-qm", "Autopilot commit"]);
    let head = f.git(&["rev-parse", "HEAD"]);
    f.once();
    let mut state = f.state();
    state["push_commits"] = json!([head.trim()]);
    f.save_state(&state);

    let fake_bin = f.r.join("scratch/push-test-bin");
    fs::create_dir(&fake_bin).unwrap();
    for (name, script) in [
        (
            "git",
            r#"#!/bin/sh
if [ "$1" = push ]; then
    flock -n scratch/.locks/records.lock true && touch push-unlocked
    exec sleep 4
fi
exec /usr/bin/git "$@"
"#,
        ),
        (
            "timeout",
            r#"#!/bin/sh
if [ "$3" = git ] && [ "$4" = push ]; then
    [ "$1" = --kill-after=10s ] && [ "$2" = 20m ] || exit 2
    shift 2
    exec /usr/bin/timeout --kill-after=1s 0.2s "$@"
fi
exec /usr/bin/timeout "$@"
"#,
        ),
    ] {
        let executable = fake_bin.join(name);
        fs::write(&executable, script).unwrap();
        fs::set_permissions(executable, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = std::env::join_paths(
        std::iter::once(fake_bin).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let start = Instant::now();
    good(
        &f.command(&["once", "--target", "30"])
            .env("PATH", path)
            .output()
            .unwrap(),
    );
    assert!(start.elapsed() < Duration::from_secs(3));
    assert!(f.r.join("push-unlocked").exists());
    assert_eq!(f.state()["push_failures"], 1);
    assert_eq!(f.state()["push_pending"], true);
    assert_ne!(f.git(&["rev-parse", "origin/main"]), head);

    f.once();
    assert_eq!(f.git(&["rev-parse", "origin/main"]), head);
    assert_eq!(f.state()["push_failures"], 0);
    assert_eq!(f.state()["push_pending"], false);
}

#[test]
fn manually_released_roadmap_hold_restarts_attempts_after_invalid_output() {
    let f = Fixture::new();
    f.once();
    f.job("p01-roadmap", "done");
    f.once();
    f.job("p01-roadmap-r2", "done");
    f.once();
    assert!(f.holds().contains("| roadmap |"));
    assert_eq!(f.state()["roadmaps"][P]["attempts"], 2);

    let holds = f
        .holds()
        .lines()
        .filter(|line| !line.contains("| roadmap |"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    fs::write(f.r.join("progress/holds.md"), holds).unwrap();
    f.once();
    assert_eq!(f.jobs()["p01-roadmap-r3"], "running");
    assert_eq!(f.state()["roadmaps"][P]["attempts"], 1);
    assert!(!f.holds().contains("| roadmap |"));

    f.job("p01-roadmap-r3", "done");
    f.once();
    assert_eq!(f.jobs()["p01-roadmap-r4"], "running");
    f.job("p01-roadmap-r4", "done");
    f.once();
    assert!(f.holds().contains("| roadmap |"));
    assert_eq!(f.state()["roadmaps"][P]["attempts"], 2);
}
