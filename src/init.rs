//! Native offline workspace initializer (`gda init --engine ...`) with zero Python dependency.

use serde_json::json;
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

const DOMAINS: [&str; 5] = ["Movement", "Combat", "Level", "Feedback", "HUD"];
const LAYERS: [&str; 3] = ["Domain", "Application", "Adapters"];

fn feature_root(engine: &str) -> Result<&'static str, String> {
    match engine {
        "godot" => Ok("features"),
        "unity" => Ok("Assets/Game/Features"),
        "web" | "bevy" => Ok("src/features"),
        _ => Err(format!(
            "Unsupported engine '{engine}'. Choose godot, unity, web or bevy"
        )),
    }
}

fn test_dir(engine: &str) -> &'static str {
    match engine {
        "godot" => "test/unit",
        "unity" => "Assets/Tests/EditMode",
        _ => "tests",
    }
}

fn check_conflicting_markers(root: &Path, engine: &str) -> Result<(), String> {
    let repository = root.join("skills/2d-gamedev-architect-skill");
    if [root, repository.as_path()]
        .iter()
        .any(|dir| dir.join("SKILL.md").is_file() && dir.join("routes.json").is_file())
    {
        return Err("Choose a game directory outside the GDA skill repository".into());
    }
    let markers = crate::project::detect(root)?;
    if markers.len() > 1 || markers.iter().any(|(kind, _)| *kind != engine) {
        let summary = markers
            .iter()
            .map(|(kind, src)| format!("{kind} ({src})"))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "Conflicting engine markers: {summary}. Choose a single {engine} game directory."
        ));
    }
    if let Some(existing) = crate::state::read_optional(root)? {
        let current = existing
            .get("Engine")
            .map(String::as_str)
            .unwrap_or("undecided");
        if current != "undecided" && current != engine {
            return Err(format!(
                "Resolve Engine={current} in existing docs/STATE.md before initializing {engine}"
            ));
        }
    }
    Ok(())
}

fn validate_safe_target(root: &Path, rel: &str, expect_dir: bool) -> Result<PathBuf, String> {
    let mut cur = root.to_path_buf();
    let parts: Vec<&str> = rel.split('/').collect();
    for (idx, part) in parts.iter().enumerate() {
        cur.push(part);
        let is_last = idx + 1 == parts.len();
        if let Ok(meta) = fs::symlink_metadata(&cur) {
            if crate::walk::is_redirected(&cur, &meta) {
                return Err(format!("Refusing symlink or junction at {}", cur.display()));
            }
            if !is_last || expect_dir {
                if !meta.is_dir() {
                    return Err(format!("Expected a directory at {}", cur.display()));
                }
            } else if !meta.is_file() {
                return Err(format!("Expected a regular file at {}", cur.display()));
            }
            let resolved = cur.canonicalize().map_err(|e| e.to_string())?;
            if !resolved.starts_with(root) {
                return Err(format!("Refusing redirected path {}", cur.display()));
            }
        }
    }
    Ok(cur)
}

pub fn init_workspace(
    root: &Path,
    engine: &str,
    layered: bool,
) -> Result<serde_json::Value, String> {
    let feat_root = feature_root(engine)?;
    let root = root.canonicalize().map_err(|e| format!("Project: {e}"))?;
    if !root.is_dir() {
        return Err("Expected an existing game directory".into());
    }
    check_conflicting_markers(&root, engine)?;

    let initial_state =
        include_str!("../skills/2d-gamedev-architect-skill/templates/STATE_TEMPLATE.md")
            .replace("Engine=undecided", &format!("Engine={engine}"))
            .replace("Locked=none", "Locked=Engine");
    let lessons =
        include_str!("../skills/2d-gamedev-architect-skill/templates/LESSONS_TEMPLATE.md")
            .to_owned();
    let feat_readme = format!("{feat_root}/README.md");

    let mut starter_files: Vec<(String, String)> = vec![
        ("docs/STATE.md".into(), initial_state),
        (
            "docs/GDD.md".into(),
            "# Game design\n\nDiscovery is open. Co-create options, recommend engine and visual direction with evidence, and get user approval before coding.\n".into(),
        ),
        (
            "docs/ROADMAP.md".into(),
            "# Vertical slice\n\n| Week | Status | Acceptance |\n|---|---|---|\n| 1 | Discovery | Play through win and loss |\n| 2 | Backlog | Verify exported level and visual quality on target hardware |\n".into(),
        ),
        ("docs/LESSONS.md".into(), lessons),
        (
            feat_readme,
            "# Gameplay boundaries\n\nKeep deterministic simulation rules separate from engine input, physics, rendering and HUD. Add layered subdirectories only when a feature grows.\n".into(),
        ),
    ];
    if layered {
        starter_files.extend([
            (
                "data/dialogues.json".into(),
                "{\"version\":1,\"nodes\":[]}\n".into(),
            ),
            (
                "data/quests.csv".into(),
                "id,kind,requires,dialogue,event,count,reward\n".into(),
            ),
            (
                "data/balance.csv".into(),
                "enemy,hp,raw,armor,interval_s,hits,ttk_s,reward,cost,price,runs\n".into(),
            ),
        ]);
    }

    let mut dirs = BTreeSet::new();
    for (rel, _) in &starter_files {
        if let Some((parent, _)) = rel.rsplit_once('/') {
            dirs.insert(parent.to_owned());
        }
    }
    if layered {
        for domain in DOMAINS {
            for layer in LAYERS {
                dirs.insert(format!("{feat_root}/{domain}/{layer}"));
            }
        }
    }
    dirs.insert(test_dir(engine).to_owned());

    // Validate every path before mutating anything on disk.
    for rel in &dirs {
        validate_safe_target(&root, rel, true)?;
    }
    for (rel, _) in &starter_files {
        validate_safe_target(&root, rel, false)?;
    }

    for rel in &dirs {
        fs::create_dir_all(root.join(rel)).map_err(|e| e.to_string())?;
    }

    let mut created = Vec::new();
    let mut preserved = Vec::new();
    for (rel, content) in starter_files {
        let dest = root.join(&rel);
        match OpenOptions::new().create_new(true).write(true).open(&dest) {
            Ok(mut file) => {
                file.write_all(content.as_bytes())
                    .map_err(|e| format!("{rel}: {e}"))?;
                created.push(rel);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                preserved.push(rel);
            }
            Err(e) => return Err(format!("{rel}: {e}")),
        }
    }

    Ok(json!({
        "ok": true,
        "engine": engine,
        "layered": layered,
        "root": root.display().to_string(),
        "created_files": created.len(),
        "created": created,
        "preserved": preserved,
        "directories": dirs.len(),
    }))
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda init --engine <godot|unity|web|bevy> [--root DIR] [--layered] [--json]";
    let mut engine: Option<String> = None;
    let mut root = PathBuf::from(".");
    let mut layered = false;
    let mut machine = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("{usage}");
                return Ok(true);
            }
            Some("--json") => machine = true,
            Some("--layered") => layered = true,
            Some("--engine") if engine.is_none() => {
                let val = iter
                    .next()
                    .and_then(|v| v.to_str())
                    .ok_or("Missing --engine value")?;
                engine = Some(val.to_owned());
            }
            Some("--root") => {
                let val = iter.next().ok_or("Missing --root value")?;
                root = PathBuf::from(val);
            }
            _ => return Err(usage.into()),
        }
    }
    let engine = engine.ok_or(usage)?;
    let data = init_workspace(&root, &engine, layered)?;
    if machine {
        println!("{data}");
    } else {
        println!(
            "Initialized {} workspace at {}: created {} files, preserved {} existing files.",
            engine,
            data["root"].as_str().unwrap_or("."),
            data["created_files"],
            data["preserved"].as_array().map_or(0, Vec::len),
        );
    }
    Ok(true)
}
