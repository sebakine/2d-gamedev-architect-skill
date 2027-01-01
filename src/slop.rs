use crate::{
    analyze,
    architecture::{contains_marker, lex_strip, lex_strip_lang, AnalyzeConfig},
    walk,
};
use serde_json::{json, Value};
use std::{ffi::OsString, fs, io, path::Path};

pub const RULES: &[&str] = &[
    "godot-legacy-api",
    "godot-pixel-filter",
    "godot-hot-loop-load",
    "hot-loop-log",
    "fps-dependent-motion",
    "unity-hot-loop-find",
    "unity-hot-loop-lookup",
    "unity-mixed-input",
    "web-hot-loop-listener",
    "web-hot-loop-alloc",
    "bevy-hot-unwrap",
    "bevy-hot-loop-load",
];
const MAX_DEPTH: usize = 32;
const MAX_FILES: usize = 20_000;

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn has_non_empty_call_args(line: &str, call: &str) -> bool {
    let bytes = line.as_bytes();
    let mut offset = 0usize;
    while let Some(rel) = line[offset..].find(call) {
        let start = offset + rel;
        let left_ok = start == 0 || !is_ident_byte(bytes[start - 1]);
        if left_ok {
            let tail = &line[start + call.len()..];
            if let Some((inside, _)) = tail.split_once(')') {
                if !inside.trim().is_empty() {
                    return true;
                }
            }
        }
        offset = start + 1;
    }
    false
}

fn contains_standalone_call(line: &str, call: &str, allowed_receiver: Option<&str>) -> bool {
    let bytes = line.as_bytes();
    let mut offset = 0usize;
    while let Some(rel) = line[offset..].find(call) {
        let start = offset + rel;
        let left_ok = if start == 0 {
            true
        } else if bytes[start - 1] == b'.' {
            allowed_receiver.is_some_and(|recv| line[..start].ends_with(recv))
        } else {
            !is_ident_byte(bytes[start - 1])
        };
        if left_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

fn push_finding(
    findings: &mut Vec<Value>,
    rule: &str,
    severity: &str,
    file: &str,
    line: usize,
    message: &str,
) {
    findings.push(json!({
        "rule": rule,
        "severity": severity,
        "file": file,
        "line": line,
        "message": message
    }));
}

fn check_gdscript(rel: &str, text: &str, findings: &mut Vec<Value>) {
    let (plain, code) = lex_strip(text, true);
    let mut original = plain.lines();
    let text = &code;
    let mut in_process = false;
    let mut in_physics = false;
    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        let plain = original.next().unwrap_or_default();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !raw.starts_with([' ', '\t']) && !trimmed.starts_with('@') {
            in_process = trimmed.starts_with("func _process(");
            in_physics = trimmed.starts_with("func _physics_process(");
        }
        if contains_marker(trimmed, "KinematicBody2D") {
            push_finding(
                findings,
                "godot-legacy-api",
                "error",
                rel,
                line_no,
                "Godot 3 API 'KinematicBody2D' detected; use CharacterBody2D in Godot 4",
            );
        }
        if contains_marker(trimmed, "yield(") {
            push_finding(
                findings,
                "godot-legacy-api",
                "error",
                rel,
                line_no,
                "Godot 3 'yield()' detected; use 'await' in Godot 4",
            );
        }
        if has_non_empty_call_args(trimmed, "move_and_slide(") {
            push_finding(
                findings,
                "godot-legacy-api",
                "error",
                rel,
                line_no,
                "Godot 4 move_and_slide() takes no arguments; set velocity first",
            );
        }
        if trimmed.contains(".connect(")
            && (plain.contains(".connect(\"") || plain.contains(".connect('"))
        {
            push_finding(
                findings,
                "godot-legacy-api",
                "warning",
                rel,
                line_no,
                "String-based Godot 3 signal connect(); use typed signal.connect(callable)",
            );
        }
        if (in_process || in_physics) && contains_standalone_call(trimmed, "print(", None) {
            push_finding(
                findings,
                "hot-loop-log",
                "warning",
                rel,
                line_no,
                "print() inside _process/_physics_process degrades frame pacing",
            );
        }
        if (in_process || in_physics)
            && contains_standalone_call(trimmed, "load(", Some("ResourceLoader."))
        {
            push_finding(
                findings,
                "godot-hot-loop-load",
                "error",
                rel,
                line_no,
                "Synchronous load() inside _process/_physics_process causes frame hitches; preload or cache in _ready()",
            );
        }
        if in_process
            && (trimmed.contains("position +=") || trimmed.contains("global_position +="))
            && !trimmed.contains("delta")
        {
            push_finding(
                findings,
                "fps-dependent-motion",
                "error",
                rel,
                line_no,
                "Position update in _process() without delta is frame-rate dependent",
            );
        }
    }
}

fn is_unity_lifecycle_decl(trimmed: &str, name: &str) -> bool {
    let needle = format!("void {name}(");
    let Some((_, tail)) = trimmed.split_once(&needle) else {
        return false;
    };
    let Some((params, _)) = tail.split_once(')') else {
        return false;
    };
    params.trim().is_empty()
}

fn check_csharp_hot_line(
    rel: &str,
    line_no: usize,
    expr: &str,
    is_variable_update: bool,
    findings: &mut Vec<Value>,
) {
    if contains_marker(expr, "GameObject.Find(")
        || contains_marker(expr, "GameObject.FindWithTag(")
        || contains_marker(expr, "GameObject.FindGameObjectsWithTag(")
        || contains_marker(expr, "FindObjectOfType<")
        || contains_marker(expr, "FindObjectsOfType<")
        || contains_marker(expr, "FindFirstObjectByType<")
        || contains_marker(expr, "FindAnyObjectByType<")
        || contains_marker(expr, "FindObjectsByType<")
    {
        push_finding(
            findings,
            "unity-hot-loop-find",
            "error",
            rel,
            line_no,
            "Scene lookup (Find/FindObjectOfType/FindFirstObjectByType) inside Update/FixedUpdate/LateUpdate causes spikes",
        );
    }
    if contains_marker(expr, "GetComponent<")
        || contains_marker(expr, "GetComponent(")
        || contains_marker(expr, "Camera.main")
    {
        push_finding(
            findings,
            "unity-hot-loop-lookup",
            "error",
            rel,
            line_no,
            "GetComponent/Camera.main inside Update/FixedUpdate/LateUpdate causes repeated lookup overhead; cache in Awake/Start",
        );
    }
    if contains_marker(expr, "Debug.Log(") {
        push_finding(
            findings,
            "hot-loop-log",
            "warning",
            rel,
            line_no,
            "Debug.Log() inside Update/FixedUpdate/LateUpdate allocates garbage every frame",
        );
    }
    if is_variable_update && expr.contains("position +=") && !expr.contains("deltaTime") {
        push_finding(
            findings,
            "fps-dependent-motion",
            "error",
            rel,
            line_no,
            "Position update in Update/LateUpdate without Time.deltaTime is frame-rate dependent",
        );
    }
}

fn check_csharp(rel: &str, text: &str, findings: &mut Vec<Value>) {
    let uses_new_input = text.contains("UnityEngine.InputSystem");
    let mut in_update = false;
    let mut in_fixed = false;
    let mut brace_depth: i32 = 0;
    let mut loop_depth: Option<i32> = None;

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if uses_new_input
            && (contains_marker(trimmed, "Input.GetAxis")
                || contains_marker(trimmed, "Input.GetAxisRaw")
                || contains_marker(trimmed, "Input.GetKey")
                || contains_marker(trimmed, "Input.GetKeyDown")
                || contains_marker(trimmed, "Input.GetKeyUp")
                || contains_marker(trimmed, "Input.GetButton")
                || contains_marker(trimmed, "Input.GetButtonDown")
                || contains_marker(trimmed, "Input.GetButtonUp"))
        {
            push_finding(
                findings,
                "unity-mixed-input",
                "error",
                rel,
                line_no,
                "Mixing legacy Input.* with UnityEngine.InputSystem in the same script",
            );
        }
        let is_var_decl = is_unity_lifecycle_decl(trimmed, "Update")
            || is_unity_lifecycle_decl(trimmed, "LateUpdate");
        let is_fixed_decl = is_unity_lifecycle_decl(trimmed, "FixedUpdate");
        let expr_body = !trimmed.contains('{') && trimmed.contains("=>");
        let single_line_decl = !trimmed.contains('{') && (expr_body || trimmed.ends_with(';'));
        if is_var_decl {
            if expr_body {
                if let Some((_, body)) = trimmed.split_once("=>") {
                    check_csharp_hot_line(rel, line_no, body, true, findings);
                }
            } else if !single_line_decl && !in_update && !in_fixed {
                in_update = true;
                in_fixed = false;
                loop_depth = Some(brace_depth);
            }
        } else if is_fixed_decl {
            if expr_body {
                if let Some((_, body)) = trimmed.split_once("=>") {
                    check_csharp_hot_line(rel, line_no, body, false, findings);
                }
            } else if !single_line_decl && !in_update && !in_fixed {
                in_fixed = true;
                in_update = false;
                loop_depth = Some(brace_depth);
            }
        }
        if in_update || in_fixed {
            check_csharp_hot_line(rel, line_no, trimmed, in_update, findings);
        }
        for ch in trimmed.chars() {
            match ch {
                '{' => brace_depth += 1,
                '}' => {
                    brace_depth -= 1;
                    if loop_depth.is_some_and(|d| brace_depth <= d) {
                        in_update = false;
                        in_fixed = false;
                        loop_depth = None;
                    }
                }
                _ => {}
            }
        }
    }
}

fn raf_callback_names(code: &str) -> std::collections::BTreeSet<String> {
    let mut names = std::collections::BTreeSet::new();
    let mut rest = code;
    while let Some((_, tail)) = rest.split_once("requestAnimationFrame(") {
        let trimmed = tail.trim_start();
        let trimmed = trimmed.strip_prefix("this.").unwrap_or(trimmed);
        let ident_len = trimmed
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '$')
            .unwrap_or(trimmed.len());
        let arg = &trimmed[..ident_len];
        let after = trimmed[ident_len..].trim_start();
        // Only treat direct callback identifiers like `requestAnimationFrame(step)` or
        // `requestAnimationFrame(this.step)`, never arrow parameters like `t => step(t)`.
        if !arg.is_empty() && arg != "function" && after.starts_with(')') {
            names.insert(arg.to_owned());
        }
        rest = tail;
    }
    names
}

fn declares_raf_loop(trimmed: &str, raf_names: &std::collections::BTreeSet<String>) -> bool {
    if contains_marker(trimmed, "requestAnimationFrame(")
        && (trimmed.contains("=>") || trimmed.contains("function"))
        && trimmed.contains('{')
    {
        return true;
    }
    for name in raf_names {
        let fn_pat = format!("function {name}(");
        let const_pat = format!("{name} =");
        let const_pat_tight = format!("{name}=");
        let method_pat = format!("{name}(");
        if contains_marker(trimmed, &fn_pat)
            || ((contains_marker(trimmed, &const_pat)
                || contains_marker(trimmed, &const_pat_tight))
                && (trimmed.contains("=>") || trimmed.contains("function")))
            || (trimmed.starts_with(&method_pat) && !trimmed.ends_with(';'))
        {
            return true;
        }
    }
    false
}

fn is_web_update_decl(trimmed: &str) -> bool {
    let mut s = trimmed;
    for kw in [
        "export ",
        "default ",
        "public ",
        "protected ",
        "private ",
        "override ",
        "async ",
        "function ",
    ] {
        if let Some(rest) = s.strip_prefix(kw) {
            s = rest.trim_start();
        }
    }
    if s.starts_with("update:")
        && (s.contains("function") || s.contains("=>"))
        && !trimmed.ends_with(';')
    {
        return true;
    }
    s.starts_with("update(")
        && !trimmed.ends_with(';')
        && !s.contains(").")
        && (trimmed.contains('{')
            || trimmed.starts_with("function ")
            || trimmed.starts_with("async function ")
            || trimmed.ends_with(')'))
}

fn check_web_script(rel: &str, code: &str, findings: &mut Vec<Value>) {
    let raf_names = raf_callback_names(code);
    let mut in_loop = false;
    let mut pending_loop_brace = false;
    let mut brace_depth: i32 = 0;
    let mut loop_depth: Option<i32> = None;

    for (idx, raw) in code.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if pending_loop_brace {
            if trimmed.starts_with('{') {
                in_loop = true;
                loop_depth = Some(brace_depth);
            }
            pending_loop_brace = false;
        }
        let is_on_update = contains_marker(trimmed, "onUpdate(")
            && (trimmed.contains("=>") || trimmed.contains("function"));
        let is_update_decl = is_web_update_decl(trimmed);
        let is_raf_loop = declares_raf_loop(trimmed, &raf_names);
        let single_line_arrow = is_on_update && trimmed.contains("=>") && !trimmed.contains('{');
        if single_line_arrow {
            if trimmed.contains("console.log(") {
                push_finding(
                    findings,
                    "hot-loop-log",
                    "warning",
                    rel,
                    line_no,
                    "console.log() inside frame update loop degrades browser frame pacing",
                );
            }
            if contains_marker(trimmed, "addEventListener(") || trimmed.contains(".on(") {
                push_finding(
                    findings,
                    "web-hot-loop-listener",
                    "error",
                    rel,
                    line_no,
                    "Registering event listeners inside frame update loop leaks callbacks every frame",
                );
            }
            if trimmed.contains("new Image(") || trimmed.contains("new Audio(") {
                push_finding(
                    findings,
                    "web-hot-loop-alloc",
                    "error",
                    rel,
                    line_no,
                    "Allocating Image/Audio inside frame update loop triggers GC spikes; preload once outside loop",
                );
            }
            continue;
        }
        if !in_loop && (is_update_decl || is_on_update || is_raf_loop) {
            if trimmed.contains('{') {
                in_loop = true;
                loop_depth = Some(brace_depth);
            } else {
                pending_loop_brace = true;
            }
        }
        if in_loop && trimmed.contains("console.log(") {
            push_finding(
                findings,
                "hot-loop-log",
                "warning",
                rel,
                line_no,
                "console.log() inside frame update loop degrades browser frame pacing",
            );
        }
        if in_loop && (contains_marker(trimmed, "addEventListener(") || trimmed.contains(".on(")) {
            push_finding(
                findings,
                "web-hot-loop-listener",
                "error",
                rel,
                line_no,
                "Registering event listeners inside frame update loop leaks callbacks every frame",
            );
        }
        if in_loop && (trimmed.contains("new Image(") || trimmed.contains("new Audio(")) {
            push_finding(
                findings,
                "web-hot-loop-alloc",
                "error",
                rel,
                line_no,
                "Allocating Image/Audio inside frame update loop triggers GC spikes; preload once outside loop",
            );
        }
        for ch in trimmed.chars() {
            match ch {
                '{' => brace_depth += 1,
                '}' => {
                    brace_depth -= 1;
                    if loop_depth.is_some_and(|d| brace_depth <= d) {
                        in_loop = false;
                        loop_depth = None;
                    }
                }
                _ => {}
            }
        }
    }
}

fn check_rust_bevy(rel: &str, text: &str, findings: &mut Vec<Value>) {
    match crate::rust_scan::checks(text) {
        Ok(hits) => {
            for (rule, line) in hits {
                match rule {
                    "bevy-hot-unwrap" => push_finding(
                        findings,
                        rule,
                        "error",
                        rel,
                        line,
                        "Query single-result unwrap can panic with zero or multiple entities. Handle the result explicitly.",
                    ),
                    "bevy-hot-loop-load" => push_finding(
                        findings,
                        rule,
                        "warning",
                        rel,
                        line,
                        "AssetServer::load() inside a Bevy Query system; verify schedule or cache handles on Startup.",
                    ),
                    _ => push_finding(
                        findings,
                        rule,
                        "warning",
                        rel,
                        line,
                        "println! in a Bevy query system. Check its schedule and gate logging if it runs every frame.",
                    ),
                }
            }
        }
        Err(line) => push_finding(
            findings,
            "rust-parse",
            "error",
            rel,
            line,
            "Cannot analyze Rust syntax. Fix parsing before interpreting findings.",
        ),
    }
}

pub fn scan_slop(root: &Path) -> io::Result<Value> {
    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err(io::Error::other("Expected a game directory"));
    }
    let mut findings = Vec::new();
    let mut files_scanned = 0usize;
    let mut pending = vec![(root.clone(), 0usize)];
    let mut godot_projects: Vec<(String, String)> = Vec::new();
    let cfg = AnalyzeConfig::load(&root)?;
    let mut scripts = 0usize;
    let mut oversized = 0usize;

    while let Some((dir, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            continue;
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if walk::is_redirected(&path, &meta) || name.starts_with('.') {
                continue;
            }
            let kind = meta.file_type();
            if kind.is_dir() {
                if !analyze::excluded_dir(&name) && !cfg.ignore_dirs.contains(name.as_ref()) {
                    pending.push((path, depth + 1));
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            files_scanned += 1;
            if files_scanned > MAX_FILES {
                return Err(io::Error::other("Project exceeds 20,000 file safety limit"));
            }
            let rel = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if name == "project.godot" {
                if let Ok(proj_text) = walk::read_bounded_lossy(&path, 256_000, &rel) {
                    godot_projects.push((rel, proj_text));
                }
                continue;
            }
            let ext_lc = path
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let ext = ext_lc.as_str();
            if !matches!(ext, "gd" | "cs" | "ts" | "js" | "tsx" | "mjs" | "rs") {
                continue;
            }
            if meta.len() > 4_000_000 {
                oversized += 1;
                continue;
            }
            let (text, _) = walk::read_bounded_lossy_flagged(&path, 4_000_000, &rel)?;
            scripts += 1;
            match ext {
                "gd" => check_gdscript(&rel, &text, &mut findings),
                "cs" => check_csharp(&rel, &lex_strip_lang(&text, false, false).1, &mut findings),
                "rs" => check_rust_bevy(&rel, &text, &mut findings),
                _ => check_web_script(&rel, &lex_strip_lang(&text, false, true).1, &mut findings),
            }
        }
    }

    if cfg.pixel_art {
        for (rel, proj) in &godot_projects {
            let filter = proj
                .lines()
                .enumerate()
                .filter_map(|(i, line)| {
                    let (key, value) = line.split_once('=')?;
                    matches!(
                        key.trim(),
                        "textures/canvas_textures/default_texture_filter"
                            | "default_texture_filter"
                    )
                    .then_some((i + 1, value.split(';').next()?.trim()))
                })
                .last();
            if !matches!(filter, Some((_, "0"))) {
                push_finding(
                    &mut findings,
                    "godot-pixel-filter",
                    "warning",
                    rel,
                    filter.map_or(1, |f| f.0),
                    "pixel_art enabled in .gdarc.json. Check textures/canvas_textures/default_texture_filter=0 (Nearest).",
                );
            }
        }
    }
    findings.retain_mut(|item| {
        match cfg
            .rules
            .get(item["rule"].as_str().unwrap())
            .map(String::as_str)
        {
            Some("off") => false,
            Some(level) => {
                item["severity"] = json!(level);
                true
            }
            None => true,
        }
    });
    findings.sort_by(|a, b| {
        (a["file"].as_str(), a["line"].as_u64(), a["rule"].as_str()).cmp(&(
            b["file"].as_str(),
            b["line"].as_u64(),
            b["rule"].as_str(),
        ))
    });
    let errors = findings.iter().filter(|f| f["severity"] == "error").count();
    Ok(json!({
        "ok": errors == 0,
        "files_scanned": files_scanned,
        "scripts_scanned":scripts,"oversized":oversized,
        "errors": errors,
        "warnings": findings.len() - errors,
        "findings": findings
    }))
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda slop [ROOT] [--json] [--strict | --fail-on error|warning]";
    let mut root = None;
    let (mut machine, mut strict) = (false, false);
    let mut fail_on = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("{usage}");
                return Ok(true);
            }
            Some("--json") => machine = true,
            Some("--strict") => strict = true,
            Some("--fail-on") if fail_on.is_none() => {
                fail_on = match iter.next().and_then(|v| v.to_str()) {
                    Some("warning") => Some(true),
                    Some("error") => Some(false),
                    _ => return Err(usage.into()),
                };
            }
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => return Err(usage.into()),
        }
    }
    if strict && fail_on.is_some() {
        return Err(usage.into());
    }
    let data = scan_slop(root.unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
    let findings = data["findings"].as_array().unwrap();
    if machine {
        println!("{data}");
    } else {
        println!(
            "gda slop: scanned={} errors={} warnings={}",
            data["files_scanned"], data["errors"], data["warnings"]
        );
        for item in findings {
            println!(
                "  [{}] {}:{} ({}) {}",
                item["severity"].as_str().unwrap_or(""),
                item["file"].as_str().unwrap_or(""),
                item["line"],
                item["rule"].as_str().unwrap_or(""),
                item["message"].as_str().unwrap_or("")
            );
        }
    }
    Ok(match fail_on {
        Some(false) => data["errors"] == 0,
        Some(true) => findings.is_empty(),
        None => !strict || findings.is_empty(),
    })
}
