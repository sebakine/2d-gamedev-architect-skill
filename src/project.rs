use crate::{analyze, architecture, assets, audio, slop, walk};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const MAX_MARKER_BYTES: u64 = 4 * 1024 * 1024;

pub fn routes() -> BTreeMap<String, String> {
    serde_json::from_str(include_str!(
        "../skills/2d-gamedev-architect-skill/routes.json"
    ))
    .expect("bundled routes")
}

fn read(root: &Path, name: &str) -> Result<Option<String>, String> {
    let path = root.join(name);
    if !path.try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    let resolved = path.canonicalize().map_err(|e| e.to_string())?;
    if !resolved.starts_with(root) || !resolved.is_file() {
        return Err(format!("Invalid project file: {name}"));
    }
    walk::read_bounded_lossy(&resolved, MAX_MARKER_BYTES, name)
        .map(|s| Some(s.trim_start_matches('\u{feff}').to_owned()))
        .map_err(|e| format!("{name}: {e}"))
}

fn has_local_js(root: &Path) -> bool {
    for sub in ["", "src", "js", "scripts"] {
        let dir = if sub.is_empty() {
            root.to_path_buf()
        } else {
            root.join(sub)
        };
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|e| matches!(e, "js" | "mjs" | "ts"))
            {
                return true;
            }
        }
    }
    false
}

pub(crate) fn detect(root: &Path) -> Result<Vec<(&'static str, String)>, String> {
    let mut found = Vec::new();
    if read(root, "project.godot")?.is_some() {
        found.push(("godot", "project.godot".into()))
    }
    if let Some(text) = read(root, "ProjectSettings/ProjectVersion.txt")? {
        let version = text
            .lines()
            .find_map(|l| l.strip_prefix("m_EditorVersion: "))
            .unwrap_or("unknown");
        found.push((
            "unity",
            format!("ProjectSettings/ProjectVersion.txt ({version})"),
        ))
    }
    if let Some(text) = read(root, "package.json")? {
        if let Ok(pkg) = serde_json::from_str::<Value>(&text) {
            for name in ["phaser", "kaplay"] {
                if let Some(spec) = ["dependencies", "devDependencies"]
                    .iter()
                    .find_map(|key| pkg[*key][name].as_str())
                {
                    let range = if spec
                        .chars()
                        .all(|c| c.is_ascii_digit() || ".^~* <>=|-".contains(c))
                    {
                        spec
                    } else {
                        "custom"
                    };
                    found.push(("web", format!("package.json ({name} {range})")))
                }
            }
        }
    }
    if let Some(text) = read(root, "Cargo.toml")? {
        let mut in_deps = false;
        for line in text.lines() {
            let t = line.split('#').next().unwrap_or("").trim();
            if t.starts_with('[') && t.ends_with(']') {
                let section = &t[1..t.len() - 1].trim();
                if *section == "dependencies.bevy"
                    || *section == "workspace.dependencies.bevy"
                    || section.ends_with(".dependencies.bevy")
                {
                    found.push(("bevy", "Cargo.toml (bevy)".into()));
                    break;
                }
                in_deps = *section == "dependencies"
                    || *section == "workspace.dependencies"
                    || section.ends_with(".dependencies");
                continue;
            }
            if in_deps {
                if let Some(rest) = t.strip_prefix("bevy") {
                    if rest.starts_with(|c: char| c.is_ascii_whitespace() || c == '=' || c == '.') {
                        found.push(("bevy", "Cargo.toml (bevy)".into()));
                        break;
                    }
                }
            }
        }
    }
    if found.is_empty() {
        if let Some(html) = read(root, "index.html")? {
            let lower = html.to_ascii_lowercase();
            if lower.contains("<canvas") && (lower.contains("<script") || has_local_js(root)) {
                found.push(("web", "index.html (HTML5 Canvas)".into()));
            }
        }
    }
    Ok(found)
}

pub fn inspect_data(root: &Path, validate: bool) -> Result<(bool, Value), String> {
    let root = root.canonicalize().map_err(|e| format!("Project: {e}"))?;
    if !root.is_dir() {
        return Err("Expected a directory".into());
    }
    let found = detect(&root)?;
    let mut problems = Vec::new();
    let mut warnings = Vec::new();
    let parsed = match crate::state::read_optional(&root) {
        Ok(Some(fields)) => Some(fields),
        Ok(None) => {
            if validate {
                problems.push("Missing docs/STATE.md".to_string())
            } else {
                warnings.push("Uninitialized: start with /pitch")
            }
            None
        }
        Err(e) => {
            problems.push(e);
            None
        }
    };
    if found.is_empty() {
        warnings.push("No supported engine marker detected")
    }
    if found.len() > 1 {
        problems.push("Multiple engine markers: select a single game root".into())
    }
    if let Some(fields) = &parsed {
        let engine = fields["Engine"].as_str();
        if engine != "undecided" && found.iter().any(|(kind, _)| *kind != engine) {
            problems.push(format!("Engine={engine} conflicts with project files"))
        }
    }
    let phase = parsed.as_ref().map(|s| s["Phase"].as_str());
    let ok = problems.is_empty();
    Ok((
        ok,
        json!({"ok":ok,"markers":found,"phase":phase,"warnings":warnings,"errors":problems}),
    ))
}

fn rescue_plan(root: &Path, slop_data: &Value) -> Result<Value, String> {
    let cfg = architecture::AnalyzeConfig::load(root).map_err(|e| e.to_string())?;
    let mut oversized = 0usize;
    let files = analyze::collect_scripts(root, &mut oversized).map_err(|e| e.to_string())?;
    let graph = architecture::build_graph(root, &files, &cfg.ts_aliases);

    let mut in_degree: BTreeMap<&str, usize> = BTreeMap::new();
    for src in graph.keys() {
        in_degree.entry(src.as_str()).or_insert(0);
    }
    for targets in graph.values() {
        for dst in targets {
            *in_degree.entry(dst.as_str()).or_insert(0) += 1;
        }
    }

    let mut slop_by_file: BTreeMap<&str, usize> = BTreeMap::new();
    if let Some(arr) = slop_data["findings"].as_array() {
        for item in arr {
            if let Some(file) = item["file"].as_str() {
                *slop_by_file.entry(file).or_insert(0) += 1;
            }
        }
    }

    let mut ranked: Vec<(usize, usize, String, Value)> = Vec::new();
    for (file, facts) in &files {
        let fan_in = in_degree.get(file.as_str()).copied().unwrap_or(0);
        let fan_out = graph.get(file).map_or(0, BTreeSet::len);
        let slop_hits = slop_by_file.get(file.as_str()).copied().unwrap_or(0);
        let god_families = facts.roles.len();
        let risk = slop_hits * 10
            + usize::from(facts.lines > cfg.max_lines) * 8
            + usize::from(god_families >= cfg.god_object_threshold) * 8
            + fan_out;
        let strategy = if fan_in >= 2
            && (facts.lines > cfg.max_lines || god_families >= cfg.god_object_threshold)
        {
            "stabilize-with-tests-before-extracting"
        } else if fan_in == 0 && risk > 0 {
            "safe-leaf-fix-first"
        } else if risk > 0 {
            "extract-behind-seam"
        } else {
            "low-risk"
        };
        ranked.push((
            fan_in,
            usize::MAX.saturating_sub(risk),
            file.clone(),
            json!({
                "file": file,
                "lines": facts.lines,
                "fan_in": fan_in,
                "fan_out": fan_out,
                "slop_hits": slop_hits,
                "god_object_families": god_families,
                "risk_score": risk,
                "strategy": strategy,
            }),
        ));
    }
    ranked.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
    let extraction_order: Vec<Value> = ranked
        .into_iter()
        .filter(|(_, _, _, item)| item["risk_score"].as_u64().unwrap_or(0) > 0)
        .take(25)
        .map(|(_, _, _, item)| item)
        .collect();

    let has_tests = ["tests", "test", "spec", "Assets/Tests"]
        .iter()
        .any(|d| root.join(d).is_dir())
        || root.join("run_tests.gd").is_file();
    let readiness = json!({
        "has_git": root.join(".git").exists(),
        "has_tests": has_tests,
        "has_state": root.join("docs/STATE.md").is_file(),
        "has_lessons": root.join("docs/LESSONS.md").is_file(),
    });
    Ok(json!({
        "readiness": readiness,
        "extraction_order": extraction_order,
    }))
}

pub fn inspect_full(
    root: &Path,
    validate: bool,
    rescue: bool,
    strict: bool,
) -> Result<(bool, Value), String> {
    let canonical = root.canonicalize().map_err(|e| format!("Project: {e}"))?;
    let (base_ok, base) = inspect_data(&canonical, validate)?;
    let arch = analyze::analyze_project(&canonical, false).map_err(|e| e.to_string())?;
    let slop_data = slop::scan_slop(&canonical).map_err(|e| e.to_string())?;
    let asset_data = assets::scan_assets_with_heuristics(&canonical, strict, true)?;
    let audio_data = audio::scan_audio(&canonical, strict)?;

    let arch_findings = arch["findings"].as_array().map_or(0, Vec::len);
    let slop_errors = slop_data["errors"].as_u64().unwrap_or(0);
    let slop_warnings = slop_data["warnings"].as_u64().unwrap_or(0);
    let asset_errors = asset_data["errors"].as_u64().unwrap_or(0);
    let asset_warnings = asset_data["warnings"].as_u64().unwrap_or(0);
    let audio_errors = audio_data["errors"].as_u64().unwrap_or(0);
    let audio_warnings = audio_data["warnings"].as_u64().unwrap_or(0);

    let ok = base_ok
        && slop_errors == 0
        && asset_errors == 0
        && audio_errors == 0
        && (!strict
            || (arch_findings == 0
                && slop_warnings == 0
                && asset_warnings == 0
                && audio_warnings == 0));

    let mut payload = json!({
        "ok": ok,
        "mode": if rescue { "rescue" } else { "full" },
        "strict": strict,
        "doctor": base,
        "summary": {
            "architecture_findings": arch_findings,
            "slop_errors": slop_errors,
            "slop_warnings": slop_warnings,
            "asset_errors": asset_errors,
            "asset_warnings": asset_warnings,
            "audio_errors": audio_errors,
            "audio_warnings": audio_warnings,
        },
        "analyze": arch,
        "slop": slop_data,
        "assets": asset_data,
        "audio": audio_data,
    });
    if rescue {
        payload["rescue"] = rescue_plan(&canonical, &slop_data)?;
    }
    Ok((ok, payload))
}

pub fn inspect(
    root: &Path,
    validate: bool,
    machine: bool,
    full: bool,
    rescue: bool,
    strict: bool,
) -> Result<bool, String> {
    if full || rescue {
        let (ok, data) = inspect_full(root, validate, rescue, strict)?;
        if machine {
            println!("{data}");
        } else {
            let doc = &data["doctor"];
            for pair in doc["markers"].as_array().unwrap() {
                println!(
                    "Engine: {} via {}",
                    pair[0].as_str().unwrap(),
                    pair[1].as_str().unwrap()
                );
            }
            if let Some(route) = doc["phase"].as_str() {
                println!("Phase: {route}");
            }
            if let Some(warnings) = doc["warnings"].as_array() {
                for item in warnings {
                    if let Some(msg) = item.as_str() {
                        println!("WARN {msg}");
                    }
                }
            }
            if let Some(errors) = doc["errors"].as_array() {
                for item in errors {
                    if let Some(msg) = item.as_str() {
                        println!("ERROR {msg}");
                    }
                }
            }
            let s = &data["summary"];
            println!(
                "Full check: arch={} slop={}e/{}w assets={}e/{}w audio={}e/{}w",
                s["architecture_findings"],
                s["slop_errors"],
                s["slop_warnings"],
                s["asset_errors"],
                s["asset_warnings"],
                s["audio_errors"],
                s["audio_warnings"]
            );
            if rescue {
                let r = &data["rescue"]["readiness"];
                println!(
                    "Rescue readiness: git={} tests={} state={} lessons={}",
                    r["has_git"], r["has_tests"], r["has_state"], r["has_lessons"]
                );
                if let Some(order) = data["rescue"]["extraction_order"].as_array() {
                    if !order.is_empty() {
                        println!("Safe surgery order (lowest fan-in first):");
                        for item in order.iter().take(10) {
                            println!(
                                "  - {} [{}] lines={} fan_in={} slop={}",
                                item["file"].as_str().unwrap_or(""),
                                item["strategy"].as_str().unwrap_or(""),
                                item["lines"],
                                item["fan_in"],
                                item["slop_hits"]
                            );
                        }
                    }
                }
            }
            if ok {
                println!("No blocking findings");
            }
        }
        return Ok(ok);
    }

    let (mut ok, mut data) = inspect_data(root, validate)?;
    if strict && data["warnings"].as_array().is_some_and(|w| !w.is_empty()) {
        ok = false;
        data["ok"] = json!(false);
    }
    if machine {
        println!("{data}");
    } else {
        for pair in data["markers"].as_array().unwrap() {
            println!(
                "Engine: {} via {}",
                pair[0].as_str().unwrap(),
                pair[1].as_str().unwrap()
            );
        }
        if let Some(route) = data["phase"].as_str() {
            println!("Phase: {route}")
        }
        for item in data["warnings"].as_array().unwrap() {
            println!("WARN {}", item.as_str().unwrap())
        }
        for item in data["errors"].as_array().unwrap() {
            println!("ERROR {}", item.as_str().unwrap())
        }
        if ok {
            println!("No blocking findings (run `gda doctor --full` for code, slop, PNG, and WAV checks)")
        }
    }
    Ok(ok)
}

pub fn intent_data(root: &Path, text: &str) -> Result<Value, String> {
    let (phase, read_only) = crate::intent::parse(text)?;
    let (mut data, state) = route_snapshot_with_mode(root, Some(phase), read_only)?;
    if phase == "/pitch" && data["route"] == phase {
        let saved = state.as_ref().and_then(|s| s["Genre"].as_str());
        let source = saved.filter(|g| *g != "undecided").unwrap_or(text);
        if let Some(slug) = crate::intent::genre(source) {
            data["genre_guide"] = json!(format!("genres/{slug}/GUIDE.md"));
        }
    }
    if read_only {
        data["read_only"] = json!(true);
    }
    Ok(data)
}

pub fn next_data(root: &Path, request: Option<&str>) -> Result<Value, String> {
    route_snapshot(root, request).map(|(decision, _)| decision)
}

/// A prompt must describe exactly the state that determined its route.
pub fn route_snapshot(
    root: &Path,
    request: Option<&str>,
) -> Result<(Value, Option<Value>), String> {
    route_snapshot_with_mode(root, request, false)
}

pub fn route_snapshot_with_mode(
    root: &Path,
    request: Option<&str>,
    read_only: bool,
) -> Result<(Value, Option<Value>), String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Expected a project directory".into());
    }
    let routes = routes();
    if let Some(route) = request {
        if !routes.contains_key(route) {
            return Err("Unknown phase. Run gda routes".into());
        }
    }
    let fields = crate::state::read_optional(&root)?;
    let markers = detect(&root)?;
    let conflict = markers.len() > 1
        || fields.as_ref().is_some_and(|f| {
            f["Engine"] != "undecided" && markers.iter().any(|(kind, _)| *kind != f["Engine"])
        });
    let (mut route, mut reason) = if conflict {
        ("/doctor", "Conflicting engine evidence")
    } else if let Some(explicit) = request.filter(|v| *v != "/resume") {
        (explicit, "Requested phase")
    } else if let Some(f) = &fields {
        if f["Phase"] == "/resume" {
            ("/doctor", "Resolve recursive resume in state")
        } else {
            (f["Phase"].as_str(), "Saved phase")
        }
    } else if !markers.is_empty() || root.join("docs/GDD.md").is_file() {
        if request == Some("/resume") {
            (
                "/resume",
                "Recover the current task from project evidence in read-only mode",
            )
        } else {
            ("/doctor", "Existing project without GDA state")
        }
    } else {
        ("/pitch", "New project")
    };
    let allow_existing_patch =
        !conflict && !markers.is_empty() && matches!(route, "/lite" | "/refactor");
    if read_only && !conflict {
        if fields.is_none() && !markers.is_empty() && matches!(route, "/juice" | "/ui" | "/level") {
            reason = "Read-only inspection requested; answer without editing files";
        }
    } else if fields.is_none()
        && !markers.is_empty()
        && matches!(route, "/juice" | "/ui" | "/level")
    {
        reason = "Inspect the existing mechanic first. Confirm scope before implementation";
    } else if !allow_existing_patch
        && matches!(
            route,
            "/lite" | "/prototype" | "/refactor" | "/save" | "/juice" | "/ui" | "/level"
        )
    {
        if fields.as_ref().is_none_or(|f| f["Loop"] == "undecided") {
            (route, reason) = ("/pitch", "Confirm loop before implementation")
        } else if fields
            .as_ref()
            .is_some_and(|f| matches!(f["Slice"].as_str(), "unplanned" | "undecided"))
        {
            (route, reason) = ("/plan", "Confirm slice before implementation")
        } else if fields
            .as_ref()
            .is_some_and(|f| f["Contracts"] != "confirmed")
        {
            (route, reason) = ("/arch", "Confirm contracts before implementation")
        }
    }
    let decision = json!({"route":route,"module":routes[route],"reason":reason,"requested":request,"blocker":fields.as_ref().map(|f|&f["Blocker"])});
    Ok((decision, fields.map(|f| json!(f))))
}

pub fn next(root: &Path, request: Option<&str>) -> Result<bool, String> {
    let data = next_data(root, request)?;
    println!("{data}");
    Ok(true)
}
