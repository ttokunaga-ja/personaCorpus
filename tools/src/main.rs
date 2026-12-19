mod autopilot;
mod batch;
mod check;
mod manifest;
mod media;
mod ops;
mod pack;
mod rename;
mod resources;
static REPO: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
fn base() -> std::path::PathBuf {
    if let Some(repo) = REPO.get() {
        return repo.clone();
    }
    std::env::var_os("CORPUS_BASE")
        .map(Into::into)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .into()
        })
}
fn main() {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|a| a == "--repo") {
        let Some(repo) = args
            .get(1)
            .and_then(|p| std::fs::canonicalize(p).ok())
            .filter(|p| p.join("config/limits.json").is_file())
        else {
            eprintln!("--repo requires a personaCorpus directory containing config/limits.json");
            std::process::exit(2);
        };
        REPO.set(repo).unwrap();
        args.drain(..2);
    }
    let code = match args.first().map(String::as_str) {
        Some("--help" | "-h") => {
            println!(
                "usage: personaCorpus [--repo PATH] <check|batch|manifest|pack|render|office-pdf|tex|scan|stamp|recalc|autopilot|rename|job|alert|watchd> [arguments]"
            );
            0
        }
        Some("manifest") => manifest::run(&args[1..]),
        Some("pack") => pack::run(&args[1..]),
        Some("check") => check::run(&args[1..]),
        Some("autopilot") => autopilot::run(&args[1..]),
        Some("batch") => batch::run(&args[1..]),
        Some("rename") => rename::run(&args[1..]),
        Some(c @ ("render" | "office-pdf" | "tex" | "scan" | "stamp" | "recalc")) => {
            media::run(c, &args[1..])
        }
        Some(c @ ("job" | "alert" | "watchd" | "codex-job" | "agent-alert" | "agent-watchd")) => {
            ops::run(c, &args[1..])
        }
        _ => {
            eprintln!(
                "usage: personaCorpus [--repo PATH] <check|batch|manifest|pack|render|office-pdf|tex|scan|stamp|recalc|autopilot|rename|job|alert|watchd> [arguments]"
            );
            2
        }
    };
    std::process::exit(code)
}
