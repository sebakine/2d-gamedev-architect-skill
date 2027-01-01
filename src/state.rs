use crate::{project, walk};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs,
    io::Write,
    path::Path,
};

const MAX_STATE_BYTES: u64 = 65_536;

fn parse_ordered_state(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut entries = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if i >= 30 {
            return Err("State exceeds 30 lines".into());
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("Missing = on line {}", i + 1))?;
        entries.push((key.to_owned(), value.to_owned()));
    }
    validate_entries(&entries)?;
    Ok(entries)
}

fn validate_entries(entries: &[(String, String)]) -> Result<(), String> {
    if entries.is_empty() || entries.len() > 30 {
        return Err("State must have between 1 and 30 lines".into());
    }
    let map: BTreeMap<&str, &str> = entries
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    if map.len() != entries.len() {
        return Err("Duplicate key in state".into());
    }
    for (k, v) in entries {
        if !k.starts_with(|c: char| c.is_alphabetic() || c == '_')
            || !k.chars().all(|c| c.is_alphanumeric() || c == '_')
        {
            return Err(format!("Invalid key: {k}"));
        }
        if v.trim().is_empty() || v.chars().any(char::is_control) {
            return Err(format!("Invalid single-line value for {k}"));
        }
    }

    for line in
        include_str!("../skills/2d-gamedev-architect-skill/templates/STATE_TEMPLATE.md").lines()
    {
        let key = line.split_once('=').unwrap().0;
        if !map.contains_key(key) {
            return Err(format!("Missing {key}"));
        }
    }
    if !project::routes().contains_key(map["Phase"]) {
        return Err(format!("Unknown Phase: {}", map["Phase"]));
    }
    if !matches!(
        map["Engine"],
        "godot" | "unity" | "web" | "bevy" | "undecided"
    ) {
        return Err(format!("Unknown Engine: {}", map["Engine"]));
    }
    let lock_items: Vec<&str> = map["Locked"].split(',').map(str::trim).collect();
    if lock_items.iter().any(|k| k.is_empty())
        || (lock_items.len() > 1 && lock_items.contains(&"none"))
    {
        return Err(format!("Invalid Locked value: {}", map["Locked"]));
    }
    for key in lock_items {
        if key != "none" && !map.contains_key(key) {
            return Err(format!("Unknown lock: {key}"));
        }
    }
    Ok(())
}

fn state_path(root: &Path) -> Result<std::path::PathBuf, String> {
    let root = root.canonicalize().map_err(|e| format!("Project: {e}"))?;
    if !root.is_dir() {
        return Err("Expected a project directory".into());
    }
    let docs = root.join("docs");
    walk::reject_redirected(&docs, "docs/")?;
    let state = docs.join("STATE.md");
    walk::reject_redirected(&state, "docs/STATE.md")?;
    Ok(state)
}

pub(crate) fn read_optional(root: &Path) -> Result<Option<BTreeMap<String, String>>, String> {
    let path = state_path(root)?;
    let text = match walk::read_bounded_string(&path, MAX_STATE_BYTES, "docs/STATE.md") {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("docs/STATE.md: {e}")),
    };
    let entries = parse_ordered_state(text.trim_start_matches('\u{feff}'))?;
    Ok(Some(entries.into_iter().collect()))
}

pub fn read_state_json(root: &Path) -> Result<Value, String> {
    let state = read_optional(root)?.ok_or("Missing docs/STATE.md")?;
    Ok(json!(state))
}

// All CLI and MCP writers stage in the same directory. Only the writer that
// created the staging file may remove it. Recheck the input after acquiring it.
fn commit(path: &Path, original: Option<&str>, body: &str) -> Result<(), String> {
    if original.is_none() {
        // Portable exclusive creation (works on FAT32/exFAT/FUSE without hard_link).
        let mut dest = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(path)
            .map_err(|e| format!("docs/STATE.md: {e}"))?;
        if let Err(err) = dest
            .write_all(body.as_bytes())
            .and_then(|_| dest.sync_all())
        {
            let _ = fs::remove_file(path);
            return Err(err.to_string());
        }
        return Ok(());
    }
    let temp = path.with_file_name(".STATE.md.pending");
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)
        .map_err(|e| {
            format!(
                "Cannot stage docs/STATE.md ({e}). Check for a pending .STATE.md.pending write."
            )
        })?;
    let result = (|| -> std::io::Result<()> {
        file.write_all(body.as_bytes())?;
        file.sync_all()?;
        drop(file);
        if let Some(before) = original {
            if walk::read_bounded_string(path, MAX_STATE_BYTES, "docs/STATE.md")? != before {
                return Err(std::io::Error::other(
                    "State changed during update. Read it again.",
                ));
            }
            crate::architecture::rename_with_retry(&temp, path)?;
        }
        Ok(())
    })();
    if let Err(err) = result {
        let _ = fs::remove_file(&temp);
        return Err(err.to_string());
    }
    Ok(())
}

pub fn init_state(root: &Path) -> Result<Value, String> {
    let path = state_path(root)?;
    if path.exists() {
        return Err("docs/STATE.md already exists".into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    commit(
        &path,
        None,
        include_str!("../skills/2d-gamedev-architect-skill/templates/STATE_TEMPLATE.md"),
    )?;
    read_state_json(root)
}

pub fn update_state_json(
    root: &Path,
    updates: &[(String, String)],
    unlock: &[String],
) -> Result<Value, String> {
    if updates.is_empty() {
        return Err("Provide at least one KEY=VALUE pair".into());
    }
    let path = state_path(root)?;
    if !path.is_file() {
        return Err("Missing docs/STATE.md (run `gda state init` first)".into());
    }
    let text = walk::read_bounded_string(&path, MAX_STATE_BYTES, "docs/STATE.md")
        .map_err(|e| e.to_string())?;
    let mut entries = parse_ordered_state(text.trim_start_matches('\u{feff}'))?;
    let locked: BTreeSet<String> = entries
        .iter()
        .find(|(k, _)| k == "Locked")
        .map(|(_, v)| {
            v.split(',')
                .map(|s| s.trim().to_owned())
                .filter(|s| s != "none" && !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let unlocked: BTreeSet<&str> = unlock.iter().map(String::as_str).collect();
    if let Some(key) = unlocked.iter().find(|key| !locked.contains(**key)) {
        return Err(format!("Not a locked key: {key}"));
    }

    let mut seen = BTreeSet::new();
    for (key, value) in updates {
        if !seen.insert(key) {
            return Err(format!("Repeated update for {key}"));
        }
        if locked.contains(key) && !unlocked.contains(key.as_str()) {
            return Err(format!(
                "Key '{key}' is locked in docs/STATE.md; pass --unlock {key} to modify"
            ));
        }
        if let Some((_, existing)) = entries.iter_mut().find(|(k, _)| k == key) {
            *existing = value.clone();
        } else {
            entries.push((key.clone(), value.clone()));
        }
    }
    validate_entries(&entries)?;
    let retained: BTreeSet<_> = entries
        .iter()
        .find(|(key, _)| key == "Locked")
        .expect("validated state has Locked")
        .1
        .split(',')
        .map(str::trim)
        .collect();
    for key in &locked {
        if !retained.contains(key.as_str()) && !unlocked.contains(key.as_str()) {
            return Err(format!("Removing lock on '{key}' requires --unlock {key}"));
        }
    }

    let body = entries
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    commit(&path, Some(&text), &body)?;
    read_state_json(root)
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage:\n  gda state init [--root DIR] [--json]\n  gda state get [KEY] [--root DIR] [--json]\n  gda state set KEY=VALUE [KEY2=VALUE2 ...] [--root DIR] [--unlock KEY] [--json]";
    match args.first().and_then(|v| v.to_str()) {
        None | Some("-h" | "--help") => {
            println!("{usage}");
            Ok(true)
        }
        Some("init") => {
            let mut root = Path::new(".");
            let mut machine = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].to_str() {
                    Some("-h" | "--help") => {
                        println!("{usage}");
                        return Ok(true);
                    }
                    Some("--json") => machine = true,
                    Some("--root") => {
                        i += 1;
                        root = Path::new(args.get(i).ok_or("Missing --root value")?);
                    }
                    _ => return Err(usage.into()),
                }
                i += 1;
            }
            let data = init_state(root)?;
            if machine {
                println!("{data}");
            } else {
                println!("Initialized docs/STATE.md");
            }
            Ok(true)
        }
        Some("get") => {
            let mut root = Path::new(".");
            let mut key: Option<String> = None;
            let mut machine = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].to_str() {
                    Some("-h" | "--help") => {
                        println!("{usage}");
                        return Ok(true);
                    }
                    Some("--json") => machine = true,
                    Some("--root") => {
                        i += 1;
                        root = Path::new(args.get(i).ok_or("Missing --root value")?);
                    }
                    Some(arg) if !arg.starts_with('-') && key.is_none() => {
                        key = Some(arg.to_owned());
                    }
                    _ => return Err(usage.into()),
                }
                i += 1;
            }
            let data = read_state_json(root)?;
            if let Some(k) = key {
                let val = data
                    .get(&k)
                    .and_then(Value::as_str)
                    .ok_or_else(|| format!("Key not found: {k}"))?;
                if machine {
                    println!("{}", json!({ k: val }));
                } else {
                    println!("{val}");
                }
            } else if machine {
                println!("{data}");
            } else {
                for (k, v) in data.as_object().unwrap() {
                    println!("{k}={}", v.as_str().unwrap());
                }
            }
            Ok(true)
        }
        Some("set") => {
            let mut root = Path::new(".");
            let mut machine = false;
            let mut updates = Vec::new();
            let mut unlock = Vec::new();
            let mut i = 1;
            while i < args.len() {
                match args[i].to_str() {
                    Some("-h" | "--help") => {
                        println!("{usage}");
                        return Ok(true);
                    }
                    Some("--json") => machine = true,
                    Some("--root") => {
                        i += 1;
                        root = Path::new(args.get(i).ok_or("Missing --root value")?);
                    }
                    Some("--unlock") => {
                        i += 1;
                        let k = args
                            .get(i)
                            .and_then(|v| v.to_str())
                            .ok_or("Missing --unlock key")?;
                        unlock.push(k.to_owned());
                    }
                    Some(pair) if pair.contains('=') && !pair.starts_with('-') => {
                        let (k, v) = pair.split_once('=').unwrap();
                        updates.push((k.to_owned(), v.to_owned()));
                    }
                    _ => return Err(usage.into()),
                }
                i += 1;
            }
            let data = update_state_json(root, &updates, &unlock)?;
            if machine {
                println!("{data}");
            } else {
                println!(
                    "Updated docs/STATE.md ({} keys)",
                    data.as_object().unwrap().len()
                );
            }
            Ok(true)
        }
        _ => Err(usage.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_write_and_reinitialization_leave_current_state_intact() {
        let root = std::env::temp_dir().join(format!("gda-write-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("STATE.md");
        commit(&path, None, "current").unwrap();
        assert!(commit(&path, Some("stale"), "replacement").is_err());
        assert!(commit(&path, None, "reset").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "current");
        assert!(!root.join(".STATE.md.pending").exists());
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
