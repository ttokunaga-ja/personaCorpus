mod batch_support;
use batch_support::*;
use serde_json::{Value, json};
use std::{fs, path::Path};
fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).into()
}
fn count_files(p: &Path) -> usize {
    walkdir::WalkDir::new(p)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .count()
}
#[test]
fn happy_models_dates_and_complete_report() {
    let f = Fixture::new();
    f.run("ok", true);
    let s = f.state();
    assert_eq!(s["status"], "done");
    assert_eq!(s["count"], 2);
    assert_eq!(
        f.calls(),
        json!({"templates":1,"templates-review":1,"plan":1,"draft":1,"draft-review":1,"build":1,"build-review":1})
    );
    assert!(f.scratch().join("review-r0.tsv").exists());
    let argv = f.lines("argv.jsonl");
    let models: Vec<_> = argv
        .iter()
        .map(|a| {
            let a = a.as_array().unwrap();
            a[a.iter().position(|v| v == "-m").unwrap() + 1].clone()
        })
        .collect();
    assert_eq!(
        models,
        json!([
            "gpt-6.2-sol",
            "gpt-6.2-sol",
            "gpt-6.2-sol",
            "gpt-6.1-terra",
            "gpt-6.2-sol",
            "gpt-6.1-terra",
            "gpt-6.2-sol"
        ])
        .as_array()
        .unwrap()
        .clone()
    );
    assert_eq!(
        filetime::FileTime::from_last_modification_time(&fs::metadata(f.artifact(FIRST)).unwrap())
            .unix_seconds(),
        1772766000
    );
    let report = read(&f.root.join(format!("progress/{P}/b001.result.md")));
    for t in ["原稿", "成形", "原稿の所要時間：", "成形の所要時間："] {
        assert!(report.contains(t));
    }
}
#[test]
fn producer_override_and_medium_workspace_flags() {
    let f = Fixture::new();
    f.cli(
        &["run", "p01", "b001", "--producer", "gpt-6.2-sol"],
        "ok",
        true,
    );
    for args in f.lines("argv.jsonl") {
        let a = args.as_array().unwrap();
        assert_eq!(
            a[a.iter().position(|v| v == "-m").unwrap() + 1],
            "gpt-6.2-sol"
        );
        assert!(a.contains(&json!("model_reasoning_effort=\"medium\"")));
        assert!(a.contains(&json!("workspace-write")));
        assert_eq!(a.last().unwrap(), "-");
    }
}
#[test]
fn plan_only_resumes_without_replanning() {
    let f = Fixture::new();
    f.planned();
    assert_eq!(count_files(&f.root.join(format!("people/{P}"))), 0);
    f.run("ok", true);
    assert_eq!(f.calls()["plan"], 1);
}
#[test]
fn invalid_plan_retried_once_and_stops() {
    let f = Fixture::new();
    f.run("badplan", true);
    assert_eq!(f.calls()["plan"], 2);
    let f = Fixture::new();
    f.run("badplan-always", false);
    assert_eq!(f.state()["stage"], "plan");
    assert_eq!(f.calls()["plan"], 2);
}
#[test]
fn plan_dates_to_the_minute_are_accepted() {
    let f = Fixture::new();
    f.planned();
    let plan = read(&f.plan());
    assert!(plan.contains(" | 2026-03-06 | "));
    f.reset_scratch();
    write(
        &f.root.join("fixture-plan.md"),
        plan.replacen(" | 2026-03-06 | ", " | 2026-03-06 18:42 | ", 1),
    );
    f.run("ok", true);
    let state = f.state();
    assert!(!string(&state["reason"]).contains("premature"), "{state}");
    assert_ne!(state["stage"], "plan", "{state}");
}
#[test]
fn plan_path_date_method_and_existing_file_guards() {
    for (old, new) in [
        (FIRST, "../外.txt"),
        (FIRST, "Documents//連絡.txt"),
        (FIRST, SECOND),
        (FIRST, "Documents/.隠し.txt"),
        (FIRST, "Documents/full.txt"),
        (FIRST, "Documents/batch.txt"),
        ("2026-03-06", "2027-03-06"),
        (FIRST, "Documents/記録.docx"),
        (" | text | ", " | 不明 | "),
    ] {
        let f = Fixture::new();
        f.planned();
        let original = read(&f.plan());
        f.reset_scratch();
        write(&f.root.join("fixture-plan.md"), original.replace(old, new));
        f.run("ok", false);
        assert_eq!(f.state()["stage"], "plan");
    }
    let f = Fixture::new();
    f.planned();
    let plan = read(&f.plan());
    f.reset_scratch();
    write(&f.root.join("fixture-plan.md"), plan);
    write(&f.artifact(FIRST), "既存");
    f.run("ok", false);
    assert!(string(&f.state()["reason"]).contains("既存"));
}
#[test]
fn plan_checks_name_length_date_prefix_and_duplicate_day() {
    for (path, reason) in [
        (
            format!("Documents/{}.txt", "あ".repeat(41)),
            "名前が長すぎる",
        ),
        ("Documents/Mar 6 agenda.txt".into(), "日付の形"),
        (
            "Documents/2026-03-06/0306_agenda.txt".into(),
            "日付のフォルダ",
        ),
        ("Documents/0306_agenda.txt".into(), ""),
    ] {
        let f = Fixture::new();
        f.planned();
        let original = read(&f.plan());
        f.reset_scratch();
        let persona = f.root.join(format!("personas/{P}.md"));
        write(
            &persona,
            read(&persona).replace("timezone:", "date_prefix: MMDD_\ntimezone:"),
        );
        write(
            &f.root.join("fixture-plan.md"),
            original.replace(FIRST, &path),
        );
        f.cli(
            &["run", "p01", "b001", "--plan-only"],
            "ok",
            reason.is_empty(),
        );
        if reason.is_empty() {
            assert_eq!(f.rows()[0]["パス"], path);
        } else {
            let state = f.state();
            assert!(string(&state["reason"]).contains(reason), "{state}");
        }
    }
}
#[test]
fn machine_and_review_rejections_retry_only_failed_rows() {
    for (mode, stage) in [
        ("machine-once", "draft"),
        ("draft-reject-once", "draft"),
        ("reject-once", "build"),
        ("auto-reject", "build"),
    ] {
        let f = Fixture::new();
        f.run(mode, true);
        assert_eq!(f.state()["count"], 2);
        assert_eq!(f.calls()[stage], 2);
        if stage == "build" {
            assert_eq!(f.calls()["draft"], 1);
        } else {
            assert_eq!(f.calls()["build"], 1);
        }
    }
}
#[test]
fn draft_rejection_never_builds_and_build_rejection_keeps_source() {
    let f = Fixture::new();
    f.run("draft-reject-always", true);
    assert_eq!(f.calls()["draft"], 3);
    assert!(!f.artifact(FIRST).exists());
    assert!(!f.source(FIRST).exists());
    assert!(f.artifact(SECOND).exists());
    let f = Fixture::new();
    f.run("reject-always", true);
    assert_eq!(f.state()["rebuilds"], 2);
    assert!(!f.artifact(FIRST).exists());
    assert!(f.source(FIRST).exists());
    assert!(read(&f.plan()).contains("成形待ち：数値不整合。"));
}
#[test]
fn draft_frontmatter_empty_trace_missing_path_and_kind_contract() {
    let body = "資金調達の条件について経理部長が確認し、銀行への返済期限を変更する方針を決めた。";
    for (v, reason) in [
        (json!({"body":""}), "本文が空"),
        (json!({"body":"placeholder"}), "制作の痕跡"),
        (
            json!({"body":body,"metadata":{"kind":"other"}}),
            "frontmatter",
        ),
        (
            json!({"body":body,"metadata":{"path":"wrong.txt"}}),
            "frontmatter",
        ),
        (json!({"raw":body}), "frontmatter"),
        (Value::Null, "No such file"),
    ] {
        let f = Fixture::new();
        f.overrides(json!({FIRST:v}));
        f.run("ok", true);
        assert_eq!(f.state()["draft_failures"].as_object().unwrap().len(), 1);
        assert!(string(&f.state()["draft_failures"][FIRST]).contains(reason));
        assert!(f.artifact(SECOND).exists());
    }
}
#[test]
fn japanese_production_note_rejected_but_ordinary_annotation_allowed() {
    for body in [
        "終了区分の扱いを直した。\n【河野隆之、2026年7月10日 11:40、削除・取り消し線】期限到来で削除完了。",
        "添付：受領控え.pdf（保存先：Documents/引渡し。本文への埋め込みなし）",
    ] {
        let f = Fixture::new();
        f.overrides(json!({FIRST:{"body":"【重要】申請書の保存先：共有フォルダ。部長の赤字を反映して版を上げた。"},SECOND:{"body":body}}));
        f.run("ok", true);
        assert_eq!(
            f.state()["draft_failures"]
                .as_object()
                .unwrap()
                .keys()
                .collect::<Vec<_>>(),
            vec![SECOND]
        );
    }
}
#[test]
fn related_versions_exempt_normalized_duplicates_but_not_identical_bytes() {
    for (related, same, expected) in [(false, false, 2), (true, false, 0), (true, true, 2)] {
        let f = Fixture::new();
        f.planned();
        let mut rows = f.rows();
        if related {
            rows[1]["関連"] = json!(FIRST);
        }
        f.set_plan(&rows, true);
        let body = |n: &str| {
            format!(
                "入金予定の確認結果を記録。銀行照会と取引先回答を照合して入金額{n}円を翌営業日に計上する。"
            )
        };
        f.overrides(
            json!({FIRST:{"body":body("100")},SECOND:{"body":body(if same{"100"}else{"200"})}}),
        );
        f.run("ok", true);
        let state = f.state();
        let failures = state["draft_failures"].as_object().unwrap();
        assert_eq!(failures.len(), expected);
        for (p, r) in failures {
            assert_ne!(string(r).rsplit(": ").next().unwrap(), p);
        }
    }
}
#[test]
fn derived_differences_do_not_count_as_duplicate_full_documents() {
    let f = Fixture::new();
    write(
        &f.source("Documents/元.txt"),
        "---\npath: Documents/元.txt\nkind: text\nauthor: 花子\nderived_from:\n---\n元となる文書の中身",
    );
    write(&f.artifact("Documents/元.txt"), "元となる文書の中身");
    f.overrides(json!({FIRST:{"body":"違いなし","metadata":{"derived_from":"Documents/元.txt"}},SECOND:{"body":"違いなし","metadata":{"derived_from":"Documents/元.txt"}}}));
    f.run("ok", true);
    assert_eq!(f.state()["draft_failures"], json!({}));
    assert_eq!(f.state()["pending"], 0);
}
#[test]
fn draft_duplicate_check_distinguishes_concentration_exports() {
    for (values, expected) in [
        (vec!["4.68", "5.16", "4.91", "5.04"], 0),
        (vec!["4.86", "5.23", "4.97", "5.31"], 2),
    ] {
        let f = Fixture::new();
        f.planned();
        let first = "Downloads/October 21.csv";
        let second = "Downloads/October 22.csv";
        f.set_plan(&rows_named(&f, &[first.into(), second.into()]), true);
        let draft = |day, values: &[&str]| {
            let mut body = "```csv\nresult_id,local_timestamp_edt,reader_tag,concentration_ng_ml\n"
                .to_string();
            for (i, value) in values.iter().enumerate() {
                body.push_str(&format!(
                    "OCT-{day}-{i:02},2024-10-{day} 10:{i:02}:12,CE-Reader-2,{value}\n"
                ));
            }
            body + "```"
        };
        f.overrides(json!({
            first: {"body": draft(21, &["4.86", "5.23", "4.97", "5.31", "4.72", "5.08"])},
            second: {"body": draft(22, &values)},
        }));
        f.run("ok", true);
        let state = f.state();
        assert_eq!(
            state["draft_failures"].as_object().unwrap().len(),
            expected,
            "{state}"
        );
    }
}

#[test]
fn dependency_parent_finishes_review_before_child_and_failed_parent_blocks_build() {
    let f = Fixture::new();
    f.run("dependency", true);
    let contexts = f.lines("contexts.jsonl");
    let builds = f.contexts("build");
    assert_eq!(
        builds
            .iter()
            .map(|c| string(&c["rows"][0]["パス"]))
            .collect::<Vec<_>>(),
        vec![FIRST, SECOND]
    );
    let review = contexts
        .iter()
        .position(|c| c["stage"] == "build-review")
        .unwrap();
    let child = contexts
        .iter()
        .position(|c| c["stage"] == "build" && c["rows"][0]["パス"] == SECOND)
        .unwrap();
    assert!(review < child);
    let f = Fixture::new();
    f.run("parent-fail", true);
    assert!(f.contexts("build").iter().all(|c| {
        c["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["パス"] != SECOND)
    }));
    assert_eq!(f.state()["pending"], 2);
    assert!(read(&f.plan()).contains(&format!("元のファイル {FIRST} が未完成。")));
    assert_eq!(count_files(&f.root.join(format!("sources/{P}"))), 2);
    assert!(!read(&f.root.join("progress/findings.tsv")).contains("\tdependency\t"));
}
#[test]
fn attachment_declarations_schedule_email_after_attachment_review() {
    let email = "Documents/Mail/返事.eml";
    for (heading, detail) in [
        (
            "## 添付",
            format!("| 添付名 | 添付元 |\n|---|---|\n| 記録.txt | {FIRST} |"),
        ),
        (
            "## Attachment",
            format!("- 記録.txt — text/plain; source: {FIRST}"),
        ),
        ("Attachments (actual files):", format!("- {FIRST}")),
        ("添付（実ファイル）：", format!("- {FIRST}")),
        (
            "## 今回の添付",
            format!("- {}", FIRST.rsplit('/').next().unwrap()),
        ),
        ("添付（今回）：記録外.csv、記録.txt", String::new()),
        ("## 添付", format!("1. 記録.txt — {FIRST}")),
        (
            "## 添付",
            format!(
                "今回の実添付は資料、記録の順。\n\n1. 資料.pdf — 資料.pdf\n2. 記録.txt — {FIRST}"
            ),
        ),
        ("## 添付元", format!("- {FIRST}")),
        ("## 添付", format!("- 記録.txt — `{FIRST}`")),
        (
            "## Attachment",
            format!("記録.txt — {FIRST} (actual MIME attachment)"),
        ),
    ] {
        let f = Fixture::new();
        f.planned();
        let mut rows = f.rows();
        rows[1]["パス"] = json!(email);
        rows.swap(0, 1);
        f.set_plan(&rows, true);
        f.overrides(json!({email: {"body": format!(
            "銀行照会を終えて明日の入金額を確認しました。\n\n{heading}\n\n{detail}"
        )}}));
        f.run("ok", true);

        let contexts = f.lines("contexts.jsonl");
        let stage_for = |stage: &str, path: &str| {
            contexts
                .iter()
                .position(|c| {
                    c["stage"] == stage
                        && c["rows"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|r| r["パス"] == path)
                })
                .unwrap()
        };
        let attachment_review = stage_for("build-review", FIRST);
        let email_build = stage_for("build", email);
        assert!(attachment_review < email_build, "{heading}");
    }
}

#[test]
fn embedded_photo_finishes_review_before_handout() {
    let f = Fixture::new();
    f.planned();
    let photo = "Pictures/共通 見本/中央.jpg";
    let handout = "Documents/教材.docx";
    let mut rows = rows_named(&f, &[handout.into(), photo.into()]);
    rows[0]["関連"] = json!(photo);
    f.set_plan(&rows, true);
    f.overrides(json!({handout: {"body": format!(
        "測定子を下ろし、平らな頂面の中央印に当てる。手順の補助写真は `{photo}`。"
    )}}));
    f.run("ok", true);
    let builds = f.contexts("build");
    assert_eq!(builds.len(), 2);
    assert_eq!(builds[0]["rows"][0]["パス"], photo);
    assert_eq!(builds[1]["rows"][0]["パス"], handout);
}

#[test]
fn linked_plan_prerequisite_finishes_before_the_document_is_built() {
    assert_linked_build_order(FIRST, "../Documents/記録.txt");
}

#[test]
fn percent_encoded_link_waits_for_planned_file_with_spaces() {
    assert_linked_build_order("Documents/Trial scope.txt", "Trial%20scope.txt");
}

fn assert_linked_build_order(parent: &str, link: &str) {
    let f = Fixture::new();
    f.planned();
    let mut rows = f.rows();
    rows[0]["パス"] = json!(parent);
    rows[1]["先に要るもの"] = json!(parent);
    rows.swap(0, 1);
    f.set_plan(&rows, true);
    f.overrides(json!({SECOND: {"body": format!("受領した件数は[照合記録]({link})を参照。")}}));
    f.run("ok", true);
    let contexts = f.lines("contexts.jsonl");
    let first_stage = |stage: &str, path: &str| {
        contexts
            .iter()
            .position(|c| {
                c["stage"] == stage
                    && c["rows"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|r| r["パス"] == path)
            })
            .unwrap()
    };
    assert!(first_stage("build-review", parent) < first_stage("build", SECOND));
}

#[test]
fn draft_parent_rejection_still_writes_child_with_missing_prerequisite_context() {
    let f = Fixture::new();
    f.planned();
    let mut rows = f.rows();
    rows[1]["先に要るもの"] = json!(FIRST);
    f.set_plan(&rows, true);
    f.run("draft-parent-fail", true);
    assert_eq!(f.state()["draft_failures"].as_object().unwrap().len(), 1);
    let child = f
        .contexts("draft")
        .into_iter()
        .find(|c| c["rows"][0]["パス"] == SECOND)
        .unwrap();
    assert_eq!(child["missing_prerequisites"][SECOND], json!([FIRST]));
    assert!(
        read(&f.root.join(format!("progress/{P}/b001.result.md")))
            .split("## 先に要る原稿が欠けたまま書いた行")
            .nth(1)
            .unwrap()
            .contains(SECOND)
    );
}
#[test]
fn derived_missing_parent_waits_at_build() {
    let f = Fixture::new();
    f.planned();
    let mut rows = f.rows();
    rows[1]["先に要るもの"] = json!(FIRST);
    f.set_plan(&rows, true);
    f.overrides(json!({SECOND:{"body":"銀行照会を終えて明日の入金額を確認した。返済期限は翌月末とする。","metadata":{"derived_from":FIRST}}}));
    f.run("draft-parent-fail", true);
    assert!(string(&f.state()["failures"][SECOND]).contains("が未完成"));
}
#[test]
fn review_and_build_source_hash_guards() {
    for mode in [
        "mutate",
        "mutate-draft",
        "mutate-build",
        "mutate-build-review-source",
    ] {
        let f = Fixture::new();
        f.run(mode, false);
        assert!(string(&f.state()["reason"]).contains("変更"));
    }
}
#[test]
fn missing_review_rejected_and_re_review_keeps_manuscripts() {
    let f = Fixture::new();
    f.run("missing-review", true);
    assert!(read(&f.plan()).contains("判定なし"));
    let f = Fixture::new();
    f.run("ok", true);
    let before = fs::read(f.source(FIRST)).unwrap();
    f.cli(
        &["run", "p01", "b001", "--review-again"],
        "reject-once",
        true,
    );
    assert_eq!(fs::read(f.source(FIRST)).unwrap(), before);
    assert_eq!(f.calls()["draft"], 1);
}
#[test]
fn re_review_retains_previous_verdicts_and_produces_no_new_artifacts() {
    let f = Fixture::new();
    f.run("ok", true);
    f.cli(&["run", "p01", "b001", "--review-again"], "ok", true);
    assert_eq!(f.calls()["build"], 1);
    assert_eq!(f.calls()["build-review"], 2);
    let review = f.contexts("build-review").pop().unwrap();
    assert_eq!(review["previous_verdicts"].as_object().unwrap().len(), 2);
    assert!(
        review["previous_verdicts"]
            .as_object()
            .unwrap()
            .values()
            .all(|v| v[0] == "pass")
    );
    assert_eq!(review["reasons"], json!({}));
    let f = Fixture::new();
    f.run("ok", true);
    f.cli(&["run", "p01", "b001", "--draft-review-again"], "ok", true);
    assert_eq!(f.calls()["draft"], 1);
    assert_eq!(f.calls()["draft-review"], 2);
}
#[test]
fn rejected_review_previous_reason_forwarded_and_notes_once() {
    let f = Fixture::new();
    f.run("reject-once", true);
    let review = f
        .contexts("build-review")
        .into_iter()
        .find(|c| c["round"] == 1)
        .unwrap();
    assert_eq!(review["previous_verdicts"][FIRST][0], "reject");
    assert_eq!(review["reasons"][FIRST], "数値不整合");
    assert_eq!(
        read(&f.root.join(format!("progress/{P}/b001.result.md")))
            .matches("全体所見：途中のメモも含め自然。")
            .count(),
        3
    );
    let f = Fixture::new();
    f.run("draft-reject-once", true);
    let review = f
        .contexts("draft-review")
        .into_iter()
        .find(|c| c["round"] == 1)
        .unwrap();
    assert_eq!(review["previous_verdicts"][FIRST][0], "reject");
    assert_eq!(review["reasons"][FIRST], "数値不整合");
}
#[test]
fn ordinary_rate_limit_text_stays_private_and_resume_does_not_replan() {
    let f = Fixture::new();
    let out = f.cli(&["run", "p01", "b001"], "fail", false);
    assert!(!stdout(&out).contains("retry tomorrow"));
    assert_eq!(out.status.code(), Some(1));
    assert!(string(&f.state()["reason"]).starts_with("codex exit 3"));
    assert!(string(&f.state()["failure_tail"]).contains("retry tomorrow"));
    f.run("ok", true);
    let calls = f.calls();
    assert_eq!(calls["plan"], 1);
    assert_eq!(calls["draft"], 1);
    assert_eq!(calls["draft-review"], 1);
    assert_eq!(calls["build"], 3);
}
#[test]
fn finished_run_is_idempotent_preserving_discard_report() {
    let f = Fixture::new();
    f.run("reject-always", true);
    let report = f.root.join(format!("progress/{P}/b001.result.md"));
    let before = fs::read(&report).unwrap();
    let calls = f.calls();
    f.run("ok", true);
    assert_eq!(fs::read(&report).unwrap(), before);
    assert_eq!(f.calls(), calls);
    f.cli(&["run", "p01", "b001", "--review-again"], "ok", true);
    assert!(read(&report).contains("数値不整合"));
    assert_eq!(f.state()["count"], 1);
}
#[test]
fn final_check_failure_resumes_without_reproducing_or_losing_discards() {
    for mode in ["final-fail", "draft-final-fail", "build-final-fail"] {
        let f = Fixture::new();
        f.run(mode, false);
        assert_eq!(f.state()["stage"], "final-check");
        let calls = f.calls();
        f.run("ok", true);
        assert_eq!(f.calls(), calls);
        assert_eq!(f.state()["count"], if mode == "final-fail" { 2 } else { 1 });
        if mode != "final-fail" {
            assert_eq!(f.source(FIRST).exists(), mode == "build-final-fail");
        }
    }
}

const REVIEW_DOC: &str = "Documents/Review notes.docx";
const REVIEW_LOCK: &str = "Documents/.~lock.Review notes.docx#";

fn interrupted_office_review(f: &Fixture) -> (std::path::PathBuf, Value) {
    f.planned();
    let mut rows = f.rows();
    rows[0]["パス"] = json!(REVIEW_DOC);
    f.set_plan(&rows, true);
    f.run("final-fail", false);
    let context = f.contexts("build-review").pop().unwrap();
    let work = f.root.join(string(&context["work"]));
    let profile = work.join("tmp/uno-profile");
    fs::create_dir_all(&profile).unwrap();
    write(
        &f.artifact(REVIEW_LOCK),
        format!(
            ",tester,machine,20.11.2026 03:07,file://{};",
            profile.display()
        ),
    );
    let log = f.scratch().join("logs").join(format!(
        "{}-a0.log",
        work.file_name().unwrap().to_str().unwrap()
    ));
    record_office_review(&log, &context);
    executable(
        &f.root.join("bin/check"),
        &format!(
            "#!/bin/sh\nif [ -e 'people/{P}/{REVIEW_LOCK}' ] || [ -L 'people/{P}/{REVIEW_LOCK}' ]; then\n  if [ \"$3\" = b001 ] && [ \"$4\" = --report ]; then\n    printf '%s\\t%s\\tplan\\tuntracked file outside batch plan\\n' '{P}' '{REVIEW_LOCK}' > \"$5\"\n  fi\n  exit 1\nfi\nif [ \"$4\" = --report ]; then : > \"$5\"; fi\n"
        ),
    );
    (profile, context)
}

fn record_office_review(log: &Path, context: &Value) {
    write(
        log,
        format!("user\nBATCH_CONTEXT\n{context}\nEND_BATCH_CONTEXT\ncodex\n"),
    );
}

#[test]
fn resume_quarantines_abandoned_completed_reviewer_office_lock_before_check() {
    for build_check in [true, false] {
        let f = Fixture::new();
        let (profile, _) = interrupted_office_review(&f);
        if build_check {
            let mut state = f.state();
            state["stage"] = json!("build-check-r0");
            let completed = state["completed"].as_object_mut().unwrap();
            completed.remove("build-complete").unwrap();
            completed.remove("build-check-r0").unwrap();
            f.save(&state);
        }
        let lock = fs::read(f.artifact(REVIEW_LOCK)).unwrap();
        let doc = fs::read(f.artifact(REVIEW_DOC)).unwrap();
        let calls = f.calls();
        f.run("ok", true);
        assert_eq!(f.state()["status"], "done");
        assert_eq!(f.calls(), calls);
        assert!(!f.artifact(REVIEW_LOCK).exists());
        assert_eq!(fs::read(f.artifact(REVIEW_DOC)).unwrap(), doc);
        let work = profile.parent().unwrap().parent().unwrap();
        let archived = walkdir::WalkDir::new(work)
            .into_iter()
            .filter_map(Result::ok)
            .find(|entry| entry.file_name() == ".~lock.Review notes.docx#")
            .unwrap();
        assert_eq!(fs::read(archived.path()).unwrap(), lock);
    }
}

#[test]
fn resume_preserves_office_locks_without_proof_of_abandonment() {
    use std::os::unix::process::CommandExt;

    for kind in [
        "live-profile",
        "running-process",
        "unfinished-review",
        "wrong-row",
        "symlink",
        "staged",
    ] {
        let f = Fixture::new();
        let (profile, mut context) = interrupted_office_review(&f);
        let lock = f.artifact(REVIEW_LOCK);
        let expected = fs::read(&lock).unwrap();
        let mut process = None;
        match kind {
            "live-profile" => write(&profile.join(".lock"), "active profile"),
            "running-process" => {
                process = Some(
                    std::process::Command::new("sleep")
                        .arg0(format!(
                            "-env:UserInstallation=file://{}",
                            profile.display()
                        ))
                        .arg("15")
                        .spawn()
                        .unwrap(),
                );
            }
            "unfinished-review" => {
                let mut state = f.state();
                state["completed"]
                    .as_object_mut()
                    .unwrap()
                    .remove("build-review-r0-g0");
                f.save(&state);
            }
            "wrong-row" => {
                context["rows"] = json!([]);
                let work = f.root.join(string(&context["work"]));
                let log = f.scratch().join("logs").join(format!(
                    "{}-a0.log",
                    work.file_name().unwrap().to_str().unwrap()
                ));
                record_office_review(&log, &context);
            }
            "symlink" => {
                let target = f.scratch().join("lock-target");
                fs::rename(&lock, &target).unwrap();
                std::os::unix::fs::symlink(target, &lock).unwrap();
            }
            "staged" => {
                f.git(&["add", "--", &format!("people/{P}/{REVIEW_LOCK}")]);
            }
            _ => unreachable!(),
        }
        f.run("ok", false);
        if let Some(mut process) = process {
            assert!(process.try_wait().unwrap().is_none());
            process.kill().unwrap();
            process.wait().unwrap();
        }
        assert_eq!(fs::read(&lock).unwrap(), expected, "{kind}");
    }
}
#[test]
fn pending_rebuild_preserves_original_source_and_supports_accept_redo() {
    for accept_first in [false, true] {
        let f = Fixture::new();
        f.run("reject-always", true);
        let before = fs::read(f.source(FIRST)).unwrap();
        if accept_first {
            write(
                &f.root.join(format!("progress/{P}/b001.judgment.md")),
                "- 再制作の担当：gpt-6.2-sol\n",
            );
            f.accepted();
            let accepted = f.state();
            f.run("ok", true);
            assert_eq!(f.state(), accepted);
        }
        f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
        if accept_first {
            assert_eq!(f.state()["producer"], "gpt-6.2-sol");
        }
        assert_eq!(fs::read(f.source(FIRST)).unwrap(), before);
        assert!(!read(&f.plan()).contains("成形待ち："));
        assert!(f.artifact(FIRST).exists());
        f.accepted();
        assert!(!f.scratch().exists());
    }
}
#[test]
fn audit_rebuild_replaces_only_rejected_output_and_resumes() {
    let f = Fixture::new();
    f.run("ok", true);
    let source = fs::read(f.source(FIRST)).unwrap();
    let other = fs::read(f.artifact(SECOND)).unwrap();
    write(&f.artifact(FIRST), "監査の不合格版");
    let audit = f.root.join(format!("progress/{P}/b001.audit.md"));
    let hold = format!("verdict: hold\ndrop: {}\n", json!([FIRST]));
    write(&audit, &hold);
    f.cli(&["run", "p01", "b001", "--rebuild"], "final-fail", false);
    let rebuild = f.state();
    assert_eq!(rebuild["rebuild_paths"], json!([FIRST]));
    assert_eq!(
        rebuild["completed"]["rebuild1/audit-selection"],
        json!([FIRST])
    );
    assert!(rebuild.get("rebuild_audit_paths").is_none());
    assert_eq!(f.calls()["build"], 2);
    assert_eq!(f.calls()["build-review"], 2);
    assert_eq!(fs::read(f.source(FIRST)).unwrap(), source);
    assert_eq!(fs::read(f.artifact(SECOND)).unwrap(), other);
    assert_ne!(read(&f.artifact(FIRST)), "監査の不合格版");
    let rejected = f.scratch().join("rebuild1/audit-rejected").join(FIRST);
    assert_eq!(read(&rejected), "監査の不合格版");
    f.cli(&["accept", "p01", "b001"], "ok", false);
    f.run("ok", true);
    assert_eq!(f.state()["status"], "done");
    assert_eq!(
        f.state()["rebuild_generation"],
        rebuild["rebuild_generation"]
    );
    assert_eq!(f.calls()["build"], 2);
    assert_eq!(f.calls()["build-review"], 2);
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    assert_eq!(f.calls()["build"], 2);

    write(&audit, &hold);
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    assert_eq!(f.state()["rebuild_generation"], 2);
    assert_eq!(f.calls()["build"], 3);
    f.accepted();
    let manifest = read(&f.root.join(format!("manifests/{P}.tsv")));
    assert!(manifest.contains(FIRST) && manifest.contains(SECOND));
}

#[test]
fn audit_rebuild_checks_drop_scope_and_protects_committed_files() {
    let f = Fixture::new();
    f.run("ok", true);
    let audit = f.root.join(format!("progress/{P}/b001.audit.md"));
    let output = fs::read(f.artifact(FIRST)).unwrap();
    write(
        &audit,
        format!("verdict: hold\ndrop: {}\n", json!([FIRST, "outside.txt"])),
    );
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", false);
    assert_eq!(f.calls()["build"], 1);
    assert_eq!(fs::read(f.artifact(FIRST)).unwrap(), output);

    let f = Fixture::new();
    f.run("ok", true);
    let output = fs::read(f.artifact(FIRST)).unwrap();
    f.git(&["add", "--", &format!("people/{P}/{FIRST}")]);
    f.git(&["commit", "-m", "Protect committed output"]);
    write(
        &f.root.join(format!("progress/{P}/b001.audit.md")),
        format!("verdict: hold\ndrop: {}\n", json!([FIRST])),
    );
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", false);
    assert_eq!(f.calls()["build"], 1);
    assert_eq!(fs::read(f.artifact(FIRST)).unwrap(), output);

    f.git(&["add", "--", &format!("progress/{P}/b001.md")]);
    f.git(&["commit", "-m", "Accept batch plan"]);
    write(
        &f.root.join(format!("progress/{P}/b001.audit.md")),
        format!("verdict: hold\ndrop: {}\n", json!([SECOND])),
    );
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    assert_eq!(f.calls()["build"], 1);
}
#[test]
fn interrupted_rebuild_recovers_selected_paths_after_plan_was_restored() {
    let f = Fixture::new();
    f.run("reject-always", true);
    let mut state = f.state();
    state["status"] = json!("running");
    state["stage"] = json!("rebuild1/build-r0-g0");
    state["rebuild_generation"] = json!(1);
    state["rebuild_paths"] = json!([FIRST]);
    f.save(&state);
    let plan = read(&f.plan());
    let plan = plan.replace("成形待ち：数値不整合。", "");
    assert!(!plan.contains("成形待ち："));
    write(&f.plan(), plan.as_bytes());
    f.run("ok", true);
    assert_eq!(f.state()["status"], "done");
    assert_eq!(f.state()["rebuild_generation"], 1);
    assert_eq!(f.state()["rebuild_paths"], json!([FIRST]));
    assert!(f.artifact(FIRST).is_file());
}
#[test]
fn accepted_redo_does_not_reaccept_already_committed_paths() {
    let f = Fixture::new();
    f.run("reject-always", true);
    f.accepted();
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    let redone = f.state();
    f.accepted();
    fs::create_dir_all(f.scratch()).unwrap();
    f.save(&redone);
    let out = f.cli(&["accept", "p01", "b001"], "ok", false);
    assert!(String::from_utf8_lossy(&out.stderr).contains("受入するものがない"));
}
#[test]
fn unaccepted_rebuild_can_drop_rows_built_earlier() {
    let f = Fixture::new();
    f.run("reject-always", true);
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    f.cli(&["accept", "p01", "b001", "--drop", SECOND], "ok", true);
    assert!(!f.artifact(SECOND).exists());
    let manifest = read(&f.root.join(format!("manifests/{P}.tsv")));
    assert!(manifest.contains(FIRST) && !manifest.contains(SECOND));
}
#[test]
fn accepted_failed_rebuild_new_generation_and_final_check_resume() {
    let f = Fixture::new();
    f.run("reject-always", true);
    f.accepted();
    f.cli(&["run", "p01", "b001", "--rebuild"], "reject-always", true);
    f.accepted();
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    assert_eq!(f.state()["pending"], 0);
    assert!(f.artifact(FIRST).is_file());
    let f = Fixture::new();
    f.run("reject-always", true);
    f.cli(&["run", "p01", "b001", "--rebuild"], "final-fail", false);
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    assert_eq!(f.state()["status"], "done");
    assert!(!read(&f.plan()).contains("成形待ち："));
}
fn replan_diff(f: &Fixture, path: &str, old: &str, new: &str) -> String {
    let blob = |content: &str| {
        let file = f.scratch().join("replan-blob");
        write(&file, content);
        f.git(&["hash-object", file.to_str().unwrap()])
            .trim()
            .to_owned()
    };
    let range = |content: &str| {
        let lines = content.lines().count();
        format!("{},{lines}", usize::from(lines != 0))
    };
    let mut diff = format!(
        "diff --git a/{path} b/{path}\nindex {}..{} 100644\n--- a/{path}\n+++ b/{path}\n@@ -{} +{} @@\n",
        blob(old),
        blob(new),
        range(old),
        range(new)
    );
    for (prefix, content) in [('-', old), ('+', new)] {
        for line in content.lines() {
            diff.push_str(&format!("{prefix}{line}\n"));
        }
    }
    diff
}

#[test]
fn redraft_coordinator_patch_runs_all_rows_and_is_consumed() {
    let f = Fixture::new();
    f.run("ok", true);
    let plan_path = format!("progress/{P}/b001.md");
    let facts_path = format!("progress/{P}/facts.md");
    let definition_path = format!("personas/{P}.md");
    let patch_path = f.root.join(format!("progress/{P}/b001.replan.patch"));
    let old_plan = read(&f.plan());
    let new_plan = old_plan.replace("案件の判断と相手への連絡。", "承認後に修正点を通知する。");
    assert_ne!(new_plan, old_plan);
    let old_definition = read(&f.root.join(&definition_path));
    let dirty_definition = format!("{old_definition}既存の追記\n");
    let new_definition = format!("{dirty_definition}承認済みの追記\n");
    write(&f.root.join(&definition_path), &dirty_definition);
    // An earlier attempt may have already applied some entries.
    write(&f.root.join(&facts_path), "更新済み\n");
    write(
        &patch_path,
        replan_diff(&f, &definition_path, &dirty_definition, &new_definition)
            + &replan_diff(&f, &facts_path, "以前\n", "更新済み\n")
            + &replan_diff(&f, &plan_path, &old_plan, &new_plan),
    );
    f.git(&["add", patch_path.to_str().unwrap()]);
    f.git(&["commit", "-qm", "Approve replan"]);
    let index = f.git(&["ls-files", "--stage"]);
    f.cli(&["run", "p01", "b001", "--redraft"], "final-fail", false);
    assert_eq!(f.state()["redraft_paths"], json!([FIRST, SECOND]));
    assert_eq!(read(&f.root.join(&definition_path)), new_definition);
    assert_eq!(read(&f.plan()), new_plan);
    f.run("ok", true);
    f.cli(&["run", "p01", "b001", "--redraft"], "ok", true);
    assert_eq!(f.state()["redraft_generation"], 1);
    assert_eq!(f.calls()["draft"], 2);
    assert_eq!(f.git(&["ls-files", "--stage"]), index);
}

#[test]
fn redraft_intent_survives_background_launch_and_preflight_failure() {
    let f = Fixture::new();
    f.run("ok", true);
    let path = format!("progress/{P}/facts.md");
    let patch = f.root.join(format!("progress/{P}/b001.replan.patch"));
    write(&f.root.join(&path), "未解決\n");
    write(&patch, replan_diff(&f, &path, "修正前\n", "修正後\n"));
    f.git(&["add", patch.to_str().unwrap()]);
    f.git(&["commit", "-qm", "Approve replan"]);

    // The fake job recorder accepts the launch without running the worker.
    f.cli(&["resume", "p01", "b001", "--redraft"], "ok", true);
    assert_eq!(f.state()["status"], "running");
    f.run("ok", false);
    assert_eq!(f.state()["status"], "failed");
    f.cli(&["accept", "p01", "b001"], "ok", false);
    assert_eq!(f.calls()["draft"], 1);

    write(&f.root.join(&path), "修正前\n");
    f.run("ok", true);
    assert_eq!(read(&f.root.join(&path)), "修正後\n");
    assert_eq!(f.state()["status"], "done");
    assert_eq!(f.calls()["draft"], 2);
    f.accepted();
}

#[test]
fn redraft_coordinator_patch_rejects_stale_disallowed_and_accepted_inputs() {
    for case in [
        "stale",
        "disallowed",
        "rename",
        "accepted",
        "untracked",
        "modified",
    ] {
        let f = Fixture::new();
        f.run("ok", true);
        let plan_path = format!("progress/{P}/b001.md");
        let facts_path = format!("progress/{P}/facts.md");
        let patch_path = f.root.join(format!("progress/{P}/b001.replan.patch"));
        let before = read(&f.plan());
        if case == "accepted" {
            f.accepted();
        }
        write(&f.root.join(&facts_path), "現在\n");
        let mut patch = replan_diff(&f, &facts_path, "現在\n", "更新\n");
        patch += &match case {
            "stale" => replan_diff(&f, &plan_path, "古い内容\n", "異なる内容\n"),
            "disallowed" => replan_diff(&f, "jobs.tsv", "", "許可対象外\n"),
            "rename" => replan_diff(
                &f,
                &plan_path,
                &before,
                &before.replace(FIRST, "Documents/変更.txt"),
            ),
            _ => String::new(),
        };
        write(&patch_path, &patch);
        if case != "untracked" {
            f.git(&["add", patch_path.to_str().unwrap()]);
            f.git(&["commit", "-qm", "Approve replan"]);
        }
        if case == "modified" {
            write(&patch_path, patch + "\n");
        }
        f.cli(&["run", "p01", "b001", "--redraft"], "ok", false);
        assert_eq!(read(&f.root.join(&facts_path)), "現在\n", "{case}");
        assert_eq!(read(&f.plan()), before, "{case}");
        if case == "accepted" {
            assert!(!f.scratch().join("calls.json").exists());
        } else {
            assert_eq!(f.calls()["draft"], 1, "{case}");
        }
    }
}

#[test]
fn redraft_only_failed_drafts_preserves_other_work_and_accepted_ledger_recovery() {
    for accepted in [false, true] {
        let f = Fixture::new();
        f.run("draft-reject-always", true);
        let before = fs::read(f.source(SECOND)).unwrap();
        let artifact = fs::read(f.artifact(SECOND)).unwrap();
        if accepted {
            f.accepted();
            assert!(!f.scratch().join("state.json").exists());
        } else {
            let mut s = f.state();
            s["status"] = json!("failed");
            f.save(&s);
        }
        f.cli(&["run", "p01", "b001", "--redraft"], "ok", true);
        assert_eq!(f.state()["status"], "done");
        assert_eq!(f.state()["redraft_paths"], json!([FIRST]));
        assert_eq!(fs::read(f.source(SECOND)).unwrap(), before);
        assert_eq!(fs::read(f.artifact(SECOND)).unwrap(), artifact);
        assert!(!read(&f.plan()).contains("破棄："));
        if accepted {
            f.accepted();
        }
    }
}
#[test]
fn visual_review_after_redraft_checks_recovered_files() {
    let f = Fixture::new();
    f.run("draft-reject-always", true);
    f.cli(&["run", "p01", "b001", "--redraft"], "ok", true);
    let recovered = fs::read(f.artifact(FIRST)).unwrap();
    let before = f.contexts("build-review").len();
    f.cli(&["run", "p01", "b001", "--review-again"], "ok", true);
    assert_eq!(f.state()["count"], 2);
    assert_eq!(fs::read(f.artifact(FIRST)).unwrap(), recovered);
    assert!(f.contexts("build-review")[before..].iter().any(|context| {
        context["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["パス"] == FIRST)
    }));
}

#[test]
fn redraft_resumes_after_build_failure_without_new_generation() {
    let f = Fixture::new();
    f.run("draft-parent-fail", true);
    f.cli(&["run", "p01", "b001", "--redraft"], "fail", false);
    assert_eq!(f.state()["redraft_active"], true);
    f.cli(&["run", "p01", "b001", "--redraft"], "ok", true);
    assert_eq!(f.state()["redraft_active"], false);
    assert_eq!(f.state()["redraft_generation"], 1);
    assert_eq!(f.state()["status"], "done");
}
#[test]
fn resumed_redraft_keeps_its_saved_scope() {
    let f = Fixture::new();
    f.run("draft-parent-fail", true);
    f.cli(&["run", "p01", "b001", "--redraft"], "fail", false);
    assert_eq!(f.state()["redraft_paths"], json!([FIRST]));

    let mut state = f.state();
    state["draft_failures"][SECOND] = json!("別の原稿の不合格");
    state["redraft_previous_draft_failures"][SECOND] = json!("別の原稿の不合格");
    state["redraft_paths"] = json!([FIRST, SECOND]);
    state["completed"]["redraft1/build-complete"] = json!({});
    state["completed"]["redraft1/build-r0-g0"] = Value::Null;
    state["completed"]["redraft1/dates-r0"] = json!({});
    state["completed"]["redraft1/build-check-r0"] = json!({});
    state["completed"]["redraft1/build-review-r0-g0"] = json!({});
    state["completed"]["redraft0/build-complete"] = json!({SECOND: "別世代の結果"});
    state["build_groups"]["redraft1/build-r0-g0"] = json!([FIRST, SECOND]);
    state["build_runs"]["redraft1/build-r0-g0"] = json!({"completed": 3, "output": {}});
    state["attempted"]
        .as_array_mut()
        .unwrap()
        .push(json!("redraft1/build-r0-g0"));
    let original_build = state["completed"]["build-complete"].clone();
    f.save(&state);
    write(&f.artifact(FIRST), "古い成果物");
    write(
        &f.plan(),
        read(&f.plan()).replace(
            &format!("| {SECOND} | 2026-03-06 | text | 案件"),
            &format!("| {SECOND} | 2026-03-06 | text | 破棄：別の原稿の不合格。案件"),
        ),
    );
    let reviewed = f.calls()["build-review"].as_u64().unwrap();
    let unrelated = fs::read(f.artifact(SECOND)).unwrap();

    f.run("ok-final-fail", false);
    let state = f.state();
    assert_eq!(state["redraft_paths"], json!([FIRST]));
    assert_eq!(
        state["build_groups"]["redraft1/build-r0-g0"],
        json!([FIRST])
    );
    assert_eq!(state["completed"]["build-complete"], original_build);
    assert_eq!(
        state["completed"]["redraft0/build-complete"],
        json!({SECOND: "別世代の結果"})
    );
    assert_eq!(fs::read(f.artifact(SECOND)).unwrap(), unrelated);
    assert!(read(&f.plan()).contains("破棄：別の原稿の不合格。"));
    let backup = f
        .scratch()
        .join(format!("redraft1/previous-build/people/{P}/{FIRST}"));
    assert_eq!(read(&backup), "古い成果物");
    let replacement = read(&f.artifact(FIRST));
    assert_ne!(replacement, "古い成果物");
    assert_eq!(f.calls()["build-review"], reviewed + 1);
    assert_eq!(
        filetime::FileTime::from_last_modification_time(&fs::metadata(f.artifact(FIRST)).unwrap())
            .unix_seconds(),
        1772766000
    );

    let calls = f.calls();
    f.run("ok", true);
    assert_eq!(f.calls(), calls);
    assert_eq!(read(&f.artifact(FIRST)), replacement);
    assert_eq!(read(&backup), "古い成果物");
    assert_eq!(f.state()["redraft_active"], false);
}

#[test]
fn ordinary_resume_keeps_completed_build() {
    let f = Fixture::new();
    f.run("ok-final-fail", false);
    assert_eq!(f.state()["completed"]["build-complete"], json!({}));
    let calls = f.calls();
    f.run("ok", true);
    assert_eq!(f.calls(), calls);
}

#[test]
fn redraft_excludes_coordinator_and_unknown_drops() {
    let f = Fixture::new();
    f.run("draft-reject-always", true);
    let plan = read(&f.plan())
        .replace("破棄：数値不整合。", "破棄：統括の抜き取りで不合格。")
        .replace(
            "| 案件の判断と相手への連絡。 |",
            "| 破棄：理由不明。案件の判断と相手への連絡。 |",
        );
    write(&f.plan(), &plan);
    let out = f.cli(&["run", "p01", "b001", "--redraft"], "ok", true);
    assert_eq!(read(&f.plan()), plan);
    assert!(stdout(&out).contains(SECOND));
    assert!(f.state().get("redraft_paths").is_none());
}
#[test]
fn redraft_preserves_unrelated_build_pending_artifact_and_source() {
    let f = Fixture::new();
    f.run("draft-parent-fail", true);
    let plan = read(&f.plan()).replace(
        "| 案件の判断と相手への連絡。 |",
        "| 成形待ち：既存の成形待ち。案件の判断と相手への連絡。 |",
    );
    write(&f.plan(), plan);
    let mut s = f.state();
    s["failures"][SECOND] = json!("既存の成形待ち");
    f.save(&s);
    let before = fs::read(f.source(SECOND)).unwrap();
    let artifact = fs::read(f.artifact(SECOND)).unwrap();
    f.cli(&["run", "p01", "b001", "--redraft"], "ok", true);
    assert_eq!(fs::read(f.source(SECOND)).unwrap(), before);
    assert_eq!(fs::read(f.artifact(SECOND)).unwrap(), artifact);
    assert!(read(&f.plan()).contains("成形待ち：既存の成形待ち。"));
}
#[test]
fn acceptance_scopes_batch_files_roadmap_and_drops_only_selected_rows() {
    let f = Fixture::new();
    f.run("ok", true);
    write(
        &f.root.join(format!("progress/{P}/roadmap.md")),
        "受入済み b001\n",
    );
    write(&f.root.join("progress/holds.md"), "無関係な保留\n");
    let judgment = f.root.join(format!("progress/{P}/b001.judgment.md"));
    let section = "## 統括の判断（監査 hold の処理）\n\n確認した図面と数値。";
    write(&judgment, section);
    let original = read(&f.root.join(format!("progress/{P}/b001.result.md")));
    f.cli(&["accept", "p01", "b001", "--drop", FIRST], "ok", true);
    let report = read(&f.root.join(format!("progress/{P}/b001.result.md")));
    assert!(report.ends_with(&format!("{section}\n")));
    assert!(report.contains(original.lines().next().unwrap()));
    assert!(!judgment.exists());
    assert!(!f.scratch().exists());
    assert!(!f.artifact(FIRST).exists());
    assert!(!f.source(FIRST).exists());
    assert!(read(&f.root.join(format!("manifests/{P}.tsv"))).contains(SECOND));
    assert!(
        f.git(&["log", "-1", "--format=%s"])
            .contains("Accept p01-test b001: 月次報告 (1 files)")
    );
    let names = f.git(&["show", "--format=", "--name-only", "HEAD"]);
    assert!(names.contains(&format!("progress/{P}/roadmap.md")));
    assert!(!names.contains("progress/holds.md"));
    assert_eq!(
        f.git(&["show", "HEAD:progress/p01-test/roadmap.md"]),
        "受入済み b001\n"
    );
    assert!(stdout(&f.cli(&["status", "p01"], "ok", true)).contains("受入済み"));
}
#[test]
fn accept_drop_refuses_to_remove_a_source_used_by_a_remaining_row() {
    let f = Fixture::new();
    f.overrides(json!({SECOND:{"body":"銀行照会を終えて明日の入金額を確認した。返済期限は翌月末とする。","metadata":{"derived_from":FIRST}}}));
    f.run("ok", true);
    assert!(f.artifact(SECOND).is_file());
    let plan = read(&f.plan());

    let out = f.cli(&["accept", "p01", "b001", "--drop", FIRST], "ok", false);
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("derived_from"));
    assert!(error.contains(FIRST));
    assert!(error.contains(SECOND));
    assert!(f.source(FIRST).is_file());
    assert!(f.artifact(FIRST).is_file());
    assert_eq!(read(&f.plan()), plan);

    f.cli(
        &["accept", "p01", "b001", "--drop", FIRST, "--drop", SECOND],
        "ok",
        true,
    );
    assert!(!f.source(FIRST).exists());
    assert!(!f.source(SECOND).exists());
}

#[test]
fn discard_refuses_to_remove_a_source_used_by_a_pending_source_in_another_batch() {
    let f = Fixture::new();
    f.run("ok", true);
    let child = "Documents/控え.txt";
    write(
        &f.source(child),
        format!(
            "---\npath: {child}\nkind: text\nauthor: 花子\nderived_from: \"./{FIRST}\"\n---\n追記した本文"
        ),
    );
    let plan = read(&f.plan());
    write(
        &f.root.join(format!("progress/{P}/b002.md")),
        plan.lines()
            .take(3)
            .collect::<Vec<_>>()
            .join("\n")
            .replace(FIRST, child)
            .replace(" | text | ", " | text | 成形待ち："),
    );

    let out = f.cli(&["discard", "p01", "b001", "--reason", "品質"], "ok", false);
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains(child));
    assert!(f.source(FIRST).is_file());
    assert!(f.artifact(FIRST).is_file());
    assert_eq!(read(&f.plan()), plan);
}

#[test]
fn pending_accept_commits_source_and_preserves_waiting_status() {
    let f = Fixture::new();
    f.run("reject-always", true);
    assert!(stdout(&f.cli(&["status", "p01", "b001"], "ok", true)).contains("成形待ち1"));
    f.accepted();
    let out = stdout(&f.cli(&["status", "p01", "b001"], "ok", true));
    assert!(out.contains("成形待ち1"));
    assert!(out.contains("受入済み"));
    assert!(
        f.git(&["show", "--format=", "--name-only", "HEAD"])
            .contains(&format!("sources/{P}/{FIRST}.md"))
    );
}
#[test]
fn unrelated_staged_index_preserved_before_any_drop_or_discard() {
    let f = Fixture::new();
    f.run("ok", true);
    write(&f.root.join("unrelated"), "keep");
    f.git(&["add", "unrelated"]);
    let before = f.git(&["diff", "--cached"]);
    f.cli(&["accept", "p01", "b001", "--drop", FIRST], "ok", false);
    assert_eq!(f.git(&["diff", "--cached"]), before);
    assert!(f.artifact(FIRST).exists());
    f.cli(&["discard", "p01", "b001", "--reason", "品質"], "ok", false);
    assert!(f.artifact(FIRST).exists());
}
#[test]
fn discard_records_reasons_removes_only_unaccepted_files_and_scopes_commit() {
    let f = Fixture::new();
    f.run("ok", true);
    f.cli(&["discard", "p01", "b001", "--reason", "品質"], "ok", true);
    assert!(!f.scratch().exists());
    assert_eq!(count_files(&f.root.join(format!("people/{P}"))), 0);
    assert_eq!(count_files(&f.root.join(format!("sources/{P}"))), 0);
    assert!(read(&f.plan()).contains("破棄：品質。"));
    assert!(read(&f.root.join("progress/findings.tsv")).contains("coordinator"));
    assert!(read(&f.root.join("progress/batches.tsv")).contains("discarded"));
    for p in f
        .git(&["show", "--format=", "--name-only", "HEAD"])
        .lines()
        .filter(|s| !s.is_empty())
    {
        assert!(
            p.starts_with("progress/p01-test/b001.")
                || ["progress/findings.tsv", "progress/batches.tsv"].contains(&p)
        );
    }
}
#[test]
fn accepted_files_protected_from_discard_and_failed_accept_preserves_done_ledger() {
    let f = Fixture::new();
    f.run("ok", true);
    f.accepted();
    f.cli(
        &["discard", "p01", "b001", "--reason", "誤操作"],
        "ok",
        false,
    );
    assert!(f.artifact(FIRST).exists());
    assert!(f.artifact(SECOND).exists());
    let f = Fixture::new();
    f.run("ok", true);
    executable(&f.root.join("bin/check"), "#!/bin/sh\nexit 1\n");
    f.cli(&["accept", "p01", "b001"], "ok", false);
    assert!(!read(&f.root.join("progress/batches.tsv")).contains("accepted"));
}
#[test]
fn template_retry_fix_and_terminal_rejection() {
    let f = Fixture::new();
    f.run("template-once", true);
    assert_eq!(f.calls()["templates"], 2);
    assert_eq!(f.calls()["templates-review"], 2);
    assert!(read(&f.root.join("progress/findings.tsv")).contains("templates-review"));
    f.cli(&["templates", "p01", "--fix", "フッタ欠落"], "ok", true);
    assert!(f.root.join(format!("templates/{P}/README.md")).exists());
    let f = Fixture::new();
    f.run("template-always", false);
    assert_eq!(f.calls()["templates"], 3);
}
#[test]
fn findings_idempotence_filters_and_four_column_criteria() {
    let f = Fixture::new();
    write(&f.root.join("four-column"), "");
    f.run("draft-reject-once", true);
    let path = f.root.join("progress/findings.tsv");
    let before = fs::read(&path).unwrap();
    f.run("ok", true);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(read(&path).contains("D3"));
    let report = read(&f.scratch().join("draft-review-r0.tsv"));
    assert!(report.lines().next().unwrap().split('\t').count() == 4);
    assert!(report.contains("\tD3\t"));
    write(
        &f.root.join("progress/improvements.md"),
        "## 2020-01-01\n- D3: 合計検査\n",
    );
    let summary = stdout(&f.cli(
        &["findings", "--since", "2020-01-01", "--persona", "p01"],
        "ok",
        true,
    ));
    assert!(summary.contains("draft-review"));
    assert!(summary.contains("b001"));
    assert!(summary.contains("2020-01-01\tD3\t0\t1"));
    assert!(
        !stdout(&f.cli(&["findings", "--since", "2999-01-01"], "ok", true))
            .contains("draft-review")
    );
    f.cli(&["accept", "p01", "b001", "--drop", FIRST], "ok", true);
    assert!(read(&path).contains("coordinator"));
}
#[test]
fn stamp_failure_isolated_per_artifact_and_device_metadata_forwarded() {
    let f = Fixture::new();
    f.run("stamp-fail", true);
    assert_eq!(f.state()["pending"], 1);
    assert_eq!(count_files(&f.root.join(format!("sources/{P}"))), 2);
    assert!(f.artifact(SECOND).exists());
    assert!(read(&f.root.join("progress/findings.tsv")).contains("metadata"));
    let f = Fixture::new();
    f.run("device", true);
    for entry in read(&f.root.join("tool-calls.jsonl"))
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|v| v[0] == "stamp")
    {
        let args = entry[1].as_array().unwrap();
        let i = args.iter().position(|v| v == "--device").unwrap();
        assert_eq!(args[i + 1], "Office Scanner 42");
    }
}
#[test]
fn formula_recalc_precedes_stamp_value_only_bypasses_and_failure_prevents_stamp() {
    for (formula, fail) in [(true, false), (false, false), (true, true)] {
        let f = Fixture::new();
        f.planned();
        let mut row = f.rows()[0].clone();
        row["パス"] = json!("Documents/計算.xlsx");
        row["作り方"] = json!("office:xlsx");
        f.set_plan(&[row], true);
        if !formula {
            write(&f.root.join("value-only"), "");
        }
        f.overrides(json!({"Documents/計算.xlsx":{"body":"計算結果を確認した。銀行の入金予定を翌月の資金繰りへ反映する。","metadata":if formula{json!({"modified_by":"千田","created":"2026-02-01"})}else{json!({})}}}));
        f.run(if fail { "recalc-fail" } else { "ok" }, true);
        let tools: Vec<Value> = read(&f.root.join("tool-calls.jsonl"))
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .filter(|v: &Value| v[0] == "stamp" || v[0] == "recalc")
            .collect();
        if fail {
            assert!(tools.iter().all(|v| v[0] == "recalc"));
            assert!(
                string(&f.state()["failures"]["Documents/計算.xlsx"]).contains("conversion failed")
            );
        } else if formula {
            assert_eq!(
                tools.iter().map(|v| string(&v[0])).collect::<Vec<_>>(),
                vec!["recalc", "stamp"]
            );
            let args = tools[1][1].as_array().unwrap();
            let i = args.iter().position(|v| v == "--modified-by").unwrap();
            assert_eq!(args[i + 1], "千田");
            let i = args.iter().position(|v| v == "--created").unwrap();
            assert_eq!(args[i + 1], "2026-02-01");
        } else {
            assert_eq!(tools.len(), 1);
            assert_eq!(tools[0][0], "stamp");
            assert!(
                !tools[0][1]
                    .as_array()
                    .unwrap()
                    .contains(&json!("--created"))
            );
        }
    }
}
#[test]
fn prompt_uses_references_not_large_source_bodies_and_other_active_plans() {
    let f = Fixture::new();
    write(
        &f.root.join(format!("progress/{P}/facts.md")),
        "F".repeat(200_000),
    );
    write(
        &f.root.join(format!("templates/{P}/README.md")),
        "PRIVATE_DOCUMENT_BODY",
    );
    write(
        &f.root.join(format!("progress/{P}/b002.request.md")),
        "OTHER_REQUEST_BODY",
    );
    write(
        &f.root.join(format!("progress/{P}/b002.md")),
        format!("{HEADER}| Documents/別.txt | 2026-03-06 | text | OTHER_PLAN_BODY | | |\n"),
    );
    write(&f.root.join(format!("scratch/{P}/b002/state.json")), "{}");
    f.planned();
    let prompts = f.lines("prompts.jsonl");
    let prompt = prompts
        .iter()
        .map(string)
        .find(|p| p.contains("\"stage\":\"plan\""))
        .unwrap();
    for text in [
        "PRIVATE_DOCUMENT_BODY",
        "OTHER_REQUEST_BODY",
        "OTHER_PLAN_BODY",
        &"F".repeat(100),
    ] {
        assert!(!prompt.contains(text));
    }
    for path in [
        format!("personas/{P}.md"),
        format!("templates/{P}/README.md"),
        format!("progress/{P}/facts.md"),
        format!("progress/{P}/b002.request.md"),
        format!("progress/{P}/b002.md"),
    ] {
        assert!(prompt.contains(&path));
    }
    assert!(prompt.contains("範囲：月次報告"));
    assert!(prompt.len() < 60 * 1024);
    for a in f.lines("argv.jsonl") {
        assert!(
            a.as_array()
                .unwrap()
                .iter()
                .all(|v| !string(v).contains("BATCH_CONTEXT"))
        );
    }
}
#[test]
fn oversized_request_and_template_rejected_before_codex() {
    for request in [true, false] {
        let f = Fixture::new();
        if request {
            write(
                &f.root.join(format!("progress/{P}/b001.request.md")),
                "依".repeat(21000),
            );
        } else {
            write(&f.root.join("prompts/templates.md"), "T".repeat(61441));
        }
        let out = f.cli(&["run", "p01", "b001"], "ok", false);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("60 KiB"));
        assert!(stderr.contains(if request {
            "依頼本文="
        } else {
            "ひな形=61441 bytes"
        }));
        assert!(stderr.contains("BATCH_CONTEXT="));
        assert!(!f.scratch().join("calls.json").exists());
    }
}
#[test]
fn review_prompts_do_not_contain_producer_output() {
    let f = Fixture::new();
    write(&f.root.join("producer-note.md"), "PRODUCER_SECRET");
    f.run("ok", true);
    let stages = f.lines("contexts.jsonl");
    let prompts = f.lines("prompts.jsonl");
    for (stage, prompt) in stages.iter().zip(&prompts) {
        if string(&stage["stage"]).ends_with("-review") {
            assert!(!string(prompt).contains("PRODUCER_SECRET"));
            assert!(string(prompt).contains(&format!("progress/{P}/b001.md")));
        }
    }
}
#[test]
fn real_checker_and_manifest_contract_and_source_repair() {
    let f = Fixture::new();
    f.real("check");
    f.real("manifest");
    f.run("ok", true);
    assert_eq!(f.state()["count"], 2);
    f.accepted();
    let manifest = read(&f.root.join(format!("manifests/{P}.tsv")));
    assert_eq!(manifest.lines().count(), 2);
    assert_eq!(manifest.lines().next().unwrap().split('\t').count(), 4);
    let f = Fixture::new();
    f.real("check");
    f.run("number-once", true);
    assert_eq!(f.calls()["draft"], 1);
    assert_eq!(f.calls()["build"], 2);
    assert!(read(&f.artifact(FIRST)).contains("1240"));
}
#[test]
fn zero_build_pipeline_with_real_check_missing_persona_and_symlink_guard() {
    let f = Fixture::new();
    f.planned();
    let rows = f.rows()[..1].to_vec();
    f.set_plan(&rows, true);
    f.real("check");
    fs::remove_dir_all(f.root.join(format!("people/{P}"))).unwrap();
    f.run("draft-reject-always", true);
    assert_eq!(f.state()["count"], 0);
    assert!(!f.root.join(format!("people/{P}")).exists());
    assert!(read(&f.scratch().join("logs/final-check.log")).contains("passed: 0, failed: 0"));
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_personaCorpus"))
        .args(["check", "p99", "--batch", "b001"])
        .env("CORPUS_BASE", &f.root)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        format!("{}{}", stdout(&out), String::from_utf8_lossy(&out.stderr))
            .contains("persona not found")
    );
    std::os::unix::fs::symlink(f.root.join("progress"), f.root.join(format!("people/{P}")))
        .unwrap();
    let mut s = f.state();
    s["status"] = json!("failed");
    s["completed"]
        .as_object_mut()
        .unwrap()
        .remove("final-check");
    f.save(&s);
    let out = f.cli(&["run", "p01", "b001"], "ok", false);
    assert!(String::from_utf8_lossy(&out.stderr).contains("symlink"));
}
#[test]
fn grouped_extension_targets_and_status_report() {
    let f = Fixture::new();
    write(
        &f.root.join(format!("personas/{P}.md")),
        "---\nperiod: 2026-01-01..2026-12-31\n---\n## 形式の目安\n| pdf（テキスト） | 16% |\n| pdf（スキャン） | 9% |\n| png・jpg | 4% |\n| txt・md | 3% |\n",
    );
    write(
        &f.root.join(format!("manifests/{P}.tsv")),
        "file.pdf\thash\n",
    );
    let out = stdout(&f.cli(&["status", "p01"], "ok", true));
    assert!(out.contains("差 +75.0 pt"));
    assert!(out.contains("jpg・png"));
}
#[test]
fn command_argument_contracts_and_missing_request() {
    let f = Fixture::new();
    for args in [
        vec!["findings", "--since", "2020-01-01", "--persona", "p01"],
        vec!["status"],
    ] {
        f.cli(&args, "ok", true);
    }
    for args in [
        vec!["run", "p01"],
        vec!["status", "p01", "b001", "extra"],
        vec!["accept", "p01", "b001", "--rebuild"],
        vec!["discard", "p01", "b001"],
        vec!["findings", "p01"],
        vec!["start", "p01", "b001", "--wait-lock"],
    ] {
        let out = f.command(&args, "ok").output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
    fs::remove_file(f.root.join(format!("progress/{P}/b001.request.md"))).unwrap();
    let out = f.cli(&["start", "p01", "b001"], "ok", false);
    assert!(String::from_utf8_lossy(&out.stderr).contains("依頼なし"));
}
fn rows_named(f: &Fixture, names: &[String]) -> Vec<Value> {
    let first = f.rows()[0].clone();
    names
        .iter()
        .map(|p| {
            let mut row = first.clone();
            row["パス"] = json!(p);
            row
        })
        .collect()
}
#[test]
fn weighted_build_and_ten_file_draft_review_groups() {
    let f = Fixture::new();
    f.planned();
    let rows = rows_named(
        &f,
        &(0..23)
            .map(|i| format!("Documents/連絡-{i}.txt"))
            .collect::<Vec<_>>(),
    );
    f.set_plan(&rows, true);
    f.run("ok", true);
    let calls = f.calls();
    assert_eq!(calls["build"], 4);
    assert_eq!(calls["build-review"], 3);
    assert_eq!(calls["draft"], 3);
    assert_eq!(calls["draft-review"], 3);
}
#[test]
fn expensive_builds_group_separately_from_lightweight_documents() {
    let f = Fixture::new();
    f.planned();
    let rows = rows_named(
        &f,
        &(0..8)
            .map(|i| format!("Documents/{i}.{}", if i < 2 { "pptx" } else { "eml" }))
            .collect::<Vec<_>>(),
    );
    f.set_plan(&rows, true);
    f.run("ok", true);
    let builds = f.contexts("build");
    let mut sizes: Vec<_> = builds
        .iter()
        .map(|c| c["rows"].as_array().unwrap().len())
        .collect();
    sizes.sort();
    assert_eq!(sizes, vec![2, 6]);
    assert_eq!(f.state()["build_groups"].as_object().unwrap().len(), 2);
    assert_eq!(
        f.contexts("build-review")[0]["rows"]
            .as_array()
            .unwrap()
            .len(),
        8
    );
}
#[test]
fn custom_weights_allow_oversize_singleton_and_fractional_lightweight_group() {
    let f = Fixture::new();
    f.planned();
    let mut names = vec!["Documents/a.pptx".to_string()];
    names.extend((0..6).map(|i| format!("Documents/連絡-{i}.eml")));
    let rows = rows_named(&f, &names);
    f.set_plan(&rows, true);
    write(
        &f.root.join("config/limits.json"),
        json!({"max_build_weight":2,"build_weights":{"pptx":9,"other":0.5}}).to_string(),
    );
    f.run("ok", true);
    let builds = f.contexts("build");
    let mut sizes: Vec<_> = builds
        .iter()
        .map(|c| c["rows"].as_array().unwrap().len())
        .collect();
    sizes.sort();
    assert_eq!(sizes, vec![1, 2, 4]);
    assert!(
        builds
            .iter()
            .any(|c| c["rows"].as_array().unwrap().len() == 1
                && c["rows"][0]["パス"] == "Documents/a.pptx")
    );
}
#[test]
fn default_weights_preserve_method_and_extension_distinctions() {
    let f = Fixture::new();
    f.planned();
    let mut rows = vec![];
    for (i, (ext, method)) in [
        ("xlsx", "office:t.xlsx"),
        ("png", "handwriting"),
        ("pdf", "scan:t.pdf"),
        ("pdf", "tex:t.tex"),
        ("docx", "office:t.docx"),
        ("pdf", "office:a.docx"),
    ]
    .iter()
    .enumerate()
    {
        let mut row = f.rows()[0].clone();
        row["パス"] = json!(format!("Documents/連絡-{i}.{ext}"));
        row["作り方"] = json!(method);
        rows.push(row);
    }
    f.set_plan(&rows, true);
    write(
        &f.root.join("config/limits.json"),
        json!({"max_build_weight":2,"build_weights":{"other":0.5}}).to_string(),
    );
    f.run("ok", true);
    let groups = f.contexts("build");
    assert_eq!(groups.len(), 5);
    assert_eq!(
        groups
            .iter()
            .map(|g| g["rows"].as_array().unwrap().len())
            .collect::<Vec<_>>()
            .iter()
            .sum::<usize>(),
        6
    );
    assert!(
        groups
            .iter()
            .any(|g| g["rows"].as_array().unwrap().len() == 2
                && g["rows"][0]["パス"] == rows[4]["パス"]
                && g["rows"][1]["パス"] == rows[5]["パス"])
    );
}
#[test]
fn partial_success_continues_same_round_with_explanation_and_no_retry() {
    let f = Fixture::new();
    f.run("skip-continuation-once", true);
    let builds = f.contexts("build");
    assert_eq!(
        builds
            .iter()
            .map(|c| c["rows"].as_array().unwrap().len())
            .collect::<Vec<_>>(),
        vec![2, 1]
    );
    assert!(builds.iter().all(|c| c["round"] == 0));
    assert_eq!(builds[1]["continuation"], 1);
    assert!(string(&builds[1]["continuation_output"][FIRST]).contains("写真生成ができなかった"));
    assert_eq!(builds[1]["reasons"], json!({}));
    assert_eq!(f.state()["build_retries"], 0);
    assert_eq!(f.state()["build_history"][0]["failures"], json!({}));
    assert!(
        read(&f.root.join(format!("progress/{P}/b001.result.md")))
            .split("## 続きを使った行")
            .nth(1)
            .unwrap()
            .contains(FIRST)
    );
    assert!(
        stdout(&f.cli(&["status", "p01", "b001"], "ok", true))
            .contains("成形の組 1 / 続きを使った行 1 件")
    );
}
#[test]
fn exhausted_continuations_record_missing_once_and_include_final_output() {
    let f = Fixture::new();
    f.run("skip-build-always", true);
    let builds = f.contexts("build");
    assert_eq!(builds.len(), 9);
    for (i, c) in builds.iter().enumerate() {
        assert_eq!(c["round"], i / 3);
        assert_eq!(c["continuation"], i % 3);
    }
    let state = f.state();
    assert!(string(&state["failures"][FIRST]).contains("planned file missing"));
    let events: Vec<_> = state["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e[5] == "plan")
        .collect();
    assert_eq!(events.len(), 1);
    assert!(string(&events[0][7]).contains("写真生成ができなかった"));
    for p in [
        f.plan(),
        f.root.join(format!("progress/{P}/b001.result.md")),
    ] {
        assert!(read(&p).contains("写真生成ができなかった"));
    }
}
#[test]
fn eventual_build_success_does_not_record_transient_missing_failure_and_rebuild_restores_content() {
    let f = Fixture::new();
    f.run("skip-build-once", true);
    assert_eq!(f.state()["pending"], 0);
    assert!(!read(&f.root.join("progress/findings.tsv")).contains("planned file missing"));
    let f = Fixture::new();
    f.run("skip-build-always", true);
    f.accepted();
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    assert_eq!(f.state()["pending"], 0);
    assert!(!read(&f.plan()).contains("成形待ち："));
    assert_eq!(
        read(&f.plan())
            .matches("案件の判断と相手への連絡。")
            .count(),
        2
    );
}
#[test]
fn continuation_budget_survives_resume_and_global_slot_limit() {
    let mut f = Fixture::new();
    write(&f.root.join("events-enabled"), "");
    write(
        &f.root.join("config/limits.json"),
        "{\"max_build_weight\":1}",
    );
    f.env.insert("CORPUS_MAX_CODEX".into(), "1".into());
    f.run("skip-continuation-once", true);
    let mut active = 0;
    let mut maximum = 0;
    for e in f.lines("events.jsonl") {
        if e[0] == "start" {
            active += 1;
        } else {
            active -= 1;
        }
        maximum = maximum.max(active);
    }
    assert_eq!((maximum, active), (1, 0));
    assert_eq!(f.state()["build_retries"], 0);
    let mut s = f.state();
    s["status"] = json!("failed");
    s["completed"]
        .as_object_mut()
        .unwrap()
        .remove("build-complete");
    s["completed"]
        .as_object_mut()
        .unwrap()
        .remove("build-r0-g0");
    s["build_runs"]["build-r0-g0"]["completed"] = json!(3);
    fs::remove_file(f.artifact(FIRST)).unwrap();
    f.save(&s);
    let before = f.contexts("build").len();
    f.run("skip-build-always", true);
    assert!(
        f.contexts("build")[before..]
            .iter()
            .all(|c| c["round"] != 0)
    );
}
#[test]
fn root_strays_quarantined_while_tracked_ignored_and_existing_paths_preserved() {
    let f = Fixture::new();
    write(
        &f.root.join(".gitignore"),
        "scratch/\n.venv/\nignored.txt\n",
    );
    f.git(&["add", ".gitignore"]);
    f.git(&["commit", "-qm", "Ignore temporary files"]);
    write(&f.root.join("before.txt"), "before");
    let tracked = fs::read(f.root.join("bin/batch")).unwrap();
    f.run("stray", true);
    assert!(!f.root.join("unexpected.txt").exists());
    assert!(!f.root.join("unexpected-dir").exists());
    assert!(f.root.join("before.txt").exists());
    assert!(f.root.join("ignored.txt").exists());
    assert!(f.root.join("config/new.json").exists());
    assert_eq!(fs::read(f.root.join("bin/batch")).unwrap(), tracked);
    assert!(
        walkdir::WalkDir::new(f.scratch().join("work"))
            .into_iter()
            .flatten()
            .any(|e| e.path().ends_with("stray/unexpected.txt"))
    );
    assert!(
        read(&f.root.join(format!("progress/{P}/b001.result.md")))
            .contains("repo の直下に作られたファイル：unexpected.txt（build、")
    );
}
#[test]
fn auxiliary_rejects_scratch_symlink_escaping_repo() {
    let f = Fixture::new();
    let external = tempfile::tempdir().unwrap();
    write(&external.path().join("brief.md"), "instruction");
    std::os::unix::fs::symlink(external.path(), f.root.join("scratch/escape")).unwrap();
    let brief = f.root.join("scratch/escape/brief.md");
    let output = f.root.join("scratch/escape/out.md");
    let out = f.cli(
        &[
            "codex-once",
            "--brief",
            brief.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
        ],
        "ok",
        false,
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("scratch"));
    assert!(!external.path().join("out.md").exists());
}
#[test]
fn concurrent_stray_records_all_candidate_executions_and_failed_run_preserves_ignored_children() {
    let mut f = Fixture::new();
    write(
        &f.root.join("config/limits.json"),
        "{\"max_build_weight\":1}",
    );
    f.env.insert("CORPUS_MAX_CODEX".into(), "2".into());
    f.run("parallel-stray", true);
    let state = f.state();
    let records: Vec<_> = state["strays"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["name"] == "shared-stray.txt")
        .collect();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["candidates"].as_array().unwrap().len(), 2);
    assert!(f.root.join(string(&records[0]["destination"])).is_file());
    let f = Fixture::new();
    write(&f.root.join(".gitignore"), "scratch/\nmixed/keep.txt\n");
    f.git(&["add", ".gitignore"]);
    f.git(&["commit", "-qm", "Ignore protected child"]);
    write(&f.root.join("mixed-stray-enabled"), "");
    f.run("fail", false);
    assert!(f.root.join("mixed/keep.txt").exists());
    assert!(!f.root.join("mixed/move.txt").exists());
    assert_eq!(f.state()["strays"].as_array().unwrap().len(), 2);
}
#[test]
fn missing_output_extracts_row_section_and_unlabelled_reason() {
    for note in [
        format!(
            "## 作れなかった行\n- {FIRST}\n  画像生成が利用できない。\n- {SECOND}: 完了\n別の所見"
        ),
        "全体が利用上限".into(),
    ] {
        let f = Fixture::new();
        write(&f.root.join("producer-note.md"), &note);
        f.run("skip-build-always", true);
        let continuation = f
            .contexts("build")
            .into_iter()
            .find(|c| c["continuation"] == 1)
            .unwrap();
        let reason = string(&continuation["continuation_output"][FIRST]);
        if note.starts_with('#') {
            assert!(reason.contains("画像生成が利用できない"));
            assert!(!reason.contains(SECOND));
            assert!(!reason.contains("別の所見"));
        } else {
            assert_eq!(reason, note);
        }
    }
}
#[test]
fn large_batch_context_rejected_before_draft_and_unicode_casefold_duplicates_detected() {
    let f = Fixture::new();
    f.planned();
    let mut rows = rows_named(
        &f,
        &(0..10)
            .map(|i| format!("Documents/連絡-{i}.txt"))
            .collect::<Vec<_>>(),
    );
    for row in &mut rows {
        row["内容"] = json!("詳".repeat(7000));
    }
    f.set_plan(&rows, true);
    f.run("ok", false);
    assert!(string(&f.state()["reason"]).contains("BATCH_CONTEXT="));
    assert!(f.calls().get("draft").is_none());
    let f = Fixture::new();
    f.overrides(json!({FIRST:{"body":"Straße alpha bravo charlie delta echo foxtrot golf hotel india juliet"},SECOND:{"body":"STRASSE alpha bravo charlie delta echo foxtrot golf hotel india juliet"}}));
    f.run("ok", true);
    assert_eq!(f.state()["draft_failures"].as_object().unwrap().len(), 2);
}

#[test]
fn coordinator_selects_sol_for_a_pending_rebuild() {
    let f = Fixture::new();
    f.run("reject-always", true);
    let request = f.root.join(format!("progress/{P}/b001.request.md"));
    fs::write(
        &request,
        format!("{}\n- 再制作の担当：gpt-6.2-sol\n", read(&request)),
    )
    .unwrap();
    f.cli(&["run", "p01", "b001", "--rebuild"], "ok", true);
    assert_eq!(f.state()["producer"], "gpt-6.2-sol");
}

#[test]
fn coordinator_selects_sol_before_the_request_is_tracked() {
    let f = Fixture::new();
    f.run("draft-reject-always", true);
    let judgment = format!("progress/{P}/b001.judgment.md");
    write(&f.root.join(&judgment), "- 再制作の担当：gpt-6.2-sol\n");
    f.cli(&["run", "p01", "b001", "--redraft"], "ok", true);
    assert!(read(&f.scratch().join("prompts.jsonl")).contains(&judgment));
    assert_eq!(f.state()["producer"], "gpt-6.2-sol");
}

#[test]
fn versioned_support_scope_reference() {
    let f = Fixture::new();
    f.overrides(json!({
        FIRST: {"body": "Match the accompanying support scope HBC-JDH-20260716-SVC-01 v1.0 before issuing the renewal."},
        SECOND: {"body": "Check support scope X17 before issuing the renewal."}
    }));
    f.run("ok", true);
    assert!(f.state()["draft_failures"].get(FIRST).is_none());
    assert!(string(&f.state()["draft_failures"][SECOND]).contains("制作の痕跡"));
}

#[test]
fn failed_accept_commit_preserves_batch_for_retry() {
    let f = Fixture::new();
    f.run("ok", true);
    let hook = f.root.join(".git/hooks/pre-commit");
    executable(&hook, "#!/bin/sh\nexit 1\n");
    let original = read(&f.root.join("progress/batches.tsv"));
    let plan = read(&f.plan());
    f.cli(&["accept", "p01", "b001", "--drop", FIRST], "ok", false);
    assert_eq!(read(&f.root.join("progress/batches.tsv")), original);
    assert_eq!(read(&f.plan()), plan);
    assert!(f.artifact(FIRST).exists());
    assert!(f.source(FIRST).exists());
    assert!(f.git(&["diff", "--cached", "--name-only"]).is_empty());
    fs::remove_file(hook).unwrap();
    f.cli(&["accept", "p01", "b001", "--drop", FIRST], "ok", true);
    assert!(!f.artifact(FIRST).exists());
}

#[test]
fn acceptance_commit_survives_failed_scratch_cleanup() {
    let f = Fixture::new();
    f.run("ok", true);
    executable(
        &f.root.join(".git/hooks/post-commit"),
        &format!("#!/bin/sh\nmkdir scratch/{P}/b001/state.json.tmp\n"),
    );
    let out = f.cli(&["accept", "p01", "b001"], "ok", true);
    let head = f.git(&["rev-parse", "HEAD"]);
    assert!(stdout(&out).contains(&format!("batch-commit: {}", head.trim())));
    assert!(
        f.git(&["show", "HEAD:progress/batches.tsv"])
            .contains("accepted")
    );
}

#[test]
fn production_batch_exports_only_confirmed_usage_limit_as_exit_76() {
    for (mode, code) in [("usage-limit", 76), ("raw-exit-76", 1)] {
        let f = Fixture::new();
        let result = f.cli(&["run", "p01", "b001"], mode, false);
        assert_eq!(result.status.code(), Some(code), "{mode}");
        if code == 76 {
            assert_eq!(f.state()["reason"], "利用上限");
            assert!(string(&f.state()["failure_tail"]).contains("Try again"));
        }
    }
}

#[test]
fn codex_exit_does_not_wait_for_descendant_stderr() {
    let f = Fixture::new();
    let brief = f.root.join("scratch/brief.md");
    let output = f.root.join("scratch/out.md");
    write(&brief, "instruction");
    executable(
        &f.root.join("fake-codex"),
        "#!/bin/sh\ncat >/dev/null\nsleep 4 >/dev/null &\nprintf \"ERROR: You've hit your usage limit. Try again\\n\" >&2\nexit 1\n",
    );
    let start = std::time::Instant::now();
    let result = f
        .command(
            &[
                "codex-once",
                "--brief",
                brief.to_str().unwrap(),
                "--output",
                output.to_str().unwrap(),
            ],
            "ok",
        )
        .output()
        .unwrap();
    assert!(start.elapsed() < std::time::Duration::from_secs(3));
    assert_eq!(result.status.code(), Some(76));
    assert!(String::from_utf8_lossy(&result.stderr).contains("Try again"));
    let slot = fs::File::open(f.root.join("scratch/.slots/0")).unwrap();
    assert!(fs2::FileExt::try_lock_exclusive(&slot).is_ok());
}

#[test]
fn acceptance_commits_only_its_rows_in_shared_ledgers() {
    let f = Fixture::new();
    f.run("ok", true);
    let batches = f.root.join("progress/batches.tsv");
    let findings = f.root.join("progress/findings.tsv");
    let other = "p02-interrupted";
    let old_batch = format!("{other}\tb001\t2026-03-06\t2\t0\t0\t0\t0\tdone\t0.00\n");
    write(&batches, format!("{}{old_batch}", read(&batches)));
    f.git(&["add", "progress/batches.tsv", "progress/findings.tsv"]);
    f.git(&["commit", "-qm", "Record completed production"]);
    write(
        &batches,
        read(&batches).replace(&old_batch, &old_batch.replace("\tdone\t", "\taccepted\t")),
    );
    let other_finding =
        format!("2026-03-06\t{other}\tb001\tcoordinator\t0\tother\tother.txt\tInterrupted\n");
    write(&findings, format!("{}{other_finding}", read(&findings)));

    f.cli(&["accept", "p01", "b001", "--drop", FIRST], "ok", true);
    let committed = f.git(&["show", "HEAD:progress/batches.tsv"]);
    assert!(committed.contains(&old_batch), "{committed}");
    assert!(
        committed
            .lines()
            .any(|row| row.starts_with(P) && row.contains("\taccepted\t"))
    );
    let committed_findings = f.git(&["show", "HEAD:progress/findings.tsv"]);
    assert!(!committed_findings.contains(other));
    assert!(committed_findings.contains("coordinator"));
    assert!(read(&batches).contains(&old_batch.replace("\tdone\t", "\taccepted\t")));
    assert!(read(&findings).contains(&other_finding));
    assert!(f.git(&["diff", "--cached", "--name-only"]).is_empty());

    let status = std::process::Command::new(env!("CARGO_BIN_EXE_personaCorpus"))
        .args(["autopilot", "status"])
        .current_dir(&f.root)
        .env("CORPUS_BASE", &f.root)
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    assert!(stdout(&status).contains(&format!("受入 commit が HEAD にない: {other}/b001")));
}

#[test]
fn resume_archives_only_confirmed_pdf_sidecar() {
    use sha2::{Digest, Sha256};
    let f = Fixture::new();
    f.planned();
    let mut rows = f.rows();
    rows[0]["パス"] = json!("Documents/Review notes.pdf");
    f.set_plan(&rows, true);
    f.run("final-fail", false);
    let name = "Documents/Review notes-1_1.png";
    let image = f.artifact(name);
    let digest = format!("{:x}", Sha256::digest(b"review image"));
    write(
        &f.plan().with_file_name("b001.judgment.md"),
        format!("- PDF検査副生成物の退避：{digest} {name}\n"),
    );
    let record = format!("progress/{P}/b001.judgment.md");
    f.git(&["add", "--", &record]);
    f.git(&["commit", "-m", "Confirm PDF sidecar", "--", &record]);
    executable(
        &f.root.join("bin/check"),
        &format!("#!/bin/sh\ntest ! -e 'people/{P}/{name}'\n"),
    );
    write(&image, "changed");
    f.run("ok", false);
    assert_eq!(read(&image), "changed");
    write(&image, "review image");
    f.run("ok", true);
    assert!(!image.exists());
    assert!(
        walkdir::WalkDir::new(f.scratch())
            .into_iter()
            .flatten()
            .any(|e| e.file_name() == "Review notes-1_1.png" && read(e.path()) == "review image")
    );
}
