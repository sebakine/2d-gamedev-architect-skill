use crate::architecture::{self, AnalyzeConfig, ScriptFacts};
use serde_json::{json, Map, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs,
    io::{self, BufWriter, Write},
    path::Path,
    time::SystemTime,
};

const INDEX_FILE: &str = ".gda-index.json";
const INDEX_SCHEMA: &str = "gda-v3";
pub(crate) const MAX_DEPTH: usize = 32;
pub(crate) const MAX_FILES: usize = 20_000;

fn load_index(cache: &Path) -> io::Result<Option<BTreeMap<String, ScriptFacts>>> {
    if !cache.try_exists()? {
        return Ok(None);
    }
    let meta = cache.symlink_metadata()?;
    if meta.is_symlink() || !meta.is_file() {
        return Err(io::Error::other("Invalid index path"));
    }
    if meta.len() > 32 * 1024 * 1024 {
        return Ok(None);
    }
    let Ok(data) = serde_json::from_slice::<Value>(&fs::read(cache)?) else {
        return Ok(None);
    };
    if data["schema"] != INDEX_SCHEMA {
        return Ok(None);
    }
    let Some(entries) = data["files"].as_object() else {
        return Ok(None);
    };
    let mut loaded = BTreeMap::new();
    for (rel, val) in entries {
        if let Some(facts) = ScriptFacts::from_value(val) {
            loaded.insert(rel.clone(), facts);
        }
    }
    Ok(Some(loaded))
}

pub fn analyze_project(root: &Path, index: bool) -> io::Result<Value> {
    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err(io::Error::other("Expected a game directory"));
    }
    scan(&root, index)
}

fn strip_html_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("<!--") {
        out.push_str(before);
        if let Some((_, tail)) = after.split_once("-->") {
            rest = tail;
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn find_html_attr(tag_lower: &str, key: &str) -> Option<usize> {
    let needle = format!("{key}=");
    let bytes = tag_lower.as_bytes();
    let mut offset = 0usize;
    while let Some(rel) = tag_lower[offset..].find(&needle) {
        let idx = offset + rel;
        if idx > 0 && bytes[idx - 1].is_ascii_whitespace() {
            return Some(idx);
        }
        offset = idx + 1;
    }
    None
}

fn extract_html_scripts(html_rel: &str, text: &str, referenced: &mut BTreeSet<String>) {
    let stripped = strip_html_comments(text);
    let base_dir = html_rel.rsplit_once('/').map_or("", |(dir, _)| dir);
    let lower = stripped.to_ascii_lowercase();
    let mut pos = 0usize;
    while let Some(rel_idx) = lower[pos..].find("<script") {
        let start = pos + rel_idx + 7;
        let Some(end_rel) = lower[start..].find('>') else {
            break;
        };
        let tag_lower = &lower[start..start + end_rel];
        let tag_orig = &stripped[start..start + end_rel];
        if let Some(src_idx) = find_html_attr(tag_lower, "src") {
            let after = tag_orig[src_idx + 4..].trim_start();
            let raw = if let Some(rest) = after.strip_prefix('"') {
                rest.split_once('"').map(|(v, _)| v)
            } else if let Some(rest) = after.strip_prefix('\'') {
                rest.split_once('\'').map(|(v, _)| v)
            } else {
                None
            };
            if let Some(raw) = raw {
                let cleaned = raw.split(['?', '#']).next().unwrap_or("").trim();
                if !cleaned.is_empty()
                    && !cleaned.contains("://")
                    && !cleaned.starts_with("//")
                    && !cleaned.starts_with("data:")
                {
                    let mut parts: Vec<&str> = Vec::new();
                    if !cleaned.starts_with('/') && !base_dir.is_empty() {
                        parts.extend(base_dir.split('/').filter(|s| !s.is_empty()));
                    }
                    let mut escaped = false;
                    for seg in cleaned.trim_start_matches('/').split('/') {
                        match seg {
                            "" | "." => {}
                            ".." => {
                                if parts.pop().is_none() {
                                    escaped = true;
                                    break;
                                }
                            }
                            _ => parts.push(seg),
                        }
                    }
                    if !escaped && !parts.is_empty() {
                        referenced.insert(parts.join("/"));
                    }
                }
            }
        }
        pos = start + end_rel + 1;
    }
}

fn extract_attr<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let bytes = line.as_bytes();
    let needle = format!("{key}=");
    let mut offset = 0usize;
    while let Some(rel) = line[offset..].find(&needle) {
        let start = offset + rel;
        let prev_ok =
            start == 0 || bytes[start - 1].is_ascii_whitespace() || bytes[start - 1] == b'[';
        if prev_ok {
            let tail = &line[start + needle.len()..];
            if let Some(rest) = tail.strip_prefix('"') {
                return rest.split_once('"').map(|(v, _)| v);
            }
            let val = tail
                .split(|c: char| c.is_ascii_whitespace() || c == ']')
                .next()
                .unwrap_or("");
            if !val.is_empty() {
                return Some(val);
            }
        }
        offset = start + 1;
    }
    None
}

fn extract_unity_guid(line: &str) -> Option<&str> {
    let (_, tail) = line.split_once("guid:")?;
    let guid = tail
        .trim_start()
        .split(|c: char| !c.is_ascii_hexdigit())
        .next()?;
    (guid.len() == 32 && !guid.starts_with("0000000000000000")).then_some(guid)
}

fn scan(root: &Path, index: bool) -> io::Result<Value> {
    let cfg = AnalyzeConfig::load(root)?;
    let max_texture_bytes = cfg.max_texture_mib.saturating_mul(1024 * 1024);
    let max_audio_bytes = cfg.max_audio_mib.saturating_mul(1024 * 1024);
    let cache = root.join(INDEX_FILE);
    let mut previous = if index { load_index(&cache)? } else { None };
    let previous_count = previous.as_ref().map(BTreeMap::len);
    let mut files = BTreeMap::new();
    let mut reused = 0;
    let mut textures = BTreeMap::new();
    let mut total = 0u64;
    let mut paths = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    let mut meta_files = Vec::new();
    let mut guid_to_asset: BTreeMap<String, String> = BTreeMap::new();
    let mut unity_guid_refs = Vec::new();
    let mut referenced_scripts = BTreeSet::new();
    let mut signal_checks: Vec<(String, usize, String, String)> = Vec::new();
    let mut promises = Vec::new();
    let mut pending = vec![(root.to_owned(), 0usize)];
    let mut total_files = 0usize;
    let mut scripts = 0;
    let mut scenes = 0;
    let mut dependencies = BTreeSet::new();
    let mut findings = Vec::new();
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
            if crate::walk::is_redirected(&path, &meta) || name.starts_with('.') {
                continue;
            }
            let kind = meta.file_type();
            if kind.is_dir() {
                if !excluded_dir(&name) && !cfg.ignore_dirs.contains(name.as_ref()) {
                    let rel_dir = path
                        .strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    dirs.insert(rel_dir);
                    pending.push((path, depth + 1));
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            total_files += 1;
            if total_files > MAX_FILES {
                return Err(io::Error::other("Project exceeds 20,000 file safety limit"));
            }
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            paths.insert(rel.clone());
            if name == "project.godot" && meta.len() <= 256_000 {
                if let Ok(proj_text) = crate::walk::read_bounded_lossy(&path, 256_000, &rel) {
                    for line in proj_text.lines() {
                        if let Some((_, tail)) = line.split_once("res://") {
                            if let Some((resource, _)) = tail.split_once('"') {
                                referenced_scripts.insert(format!(
                                    "{}{resource}",
                                    architecture::godot_prefix(root, &rel)
                                ));
                            }
                        }
                    }
                }
            }
            if (rel.starts_with("Assets/") || rel.starts_with("Packages/"))
                && rel.ends_with(".meta")
            {
                if meta.len() <= 65_536 {
                    if let Ok(meta_text) = crate::walk::read_bounded_lossy(&path, 65_536, &rel) {
                        for line in meta_text.lines() {
                            if let Some(guid) = extract_unity_guid(line) {
                                let asset = rel.strip_suffix(".meta").unwrap().to_owned();
                                guid_to_asset.insert(guid.to_ascii_lowercase(), asset);
                                break;
                            }
                        }
                    }
                }
                if rel.starts_with("Assets/") {
                    meta_files.push(rel.clone());
                }
                continue;
            }
            if rel.starts_with("docs/") && rel.ends_with(".md") && meta.len() <= 4_000_000 {
                if let Ok(doc_text) = crate::walk::read_bounded_lossy(&path, 4_000_000, &rel) {
                    for (i, line) in doc_text.lines().enumerate() {
                        if let Some(reference) = line.trim().strip_prefix("GDA-Requires: ") {
                            promises.push((rel.clone(), i + 1, reference.trim().to_owned()));
                        }
                    }
                }
            }
            let ext_raw = path.extension().and_then(|x| x.to_str()).unwrap_or("");
            let ext_lc = ext_raw.to_ascii_lowercase();
            let ext = ext_lc.as_str();
            if ext == "wav" {
                let bytes = meta.len();
                if bytes >= max_audio_bytes {
                    findings.push(format!(
                        "{rel}: {} MiB uncompressed WAV audio",
                        bytes / 1048576
                    ));
                }
                continue;
            }
            if ext == "png" {
                if let Some(bytes) = architecture::png(&path)? {
                    total = total
                        .checked_add(bytes)
                        .ok_or_else(|| io::Error::other("Texture size overflow"))?;
                    if bytes >= max_texture_bytes {
                        findings.push(format!("{rel}: {} MiB RGBA8 base texture", bytes / 1048576));
                    }
                    textures.insert(rel, bytes);
                } else {
                    findings.push(format!("{rel}: invalid PNG header"))
                }
                continue;
            }
            if ext == "html" || ext == "htm" {
                if meta.len() <= 4_000_000 {
                    let text = crate::walk::read_bounded_lossy(&path, 4_000_000, &rel)?;
                    extract_html_scripts(&rel, &text, &mut referenced_scripts);
                }
                continue;
            }
            let scene = matches!(ext, "tscn" | "unity" | "scn" | "prefab");
            let script = matches!(ext, "gd" | "cs" | "js" | "ts" | "mjs" | "tsx" | "rs");
            let manifest = matches!(rel.as_str(), "package.json" | "Packages/manifest.json");
            if !scene && !script && !manifest {
                continue;
            }
            scenes += usize::from(scene);
            scripts += usize::from(script);
            if ext == "scn" {
                continue;
            }
            let file_len = meta.len();
            if file_len > 4_000_000 {
                findings.push(format!("{rel}: skipped file over 4 MB"));
                continue;
            }
            if script {
                let mtime = meta
                    .modified()?
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_nanos());
                let cached = previous
                    .as_mut()
                    .and_then(|map| map.remove(&rel))
                    .filter(|old| mtime.is_some() && old.len == file_len && old.mtime == mtime);
                let facts = if let Some(old) = cached {
                    reused += 1;
                    old
                } else {
                    let (text, lossy) =
                        crate::walk::read_bounded_lossy_flagged(&path, 4_000_000, &rel)?;
                    let mut parsed = architecture::facts(&rel, &text, file_len, mtime);
                    parsed.lossy = lossy;
                    parsed
                };
                if facts.lossy {
                    findings.push(format!("{rel}: non-UTF-8 bytes decoded lossily"));
                }
                files.insert(rel, facts);
                continue;
            }
            if !manifest && !matches!(ext, "tscn" | "unity" | "prefab") {
                continue;
            }
            let text = crate::walk::read_bounded_lossy(&path, 4_000_000, &rel)?;
            if manifest {
                if let Ok(pkg) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}'))
                {
                    for key in ["dependencies", "devDependencies"] {
                        if let Some(map) = pkg[key].as_object() {
                            dependencies.extend(map.keys().cloned());
                        }
                    }
                } else {
                    findings.push(format!("{rel}: invalid JSON manifest"));
                }
            }

            if matches!(ext, "unity" | "prefab") {
                for (i, line) in text.lines().enumerate() {
                    if line.contains("type: 2") || line.contains("type: 3") {
                        if let Some(guid) = extract_unity_guid(line) {
                            unity_guid_refs.push((rel.clone(), i + 1, guid.to_ascii_lowercase()));
                        }
                    }
                }
            }

            if ext == "tscn" {
                let prefix = architecture::godot_prefix(root, &rel);
                let mut ext_scripts: BTreeMap<String, String> = BTreeMap::new();
                let mut node_scripts: BTreeMap<String, String> = BTreeMap::new();
                let mut current_node: Option<String> = None;
                for (i, line) in text.lines().enumerate() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("[ext_resource ") {
                        if let Some((_, tail)) = trimmed.split_once("path=\"res://") {
                            if let Some((resource, _)) = tail.split_once('"') {
                                let resolved = format!("{prefix}{resource}");
                                referenced_scripts.insert(resolved.clone());
                                if let Some(ext_id) = extract_attr(trimmed, "id") {
                                    ext_scripts.insert(ext_id.to_owned(), resolved.clone());
                                }
                                if resource
                                    .split('/')
                                    .all(|s| !s.is_empty() && s != ".." && !s.contains(['\\', ':']))
                                    && !root.join(&resolved).is_file()
                                {
                                    findings.push(format!(
                                        "{rel}:{}: check missing resource res://{resource}",
                                        i + 1
                                    ));
                                }
                            }
                        }
                        continue;
                    }
                    if trimmed.starts_with("[node ") {
                        let name = extract_attr(trimmed, "name").unwrap_or("");
                        let parent = extract_attr(trimmed, "parent");
                        current_node = match parent {
                            None => Some(".".to_owned()),
                            Some(".") => Some(name.to_owned()),
                            Some(p) => Some(format!("{p}/{name}")),
                        };
                        continue;
                    }
                    if trimmed.starts_with('[') {
                        current_node = None;
                    }
                    if let Some(ref node_path) = current_node {
                        if let Some(rest) = trimmed.strip_prefix("script = ExtResource(") {
                            let id = rest
                                .trim_end_matches(')')
                                .trim()
                                .trim_matches('"')
                                .trim_matches('\'');
                            if let Some(script_path) = ext_scripts.get(id) {
                                node_scripts.insert(node_path.clone(), script_path.clone());
                            }
                        }
                    }
                    if trimmed.starts_with("[connection ") {
                        if let (Some(to), Some(method)) =
                            (extract_attr(trimmed, "to"), extract_attr(trimmed, "method"))
                        {
                            if let Some(script_path) = node_scripts.get(to) {
                                signal_checks.push((
                                    rel.clone(),
                                    i + 1,
                                    script_path.clone(),
                                    method.to_owned(),
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    for meta in meta_files {
        let target = meta.strip_suffix(".meta").unwrap();
        if !paths.contains(target)
            && !dirs.contains(target)
            && root.join(target).symlink_metadata().is_err()
        {
            findings.push(format!("{meta}: orphaned Unity .meta without asset"));
        }
    }
    if !guid_to_asset.is_empty() {
        for (scene_file, line, guid) in unity_guid_refs {
            if let Some(asset) = guid_to_asset.get(&guid) {
                referenced_scripts.insert(asset.clone());
            } else {
                findings.push(format!(
                    "{scene_file}:{line}: check missing Unity asset GUID {guid}"
                ));
            }
        }
    }
    for (doc, line, asset) in promises {
        referenced_scripts.insert(asset.clone());
        if !paths.contains(&asset) {
            findings.push(format!(
                "{doc}:{line}: required file missing or excluded: {asset}"
            ))
        }
    }
    for (scene_file, line, script_path, method) in signal_checks {
        if let Some(facts) = files.get(&script_path) {
            if !facts.funcs.iter().any(|f| f == &method)
                && !matches!(
                    method.as_str(),
                    "queue_free"
                        | "show"
                        | "hide"
                        | "play"
                        | "stop"
                        | "start"
                        | "set_visible"
                        | "set_paused"
                        | "set_process"
                        | "set_physics_process"
                )
            {
                findings.push(format!(
                    "{scene_file}:{line}: check missing signal handler '{method}' on {script_path}"
                ));
            }
        }
    }
    let edges = architecture::review(root, &files, &cfg, &referenced_scripts, &mut findings);
    if index && (previous_count != Some(files.len()) || reused != files.len()) {
        let mut serialized = Map::with_capacity(files.len());
        for (rel, facts) in &files {
            serialized.insert(rel.clone(), facts.to_value());
        }
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temp = root.join(format!(".gda-stage-{}-{nonce}.tmp", std::process::id()));
        let file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)?;
        let write_result = (|| -> io::Result<()> {
            let mut out = BufWriter::new(file);
            serde_json::to_writer(&mut out, &json!({"schema":INDEX_SCHEMA,"files":serialized}))
                .map_err(io::Error::other)?;
            out.flush()?;
            out.get_ref().sync_all()?;
            drop(out);
            architecture::rename_with_retry(&temp, &cache)
        })();
        if let Err(err) = write_result {
            let _ = fs::remove_file(&temp);
            return Err(err);
        }
    }
    findings.sort();
    let coverage = coverage(&files, scripts - files.len());
    Ok(
        json!({"coverage":coverage,"script_edges":edges,"reused_scripts":reused,"png_rgba8_bytes":total,"png_files":textures.len(),"scripts":scripts,"scene_assets":scenes,"dependencies":dependencies,"findings":findings}),
    )
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let mut root = None;
    let (mut index, mut machine, mut markdown, mut strict) = (false, false, false, false);
    for arg in args {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("Usage: gda analyze [ROOT] [--index] [--json|--markdown] [--strict]");
                return Ok(true);
            }
            Some("--index") => index = true,
            Some("--json") => machine = true,
            Some("--markdown") => markdown = true,
            Some("--strict") => strict = true,
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => {
                return Err(
                    "Expected analyze [ROOT] [--index] [--json|--markdown] [--strict]".into(),
                )
            }
        }
    }
    if machine && markdown {
        return Err("Choose one output format".into());
    }
    let root = root.unwrap_or(Path::new("."));
    let result = analyze_project(root, index).map_err(|e| e.to_string())?;
    let finding_count = result["findings"].as_array().map_or(0, Vec::len);
    if machine {
        println!("{result}")
    } else {
        if result["coverage"]["status"] != "scanned" {
            println!("Coverage: {}", result["coverage"]);
        }
        if markdown {
            println!("# GDA project review\n\n## Inventory\n")
        }
        println!(
            "- Local script edges: {} | Reused scripts: {} | PNGs: {} | Estimated RGBA8: {:.2} MiB",
            result["script_edges"],
            result["reused_scripts"],
            result["png_files"],
            result["png_rgba8_bytes"].as_u64().unwrap() as f64 / 1048576.
        );
        println!(
            "- Scripts: {} | Scene assets: {} | Direct packages: {}",
            result["scripts"], result["scene_assets"], result["dependencies"]
        );
        if markdown {
            println!(
                "\n## Review candidates ({finding_count})\n\nConfirm findings in the engine before changing gameplay. Trace cycles before extracting ports. Compare large textures with import settings. Reconcile missing paths with the design owner.\n"
            )
        }
        for finding in result["findings"].as_array().unwrap() {
            println!(
                "- REVIEW {}",
                finding.as_str().unwrap().replace(['\n', '\r', '\t'], " ")
            )
        }
    }
    Ok(!strict || finding_count == 0)
}

fn coverage(files: &BTreeMap<String, ScriptFacts>, oversized: usize) -> Value {
    let mut by_extension = BTreeMap::new();
    let mut unparsed = Vec::new();
    for (file, facts) in files {
        if file.ends_with(".rs") && facts.imports.iter().any(|s| s.starts_with("parse:")) {
            unparsed.push(file);
            continue;
        }
        *by_extension
            .entry(file.rsplit('.').next().unwrap())
            .or_insert(0usize) += 1;
    }
    let status = if oversized > 0 || !unparsed.is_empty() {
        "partial"
    } else if by_extension.is_empty() {
        "no_scripts_analyzed"
    } else {
        "scanned"
    };
    json!({"status":status,"by_extension":by_extension,"oversized":oversized,"unparsed":unparsed})
}

pub(crate) fn collect_scripts(
    root: &Path,
    oversized: &mut usize,
) -> io::Result<BTreeMap<String, ScriptFacts>> {
    let cfg = AnalyzeConfig::load(root)?;
    let mut files = BTreeMap::new();
    let mut pending = vec![(root.to_owned(), 0usize)];
    let mut total_files = 0usize;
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
            if crate::walk::is_redirected(&path, &meta) || name.starts_with('.') {
                continue;
            }
            let kind = meta.file_type();
            if kind.is_dir() {
                if !excluded_dir(&name) && !cfg.ignore_dirs.contains(name.as_ref()) {
                    pending.push((path, depth + 1));
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            total_files += 1;
            if total_files > MAX_FILES {
                return Err(io::Error::other("Project exceeds 20,000 file safety limit"));
            }
            let ext = path
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(
                ext.as_str(),
                "gd" | "cs" | "js" | "ts" | "mjs" | "tsx" | "rs"
            ) {
                continue;
            }
            if meta.len() > 4_000_000 {
                *oversized += 1;
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let (text, lossy) = crate::walk::read_bounded_lossy_flagged(&path, 4_000_000, &rel)?;
            let mut facts = architecture::facts(&rel, &text, meta.len(), None);
            facts.lossy = lossy;
            files.insert(rel, facts);
        }
    }
    Ok(files)
}

pub fn run_graph(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda graph [ROOT] [--mermaid|--dot|--json]";
    let mut root = None;
    let mut fmt = "mermaid";
    let mut fmt_set = false;
    for arg in args {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("{usage}");
                return Ok(true);
            }
            Some("--mermaid") => {
                if fmt_set {
                    return Err("Choose one output format".into());
                }
                fmt = "mermaid";
                fmt_set = true;
            }
            Some("--dot") => {
                if fmt_set {
                    return Err("Choose one output format".into());
                }
                fmt = "dot";
                fmt_set = true;
            }
            Some("--json") => {
                if fmt_set {
                    return Err("Choose one output format".into());
                }
                fmt = "json";
                fmt_set = true;
            }
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => return Err(usage.into()),
        }
    }
    let root = root
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Expected a game directory".into());
    }
    let cfg = AnalyzeConfig::load(&root).map_err(|e| e.to_string())?;
    let mut oversized = 0;
    let files = collect_scripts(&root, &mut oversized).map_err(|e| e.to_string())?;
    let mut graph = architecture::build_graph(&root, &files, &cfg.ts_aliases);
    let coverage = coverage(&files, oversized);
    if fmt != "json" && coverage["status"] != "scanned" {
        eprintln!("Coverage: {coverage}");
    }
    let modules = architecture::module_edges(&files);
    let imports: Vec<_> = graph
        .iter()
        .filter(|(src, _)| src.ends_with(".rs"))
        .flat_map(|(src, targets)| targets.iter().map(move |dst| (src.clone(), dst.clone())))
        .collect();
    for (src, dst) in &modules {
        graph.get_mut(src).unwrap().insert(dst.clone());
    }
    let nodes: Vec<&String> = graph.keys().collect();
    let ids: BTreeMap<&str, String> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), format!("n{i}")))
        .collect();
    match fmt {
        "json" => {
            let mut edges = Vec::new();
            for (src, targets) in &graph {
                for dst in targets {
                    edges.push(json!([src, dst]));
                }
            }
            println!(
                "{}",
                json!({ "nodes": nodes, "edges": edges,"rust_mod":modules,"rust_use":imports,"coverage":coverage })
            );
        }
        "dot" => {
            println!("digraph GDA {{");
            for (src, id) in &ids {
                let escaped = src
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"")
                    .replace('\n', "\\n")
                    .replace('\r', "");
                println!("  {id} [label=\"{escaped}\"];");
            }
            for (src, targets) in &graph {
                for dst in targets {
                    let label = if modules.contains(&(src.clone(), dst.clone())) {
                        " [style=dashed,label=mod]"
                    } else {
                        ""
                    };
                    println!("  {} -> {}{label};", ids[src.as_str()], ids[dst.as_str()]);
                }
            }
            println!("}}");
        }
        _ => {
            println!("flowchart LR");
            for (src, id) in &ids {
                let escaped = src.replace('"', "'").replace(['\n', '\r'], " ");
                println!("  {id}[\"{escaped}\"]");
            }
            for (src, targets) in &graph {
                for dst in targets {
                    let arrow = if modules.contains(&(src.clone(), dst.clone())) {
                        "-. mod .->"
                    } else {
                        "-->"
                    };
                    println!("  {} {arrow} {}", ids[src.as_str()], ids[dst.as_str()]);
                }
            }
        }
    }
    Ok(true)
}

pub fn run_watch(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda watch [ROOT] [--interval MS] [--once]";
    let mut root = None;
    let mut interval_ms = 1500u64;
    let mut once = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].to_str() {
            Some("-h" | "--help") => {
                println!("{usage}");
                return Ok(true);
            }
            Some("--once") => once = true,
            Some("--interval") => {
                i += 1;
                let ms: u64 = args
                    .get(i)
                    .and_then(|v| v.to_str())
                    .and_then(|s| s.parse().ok())
                    .filter(|&v| v >= 100)
                    .ok_or("Interval must be an integer >= 100 ms")?;
                interval_ms = ms;
            }
            _ if root.is_none() && !args[i].to_string_lossy().starts_with('-') => {
                root = Some(Path::new(&args[i]))
            }
            _ => return Err(usage.into()),
        }
        i += 1;
    }
    let root = root
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Expected a game directory".into());
    }
    let mut last_snapshot: Option<String> = None;
    loop {
        let data = match analyze_project(&root, true) {
            Ok(data) => data,
            Err(err) if !once => {
                eprintln!("[gda watch] transient scan error (retrying): {err}");
                std::thread::sleep(std::time::Duration::from_millis(interval_ms));
                continue;
            }
            Err(err) => return Err(err.to_string()),
        };
        let findings = data["findings"].as_array().unwrap();
        let snapshot = json!({
            "scripts": data["scripts"],
            "edges": data["script_edges"],
            "findings": findings
        })
        .to_string();
        if last_snapshot.as_deref() != Some(snapshot.as_str()) {
            println!(
                "[gda watch] scripts={} edges={} reused={} findings={}",
                data["scripts"],
                data["script_edges"],
                data["reused_scripts"],
                findings.len()
            );
            for item in findings {
                println!("  REVIEW {}", item.as_str().unwrap_or(""));
            }
            last_snapshot = Some(snapshot);
        }
        if once {
            return Ok(findings.is_empty());
        }
        std::thread::sleep(std::time::Duration::from_millis(interval_ms));
    }
}

pub(crate) fn excluded_dir(name: &str) -> bool {
    matches!(
        name,
        "Library"
            | "Temp"
            | "Logs"
            | "node_modules"
            | "target"
            | "build"
            | "dist"
            | "obj"
            | "bin"
            | "2d-gamedev-architect-skill"
    )
}
