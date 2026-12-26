use crate::manifest;
use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use fs2::FileExt;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
const ROAD: [&str; 7] = [
    "batch",
    "範囲",
    "件数の目安",
    "重点",
    "含めたいもの",
    "避けるもの",
    "状態",
];
const ACTIVE: [&str; 5] = ["running", "stalled", "stdin-wait", "limit", "unknown"];
#[derive(Parser)]
#[command(bin_name = "personaCorpus autopilot")]
struct Cli {
    #[command(subcommand)]
    action: Action,
}
#[derive(clap::Args, Default)]
struct Limits {
    /// Stop launching batches and roadmaps at this usage percentage until manual start.
    #[arg(long)]
    soft_limit: Option<f64>,
    /// Interrupt active jobs and pause until start at this usage percentage.
    #[arg(long)]
    hard_limit: Option<f64>,
    /// Repository-wide maximum concurrent Codex sessions.
    #[arg(long)]
    max_parallel: Option<std::num::NonZeroUsize>,
    /// Minimum available memory in MiB to launch a session (default 5%, 0 disables).
    #[arg(long)]
    min_memory_mib: Option<u64>,
}

#[derive(Subcommand)]
enum Action {
    /// Start or resume background production. Limits persist across restarts.
    Start {
        #[command(flatten)]
        limits: Limits,
        /// Comma-separated persona IDs (default all).
        #[arg(long)]
        personas: Option<String>,
        /// Target files per persona (default last target, initially 300).
        #[arg(long)]
        target: Option<i64>,
    },
    /// Show or update live limits without starting production.
    Limits {
        #[command(flatten)]
        limits: Limits,
        /// Clear all CLI overrides, including both usage thresholds.
        #[arg(long, conflicts_with_all = ["soft_limit","hard_limit","max_parallel","min_memory_mib"])]
        reset: bool,
    },
    /// Run in the foreground.
    Run {
        #[command(flatten)]
        limits: Limits,
        /// Comma-separated persona IDs (default all).
        #[arg(long)]
        personas: Option<String>,
        /// Target files per persona (default last target, initially 300).
        #[arg(long)]
        target: Option<i64>,
    },
    /// Process one iteration.
    Once {
        #[command(flatten)]
        limits: Limits,
        /// Comma-separated persona IDs (default all).
        #[arg(long)]
        personas: Option<String>,
        /// Target files per persona (default last target, initially 300).
        #[arg(long)]
        target: Option<i64>,
    },
    /// Show progress, resource headroom and stop reasons.
    Status {
        /// Comma-separated persona IDs (default all).
        #[arg(long)]
        personas: Option<String>,
        /// Target files per persona (default last target, initially 300).
        #[arg(long)]
        target: Option<i64>,
    },
    /// Drain active batches, or stop the loop immediately with --now.
    Stop {
        #[arg(long)]
        now: bool,
    },
    /// Show Codex usage or set stop thresholds. Both require manual `start`
    /// even after a reset. --stop-at lets current batches finish through
    /// acceptance. --kill-at interrupts running jobs for retry on restart.
    Usage {
        #[arg(long)]
        stop_at: Option<f64>,
        #[arg(long)]
        kill_at: Option<f64>,
        #[arg(long)]
        off: bool,
        /// Ignore readings made so far (after a reset ticket on the same account).
        #[arg(long)]
        recheck: bool,
    },
    /// Pause at once: no new Codex session starts anywhere (batch stages,
    /// audits, coordinator), running sessions finish and their batches wait;
    /// the loop does nothing (no acceptance). Lasts until `start`. With
    /// --at-usage, the loop pauses itself once the Codex usage reaches it, and
    /// stays paused after the window resets.
    Pause {
        #[arg(long)]
        at_usage: Option<f64>,
        /// Force stop now: also cut off the running Codex sessions.
        #[arg(long, conflicts_with = "at_usage")]
        kill: bool,
    },
    /// Reserve the next stage's target: it starts once every persona is within
    /// one batch of its current goal.
    Next {
        target: Option<i64>,
        #[arg(long)]
        clear: bool,
    },
    /// Answer a question the coordinator left for the user (item as shown in status).
    Answer {
        item: String,
        text: String,
        /// The user approved deleting this many accepted files in the coordinator's next merge.
        #[arg(long)]
        allow_delete: Option<usize>,
    },
}
/// One rate-limit window from Codex's own session log.
struct Window {
    used: f64,
    minutes: i64,
    resets_at: Option<i64>,
}
impl Window {
    fn label(&self) -> String {
        match self.minutes {
            10080 => "週".into(),
            m if m % 60 == 0 => format!("{} 時間", m / 60),
            m => format!("{m} 分"),
        }
    }
    fn reset(&self) -> String {
        self.resets_at
            .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
            .map(|t| {
                t.with_timezone(&chrono::FixedOffset::east_opt(9 * 3600).unwrap())
                    .format("%m/%d %H:%M")
                    .to_string()
            })
            .unwrap_or("不明".into())
    }
}
/// When the Codex login last changed: the mtime of auth.json next to the
/// sessions (Unix seconds, 0 when absent). Only the time is read.
fn login_time() -> f64 {
    codex_sessions()
        .parent()
        .map(|d| d.join("auth.json"))
        .and_then(|p| p.metadata().and_then(|m| m.modified()).ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0., |d| d.as_secs_f64())
}
fn codex_sessions() -> PathBuf {
    if let Ok(d) = std::env::var("AUTOPILOT_CODEX_SESSIONS") {
        return d.into();
    }
    std::env::var("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".codex"))
        .join("sessions")
}
/// When a session log began: the timestamp on its first line (Unix seconds).
fn session_start(f: &Path) -> Option<i64> {
    use std::io::BufRead;
    let mut line = String::new();
    std::io::BufReader::new(fs::File::open(f).ok()?)
        .read_line(&mut line)
        .ok()?;
    let e: Value = serde_json::from_str(&line).ok()?;
    chrono::DateTime::parse_from_rfc3339(e["timestamp"].as_str()?)
        .ok()
        .map(|t| t.timestamp())
}
/// The latest rate-limit snapshot in the newest Codex session logs
/// (sessions/YYYY/MM/DD/rollout-*.jsonl) that began at or after `cutoff`.
/// Sessions begun under an earlier login keep reporting that account, however
/// late they write. Empty when none is found.
fn codex_usage(cutoff: i64) -> Vec<Window> {
    let mut days = Vec::new();
    for y in list(&codex_sessions()) {
        for m in list(&y) {
            days.extend(list(&m));
        }
    }
    days.sort();
    let mut files = Vec::new();
    for d in days.iter().rev().take(2) {
        for f in list(d) {
            let recent = f
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|t| chrono::DateTime::<chrono::Utc>::from(t).timestamp() >= cutoff);
            if f.extension().is_some_and(|e| e == "jsonl") && recent {
                if let Some(start) = session_start(&f).filter(|s| *s >= cutoff) {
                    files.push((start, f));
                }
            }
        }
    }
    files.sort();
    let mut best: Option<(String, Value)> = None;
    // Sessions that failed at the limit record no reading: look back until ten
    // sessions with readings are found.
    let mut with_readings = 0;
    for (_, f) in files.iter().rev() {
        if with_readings >= 10 {
            break;
        }
        let Ok(text) = fs::read_to_string(f) else {
            continue;
        };
        if text.contains("\"used_percent\"") {
            with_readings += 1;
        }
        for line in text.lines().filter(|l| l.contains("\"rate_limits\"")) {
            let Ok(e) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let limits = &e["payload"]["rate_limits"];
            let at = e["timestamp"].as_str().unwrap_or("").to_string();
            // Some limit kinds carry no window (primary and secondary are null).
            let has_window = ["primary", "secondary"]
                .iter()
                .any(|k| limits[*k]["used_percent"].is_number());
            if has_window && best.as_ref().is_none_or(|(t, _)| at > *t) {
                best = Some((at, limits.clone()));
            }
        }
    }
    let Some((_, limits)) = best else {
        return Vec::new();
    };
    ["primary", "secondary"]
        .iter()
        .filter_map(|k| {
            let w = &limits[*k];
            w["used_percent"].as_f64().map(|used| Window {
                used,
                minutes: w["window_minutes"].as_i64().unwrap_or(0),
                resets_at: w["resets_at"].as_i64(),
            })
        })
        .collect()
}
/// The smallest ordinary batch on a roadmap.
const MIN_ROW: i64 = 30;
const SOFT_STOP: &str = "soft-stop";
const SOFT_REASON: &str = "安全停止中（利用枠リセット後も `start` で再開）";

/// Honor the autopilot's recorded stop as well as live usage.
/// Other drivers (`personaCorpus rename run`) use it to stop launching Codex jobs.
pub(crate) fn usage_stopped(root: &Path) -> Option<String> {
    let home = root.join("scratch/autopilot");
    if home.join(SOFT_STOP).exists() {
        return Some(SOFT_REASON.into());
    }
    let limit = read(&home.join("usage-stop"))
        .ok()?
        .trim()
        .parse::<f64>()
        .ok()?;
    let since = read(&home.join("usage-since"))
        .ok()
        .and_then(|t| t.trim().parse::<i64>().ok())
        .unwrap_or(0);
    let now = chrono::Utc::now().timestamp();
    codex_usage((login_time() as i64).max(since))
        .into_iter()
        .find(|w| w.used >= limit && w.resets_at.is_none_or(|r| now < r))
        .map(|w| {
            format!(
                "Codex の利用枠（{}）{}% が閾値 {limit}% 以上",
                w.label(),
                w.used
            )
        })
}
fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Micros, false)
}
fn epoch() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}
fn read(p: &Path) -> Result<String> {
    Ok(fs::read_to_string(p)?)
}
fn save(p: &Path, v: &Value) -> Result<()> {
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(v)? + "\n")?;
    fs::rename(tmp, p)?;
    Ok(())
}
fn list(p: &Path) -> Vec<PathBuf> {
    let mut v = fs::read_dir(p)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect::<Vec<_>>();
    v.sort();
    v
}
fn regex(s: &str) -> regex::Regex {
    regex::Regex::new(s).unwrap()
}
fn cells(s: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut last = '\0';
    for c in s.chars() {
        if c == '|' && last != '\\' {
            parts.push(String::new())
        } else {
            parts.last_mut().unwrap().push(c)
        }
        last = c;
    }
    parts
}
#[derive(Clone)]
struct Row {
    v: BTreeMap<String, String>,
    line: usize,
}
impl Row {
    fn get(&self, k: &str) -> &str {
        self.v.get(k).map(String::as_str).unwrap_or("")
    }
}
fn table(p: &Path, columns: &[&str], root: &Path) -> Result<Vec<Row>> {
    if !p.exists() {
        bail!(
            "ファイルなし: {}",
            p.strip_prefix(root).unwrap_or(p).display()
        )
    }
    parse_table(p, columns, read(p)?.lines())
}
fn parse_table<'a>(
    p: &Path,
    columns: &[&str],
    lines: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<Row>> {
    let mut header: Option<Vec<String>> = None;
    let mut out = Vec::new();
    for (i, l) in lines.into_iter().enumerate() {
        if !l.trim().starts_with('|') {
            continue;
        }
        let c = cells(l.trim().trim_matches('|'))
            .into_iter()
            .map(|s| s.trim().trim_matches('`').to_string())
            .collect::<Vec<_>>();
        if columns.iter().all(|x| c.iter().any(|v| v == x)) {
            header = Some(c);
            continue;
        }
        let Some(h) = &header else { continue };
        if c.iter().all(|x| regex(r"^:?-+:?$").is_match(x)) {
            continue;
        }
        if c.len() != h.len() {
            bail!("表の列数が不正: {}", p.display())
        }
        out.push(Row {
            v: h.iter().cloned().zip(c).collect(),
            line: i,
        });
    }
    if header.is_none() {
        bail!("表の列が不足: {}", columns.join("、"))
    }
    Ok(out)
}
fn replace_cell(p: &Path, r: &Row, column: &str, value: &str) -> Result<()> {
    let text = read(p)?;
    let mut lines = text.lines().map(str::to_string).collect::<Vec<_>>();
    let header = lines
        .iter()
        .find(|l| l.trim().starts_with('|') && l.contains(column) && l.contains("batch"))
        .context("table header missing")?;
    let h = cells(header.trim().trim_matches('|'))
        .into_iter()
        .map(|s| s.trim().trim_matches('`').to_string())
        .collect::<Vec<_>>();
    let index = h
        .iter()
        .position(|s| s == column)
        .context("column missing")?;
    let mut row = cells(&lines[r.line]);
    row[index + 1] = format!(" {value} ");
    lines[r.line] = row.join("|");
    fs::write(p, lines.join("\n") + "\n")?;
    Ok(())
}
pub(crate) fn lock(root: &Path, name: &str, blocking: bool) -> Result<File> {
    let p = root.join("scratch/.locks").join(format!("{name}.lock"));
    fs::create_dir_all(p.parent().unwrap())?;
    let f = OpenOptions::new().create(true).append(true).open(p)?;
    if blocking {
        FileExt::lock_exclusive(&f)?
    } else {
        FileExt::try_lock_exclusive(&f)?
    }
    Ok(f)
}
fn locked(p: &Path) -> Result<bool> {
    let f = OpenOptions::new().append(true).open(p)?;
    match FileExt::try_lock_exclusive(&f) {
        Ok(()) => Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(true),
        Err(e) => Err(e.into()),
    }
}
fn loop_running(root: &Path) -> Result<bool> {
    match lock(root, "autopilot-loop", false) {
        Ok(_) => Ok(false),
        Err(e)
            if e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::WouldBlock) =>
        {
            Ok(true)
        }
        Err(e) => Err(e),
    }
}
fn ledger_rows(input: impl std::io::Read) -> Result<Vec<BTreeMap<String, String>>> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(input);
    let headers = reader.headers()?.clone();
    Ok(reader
        .records()
        .map(|row| {
            row.map(|row| {
                headers
                    .iter()
                    .map(str::to_string)
                    .zip(row.iter().map(str::to_string))
                    .collect()
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()?)
}
fn ledger(root: &Path) -> Result<Vec<BTreeMap<String, String>>> {
    let path = root.join("progress/batches.tsv");
    let mut rows = if path.exists() {
        ledger_rows(File::open(path)?)?
    } else {
        Vec::new()
    };
    // Batches finished before the ledger existed are recorded only in their result report.
    rows.extend(reported(root)?);
    Ok(rows)
}
fn write_holds(root: &Path, rows: &[Row]) -> Result<()> {
    let mut text = "# 保留\n\n| persona | batch | 理由 | 日時 |\n|---|---|---|---|\n".to_string();
    for r in rows {
        text.push_str(&format!(
            "| {} |\n",
            ["persona", "batch", "理由", "日時"]
                .iter()
                .map(|k| regex(r"[|\r\n\t]").replace_all(r.get(k), " ").into_owned())
                .collect::<Vec<_>>()
                .join(" | ")
        ))
    }
    fs::create_dir_all(root.join("progress"))?;
    fs::write(root.join("progress/holds.md"), text)?;
    Ok(())
}
/// Coordinator checks (progress/checks.tsv): (persona/batch, 判定) in order.
fn check_rows(root: &Path) -> Result<Vec<(String, String)>> {
    let p = root.join("progress/checks.tsv");
    if !p.exists() {
        return Ok(Vec::new());
    }
    let text = read(&p)?;
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    let col = |name: &str| header.iter().position(|h| *h == name);
    let (Some(pi), Some(bi), Some(vi)) = (col("persona"), col("batch"), col("判定")) else {
        bail!("progress/checks.tsv の見出しが不正");
    };
    Ok(lines
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c.len() > pi.max(bi).max(vi) && c[vi] != "監査前")
        .map(|c| (format!("{}/{}", c[pi], c[bi]), c[vi].to_string()))
        .collect())
}
fn reported(root: &Path) -> Result<Vec<BTreeMap<String, String>>> {
    let mut rows = Vec::new();
    let progress = root.join("progress");
    if !progress.is_dir() {
        return Ok(rows);
    }
    let name = regex(r"^(b\d+)\.result\.md$");
    let state = regex(r"(?m)^状態：(破棄|受入済み)\s*$");
    for persona in fs::read_dir(&progress)? {
        let persona = persona?.path();
        if !persona.is_dir() {
            continue;
        }
        for file in fs::read_dir(&persona)? {
            let file = file?.path();
            let Some(fname) = file.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some(batch) = name.captures(fname) else {
                continue;
            };
            let text = read(&file)?;
            let Some(found) = state.captures(&text) else {
                continue;
            };
            let status = if &found[1] == "破棄" {
                "discarded"
            } else {
                "accepted"
            };
            rows.push(BTreeMap::from([
                (
                    "persona".to_string(),
                    persona.file_name().unwrap().to_string_lossy().into_owned(),
                ),
                ("batch".to_string(), batch[1].to_string()),
                ("status".to_string(), status.to_string()),
            ]));
        }
    }
    Ok(rows)
}
struct Output {
    code: i32,
    text: String,
}
fn command(root: &Path, args: &[String], check: bool) -> Result<Output> {
    use std::io::{Read, Seek};
    let mut stream = tempfile::tempfile()?;
    let status = Command::new(&args[0])
        .args(&args[1..])
        .current_dir(root)
        .stdout(Stdio::from(stream.try_clone()?))
        .stderr(Stdio::from(stream.try_clone()?))
        .status()?;
    stream.rewind()?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let code = status.code().unwrap_or(-1);
    Output { code, text }.checked(args, check)
}
impl Output {
    fn checked(self, args: &[String], check: bool) -> Result<Self> {
        if check && self.code != 0 {
            bail!(
                "{}: {}",
                shell_words::join(args),
                self.text
                    .chars()
                    .rev()
                    .take(4000)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>()
            )
        }
        Ok(self)
    }
}
fn argv(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| s.to_string()).collect()
}
struct Pilot {
    root: PathBuf,
    home: PathBuf,
    state: Value,
    jobs: BTreeMap<String, String>,
    vanished: BTreeSet<String>,
    quota_exits: BTreeSet<String>,
    draining_batches: BTreeSet<String>,
    personas: Option<String>,
    target: i64,
    push_attempted: bool,
    fetch_failed: bool,
    /// Codex rate-limit windows, read at each refresh.
    usage: Vec<Window>,
    /// Set after a coordinator fix changed the tools; the loop re-executes itself.
    restart: bool,
}
impl Pilot {
    fn new(personas: Option<String>, target: i64) -> Result<Self> {
        let root = crate::base();
        let home = root.join("scratch/autopilot");
        let p = home.join("state.json");
        let mut state = if p.exists() {
            serde_json::from_str(&read(&p)?)?
        } else {
            json!({})
        };
        for (k, v) in [
            ("batches", json!({})),
            ("roadmaps", json!({})),
            ("push_failures", json!(0)),
            ("push_commits", json!([])),
        ] {
            if state.get(k).is_none() {
                state[k] = v
            }
        }
        Ok(Self {
            root,
            home,
            state,
            jobs: BTreeMap::new(),
            vanished: BTreeSet::new(),
            quota_exits: BTreeSet::new(),
            draining_batches: BTreeSet::new(),
            personas,
            target,
            push_attempted: false,
            fetch_failed: false,
            usage: Vec::new(),
            restart: false,
        })
    }
    fn store(&self) -> Result<()> {
        save(&self.home.join("state.json"), &self.state)
    }
    fn log(&self, action: &str, p: &str, b: &str, detail: &str) -> Result<()> {
        fs::create_dir_all(&self.home)?;
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.home.join("log.tsv"))?;
        let mut w = csv::WriterBuilder::new()
            .delimiter(b'\t')
            .terminator(csv::Terminator::Any(b'\n'))
            .from_writer(file);
        w.write_record([&now(), action, p, b, detail])?;
        w.flush()?;
        Ok(())
    }
    fn cmd(&self, args: &[&str], check: bool) -> Result<Output> {
        command(&self.root, &argv(args), check)
    }
    fn job(&self, args: &[String]) -> Result<Output> {
        let mut a = vec![
            self.root
                .join("ops/bin/codex-job")
                .to_string_lossy()
                .into_owned(),
        ];
        a.extend_from_slice(args);
        command(&self.root, &a, true)
    }
    fn refresh(&mut self) -> Result<()> {
        self.usage = codex_usage(self.usage_cutoff());
        let o = self.job(&argv(&["status", "--repo", "personaCorpus"]))?;
        self.vanished.clear();
        self.quota_exits.clear();
        let quota_exit = format!("exit code {}", crate::ops::CODEX_USAGE_LIMIT);
        self.jobs = o
            .text
            .lines()
            .filter_map(|l| {
                let c = l.splitn(4, '\t').collect::<Vec<_>>();
                if c.len() >= 3 && c[0] == "personaCorpus" {
                    if c.get(3) == Some(&crate::ops::SESSION_DISAPPEARED) {
                        self.vanished.insert(c[1].into());
                    } else if c[2] == "failed" && c.get(3) == Some(&quota_exit.as_str()) {
                        self.quota_exits.insert(c[1].into());
                    }
                    Some((c[1].into(), c[2].into()))
                } else {
                    None
                }
            })
            .collect();
        Ok(())
    }
    fn unique(&self, base: &str) -> String {
        let home = std::env::var_os("AGENT_OPS_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.root.join("ops"));
        let mut names = self.jobs.keys().cloned().collect::<BTreeSet<_>>();
        for p in list(&home.join("jobs/personaCorpus")) {
            names.insert(p.file_name().unwrap().to_string_lossy().into_owned());
        }
        let mut n = base.to_string();
        let mut i = 1;
        while names.contains(&n) {
            i += 1;
            n = format!("{base}-r{i}")
        }
        n
    }
    fn limited(&self, job: &str) -> bool {
        self.interrupted(job) || self.quota_exits.contains(job)
    }
    /// Stop launching Codex for 30 minutes after a job hit the usage limit.
    fn note_limit(&mut self, job: &str) -> Result<()> {
        if self.interrupted(job) {
            return Ok(());
        }
        if !self.paused() {
            self.log(
                "limit",
                "",
                "",
                &format!("{job}: Codex の利用上限。30 分待つ"),
            )?;
        }
        self.state["limit_until"] = json!(epoch() + 1800.);
        self.store()
    }
    fn clear_limit_waits(&mut self) {
        self.state["limit_until"] = json!(0);
        for batch in self.state["batches"].as_object_mut().unwrap().values_mut() {
            if let Some(since) = batch.get_mut("limit_since") {
                *since = json!(0);
            }
        }
    }
    fn paused(&self) -> bool {
        epoch() < self.state["limit_until"].as_f64().unwrap_or(0.)
    }
    fn names(&self) -> Result<Vec<String>> {
        let mut names = list(&self.root.join("personas"))
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "md"))
            .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .filter(|s| regex(r"^p[0-9][0-9]-.+$").is_match(s))
            .collect::<Vec<_>>();
        if let Some(p) = &self.personas {
            let req = p.split(',').collect::<Vec<_>>();
            names.retain(|n| {
                req.contains(&n.as_str()) || req.contains(&n.split('-').next().unwrap())
            });
            if req.iter().any(|r| {
                !names
                    .iter()
                    .any(|n| n == r || n.split('-').next() == Some(r))
            }) {
                bail!("未知の persona: {p}")
            }
        }
        Ok(names)
    }
    fn holds(&self) -> Result<Vec<Row>> {
        let p = self.root.join("progress/holds.md");
        if p.exists() {
            table(&p, &["persona", "batch", "理由", "日時"], &self.root)
        } else {
            Ok(Vec::new())
        }
    }
    fn held(&self, p: &str, b: &str) -> Result<bool> {
        Ok(self
            .holds()?
            .iter()
            .any(|r| r.get("persona") == p && r.get("batch") == b))
    }
    fn hold(&self, p: &str, b: &str, reason: &str) -> Result<()> {
        let _lock = lock(&self.root, "records", true)?;
        let mut rows = self.holds()?;
        if let Some(old) = rows
            .iter_mut()
            .find(|r| r.get("persona") == p && r.get("batch") == b)
        {
            if old.get("理由") == reason {
                return Ok(());
            }
            old.v.insert("理由".into(), reason.into());
            old.v.insert("日時".into(), now());
        } else {
            rows.push(Row {
                v: [
                    ("persona", p.to_string()),
                    ("batch", b.to_string()),
                    ("理由", reason.to_string()),
                    ("日時", now()),
                ]
                .into_iter()
                .map(|(k, v)| (k.into(), v))
                .collect(),
                line: 0,
            })
        }
        write_holds(&self.root, &rows)?;
        drop(_lock);
        self.log("hold", p, b, reason)
    }
    fn hold_result(&mut self, p: &str, b: &str, reason: &str, result: &Value) -> Result<()> {
        let key = format!("{p}/{b}");
        if self.state["hold_results"][&key] != *result {
            self.hold(p, b, reason)?;
            self.state["hold_results"][&key] = result.clone();
            self.store()?;
        }
        self.draining_batches.remove(&key);
        Ok(())
    }
    fn retry_released_batches(&mut self) -> Result<()> {
        let current = self.holds()?;
        let held: BTreeSet<_> = current
            .iter()
            .map(|r| format!("{}/{}", r.get("persona"), r.get("batch")))
            .collect();
        let mut candidates = self.state["hold_results"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        let retryable_keys = |rows: &[Row]| -> Vec<String> {
            rows.iter()
                .filter(|r| {
                    r.get("batch").starts_with('b') && !r.get("理由").starts_with("受入に失敗:")
                })
                .map(|r| format!("{}/{}", r.get("persona"), r.get("batch")))
                .collect()
        };
        let previous = if let Some(previous) = self.state["held_batches"].as_array() {
            previous
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        } else {
            // An older state may have no record of a hold the user has already removed.
            let committed = self.cmd(&["git", "show", "HEAD:progress/holds.md"], false)?;
            if committed.code == 0 {
                retryable_keys(&parse_table(
                    Path::new("progress/holds.md"),
                    &["persona", "batch", "理由", "日時"],
                    committed.text.lines(),
                )?)
            } else {
                Vec::new()
            }
        };
        for key in previous {
            candidates.entry(key).or_insert(Value::Null);
        }
        self.state["held_batches"] = json!(retryable_keys(&current));
        for (key, evidence) in candidates {
            let Some((_, batch)) = key.split_once('/') else {
                continue;
            };
            if !batch.starts_with('b') || held.contains(&key) {
                continue;
            }
            if let Some(record) = self.state["batches"]
                .get_mut(&key)
                .and_then(Value::as_object_mut)
            {
                record.remove("resumes");
                if evidence["audit_job"].is_null()
                    || record.get("audit").and_then(|a| a.get("job")) == evidence.get("audit_job")
                {
                    record.remove("audit");
                }
            }
            if let Some(results) = self.state["hold_results"].as_object_mut() {
                results.remove(&key);
            }
        }
        Ok(())
    }
    fn set_limits(&self, opts: &Limits, reset: bool, off: bool) -> Result<()> {
        let _guard = lock(&self.root, "autopilot-limits", true)?;
        let soft = opts.soft_limit.or_else(|| self.usage_stop());
        let hard = opts.hard_limit.or_else(|| self.usage_kill());
        if !reset && !off {
            if [soft, hard]
                .into_iter()
                .flatten()
                .any(|v| !(0.0..=100.0).contains(&v))
            {
                bail!("利用率は 0〜100");
            }
            if soft.zip(hard).is_some_and(|(s, h)| s >= h) {
                bail!("--soft-limit は --hard-limit より小さくしてください");
            }
        }
        fs::create_dir_all(&self.home)?;
        for (key, value) in [
            ("usage-stop", opts.soft_limit.map(|n| n.to_string())),
            ("usage-kill", opts.hard_limit.map(|n| n.to_string())),
            ("max-parallel", opts.max_parallel.map(|n| n.to_string())),
            ("min-memory-mib", opts.min_memory_mib.map(|n| n.to_string())),
        ] {
            let path = self.home.join(key);
            if reset || (off && key.starts_with("usage-")) {
                if path.try_exists()? {
                    fs::remove_file(path)?;
                }
            } else if let Some(value) = value {
                let tmp = tempfile::NamedTempFile::new_in(&self.home)?;
                fs::write(tmp.path(), format!("{value}\n"))?;
                tmp.persist(path)?;
                self.log(key, "", "", &value)?;
            }
        }
        Ok(())
    }
    fn show_limits(&self) -> Result<()> {
        let memory = crate::resources::Memory::read(&self.root)?;
        println!(
            "並列上限: {} / 利用可能メモリ: {} / 最低空き: {} MiB",
            crate::batch::max_parallel(&self.root)?,
            memory
                .available
                .map_or("取得不能".into(), |v| format!("{v} MiB")),
            memory.reserve
        );
        Ok(())
    }
    fn low_space(&self) -> Result<bool> {
        let threshold = std::env::var("AUTOPILOT_MIN_FREE_BYTES")
            .unwrap_or("30000000000".into())
            .parse::<f64>()?;
        Ok((fs2::available_space(&self.root)? as f64) < threshold)
    }
    fn stops(&self) -> Result<Vec<String>> {
        let mut reasons = Vec::new();
        if self.home.join("stop").exists() {
            reasons.push("stop".into())
        }
        if self.home.join("pause").exists() {
            reasons.push("一時停止（新しい Codex のセッションを起動しない。`start` で再開）".into())
        }

        if crate::resources::Memory::read(&self.root)?.blocked() {
            reasons.push("メモリ不足または取得不能".into());
        }
        if self.low_space()? {
            reasons.push("空き容量30GB未満".into())
        }
        // Holds stop only their persona; a share of held batches across the
        // personas points to a common cause, so new work stops everywhere.
        let limit = 5.max(self.names()?.len() / 2);
        if self
            .holds()?
            .iter()
            .filter(|r| r.get("batch").starts_with('b'))
            .count()
            >= limit
        {
            reasons.push(format!("保留{limit}件以上"))
        }
        if self.state["push_failures"].as_i64().unwrap_or(0) >= 3 {
            reasons.push("push連続失敗".into())
        }
        if self.paused() {
            reasons.push("Codex の利用上限（30 分ごとに試す）".into())
        }
        if self.home.join(SOFT_STOP).try_exists()? {
            reasons.push(SOFT_REASON.into());
        } else if let Some(why) = self.usage_stop().and_then(|limit| self.reached(limit)) {
            reasons.push(why);
        }
        Ok(reasons)
    }
    /// Snapshots older than this belong to an earlier login or were set aside
    /// by `usage --recheck`: the Codex login (auth.json) changed, or the user
    /// asked to wait for a fresh reading.
    fn usage_cutoff(&self) -> i64 {
        let auth = login_time() as i64;
        let since = read(&self.home.join("usage-since"))
            .ok()
            .and_then(|t| t.trim().parse::<i64>().ok())
            .unwrap_or(0);
        auth.max(since)
    }
    fn usage_text(&self) -> String {
        if self.usage.is_empty() {
            return "記録なし（アカウントの切替え・確かめ直しの後なら、最初のジョブの記録待ち）"
                .into();
        }
        self.usage
            .iter()
            .map(|w| format!("{} {}%（{} にリセット）", w.label(), w.used, w.reset()))
            .collect::<Vec<_>>()
            .join("、")
    }
    /// The target to advance to once every persona is near its goal.
    fn next_target(&self) -> Option<i64> {
        read(&self.home.join("next-target"))
            .ok()
            .and_then(|t| t.trim().parse::<i64>().ok())
    }
    fn usage_kill(&self) -> Option<f64> {
        read(&self.home.join("usage-kill"))
            .ok()
            .and_then(|t| t.trim().parse::<f64>().ok())
    }
    /// The usage window at or past `limit` that has not reset yet.
    fn reached(&self, limit: f64) -> Option<String> {
        let now = chrono::Utc::now().timestamp();
        self.usage
            .iter()
            .find(|w| w.used >= limit && w.resets_at.is_none_or(|r| now < r))
            .map(|w| {
                format!(
                    "Codex の利用枠（{}）{}% が {limit}% に達した",
                    w.label(),
                    w.used
                )
            })
    }
    fn active_work(&self) -> impl Iterator<Item = &String> {
        let driver = regex(r"^autopilot(?:-r\d+)?$");
        self.jobs.iter().filter_map(move |(name, state)| {
            (ACTIVE.contains(&state.as_str()) && !driver.is_match(name)).then_some(name)
        })
    }
    /// Force stop: pause, then cut off every running Codex job (batches,
    /// audits, roadmaps, the coordinator). The jobs are listed in `interrupted`
    /// so their failure is not counted and the work is redone after `start`.
    fn force_stop(&mut self, why: &str) -> Result<()> {
        let _gate = lock(&self.root, "job-launch", true)?;
        fs::write(self.home.join("pause"), "force")?;
        self.refresh()?;
        let names = self.active_work().cloned().collect::<Vec<_>>();
        let mut list = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.home.join("interrupted"))?;
        let mut stopped = 0;
        let mut failures = Vec::new();
        for n in &names {
            match self.job(&argv(&["stop", "personaCorpus", n])) {
                Ok(_) => {
                    std::io::Write::write_all(&mut list, format!("{n}\n").as_bytes())?;
                    stopped += 1;
                }
                Err(e) => {
                    if self.refresh().is_err()
                        || self
                            .jobs
                            .get(n)
                            .is_none_or(|s| ACTIVE.contains(&s.as_str()))
                    {
                        failures.push(e.to_string());
                    }
                }
            }
        }
        anyhow::ensure!(failures.is_empty(), "{}", failures.join("\n"));
        fs::write(self.home.join("stop-now"), "")?;
        self.log(
            "force-stop",
            "",
            "",
            &format!("{why}: {stopped} 件を打ち切った"),
        )
    }
    /// A job cut off by a force stop: its failure counts neither as a failure
    /// nor as a usage limit.
    fn interrupted(&self, job: &str) -> bool {
        self.vanished.contains(job)
            || (!job.is_empty()
                && read(&self.home.join("interrupted")).is_ok_and(|t| t.lines().any(|l| l == job)))
    }
    fn pause_at(&self) -> Option<f64> {
        read(&self.home.join("pause-at"))
            .ok()
            .and_then(|t| t.trim().parse::<f64>().ok())
    }
    fn usage_stop(&self) -> Option<f64> {
        read(&self.home.join("usage-stop"))
            .ok()
            .and_then(|t| t.trim().parse::<f64>().ok())
    }
    fn count(&self, p: &str) -> Result<usize> {
        let path = self.root.join("manifests").join(format!("{p}.tsv"));
        if !path.exists() {
            return Ok(0);
        }
        Ok(read(&path)?
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count())
    }
    fn valid_roadmap_count(&self, persona: &str, row: &Row) -> Result<bool> {
        let scope = row.get("範囲");
        let count = row.get("件数の目安");
        let number = count.parse::<u32>().unwrap_or(0);
        if scope.is_empty()
            || !count.bytes().all(|b| b.is_ascii_digit())
            || !(1..=40).contains(&number)
        {
            return Ok(false);
        }
        if number >= 30 || scope.starts_with("再制作：") {
            return Ok(true);
        }
        // An extension preserves completed scopes verbatim. Older accepted
        // reproductions can predate the required prefix for new short rows.
        let Some(batch) = row.get("状態").strip_prefix("受入済み ") else {
            return Ok(false);
        };
        if !scope.ends_with("の再制作") {
            return Ok(false);
        }
        Ok(ledger(&self.root)?.iter().any(|record| {
            [
                ("persona", persona),
                ("batch", batch),
                ("planned", count),
                ("status", "accepted"),
            ]
            .iter()
            .all(|&(key, value)| record.get(key).map(String::as_str) == Some(value))
        }))
    }
    fn roadmap(&self, p: &str) -> Result<Vec<Row>> {
        let rows = table(
            &self.root.join("progress").join(p).join("roadmap.md"),
            &ROAD,
            &self.root,
        )?;
        let invalid = "roadmap: 範囲が空または件数が範囲外（通常30〜40、再制作1〜40）";
        anyhow::ensure!(!rows.is_empty(), "{invalid}");
        for row in &rows {
            anyhow::ensure!(self.valid_roadmap_count(p, row)?, "{invalid}");
        }
        let open: i64 = rows
            .iter()
            .filter(|r| r.get("状態").is_empty())
            .map(|r| r.get("件数の目安").parse::<i64>().unwrap())
            .sum();
        // Extend an exhausted roadmap only if the stage has a full batch left.
        // With rows still open, plan ahead only as far as the next chunk.
        let target = if open == 0 {
            self.final_target(p)?
        } else {
            self.goal(p)?
        };
        let shortfall = target - self.count(p)? as i64 - open;
        let review = read(&self.root.join("progress").join(p).join("roadmap.md"))?
            .contains("規模の見直し：");
        if shortfall >= MIN_ROW && !review && self.active(p)?.is_empty() {
            bail!("roadmap: 未着手の行の件数が次の区切りまでに足りない")
        }
        Ok(rows)
    }
    /// Files the roadmap's open rows, and the rows of running batches, fall
    /// short of the current goal.
    fn shortfall(&self, p: &str) -> Result<i64> {
        let active = self.active(p)?;
        let open: i64 = table(
            &self.root.join("progress").join(p).join("roadmap.md"),
            &ROAD,
            &self.root,
        )?
        .iter()
        .filter(|r| {
            let state = r.get("状態");
            state.is_empty()
                || state
                    .strip_prefix("進行中 ")
                    .is_some_and(|b| active.contains(b.trim()))
        })
        .filter_map(|r| r.get("件数の目安").parse::<i64>().ok())
        .sum();
        Ok(self.goal(p)? - self.count(p)? as i64 - open)
    }
    fn limits(&self) -> Result<Value> {
        let cfg = self.root.join("config/limits.json");
        Ok(if cfg.exists() {
            serde_json::from_str(&read(&cfg)?)?
        } else {
            json!({})
        })
    }
    /// The persona's whole scale: "全体で N 件" in its definition's 規模の目安,
    /// capped by --target.
    fn final_target(&self, p: &str) -> Result<i64> {
        let text = read(&self.root.join("personas").join(format!("{p}.md")))?;
        let section = text
            .split("\n## ")
            .find(|s| s.starts_with("規模の目安"))
            .unwrap_or("");
        let scale = regex(r"全体で\s*([0-9][0-9,]*)\s*件")
            .captures(section)
            .and_then(|c| c[1].replace(',', "").parse::<i64>().ok())
            .unwrap_or(self.target);
        Ok(self.target.min(scale))
    }
    /// How far the roadmap must reach: the next `roadmap_chunk` files, or the
    /// persona's whole scale if that is nearer. Personas advance independently.
    fn goal(&self, p: &str) -> Result<i64> {
        let chunk = self.limits()?["roadmap_chunk"]
            .as_i64()
            .unwrap_or(500)
            .max(1);
        Ok(self.final_target(p)?.min(self.count(p)? as i64 + chunk))
    }
    /// Batches of the persona that are neither accepted nor discarded.
    fn active(&self, p: &str) -> Result<BTreeSet<String>> {
        let mut active = self.state["batches"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(k, v)| {
                k.starts_with(&format!("{p}/")) && !v["accepted"].as_bool().unwrap_or(false)
            })
            .map(|(k, _)| k.split('/').next_back().unwrap().to_string())
            .collect::<BTreeSet<_>>();
        for (b, path) in self.states(p) {
            let v: Value = serde_json::from_str(&read(&path)?)?;
            if !["accepted", "discarded"].contains(&v["status"].as_str().unwrap_or("")) {
                active.insert(b);
            }
        }
        let ledger = ledger(&self.root)?;
        active.retain(|b| {
            !ledger.iter().any(|r| {
                r.get("persona").map(String::as_str) == Some(p)
                    && r.get("batch") == Some(b)
                    && r.get("status")
                        .is_some_and(|s| ["accepted", "discarded"].contains(&s.as_str()))
            })
        });
        let pat = regex(&format!(
            r"^{}-(b\d+)(?:-r\d+)?$",
            regex::escape(p.split('-').next().unwrap())
        ));
        for (n, s) in &self.jobs {
            if ACTIVE.contains(&s.as_str()) {
                if let Some(c) = pat.captures(n) {
                    active.insert(c[1].into());
                }
            }
        }
        Ok(active)
    }
    /// A roadmap rewrite must keep every row that already has a state.
    fn kept(&self, name: &str, rows: &[Row]) -> Result<()> {
        let prev = self.home.join("jobs").join(name).join("previous.md");
        if name.is_empty() || !prev.exists() {
            return Ok(());
        }
        let lost: Vec<_> = table(&prev, &ROAD, &self.root)
            .unwrap_or_default()
            .iter()
            .filter(|o| !o.get("状態").is_empty())
            .filter(|o| {
                !rows
                    .iter()
                    .any(|r| r.get("範囲") == o.get("範囲") && r.get("状態") == o.get("状態"))
            })
            .map(|o| o.get("範囲").to_string())
            .collect();
        if !lost.is_empty() {
            bail!("roadmap: 着手済みの行が消えた: {}", lost.join(", "))
        }
        Ok(())
    }
    fn rows(&self, p: &str, b: &str) -> Result<Vec<Row>> {
        table(
            &self.root.join("progress").join(p).join(format!("{b}.md")),
            &["パス", "内容"],
            &self.root,
        )
    }
    fn hashes(&self, p: &str, b: &str) -> Result<Value> {
        let mut hashes = json!({});
        for row in self.rows(p, b)? {
            let rel = row.get("パス");
            if rel.is_empty()
                || Path::new(rel).is_absolute()
                || Path::new(rel)
                    .components()
                    .any(|c| c == std::path::Component::ParentDir)
                || rel.contains('\\')
            {
                bail!("計画のパスが不正")
            }
            for (folder, suffix) in [("people", ""), ("sources", ".md")] {
                let base = self.root.join(folder).join(p);
                let file = base.join(format!("{rel}{suffix}"));
                if file.is_symlink()
                    || !crate::manifest::resolve_path(&file)?
                        .starts_with(crate::manifest::resolve_path(&base)?)
                {
                    bail!("計画のパスがリンク")
                }
                let key = file
                    .strip_prefix(&self.root)?
                    .to_string_lossy()
                    .into_owned();
                hashes[&key] = if file.exists() {
                    json!(crate::manifest::digest(&file)?)
                } else {
                    Value::Null
                };
            }
        }
        Ok(hashes)
    }
    fn latest(&self, p: &str, b: &str) -> Option<String> {
        let base = format!("{}-{b}", p.split('-').next().unwrap());
        let pat = regex(&format!(r"^{}(?:-r(\d+))?$", regex::escape(&base)));
        self.jobs
            .keys()
            .filter_map(|n| {
                pat.captures(n).map(|c| {
                    (
                        c.get(1)
                            .map(|v| v.as_str().parse::<i64>().unwrap_or(1))
                            .unwrap_or(1),
                        n.clone(),
                    )
                })
            })
            .max()
            .map(|(_, n)| n)
    }
    fn track_commit(&mut self, commit: Option<&str>) -> Result<()> {
        if let Some(commit) = commit {
            self.state["push_commits"]
                .as_array_mut()
                .unwrap()
                .push(json!(commit));
        }
        self.state["push_pending"] = json!(true);
        self.store()
    }
    fn batch_cmd(&mut self, action: &str, p: &str, b: &str, flags: &[String]) -> Result<bool> {
        let mut a = Vec::new();
        let committed = matches!(action, "accept" | "discard");
        if committed {
            a.extend(argv(&["env", "CORPUS_ACCEPT_TRY_LOCK=1"]));
        }
        a.extend([
            self.root.join("bin/batch").to_string_lossy().into_owned(),
            action.into(),
            p.into(),
            b.into(),
        ]);
        a.extend_from_slice(flags);
        let output = command(&self.root, &a, false)?;
        if committed && output.code == 75 {
            return Ok(false);
        }
        let output = output.checked(&a, true)?;
        let record = (|| -> Result<()> {
            if committed {
                let commit = output
                    .text
                    .lines()
                    .rev()
                    .find_map(|line| line.strip_prefix("batch-commit: "))
                    .filter(|id| regex(r"^[0-9a-f]{40}$|^[0-9a-f]{64}$").is_match(id));
                self.track_commit(commit)?;
            }
            self.log(action, p, b, &flags.join(" "))?;
            if let Err(e) = self.refresh() {
                self.log("status-error", p, b, &e.to_string())?;
            }
            Ok(())
        })();
        if let Err(e) = record {
            if !committed {
                return Err(e);
            }
            eprintln!("autopilot: {p}/{b} commit 済み。後処理に失敗: {e}");
        }
        Ok(true)
    }
    // The journal survives a coordinator merge and the following daemon restart.
    fn action_after_job(
        &self,
        persona: &str,
        job: &str,
        launch: (&str, &str),
        action: (&str, &str),
    ) -> Result<bool> {
        let path = self.home.join("log.tsv");
        if !path.exists() {
            return Ok(false);
        }
        let mut matching_job = false;
        let mut acted = false;
        let mut log = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .has_headers(false)
            .flexible(true)
            .from_path(path)?;
        for row in log.records() {
            let row = row?;
            // A full disk can truncate the detail of a global error before its newline.
            // In that case replay the following complete event, including a batch action.
            let fields: Vec<_> = row.iter().collect();
            let (event, owner, batch, detail) = match fields.as_slice() {
                [_, event, owner, batch, detail] => (*event, *owner, *batch, *detail),
                [_, "error", "", "", joined, event, owner, batch, detail]
                    if joined.char_indices().any(|(i, _)| {
                        chrono::DateTime::parse_from_rfc3339(&joined[i..]).is_ok()
                    }) =>
                {
                    (*event, *owner, *batch, *detail)
                }
                _ => bail!(
                    "運転ログの {} 行目の列が不正",
                    row.position().unwrap().line()
                ),
            };
            if owner != persona {
                continue;
            }
            let entry = (event, batch);
            if entry == launch {
                matching_job = detail == job;
                acted = false;
            } else if matching_job && entry == action {
                acted = true;
            }
        }
        Ok(acted)
    }
    fn set_record(&mut self, p: &str, b: &str, kind: &str, record: Value) {
        if kind == "roadmap" {
            self.state["roadmaps"][p] = record
        } else {
            self.state["batches"][format!("{p}/{b}")]["audit"] = record;
        }
    }
    fn launch(&mut self, p: &str, b: &str, kind: &str, mut rec: Value) -> Result<Value> {
        let name = self.unique(&format!(
            "{}{}{kind}",
            p.split('-').next().unwrap(),
            if b.is_empty() {
                "-".to_string()
            } else {
                format!("-{b}-")
            }
        ));
        let work = self.home.join("jobs").join(&name);
        fs::create_dir_all(&work)?;
        let output = format!(
            "progress/{p}/{}.md",
            if b.is_empty() {
                "roadmap".to_string()
            } else {
                format!("{b}.audit")
            }
        );
        let context = json!({"persona":p,"batch":b,"target":self.goal(p)?,"final_target":self.final_target(p)?,"accepted":self.count(p)?,"scratch":work.strip_prefix(&self.root)?.to_string_lossy(),"output":output});
        let brief = work.join("brief.md");
        fs::write(
            &brief,
            read(&self.root.join("prompts").join(format!("{kind}.md")))?
                + "\n\nAUTOPILOT_CONTEXT\n"
                + &serde_json::to_string(&context)?
                + "\n",
        )?;
        let output = self.root.join(&output);
        // An interrupted roadmap may have partially overwritten its output.
        // Carry its original comparison copy through quota retries.
        let previous = match rec["limited_job"].as_str() {
            Some(job) if kind == "roadmap" && rec["job"].as_str() == Some(job) => {
                self.home.join("jobs").join(job).join("previous.md")
            }
            _ => output.clone(),
        };
        if previous.exists() {
            fs::copy(&previous, work.join("previous.md"))?;
            // An audit must be written afresh; a roadmap is extended in place.
            if kind == "audit" {
                fs::remove_file(&output)?;
            }
        }
        rec["job"] = json!(name);
        rec["attempts"] = json!(rec["attempts"].as_i64().unwrap_or(0) + 1);
        if kind == "audit" {
            rec["hashes"] = self.hashes(p, b)?
        }
        self.set_record(p, b, kind, rec.clone());
        self.store()?;
        let cmd = shell_words::join([
            self.root.join("bin/batch").to_string_lossy().into_owned(),
            "codex-once".into(),
            "--brief".into(),
            brief.to_string_lossy().into_owned(),
            "--output".into(),
            work.join("out.md").to_string_lossy().into_owned(),
        ]);
        let command = format!(
            "cd {} && {cmd}",
            shell_words::quote(&self.root.to_string_lossy())
        );
        self.job(&argv(&[
            "start",
            "--repo",
            "personaCorpus",
            "--name",
            &name,
            "--model",
            "gpt-6.3-astra",
            "--effort",
            "medium",
            "--command",
            &command,
        ]))?;
        self.jobs.insert(name.clone(), "running".into());
        self.log(kind, p, b, &name)?;
        Ok(rec)
    }
    fn ensure_roadmap(&mut self, p: &str) -> Result<Option<Vec<Row>>> {
        let mut rec = self.state["roadmaps"].get(p).cloned().unwrap_or(json!({}));
        let name = rec["job"].as_str().unwrap_or("").to_string();
        let name = name.as_str();
        if self
            .jobs
            .get(name)
            .is_some_and(|s| ACTIVE.contains(&s.as_str()))
        {
            return Ok(None);
        }
        let status = self.jobs.get(name).map(String::as_str);
        let unfinished = !name.is_empty() && status != Some("done");
        let result = json!({"job": name, "status": status});
        let key = format!("{p}/roadmap");
        let released = self.state["hold_results"][&key] == result && !self.held(p, "roadmap")?;
        if released {
            rec["attempts"] = json!(0);
        }
        let repaired = unfinished
            && (released
                || self.action_after_job(p, name, ("roadmap", ""), ("unhold", "roadmap"))?);
        if !repaired && status == Some("failed") && self.limited(name) {
            if self.held(p, "roadmap")? {
                return Ok(None);
            }
            if rec["limited_job"].as_str() == Some(name) {
                // The global cooldown has elapsed. Retry even if partial output looks valid.
                self.launch(p, "", "roadmap", rec)?;
            } else {
                rec["limited_job"] = json!(name);
                rec["attempts"] = json!((rec["attempts"].as_i64().unwrap_or(1) - 1).max(0));
                self.state["roadmaps"][p] = rec;
                self.note_limit(name)?;
                self.store()?;
            }
            return Ok(None);
        }
        let path = self.root.join("progress").join(p).join("roadmap.md");
        if let Some(line) = read(&path)
            .unwrap_or_default()
            .lines()
            .find(|l| l.contains("規模の見直し："))
            .filter(|_| self.shortfall(p).map_or(true, |n| n >= MIN_ROW))
        {
            if !self.held(p, "roadmap")? {
                self.hold_result(
                    p,
                    "roadmap",
                    line.trim(),
                    &json!({"job": name, "status": status, "scale": line.trim()}),
                )?;
            }
            return Ok(None);
        }
        let checked = if unfinished && !repaired {
            Err(anyhow::anyhow!("roadmap ジョブが正常終了していない"))
        } else if rec["kept"].as_str() == Some(name) {
            self.roadmap(p)
        } else {
            self.roadmap(p).and_then(|rows| {
                self.kept(name, &rows)?;
                Ok(rows)
            })
        };
        match checked {
            Ok(rows) => {
                rec["valid"] = json!(true);
                rec["kept"] = json!(name);
                rec["attempts"] = json!(0);
                self.state["roadmaps"][p] = rec;
                Ok(Some(rows))
            }
            Err(e) => {
                if !self.held(p, "roadmap")? {
                    if rec["attempts"].as_i64().unwrap_or(0) >= 2 {
                        self.hold_result(p, "roadmap", &e.to_string(), &result)?;
                    } else {
                        self.launch(p, "", "roadmap", rec)?;
                    }
                }
                Ok(None)
            }
        }
    }
    fn audit(&self, p: &str, b: &str) -> Result<(String, Vec<String>)> {
        let path = self
            .root
            .join("progress")
            .join(p)
            .join(format!("{b}.audit.md"));
        let text = read(&path)?;
        let lines = text.lines().collect::<Vec<_>>();
        if lines.len() < 2
            || !["verdict: accept", "verdict: hold"].contains(&lines[0])
            || !lines[1].starts_with("drop: ")
        {
            bail!("監査の先頭の書式が不正")
        }
        let drops: Vec<String> = serde_json::from_str(&lines[1][6..])
            .map_err(|_| anyhow::anyhow!("監査のdropが不正"))?;
        let drop_set = drops.iter().cloned().collect::<BTreeSet<_>>();
        if drop_set.len() != drops.len() {
            bail!("監査のdropが不正")
        }
        let rows = self.rows(p, b)?;
        let paths = rows
            .iter()
            .map(|r| r.get("パス").to_string())
            .collect::<BTreeSet<_>>();
        if !drop_set.is_subset(&paths) || lines[0] == "verdict: accept" && drops.len() > 1 {
            bail!("監査のdropが計画外またはacceptで2件以上")
        }
        let verdict_lines = lines
            .iter()
            .copied()
            .take_while(|line| line.trim() != "## 全体の所見");
        let inspected = parse_table(&path, &["パス", "判定", "理由"], verdict_lines)?;
        let seen = inspected
            .iter()
            .map(|r| r.get("パス").to_string())
            .collect::<BTreeSet<_>>();
        let available = rows
            .iter()
            .filter(|r| {
                !r.get("内容").starts_with("破棄：") && !r.get("内容").starts_with("成形待ち：")
            })
            .map(|r| r.get("パス").to_string())
            .collect::<BTreeSet<_>>();
        if inspected.is_empty() || seen.len() != inspected.len() || !seen.is_subset(&available) {
            bail!("監査の見たファイル一覧が不正")
        }
        if inspected
            .iter()
            .any(|r| !["合格", "破棄"].contains(&r.get("判定")) || r.get("理由").is_empty())
        {
            bail!("監査の判定・理由が不正")
        }
        let formats = |set: &BTreeSet<String>| {
            set.iter()
                .map(|s| {
                    Path::new(s)
                        .extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase()
                })
                .collect::<BTreeSet<_>>()
        };
        if seen.len() < available.len().min(8.max((rows.len() + 4) / 5))
            || !formats(&available).is_subset(&formats(&seen))
        {
            bail!("監査の件数・形式が不足")
        }
        let rejects = inspected
            .iter()
            .filter(|r| r.get("判定") == "破棄")
            .map(|r| r.get("パス").to_string())
            .collect::<BTreeSet<_>>();
        if lines[0] == "verdict: accept" && (rejects.len() > 1 || rejects != drop_set) {
            bail!("監査の判定とdropが不一致")
        }
        Ok((lines[0][9..].into(), drops))
    }
    fn update_roadmap(&self, p: &str, b: &str, status: &str) -> Result<Option<String>> {
        let path = self.root.join("progress").join(p).join("roadmap.md");
        if !path.exists() {
            return Ok(None);
        }
        let pat = regex(&format!(r"(?:^|\W){}(?:$|\W)", regex::escape(b)));
        for row in table(&path, &ROAD, &self.root)? {
            let previous = row.get("状態");
            if pat.is_match(previous) {
                replace_cell(&path, &row, "状態", status)?;
                return Ok(Some(previous.into()));
            }
        }
        Ok(None)
    }
    fn accept_batch(&mut self, p: &str, b: &str, drops: Vec<String>) -> Result<bool> {
        let flags = if drops.is_empty() {
            Vec::new()
        } else {
            std::iter::once("--drop".into()).chain(drops).collect()
        };
        let previous_status = self.update_roadmap(p, b, &format!("受入済み {b}"))?;
        let result = self.batch_cmd("accept", p, b, &flags);
        if !matches!(result, Ok(true))
            && let Some(status) = previous_status
        {
            self.update_roadmap(p, b, &status)?;
        }
        if matches!(result, Ok(true)) {
            self.state["batches"][format!("{p}/{b}")]["accepted"] = json!(true);
        }
        result
    }
    fn process_batch(&mut self, p: &str, b: &str, state: &Value) -> Result<()> {
        let key = format!("{p}/{b}");
        if self.state["batches"].get(&key).is_none() {
            self.state["batches"][&key] = json!({})
        }
        let mut rec = self.state["batches"][&key].clone();
        if self.held(p, b)?
            || ledger(&self.root)?.iter().any(|r| {
                r.get("persona").map(String::as_str) == Some(p)
                    && r.get("batch").map(String::as_str) == Some(b)
                    && r.get("status")
                        .is_some_and(|s| ["accepted", "discarded"].contains(&s.as_str()))
            })
        {
            return Ok(());
        }
        let latest = self.latest(p, b);
        let job_state = latest
            .as_ref()
            .and_then(|n| self.jobs.get(n))
            .map(String::as_str)
            .unwrap_or("");
        let runtime = self
            .root
            .join("scratch")
            .join(p)
            .join(".runtime-locks")
            .join(format!("{b}.lock"));
        self.draining_batches.insert(key.clone());
        if (runtime.exists() && locked(&runtime)?) || ACTIVE.contains(&job_state) {
            return Ok(());
        }
        let status = state["status"].as_str().unwrap_or("");
        if job_state == "failed" || ["failed", "running"].contains(&status) {
            let reason = format!(
                "{} {}",
                state["reason"].as_str().unwrap_or(""),
                state["failure_tail"].as_str().unwrap_or("")
            );
            let interrupted = latest.as_deref().is_some_and(|n| self.interrupted(n));
            let limited = latest
                .as_ref()
                .is_some_and(|n| self.quota_exits.contains(n));
            if limited && !interrupted {
                let result = json!({"job":latest, "sequence":state["execution_sequence"]});
                if rec["limit_result"] != result {
                    if rec.get("limit_result").is_some() || rec.get("limit_since").is_none() {
                        rec["limit_since"] = json!(epoch());
                    }
                    rec["limit_result"] = result;
                    self.state["batches"][&key] = rec.clone();
                }
                if epoch() - rec["limit_since"].as_f64().unwrap_or(0.) < 1800. {
                    return Ok(());
                }
            } else if !interrupted && rec["resumes"].as_i64().unwrap_or(0) >= 1 {
                // A run cut off by a force stop is not a second failure.
                return self.hold_result(
                    p, b, &format!("resume 後に再失敗: {reason}"),
                    &json!({"batch_job": latest, "sequence": state["execution_sequence"], "reason": reason}),
                );
            }
            if self.low_space()? {
                return Ok(());
            }
            self.batch_cmd("resume", p, b, &[])?;
            if !limited && !interrupted {
                rec["resumes"] = json!(rec["resumes"].as_i64().unwrap_or(0) + 1)
            }
            self.state["batches"][&key] = rec;
            return self.store();
        }
        if status != "done" {
            self.draining_batches.remove(&key);
            return Ok(());
        }
        let rows = self.rows(p, b)?;
        let mut rejected = state["draft_failures"]
            .as_object()
            .map(|m| m.keys().cloned().collect::<BTreeSet<_>>())
            .unwrap_or_default();
        let findings = self.root.join("progress/findings.tsv");
        if findings.exists() {
            let mut reader = csv::ReaderBuilder::new()
                .delimiter(b'\t')
                .from_path(findings)?;
            let h = reader.headers()?.clone();
            for row in reader.records() {
                let row = row?;
                let get = |k: &str| {
                    h.iter()
                        .position(|s| s == k)
                        .and_then(|i| row.get(i))
                        .unwrap_or("")
                };
                if get("persona") == p
                    && get("batch") == b
                    && ["draft-check", "draft-review"].contains(&get("stage"))
                {
                    rejected.insert(get("path").into());
                }
            }
        }
        let discarded = rows
            .iter()
            .filter(|r| {
                r.get("内容").starts_with("破棄：")
                    && (rejected.contains(r.get("パス"))
                        || r.get("内容").starts_with("破棄：先に要る原稿が不合格"))
            })
            .count();
        let redo = if discarded >= 3 && rec["redrafts"].as_i64().unwrap_or(0) < 1 {
            Some(("--redraft", "redrafts", 1))
        } else if rows.iter().any(|r| r.get("内容").starts_with("成形待ち："))
            && rec["rebuilds"].as_i64().unwrap_or(0) < 2
        {
            Some(("--rebuild", "rebuilds", 2))
        } else {
            None
        };
        if let Some((flag, k, max)) = redo {
            if self.low_space()? {
                return Ok(());
            }
            self.batch_cmd("resume", p, b, &[flag.into()])?;
            rec[k] = json!(max.min(rec[k].as_i64().unwrap_or(0) + 1));
            rec.as_object_mut().unwrap().remove("audit");
            self.state["batches"][&key] = rec;
            return self.store();
        }
        let audit = rec.get("audit").cloned().unwrap_or(json!({}));
        let name_owned = audit["job"].as_str().unwrap_or("").to_string();
        let name = name_owned.as_str();
        if self
            .jobs
            .get(name)
            .is_some_and(|s| ACTIVE.contains(&s.as_str()))
        {
            return Ok(());
        }
        if name.is_empty() || self.action_after_job(p, name, ("audit", b), ("resume", b))? {
            if !self.paused() {
                self.launch(
                    p,
                    b,
                    "audit",
                    if name.is_empty() { audit } else { json!({}) },
                )?;
            }
            return Ok(());
        }
        let result_id = json!({"batch_job":latest, "audit_job":name, "status":self.jobs.get(name)});
        if audit.get("hashes") != Some(&self.hashes(p, b)?) {
            return self.hold_result(p, b, "監査前後の sha256 が不一致", &result_id);
        }
        let result = if self.jobs.get(name).map(String::as_str) != Some("done") {
            Err(anyhow::anyhow!("監査ジョブが正常終了していない"))
        } else {
            self.audit(p, b)
        };
        let (verdict, drops) = match result {
            Ok(v) => v,
            Err(e) => {
                let mut audit = audit;
                if self.jobs.get(name).map(String::as_str) == Some("failed") && self.limited(name) {
                    self.note_limit(name)?;
                    audit.as_object_mut().unwrap().remove("job");
                    audit["attempts"] = json!((audit["attempts"].as_i64().unwrap_or(1) - 1).max(0));
                    rec["audit"] = audit;
                    self.state["batches"][&key] = rec;
                    return self.store();
                }
                if self.paused() {
                    return Ok(());
                }
                if audit["attempts"].as_i64().unwrap_or(0) >= 2 {
                    self.hold_result(p, b, &format!("監査の書式・実行エラー: {e}"), &result_id)?;
                } else {
                    self.launch(p, b, "audit", audit)?;
                }
                return Ok(());
            }
        };
        if verdict == "hold" {
            return self.hold_result(
                p,
                b,
                &format!("監査 hold: progress/{p}/{b}.audit.md"),
                &result_id,
            );
        }
        if self.state["push_failures"].as_i64().unwrap_or(0) >= 3 {
            return Ok(());
        }
        match self.accept_batch(p, b, drops) {
            Ok(true) => {}
            Ok(false) => return Ok(()),
            Err(e) => {
                let reason = e
                    .to_string()
                    .replace('|', "／")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                // Clearing an acceptance error authorizes a retry of the same audit.
                self.hold(
                    p,
                    b,
                    &format!(
                        "受入に失敗: {}",
                        reason.chars().take(300).collect::<String>()
                    ),
                )?;
                self.draining_batches.remove(&key);
                return Ok(());
            }
        }
        self.draining_batches.remove(&key);
        self.push()
    }
    fn clear_push_failures(&mut self) -> Result<()> {
        self.state["push_failures"] = json!(0);
        let _lock = lock(&self.root, "records", true)?;
        let mut rows = self.holds()?;
        let before = rows.len();
        rows.retain(|r| r.get("persona") != "全体" || r.get("batch") != "push");
        if rows.len() != before {
            write_holds(&self.root, &rows)?;
        }
        Ok(())
    }

    fn push(&mut self) -> Result<()> {
        if self.push_attempted || self.fetch_failed {
            return Ok(());
        }
        let local_base = self.cmd(
            &["git", "rev-parse", "--verify", "refs/remotes/origin/main"],
            false,
        )?;
        let pending = self.state["push_pending"].as_bool().unwrap_or(false);
        if !pending
            && local_base.code == 0
            && local_base.text == self.cmd(&["git", "rev-parse", "HEAD"], true)?.text
        {
            return Ok(());
        }
        self.push_attempted = true;
        let fetch = self.cmd(
            &[
                "timeout",
                "--kill-after=5s",
                "60s",
                "git",
                "fetch",
                "--quiet",
                "origin",
                "+refs/heads/main:refs/remotes/origin/main",
            ],
            false,
        )?;
        if fetch.code != 0 {
            self.fetch_failed = true;
            return self.log(
                "fetch-failed",
                "",
                "",
                &format!("git fetch exit {}", fetch.code),
            );
        }

        let (base, head) = {
            let _lock = lock(&self.root, "records", true)?;
            let head = self.cmd(&["git", "rev-parse", "HEAD"], true)?.text;
            let head = head.trim();
            let remote = self.cmd(
                &["git", "rev-parse", "--verify", "refs/remotes/origin/main"],
                true,
            )?;
            let base = remote.text.trim();
            let mut blocked = None;
            if base != head {
                let ancestor =
                    self.cmd(&["git", "merge-base", "--is-ancestor", base, head], false)?;
                if ancestor.code != 0 {
                    blocked = Some(
                        "origin/main が HEAD の祖先と確認できない。統括が fetch して履歴を確認"
                            .into(),
                    );
                } else {
                    let range = self.cmd(&["git", "rev-list", &format!("{base}..{head}")], true)?;
                    let known = self.state["push_commits"].as_array().unwrap();
                    if let Some(unknown) = range
                        .text
                        .lines()
                        .find(|oid| !known.iter().any(|v| v.as_str() == Some(*oid)))
                    {
                        blocked = Some(format!(
                            "自動運転の管理外の未送信 commit {unknown}。統括が送信範囲を確認し、承認済みの先端まで手動で origin/main に push"
                        ));
                    }
                }
            }
            if let Some(why) = blocked {
                drop(_lock);
                if self.state["push_blocked"].as_str() != Some(&why) {
                    self.log("push-blocked", "", "", &why)?;
                }
                self.state["push_pending"] = json!(true);
                self.state["push_blocked"] = json!(why);
                self.clear_push_failures()?;
                return self.store();
            }
            self.state.as_object_mut().unwrap().remove("push_blocked");
            (base.to_owned(), head.to_owned())
        };
        if base != head {
            // Push the verified commit as a plain fast-forward: if the remote moved, it fails.
            // A batch pack can approach 1 GiB, so the limit only guards against a hung remote.
            let result = self.cmd(
                &[
                    "timeout",
                    "--kill-after=10s",
                    "20m",
                    "git",
                    "push",
                    "origin",
                    &format!("{head}:refs/heads/main"),
                ],
                false,
            )?;
            if result.code != 0 {
                self.state["push_pending"] = json!(true);
                self.state["push_failures"] =
                    json!(self.state["push_failures"].as_i64().unwrap_or(0) + 1);
                let tail = result.text.chars().rev().take(2000).collect::<Vec<_>>();
                let tail = tail.into_iter().rev().collect::<String>();
                self.log(
                    "push-failed",
                    "",
                    "",
                    &format!("git push exit {} {}", result.code, tail.trim()),
                )?;
                if self.state["push_failures"].as_i64().unwrap_or(0) >= 3 {
                    self.hold("全体","push","push が3回連続で失敗。新しい受入を停止。統括がリモートと未送信commitを確認する")?
                }
                return self.store();
            }
        }
        self.clear_push_failures()?;
        self.state["push_pending"] = json!(false);
        self.state["push_commits"] = json!([]);
        self.log("push", "", "", "")?;
        self.store()
    }
    fn commit_holds(&mut self) -> Result<()> {
        let path = "progress/holds.md";
        {
            let _lock = lock(&self.root, "records", true)?;
            if self
                .cmd(&["git", "diff", "--cached", "--name-only"], true)?
                .text
                .lines()
                .any(|p| p != path)
            {
                self.log("holds-uncommitted", "", "", "無関係なstageがある")?;
                return Ok(());
            }
            if self
                .cmd(&["git", "status", "--porcelain", "--", path], true)?
                .text
                .is_empty()
            {
                return Ok(());
            }
            self.cmd(&["git", "add", "--", path], true)?;
            let summary = self.cmd(
                &[
                    "git",
                    "-c",
                    "core.abbrev=no",
                    "-c",
                    "color.ui=false",
                    "commit",
                    "-m",
                    "Update autopilot holds",
                    "--",
                    path,
                ],
                true,
            )?;
            self.track_commit(crate::batch::commit_id(&summary.text))?;
        }
        self.push()
    }
    fn states(&self, p: &str) -> Vec<(String, PathBuf)> {
        list(&self.root.join("scratch").join(p))
            .into_iter()
            .filter(|x| {
                x.file_name().unwrap().to_string_lossy().starts_with('b')
                    && x.join("state.json").exists()
            })
            .map(|x| {
                (
                    x.file_name().unwrap().to_string_lossy().into_owned(),
                    x.join("state.json"),
                )
            })
            .collect()
    }
    fn new_batch(&mut self, p: &str, rows: &[Row]) -> Result<()> {
        if self.count(p)? >= self.final_target(p)? as usize || self.held(p, "roadmap")? {
            return Ok(());
        }
        let active = self.active(p)?;
        let Some(row) = rows.iter().find(|r| r.get("状態").is_empty()) else {
            return Ok(());
        };
        if !active.is_empty() && !row.v.values().any(|v| v.contains("並行可")) {
            return Ok(());
        }
        if !active.is_empty() {
            let config = self.limits()?;
            let max = std::env::var("CORPUS_MAX_BATCHES_PER_PERSONA")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(config["max_batches_per_persona"].as_u64().unwrap_or(3) as usize);
            if active.len() >= max
                || !ledger(&self.root)?.iter().any(|r| {
                    r.get("persona").map(String::as_str) == Some(p)
                        && r.get("status").map(String::as_str) == Some("accepted")
                })
            {
                return Ok(());
            }
        }
        let folder = self.root.join("progress").join(p);
        let mut maximum = 0;
        let pat = regex(r"^b(\d+)(?:\.|$)");
        for x in list(&folder) {
            if let Some(c) = pat.captures(&x.file_name().unwrap().to_string_lossy()) {
                maximum = maximum.max(c[1].parse::<u64>()?)
            }
        }
        for b in &active {
            maximum = maximum.max(b[1..].parse::<u64>()?)
        }
        let b = format!("b{:03}", maximum + 1);
        let request = format!(
            "# {p} {b} の依頼\n\n{}",
            ROAD[1..6]
                .iter()
                .map(|k| format!("- {k}：{}\n", row.get(k)))
                .collect::<String>()
        );
        fs::write(folder.join(format!("{b}.request.md")), request)?;
        let key = format!("{p}/{b}");
        if self.state["batches"].get(&key).is_none() {
            self.state["batches"][&key] = json!({})
        }
        self.state["batches"][&key]["launch_pending"] = json!(true);
        replace_cell(
            &folder.join("roadmap.md"),
            row,
            "状態",
            &format!("進行中 {b}"),
        )?;
        self.store()?;
        self.batch_cmd("start", p, &b, &[])?;
        self.state["batches"][&key]
            .as_object_mut()
            .unwrap()
            .remove("launch_pending");
        self.store()
    }
    fn once(&mut self) -> Result<()> {
        if self
            .cmd(&["git", "branch", "--show-current"], true)?
            .text
            .trim()
            != "main"
        {
            bail!("自動運転は main で実行する")
        }
        if read(&self.home.join("pause")).is_ok_and(|s| s == "force") {
            return self.force_stop("中断処理の再試行");
        }
        if let Some(why) = self.usage_kill().and_then(|l| self.reached(l)) {
            return self.force_stop(&why);
        }
        if let Some(why) = self.pause_at().and_then(|l| self.reached(l)) {
            fs::write(self.home.join("pause"), "")?;
            fs::remove_file(self.home.join("pause-at"))?;
            self.log("pause", "", "", &why)?;
        }
        if self.home.join("pause").exists() {
            return Ok(());
        }
        // Keep draining active batches and checking the hard limit across resets.
        let soft_stop = self.home.join(SOFT_STOP);
        if !soft_stop.try_exists()?
            && let Some(why) = self.usage_stop().and_then(|limit| self.reached(limit))
        {
            fs::write(&soft_stop, &why)?;
            self.log("soft-stop", "", "", &why)?;
        }
        // Another Codex account: its limits replace the old account's. A wait
        // for the old account's usage limit and a recheck mark no longer apply.
        let login = login_time();
        if self.state["codex_login"]
            .as_f64()
            .is_some_and(|known| known != login)
        {
            self.clear_limit_waits();
            let since = self.home.join("usage-since");
            if since.exists() {
                fs::remove_file(since)?;
            }
            self.log(
                "account-switch",
                "",
                "",
                "Codex のログインが変わった。前の利用枠の待ちと記録を使わない",
            )?;
        }
        self.state["codex_login"] = json!(login);
        // A recheck after a reset ticket on the same account ends the wait too.
        let since = read(&self.home.join("usage-since"))
            .ok()
            .and_then(|t| t.trim().parse::<i64>().ok());
        if since.is_some_and(|s| Some(s) != self.state["recheck_seen"].as_i64()) {
            self.clear_limit_waits();
            self.state["recheck_seen"] = json!(since);
            self.log("usage-recheck", "", "", "利用上限の待ちを解いた")?;
        }
        if let Some(next) = self.next_target() {
            let mut ready = next > self.target;
            for p in self.names()? {
                ready &= self.count(&p)? as i64 >= self.final_target(&p)? - (MIN_ROW - 1);
            }
            if ready {
                self.log(
                    "phase-advance",
                    "",
                    "",
                    &format!("目標 {} → {next}", self.target),
                )?;
                self.target = next;
                let _ = fs::remove_file(self.home.join("next-target"));
            }
        }
        self.state["configuration"] = json!({"target":self.target,"personas":self.personas});
        self.store()?;
        self.push_attempted = false;
        self.fetch_failed = false;
        self.draining_batches.clear();
        self.push()?;
        self.retry_released_batches()?;
        self.store()?;
        for p in self.names()? {
            if self.home.join("stop-now").exists() {
                return Ok(());
            }
            if let Err(e) = self.once_persona(&p) {
                self.log("error", &p, "", &e.to_string())?;
            }
            self.store()?;
        }
        self.commit_holds()?;
        if let Err(e) = self.coordinate() {
            self.log("error", "", "", &format!("統括の起動: {e}"))?;
        }
        let pending_actions = self.state["coordinator"]["applied"] == false
            && self.state["coordinator"]["job"]
                .as_str()
                .and_then(|job| self.jobs.get(job))
                .is_some_and(|status| status == "done");
        if soft_stop.exists()
            && self.active_work().next().is_none()
            && self.draining_batches.is_empty()
            && !pending_actions
        {
            fs::write(self.home.join("stop-now"), "")?;
            self.log("soft-stop-complete", "", "", "排出対象がなくなったため終了")?;
        }
        Ok(())
    }
    fn once_persona(&mut self, p: &str) -> Result<()> {
        let paths = self.states(p).into_iter().collect::<BTreeMap<_, _>>();
        let mut batches = paths.keys().cloned().collect::<BTreeSet<_>>();
        for key in self.state["batches"].as_object().unwrap().keys() {
            if let Some(b) = key.strip_prefix(&format!("{p}/")) {
                batches.insert(b.into());
            }
        }
        let pat = regex(&format!(
            r"^{}-(b\d+)(?:-r\d+)?$",
            regex::escape(p.split('-').next().unwrap())
        ));
        for name in self.jobs.keys() {
            if let Some(c) = pat.captures(name) {
                batches.insert(c[1].into());
            }
        }
        for b in batches {
            if self.home.join("stop-now").exists() {
                return Ok(());
            }
            let process = (|| -> Result<()> {
                let state = if let Some(path) = paths.get(&b) {
                    serde_json::from_str(&read(path)?)?
                } else {
                    json!({"status":"running"})
                };
                if self.state["batches"][format!("{p}/{b}")]["launch_pending"]
                    .as_bool()
                    .unwrap_or(false)
                    && self.latest(p, &b).is_none()
                {
                    return Ok(());
                }
                self.process_batch(p, &b, &state)
            })();
            if let Err(e) = process {
                self.log("error", p, &b, &e.to_string())?;
            }
            self.store()?;
        }
        let pending = self.state["batches"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(k, v)| {
                k.starts_with(&format!("{p}/")) && v["launch_pending"].as_bool().unwrap_or(false)
            })
            .map(|(k, _)| k.clone())
            .collect::<Vec<_>>();
        for k in pending {
            if self.stops()?.is_empty() {
                let b = k.split('/').next_back().unwrap();
                if self.latest(p, b).is_none() {
                    self.batch_cmd("start", p, b, &[])?;
                }
                self.state["batches"][&k]
                    .as_object_mut()
                    .unwrap()
                    .remove("launch_pending");
                self.store()?;
            }
        }
        if self.home.join("stop-now").exists() {
            return Ok(());
        }
        if self.stops()?.is_empty() && self.count(p)? < self.final_target(p)? as usize {
            if let Some(rows) = self.ensure_roadmap(p)? {
                self.new_batch(p, &rows)?;
            }
        }
        Ok(())
    }
    /// A fresh worktree on main for the coordinator to edit (Codex cannot write .git).
    fn prepare_worktree(&self) -> Result<()> {
        let wt = self.home.join("wt");
        let w = wt.to_string_lossy().into_owned();
        if wt.exists() {
            self.cmd(&["git", "worktree", "remove", "--force", &w], false)?;
            if wt.exists() {
                fs::remove_dir_all(&wt)?;
            }
        }
        self.cmd(&["git", "worktree", "prune"], true)?;
        self.cmd(
            &[
                "git",
                "worktree",
                "add",
                "-q",
                "-B",
                "autopilot-coordinator",
                &w,
                "main",
            ],
            true,
        )?;
        let venv = self.root.join(".venv");
        if venv.exists() {
            std::os::unix::fs::symlink(&venv, wt.join(".venv"))?;
        }
        Ok(())
    }
    /// Carry out the finished coordinator's actions.json. Codex decides; this executes
    /// with the same gates as the coordinator rules (tests, full check, protected paths).
    fn apply(&mut self) -> Result<bool> {
        // The coordinator fixes things through its actions and merges, which take
        // effect at once; a graceful stop it made by hand must not outlive it.
        let stop = self.home.join("stop");
        let launched = self.state["coordinator"]["launched"]
            .as_str()
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok());
        // A stop the user made with `personaCorpus autopilot stop` (marked "user") stays.
        let by_user = read(&stop).is_ok_and(|t| t.contains("user"));
        if let (Some(launched), Ok(made), false) = (
            launched,
            fs::metadata(&stop).and_then(|m| m.modified()),
            by_user,
        ) {
            if chrono::DateTime::<chrono::Utc>::from(made) >= launched {
                fs::remove_file(&stop)?;
                self.log(
                    "coordinator-stop-cleared",
                    "",
                    "",
                    "統括のジョブ中に作られた stop を解除",
                )?;
            }
        }
        let job = self.state["coordinator"]["job"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let path = self.home.join("jobs").join(&job).join("actions.json");
        let next = self.state["coordinator"]["next_action"]
            .as_u64()
            .unwrap_or(0) as usize;
        let mut results = if next == 0 {
            Vec::new()
        } else {
            self.state["coordinator"]["last_result"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        };
        let actions = read(&path).and_then(|text| {
            let value: Value = serde_json::from_str(&text)?;
            value["actions"]
                .as_array()
                .cloned()
                .context("actions の配列がない")
        });
        match actions {
            Err(e) => {
                results.push(json!(format!("{job}: actions.json を読めない: {e}")));
            }
            Ok(actions) => {
                let agenda = self.state["coordinator"]["agenda"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                for (index, action) in actions.iter().enumerate().skip(next) {
                    let before = if self.state["coordinator"]["answers"]
                        .as_object()
                        .is_some_and(|answers| !answers.is_empty())
                    {
                        self.agenda()?
                    } else {
                        Vec::new()
                    };
                    match self.action(action) {
                        Ok(Some(message)) => {
                            if !before.is_empty() {
                                let remaining = self.agenda()?;
                                let answers = self.state["coordinator"]["answers"]
                                    .as_object_mut()
                                    .unwrap();
                                for item in &before {
                                    if agenda.iter().any(|v| v.as_str() == Some(item))
                                        && !remaining.contains(item)
                                    {
                                        answers.remove(item);
                                    }
                                }
                            }
                            results.push(json!(format!("ok {action}: {message}")));
                            self.state["coordinator"]["next_action"] = json!(index + 1);
                            self.state["coordinator"]["last_result"] = json!(results);
                            self.store()?;
                        }
                        Ok(None) => return Ok(false),
                        Err(e) => {
                            results.push(json!(format!("失敗 {action}: {e}（後続の操作を中止）")));
                            break;
                        }
                    }
                }
            }
        }
        self.state["coordinator"]["applied"] = json!(true);
        self.state["coordinator"]
            .as_object_mut()
            .unwrap()
            .remove("next_action");
        self.state["coordinator"]["last_result"] = json!(results);
        self.store()?;
        self.log(
            "coordinator-applied",
            "",
            "",
            &results
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" / "),
        )?;
        Ok(true)
    }
    fn action(&mut self, a: &Value) -> Result<Option<String>> {
        let get = |k: &str| a[k].as_str().unwrap_or("").to_string();
        let kind = get("do");
        if kind == "merge" {
            return self.merge(&get("message")).map(Some);
        }
        if kind == "ask" {
            let (item, question) = (get("item"), get("question"));
            if item.is_empty() || question.is_empty() {
                bail!("ask には item と question が要る")
            }
            self.state["coordinator"]["asked"][&item] = json!(question.clone());
            self.log("coordinator-ask", "", "", &format!("{item}: {question}"))?;
            return Ok(Some("ユーザーの判断待ちにした".into()));
        }
        if kind == "start" {
            let stop = self.home.join("stop");
            if read(&stop).is_ok_and(|t| t.contains("user")) {
                return Ok(Some("ユーザーの停止の指示なので解除しない".into()));
            }
            if stop.exists() {
                fs::remove_file(stop)?;
            }
            return Ok(Some("停止の指示を解除した".into()));
        }
        let (p, b) = (get("persona"), get("batch"));
        if !regex(r"^p\d\d-[a-z0-9-]+$").is_match(&p)
            || !self.root.join("personas").join(format!("{p}.md")).exists()
            || !(regex(r"^b\d{3}$").is_match(&b) || (kind == "unhold" && b == "roadmap"))
        {
            bail!("persona・batch が不正")
        }
        match kind.as_str() {
            "accept" => {
                let drops: Vec<String> = a["drop"]
                    .as_array()
                    .map(|d| {
                        d.iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                if drops
                    .iter()
                    .any(|d| d.is_empty() || d.starts_with('/') || d.contains(".."))
                {
                    bail!("drop のパスが不正")
                }
                if !self.accept_batch(&p, &b, drops)? {
                    return Ok(None);
                }
                self.push()?;
            }
            "discard" => {
                let reason = get("reason");
                if reason.is_empty() {
                    bail!("破棄の理由が無い")
                }
                if !self.batch_cmd("discard", &p, &b, &["--reason".into(), reason])? {
                    return Ok(None);
                }
                self.push()?;
            }
            "resume" => {
                let flag = get("flag");
                if !["", "--rebuild", "--redraft", "--review-again"].contains(&flag.as_str()) {
                    bail!("resume の flag が不正")
                }
                let flags = if flag.is_empty() { vec![] } else { vec![flag] };
                self.batch_cmd("resume", &p, &b, &flags)?;
            }
            "unhold" => {
                let _lock = lock(&self.root, "records", true)?;
                let rows: Vec<Row> = self
                    .holds()?
                    .into_iter()
                    .filter(|r| !(r.get("persona") == p && r.get("batch") == b))
                    .collect();
                write_holds(&self.root, &rows)?;
                drop(_lock);
                self.log("unhold", &p, &b, "統括")?;
            }
            _ => bail!("不明な操作"),
        }
        Ok(Some("done".into()))
    }
    fn merge(&mut self, message: &str) -> Result<String> {
        if message.trim().is_empty() {
            bail!("merge の message が無い")
        }
        let wt = self.home.join("wt");
        let w = wt.to_string_lossy().into_owned();
        if !wt.exists() {
            bail!("worktree が無い")
        }
        self.cmd(&["git", "-C", &w, "add", "-A", "--", ".", ":!.venv"], true)?;
        // Files a running batch is editing in main (uncommitted) stay the batch's:
        // the coordinator's edit to them is left out and reported.
        let dirty: BTreeSet<String> = self
            .cmd(
                &[
                    "git",
                    "status",
                    "--porcelain",
                    "-z",
                    "--untracked-files=all",
                ],
                true,
            )?
            .text
            .split('\0')
            .filter(|e| e.len() > 3)
            .map(|e| e[3..].to_string())
            .collect();
        let staged = self
            .cmd(
                &["git", "-C", &w, "diff", "--cached", "--name-only", "-z"],
                true,
            )?
            .text;
        let mut kept_back = Vec::new();
        for path in staged.split('\0').filter(|p| dirty.contains(*p)) {
            self.cmd(&["git", "-C", &w, "reset", "-q", "--", path], true)?;
            let tracked = self
                .cmd(
                    &["git", "-C", &w, "cat-file", "-e", &format!("HEAD:{path}")],
                    false,
                )?
                .code
                == 0;
            if tracked {
                self.cmd(
                    &["git", "-C", &w, "checkout", "-q", "HEAD", "--", path],
                    true,
                )?;
            } else {
                let _ = fs::remove_file(wt.join(path));
            }
            kept_back.push(path.to_string());
        }
        let diff = self
            .cmd(
                &[
                    "git",
                    "-C",
                    &w,
                    "diff",
                    "--cached",
                    "--name-status",
                    "--no-renames",
                    "-z",
                ],
                true,
            )?
            .text;
        let parts: Vec<&str> = diff.split('\0').filter(|s| !s.is_empty()).collect();
        let changes: Vec<(String, String)> = parts
            .chunks(2)
            .filter(|c| c.len() == 2)
            .map(|c| (c[0].to_string(), c[1].to_string()))
            .collect();
        let note = if kept_back.is_empty() {
            String::new()
        } else {
            format!(
                "。動いている batch が書き換え中のため取り込まなかった（batch の受入後に直し直す）: {}",
                kept_back.join(", ")
            )
        };
        if changes.is_empty() {
            return Ok(format!("変更なし{note}"));
        }
        let refused: Vec<String> = changes
            .iter()
            .filter(|(st, path)| {
                ["SPEC.md", "AGENTS.md"].contains(&path.as_str())
                    || path.starts_with(".git")
                    || ((path.starts_with("people/") || path.starts_with("sources/")) && st != "D")
            })
            .map(|(_, p)| p.clone())
            .collect();
        let removed = changes
            .iter()
            .filter(|(st, p)| st == "D" && p.starts_with("people/"))
            .count();
        let allowance = self.home.join("allow-delete");
        let limit = fs::read_to_string(&allowance)
            .ok()
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(0)
            .max(3);
        if !refused.is_empty() || removed > limit {
            self.cmd(&["git", "-C", &w, "reset", "-q"], true)?;
            bail!(
                "取り込めない変更（SPEC.md・AGENTS.md はユーザーの確認が要る。people/・sources/ は削除だけ、一度に {limit} 件まで。削除 {removed} 件）: {}",
                refused.join(", ")
            )
        }
        self.cmd(&["git", "-C", &w, "commit", "-qm", message], true)?;
        let code = changes.iter().any(|(_, p)| {
            ["tools/", "tests/", "ops/"]
                .iter()
                .any(|d| p.starts_with(d))
        });
        let personas = changes
            .iter()
            .filter(|(_, p)| p.starts_with("people/") || p.starts_with("manifests/"))
            .filter_map(|(_, p)| {
                let rest = p.split_once('/')?.1;
                Some(rest.split(['/', '.']).next()?.to_string())
            })
            .collect();
        loop {
            let base = self.cmd(&["git", "rev-parse", "main"], true)?.text;
            if self
                .cmd(&["git", "-C", &w, "rebase", "-q", base.trim()], false)?
                .code
                != 0
            {
                self.cmd(&["git", "-C", &w, "rebase", "--abort"], false)?;
                bail!("main への rebase が衝突した")
            }
            let candidate = self
                .cmd(&["git", "-C", &w, "rev-parse", "HEAD"], true)?
                .text;
            // Batch acceptance can commit during validation. Only merge the result
            // of validating a candidate whose base is still current.
            let validation = self.validate_merge(&wt, code, &personas);
            let _lock = lock(&self.root, "records", true)?;
            if self.cmd(&["git", "rev-parse", "main"], true)?.text != base {
                continue;
            }
            validation?;
            self.cmd(&["git", "merge", "--ff-only", "-q", candidate.trim()], true)?;
            self.track_commit(Some(candidate.trim()))?;
            break;
        }
        self.push_attempted = false;
        self.push()?;
        if code && self.root.join("tools/Cargo.toml").exists() {
            let manifest = self
                .root
                .join("tools/Cargo.toml")
                .to_string_lossy()
                .into_owned();
            self.cmd(
                &[
                    "cargo",
                    "build",
                    "--release",
                    "-q",
                    "--manifest-path",
                    &manifest,
                ],
                true,
            )?;
            self.restart = true;
        }
        let head = self
            .cmd(&["git", "rev-parse", "--short", "HEAD"], true)?
            .text;
        if removed > 3 && allowance.exists() {
            fs::remove_file(&allowance)?;
        }
        Ok(format!("取り込んだ {}{note}", head.trim()))
    }
    fn validate_merge(&self, wt: &Path, code: bool, personas: &BTreeSet<String>) -> Result<()> {
        if code {
            for script in ["tests/run.sh", "ops/tests/run.sh"] {
                if wt.join(script).exists() {
                    let o = command(wt, &[wt.join(script).to_string_lossy().into_owned()], false)?;
                    if o.code != 0 {
                        let tail: String = o
                            .text
                            .lines()
                            .rev()
                            .take(15)
                            .collect::<Vec<_>>()
                            .into_iter()
                            .rev()
                            .collect::<Vec<_>>()
                            .join("\n");
                        bail!("{script} が失敗した:\n{tail}")
                    }
                }
            }
            if wt.join("tools/Cargo.toml").exists() {
                let manifest = wt.join("tools/Cargo.toml").to_string_lossy().into_owned();
                self.cmd(
                    &[
                        "cargo",
                        "build",
                        "--release",
                        "-q",
                        "--manifest-path",
                        &manifest,
                    ],
                    true,
                )?;
                let binary = wt
                    .join("tools/target/release/personaCorpus")
                    .to_string_lossy()
                    .into_owned();
                let base = format!("CORPUS_BASE={}", self.root.to_string_lossy());
                let o = self.cmd(
                    &["env", &base, &binary, "check", "--all", "--accepted"],
                    false,
                )?;
                if o.code != 0 {
                    let tail: String = o
                        .text
                        .lines()
                        .rev()
                        .take(15)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join("\n");
                    bail!("受入済みの全ファイルの検査に通らない:\n{tail}")
                }
            }
        }
        for persona in personas {
            let paths = manifest::accepted(&wt.join("people").join(persona))?;
            // The candidate can only delete accepted files. Retained files keep
            // their live timestamps when Git fast-forwards the main worktree.
            manifest::verify(
                &self.root.join("people").join(persona),
                &wt.join("manifests").join(format!("{persona}.tsv")),
                &paths,
            )
            .with_context(|| format!("manifest の照合に通らない（{persona}）"))?;
        }
        Ok(())
    }
    /// What the coordinator must handle now: holds, accepted batches due for a check,
    /// and batches whose processing keeps failing.
    fn agenda(&self) -> Result<Vec<String>> {
        let mut items: Vec<String> = self
            .holds()?
            .iter()
            .map(|r| format!("hold:{}/{}", r.get("persona"), r.get("batch")))
            .collect();
        let log = self.home.join("log.tsv");
        let lines: Vec<Vec<String>> = if log.exists() {
            read(&log)?
                .lines()
                .map(|l| l.split('\t').map(str::to_string).collect())
                .filter(|c: &Vec<String>| c.len() >= 4)
                .collect()
        } else {
            Vec::new()
        };
        let checks = check_rows(&self.root)?;
        let checked: BTreeSet<String> = checks.iter().map(|(k, _)| k.clone()).collect();
        let streak = checks.iter().rev().take_while(|(_, v)| v == "一致").count();
        let mut accepts: Vec<String> = Vec::new();
        for c in lines.iter().filter(|c| c[1] == "accept") {
            let key = format!("{}/{}", c[2], c[3]);
            accepts.retain(|k| k != &key);
            accepts.push(key);
        }
        let due: Vec<String> = if streak >= 10 {
            let last = accepts.iter().rposition(|k| checked.contains(k));
            let since: Vec<String> = accepts[last.map_or(0, |i| i + 1)..]
                .iter()
                .filter(|k| !checked.contains(*k))
                .cloned()
                .collect();
            if since.len() >= 10 { since } else { Vec::new() }
        } else {
            accepts
                .into_iter()
                .filter(|k| !checked.contains(k))
                .collect()
        };
        items.extend(due.into_iter().map(|k| format!("check:{k}")));
        let since = self.state["coordinator"]["launched"].as_str().unwrap_or("");
        let mut errors: BTreeMap<String, usize> = BTreeMap::new();
        for c in lines
            .iter()
            .filter(|c| c[1] == "error" && c[0].as_str() > since)
        {
            *errors
                .entry(format!("errors:{}/{}", c[2], c[3]))
                .or_default() += 1;
        }
        items.extend(errors.into_iter().filter(|(_, n)| *n >= 3).map(|(k, _)| k));
        Ok(items)
    }
    /// Launch the Codex coordinator (prompts/coordinator.md) for the agenda, one job at a time.
    /// An item still open after three coordinator runs is left for the user.
    fn coordinate(&mut self) -> Result<()> {
        let active = self.jobs.iter().any(|(n, s)| {
            regex(r"^coordinator(?:-r\d+)?$").is_match(n) && ACTIVE.contains(&s.as_str())
        });
        if active {
            return Ok(());
        }
        let job = self.state["coordinator"]["job"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if self.state["coordinator"]["applied"] == json!(false)
            && self.jobs.get(&job).map(String::as_str) == Some("failed")
            && self.limited(&job)
        {
            self.state["coordinator"]["applied"] = json!(true);
            for item in self.state["coordinator"]["agenda"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter_map(Value::as_str)
            {
                let n = self.state["coordinator"]["attempts"][item]
                    .as_i64()
                    .unwrap_or(1);
                self.state["coordinator"]["attempts"][item] = json!((n - 1).max(0));
            }
            self.note_limit(&job)?;
        }
        if self.paused() {
            return self.store();
        }
        if self.state["coordinator"]["applied"] == json!(false) {
            if self.jobs.get(&job).map(String::as_str) == Some("done") {
                if !self.apply()? {
                    return Ok(());
                }
                self.push_attempted = false;
                self.commit_holds()?;
            } else {
                self.state["coordinator"]["applied"] = json!(true);
                self.state["coordinator"]["last_result"] =
                    json!([format!("{job}: 統括ジョブが正常終了していない")]);
                self.log("coordinator-failed", "", "", &job)?;
                self.store()?;
            }
        }
        let agenda = self.agenda()?;
        if self.state["coordinator"].get("attempts").is_none() {
            self.state["coordinator"]["attempts"] = json!({});
        }
        if !self.state["coordinator"]["asked"].is_object() {
            self.state["coordinator"]["asked"] = json!({});
        }
        let answers_guard = lock(&self.root, "autopilot-answers", true)?;
        let answers_file = self.home.join("answers.tsv");
        let mut fresh = serde_json::Map::new();
        if answers_file.exists() {
            for line in read(&answers_file)?.lines() {
                if let Some((item, text)) = line.split_once('\t') {
                    fresh.insert(item.to_string(), json!(text));
                }
            }
        }
        for item in fresh.keys() {
            self.state["coordinator"]["asked"]
                .as_object_mut()
                .unwrap()
                .remove(item);
            self.state["coordinator"]["attempts"]
                .as_object_mut()
                .unwrap()
                .remove(item);
        }
        let asked = self.state["coordinator"]["asked"].as_object_mut().unwrap();
        asked.retain(|k, _| agenda.contains(k));
        let asked: Vec<String> = asked.keys().cloned().collect();
        let agenda: Vec<String> = agenda.into_iter().filter(|i| !asked.contains(i)).collect();
        let attempts = self.state["coordinator"]["attempts"]
            .as_object_mut()
            .unwrap();
        attempts.retain(|k, _| agenda.contains(k) || k.starts_with("errors:"));
        let mut open = Vec::new();
        let mut stuck = Vec::new();
        for item in &agenda {
            if attempts.get(item).and_then(Value::as_i64).unwrap_or(0) >= 3 {
                stuck.push(item.clone())
            } else {
                open.push(item.clone())
            }
        }
        let known: Vec<String> = self.state["coordinator"]["stuck"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        for item in stuck.iter().filter(|i| !known.contains(i)) {
            self.log("coordinator-stuck", "", "", item)?;
        }
        self.state["coordinator"]["stuck"] = json!(stuck);
        if open.is_empty() {
            return self.store();
        }
        for item in &open {
            let n = self.state["coordinator"]["attempts"][item]
                .as_i64()
                .unwrap_or(0);
            self.state["coordinator"]["attempts"][item] = json!(n + 1);
        }
        let mut answers = self.state["coordinator"]["answers"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        answers.extend(fresh);
        self.state["coordinator"]["answers"] = json!(answers);
        answers.retain(|item, _| open.contains(item));
        self.store()?;
        if answers_file.exists() {
            fs::remove_file(&answers_file)?;
        }
        drop(answers_guard);
        let name = self.unique("coordinator");
        let work = self.home.join("jobs").join(&name);
        fs::create_dir_all(&work)?;
        self.prepare_worktree()?;
        let scratch = work
            .strip_prefix(&self.root)?
            .to_string_lossy()
            .into_owned();
        let context = json!({
            "agenda": open,
            "scratch": scratch,
            "worktree": "scratch/autopilot/wt",
            "actions": format!("{scratch}/actions.json"),
            "previous": self.state["coordinator"]["last_result"].clone(),
            "answers": answers,
            "launched_by": "autopilot",
        });
        let brief = work.join("brief.md");
        fs::write(
            &brief,
            read(&self.root.join("prompts/coordinator.md"))?
                + "\n\nAUTOPILOT_CONTEXT\n"
                + &serde_json::to_string(&context)?
                + "\n",
        )?;
        self.state["coordinator"]["job"] = json!(name);
        self.state["coordinator"]["agenda"] = json!(open);
        self.state["coordinator"]["launched"] = json!(now());
        self.state["coordinator"]["applied"] = json!(false);
        self.store()?;
        let cmd = shell_words::join([
            self.root.join("bin/batch").to_string_lossy().into_owned(),
            "codex-once".into(),
            "--brief".into(),
            brief.to_string_lossy().into_owned(),
            "--output".into(),
            work.join("out.md").to_string_lossy().into_owned(),
        ]);
        let command = format!(
            "cd {} && {cmd}",
            shell_words::quote(&self.root.to_string_lossy())
        );
        self.job(&argv(&[
            "start",
            "--repo",
            "personaCorpus",
            "--name",
            &name,
            "--model",
            "gpt-6.3-astra",
            "--effort",
            "medium",
            "--command",
            &command,
        ]))?;
        self.jobs.insert(name.clone(), "running".into());
        self.log("coordinator", "", "", &format!("{name} {}", open.join(" ")))
    }
    fn report_uncommitted_acceptances(&self) -> Result<()> {
        let path = "progress/batches.tsv";
        let _lock = lock(&self.root, "records", true)?;
        let file = self.root.join(path);
        if !file.exists() {
            return Ok(());
        }
        let head = self.cmd(&["git", "show", &format!("HEAD:{path}")], false)?;
        let accepted = |rows: Vec<BTreeMap<String, String>>| -> BTreeSet<String> {
            rows.into_iter()
                .filter(|row| row.get("status").is_some_and(|status| status == "accepted"))
                .filter_map(|row| Some(format!("{}/{}", row.get("persona")?, row.get("batch")?)))
                .collect()
        };
        let committed = if head.code == 0 {
            accepted(ledger_rows(head.text.as_bytes())?)
        } else {
            BTreeSet::new()
        };
        for batch in accepted(ledger_rows(File::open(file)?)?).difference(&committed) {
            println!("受入 commit が HEAD にない: {batch}（台帳は受入済み。統括が確認）");
        }
        Ok(())
    }
    fn status(&self) -> Result<()> {
        println!("persona\t受入済み/目標\t進行中 batch:段階\t成形待ち\t破棄\t保留\troadmap残り");
        for p in self.names()? {
            let mut running = Vec::new();
            let mut pending = 0;
            let mut dropped = 0;
            for (b, path) in self.states(&p) {
                match read(&path).and_then(|s| Ok(serde_json::from_str::<Value>(&s)?)) {
                    Ok(s) => {
                        if !["accepted", "discarded"].contains(&s["status"].as_str().unwrap_or(""))
                        {
                            running.push(format!(
                                "{b}:{}({})",
                                s["stage"].as_str().unwrap_or("?"),
                                s["status"].as_str().unwrap_or("?")
                            ))
                        }
                    }
                    Err(e) => running.push(format!("{b}:error {e}")),
                }
            }
            let mut reported = running
                .iter()
                .map(|s| s.split(':').next().unwrap().to_string())
                .collect::<BTreeSet<_>>();
            let pat = regex(&format!(
                r"^{}-(b\d+)(?:-r\d+)?$",
                regex::escape(p.split('-').next().unwrap())
            ));
            for (n, s) in &self.jobs {
                if ACTIVE.contains(&s.as_str()) {
                    if let Some(c) = pat.captures(n) {
                        if reported.insert(c[1].into()) {
                            running.push(format!("{}:起動待ち({s})", &c[1]));
                        }
                    }
                }
            }
            for plan in list(&self.root.join("progress").join(&p)) {
                let name = plan.file_name().unwrap().to_string_lossy();
                if regex(r"^b\d+\.md$").is_match(&name) {
                    if let Ok(rows) = self.rows(&p, plan.file_stem().unwrap().to_str().unwrap()) {
                        pending += rows
                            .iter()
                            .filter(|r| r.get("内容").starts_with("成形待ち："))
                            .count();
                        dropped += rows
                            .iter()
                            .filter(|r| r.get("内容").starts_with("破棄："))
                            .count();
                    }
                }
            }
            let remaining = self
                .roadmap(&p)
                .map(|r| {
                    r.iter()
                        .filter(|r| r.get("状態").is_empty())
                        .count()
                        .to_string()
                })
                .unwrap_or("未作成/不正".into());
            let holds = self
                .holds()?
                .iter()
                .filter(|r| [p.as_str(), "全体"].contains(&r.get("persona")))
                .map(|r| format!("{}: {}", r.get("batch"), r.get("理由")))
                .collect::<Vec<_>>()
                .join("; ");
            println!(
                "{p}\t{}/{}\t{}\t{pending}\t{dropped}\t{}\t{remaining}",
                self.count(&p)?,
                self.final_target(&p)?,
                if running.is_empty() {
                    "-".into()
                } else {
                    running.join(",")
                },
                if holds.is_empty() { "-" } else { &holds }
            );
        }
        let mut used = 0;
        for path in list(&self.root.join("scratch/.slots")) {
            if path.is_file() && locked(&path)? {
                used += 1
            }
        }
        let live = loop_running(&self.root)?
            || self.jobs.iter().any(|(n, s)| {
                regex(r"^autopilot(?:-r\d+)?$").is_match(n) && ACTIVE.contains(&s.as_str())
            });
        println!(
            "Codex 使用中: {used} / 自動運転: {}",
            if live { "稼働中" } else { "停止" }
        );
        println!(
            "Codex の利用枠: {} / 安全な停止: {} / 強制停止: {} / 一時停止の予約: {}",
            self.usage_text(),
            self.usage_stop()
                .map_or("なし".to_string(), |l| format!("{l}% 以上")),
            self.usage_kill()
                .map_or("なし".to_string(), |l| format!("{l}% 以上")),
            self.pause_at()
                .map_or("なし".to_string(), |l| format!("{l}% に達したら"))
        );
        if let Some(next) = self.next_target() {
            println!("次の段階: 全 persona が目標まで 30 件未満になったら --target {next} に進む");
        }
        let job = self.state["coordinator"]["job"].as_str().unwrap_or("");
        let stuck: Vec<&str> = self.state["coordinator"]["stuck"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let streak = check_rows(&self.root)?
            .iter()
            .rev()
            .take_while(|(_, v)| v == "一致")
            .count();
        println!(
            "統括: {} / 確認の連続一致: {streak} / 3 回で片付かず手が要るもの: {}",
            if job.is_empty() {
                "未起動".to_string()
            } else {
                format!(
                    "{job}（{}）",
                    self.jobs.get(job).map_or("不明", String::as_str)
                )
            },
            if stuck.is_empty() {
                "なし".to_string()
            } else {
                stuck.join(" ")
            }
        );
        let asked: Vec<String> = self.state["coordinator"]["asked"]
            .as_object()
            .map(|a| {
                a.iter()
                    .map(|(k, v)| format!("{k}（{}）", v.as_str().unwrap_or("")))
                    .collect()
            })
            .unwrap_or_default();
        if !asked.is_empty() {
            println!(
                "ユーザーの判断待ち（`personaCorpus autopilot answer <項目> <答え>` で答える）: {}",
                asked.join(" / ")
            );
        }
        if let Some(why) = self.state["push_blocked"].as_str() {
            println!("push 保留: {why}");
        }
        self.report_uncommitted_acceptances()?;
        let reasons = self.stops()?.join("、");
        println!(
            "止める条件: {}",
            if reasons.is_empty() {
                "なし"
            } else {
                &reasons
            }
        );
        Ok(())
    }
}
fn execute(a: Action) -> Result<i32> {
    let (personas, target, status) = match &a {
        Action::Start {
            personas, target, ..
        }
        | Action::Run {
            personas, target, ..
        }
        | Action::Once {
            personas, target, ..
        } => (personas.clone(), *target, false),
        Action::Status { personas, target } => (personas.clone(), *target, true),
        _ => (None, Some(300), false),
    };
    let mut pilot = Pilot::new(personas, target.unwrap_or(300))?;
    if target.is_none() {
        pilot.target = pilot.state["configuration"]["target"]
            .as_i64()
            .unwrap_or(300)
    }
    if status {
        if pilot.personas.is_none() {
            pilot.personas = pilot.state["configuration"]["personas"]
                .as_str()
                .map(str::to_string)
        }
    }
    if pilot.target < 1 {
        eprintln!("autopilot: error: --target は正の整数");
        return Ok(2);
    }
    if matches!(
        a,
        Action::Start { .. } | Action::Run { .. } | Action::Once { .. }
    ) && pilot
        .cmd(&["git", "branch", "--show-current"], true)?
        .text
        .trim()
        != "main"
    {
        bail!("自動運転は main で実行する")
    }
    match &a {
        Action::Start { limits, .. } | Action::Run { limits, .. } | Action::Once { limits, .. } => {
            pilot.set_limits(limits, false, false)?
        }
        _ => (),
    }
    match a {
        Action::Limits { limits, reset } => {
            pilot.set_limits(&limits, reset, false)?;
            pilot.show_limits()?;
            println!(
                "soft-limit: {} / hard-limit: {}",
                pilot.usage_stop().map_or("off".into(), |v| format!("{v}%")),
                pilot.usage_kill().map_or("off".into(), |v| format!("{v}%"))
            );
        }
        Action::Status { .. } => {
            pilot.refresh()?;
            pilot.status()?;
            pilot.show_limits()?;
        }
        Action::Usage {
            stop_at,
            kill_at,
            off,
            recheck,
        } => {
            fs::create_dir_all(&pilot.home)?;
            if off || stop_at.is_some() || kill_at.is_some() {
                pilot.set_limits(
                    &Limits {
                        soft_limit: stop_at,
                        hard_limit: kill_at,
                        ..Default::default()
                    },
                    false,
                    off,
                )?;
            }
            if recheck {
                fs::write(
                    pilot.home.join("usage-since"),
                    format!("{}\n", chrono::Utc::now().timestamp()),
                )?;
                pilot.log("usage-recheck", "", "", "これより前の記録を使わない")?;
            }
            pilot.usage = codex_usage(pilot.usage_cutoff());
            println!("{}", pilot.usage_text());
            println!(
                "安全な停止: {} / 強制停止: {}",
                pilot
                    .usage_stop()
                    .map_or("なし".to_string(), |l| format!("{l}% 以上")),
                pilot
                    .usage_kill()
                    .map_or("なし".to_string(), |l| format!("{l}% 以上"))
            );
        }
        Action::Pause { kill: true, .. } => {
            fs::create_dir_all(&pilot.home)?;
            pilot.force_stop("ユーザー")?;
            println!(
                "強制停止した。動いていた Codex のセッションを打ち切り、start まで一時停止する"
            );
        }
        Action::Pause { at_usage, .. } => {
            fs::create_dir_all(&pilot.home)?;
            match at_usage {
                Some(limit) => {
                    if !(0.0..=100.0).contains(&limit) {
                        bail!("--at-usage は 0〜100")
                    }
                    fs::write(pilot.home.join("pause-at"), format!("{limit}\n"))?;
                    pilot.log("pause-at", "", "", &format!("{limit}%"))?;
                    println!("利用枠が {limit}% に達したら一時停止する");
                }
                None => {
                    fs::write(pilot.home.join("pause"), "")?;
                    pilot.log("pause", "", "", "ユーザー")?;
                    println!(
                        "一時停止した。動いている Codex のセッションは提出まで続き、新しいセッションは起動しない"
                    );
                }
            }
        }
        Action::Next { target, clear } => {
            // A file, not the loop's state: a running loop would overwrite it.
            let path = pilot.home.join("next-target");
            if clear {
                let _ = fs::remove_file(&path);
            } else if let Some(t) = target {
                fs::create_dir_all(&pilot.home)?;
                fs::write(&path, t.to_string())?;
            }
            let next = pilot
                .next_target()
                .map_or("null".to_string(), |t| t.to_string());
            pilot.log("next-target", "", "", &next)?;
            println!("次の段階の目標: {next}");
        }
        Action::Answer {
            item,
            text,
            allow_delete,
        } => {
            if item.contains('\t')
                || text.contains('\t')
                || text.contains('\n')
                || text.trim().is_empty()
            {
                bail!("答えはタブと改行を含まない 1 行で書く")
            }
            fs::create_dir_all(&pilot.home)?;
            let _guard = lock(&pilot.root, "autopilot-answers", true)?;
            let mut f = OpenOptions::new()
                .create(true)
                .append(true)
                .open(pilot.home.join("answers.tsv"))?;
            std::io::Write::write_all(&mut f, format!("{item}\t{text}\n").as_bytes())?;
            if let Some(n) = allow_delete {
                fs::write(pilot.home.join("allow-delete"), n.to_string())?;
            }
            pilot.log("answer", "", "", &format!("{item}: {text}"))?;
            println!("答えを渡した。次の統括の起動で使われる");
        }
        Action::Stop { now } => {
            pilot.refresh()?;
            fs::create_dir_all(&pilot.home)?;
            // Outside a codex-job (a person at the terminal) the stop is marked
            // as the user's, so a coordinator's actions never lift it.
            let mut stop = OpenOptions::new()
                .create(true)
                .append(true)
                .open(pilot.home.join("stop"))?;
            if std::env::var_os("CORPUS_JOB").is_none() {
                std::io::Write::write_all(&mut stop, b"user\n")?;
            }
            if now {
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(pilot.home.join("stop-now"))?;
                for (n, s) in &pilot.jobs {
                    if regex(r"^autopilot(?:-r\d+)?$").is_match(n) && ACTIVE.contains(&s.as_str()) {
                        pilot.job(&argv(&["stop", "personaCorpus", n]))?;
                    }
                }
            }
        }
        Action::Start { .. } => {
            let _lock = lock(&pilot.root, "autopilot-start", true)?;
            let gate = lock(&pilot.root, "job-launch", true)?;
            pilot.refresh()?;
            if loop_running(&pilot.root)?
                || pilot.jobs.iter().any(|(n, s)| {
                    regex(r"^autopilot(?:-r\d+)?$").is_match(n) && ACTIVE.contains(&s.as_str())
                })
            {
                if pilot.home.join("stop-now").exists() {
                    bail!("自動運転の終了処理中です。終了後に start を実行してください")
                }
                let paused = clear_start_stops(&pilot.home)?;
                let stop = pilot.home.join("stop");
                if stop.exists() || paused {
                    if stop.exists() {
                        fs::remove_file(stop)?;
                    }
                    println!("自動運転は起動済み（停止の指示を解除した）");
                } else {
                    println!("自動運転は起動済み");
                }
                return Ok(0);
            }
            clear_start_stops(&pilot.home)?;
            for n in ["stop", "stop-now"] {
                let p = pilot.home.join(n);
                if p.exists() {
                    fs::remove_file(p)?;
                }
            }
            drop(gate);
            let mut cmd = vec![
                std::env::current_exe()?.to_string_lossy().into_owned(),
                "--repo".into(),
                pilot.root.to_string_lossy().into_owned(),
                "autopilot".into(),
                "run".into(),
                "--target".into(),
                pilot.target.to_string(),
            ];
            if let Some(p) = &pilot.personas {
                cmd.extend(["--personas".into(), p.clone()])
            }
            let shell = format!(
                "cd {} && {}",
                shell_words::quote(&pilot.root.to_string_lossy()),
                shell_words::join(cmd)
            );
            pilot.job(&argv(&[
                "start",
                "--repo",
                "personaCorpus",
                "--name",
                &pilot.unique("autopilot"),
                "--command",
                &shell,
            ]))?;
        }
        Action::Run { .. } | Action::Once { .. } => {
            let _lock = match lock(&pilot.root, "autopilot-loop", false) {
                Ok(f) => f,
                Err(e) => {
                    if e.downcast_ref::<std::io::Error>()
                        .is_some_and(|e| e.kind() == std::io::ErrorKind::WouldBlock)
                    {
                        eprintln!("別の自動運転が実行中");
                        return Ok(1);
                    }
                    return Err(e);
                }
            };
            while !pilot.home.join("stop-now").exists() {
                let result = pilot.refresh().and_then(|_| pilot.once());
                if let Err(e) = result {
                    pilot.log("error", "", "", &e.to_string())?;
                }
                if matches!(a, Action::Once { .. }) || pilot.home.join("stop-now").exists() {
                    break;
                }
                if pilot.restart {
                    // A merged coordinator fix rebuilt the tools: continue with the new binary.
                    use std::os::unix::process::CommandExt;
                    let mut args = vec![
                        "run".to_string(),
                        "--target".into(),
                        pilot.target.to_string(),
                    ];
                    if let Some(p) = &pilot.personas {
                        args.extend(["--personas".into(), p.clone()]);
                    }
                    drop(_lock);
                    let e = Command::new(pilot.root.join("tools/target/release/personaCorpus"))
                        .arg("--repo")
                        .arg(&pilot.root)
                        .arg("autopilot")
                        .args(args)
                        .exec();
                    bail!("自動運転を新しい道具で起動し直せない: {e}");
                }
                let seconds = std::env::var("AUTOPILOT_INTERVAL_SECONDS")
                    .unwrap_or("60".into())
                    .parse::<f64>()?;
                let end = std::time::Instant::now() + Duration::from_secs_f64(seconds.max(0.));
                while std::time::Instant::now() < end && !pilot.home.join("stop-now").exists() {
                    std::thread::sleep(
                        Duration::from_secs(1)
                            .min(end.saturating_duration_since(std::time::Instant::now())),
                    );
                }
            }
        }
    }
    Ok(0)
}
/// Only an explicit `start` clears these stops and pause reservations.
fn clear_start_stops(home: &Path) -> Result<bool> {
    let mut any = false;
    for n in ["pause", "pause-at", SOFT_STOP] {
        let p = home.join(n);
        if p.exists() {
            fs::remove_file(p)?;
            any = true;
        }
    }
    Ok(any)
}
pub fn run(args: &[String]) -> i32 {
    let cli = match Cli::try_parse_from(
        std::iter::once("autopilot".to_string()).chain(args.iter().cloned()),
    ) {
        Ok(a) => a,
        Err(e) => {
            let code = e.exit_code();
            let _ = e.print();
            return code;
        }
    };
    match execute(cli.action) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("autopilot: {e}");
            1
        }
    }
}
