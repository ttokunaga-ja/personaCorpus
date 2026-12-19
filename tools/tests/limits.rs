#[path = "common/space.rs"]
mod space;
use std::{fs, path::Path, process::Command};

#[test]
fn batch_refuses_admission_below_thirty_gigabytes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("repo");
    for d in ["personas", "progress/p01-test", "scratch", "ops/bin"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    fs::write(
        root.join("personas/p01-test.md"),
        "---\nperiod: 2026-01-01..2026-12-31\ntimezone: UTC\n---\n",
    )
    .unwrap();
    fs::write(
        root.join("progress/p01-test/b001.request.md"),
        "# request\n件数の目安：1\n",
    )
    .unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_personaCorpus"));
    space::set_available(&mut command, temp.path(), &root, 29_999_999_999);
    let output = command
        .args(["batch", "start", "p01", "b001"])
        .current_dir(&root)
        .env("CORPUS_BASE", &root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("30,000,000,000"),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!root.join("scratch/p01-test/b001/state.json").exists());
    assert!(!Path::new(&root.join("ops/jobs/personaCorpus/p01-b001")).exists());
}
