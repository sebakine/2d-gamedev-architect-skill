use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read},
    path::Path,
};

pub struct AnalyzeConfig {
    pub max_lines: u64,
    pub max_texture_mib: u64,
    pub max_audio_mib: u64,
    pub god_object_threshold: usize,
    pub ignore_dirs: BTreeSet<String>,
    pub pixel_art: bool,
    pub rules: BTreeMap<String, String>,
    pub ts_aliases: Vec<(String, String)>,
}

impl Default for AnalyzeConfig {
    fn default() -> Self {
        Self {
            max_lines: 500,
            max_texture_mib: 16,
            max_audio_mib: 10,
            god_object_threshold: 3,
            ignore_dirs: BTreeSet::new(),
            ts_aliases: Vec::new(),
            rules: BTreeMap::new(),
            pixel_art: false,
        }
    }
}

fn strip_json_trailing_commas(input: &str) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;
    let mut in_str = false;
    while i < len {
        let b = bytes[i];
        if in_str {
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            if b == b'\\' && i + 1 < len {
                let next = input[i + 1..].chars().next().unwrap();
                out.push(next);
                i += 1 + next.len_utf8();
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if b == b'"' {
            in_str = true;
            out.push('"');
            i += 1;
            continue;
        }
        if b == b',' {
            let mut j = i + 1;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < len && matches!(bytes[j], b'}' | b']') {
                i += 1;
                continue;
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn load_tsconfig_aliases(root: &Path) -> Vec<(String, String)> {
    let path = root.join("tsconfig.json");
    let Ok(meta) = std::fs::symlink_metadata(&path) else {
        return Vec::new();
    };
    if crate::walk::is_redirected(&path, &meta) || !meta.is_file() || meta.len() > 4_000_000 {
        return Vec::new();
    }
    let Ok(text) = crate::walk::read_bounded_string(&path, 4_000_000, "tsconfig.json") else {
        return Vec::new();
    };
    let (cleaned, _) = lex_strip_lang(text.trim_start_matches('\u{feff}'), false, false);
    let cleaned = strip_json_trailing_commas(&cleaned);
    let Ok(data) = serde_json::from_str::<Value>(&cleaned) else {
        return Vec::new();
    };
    let Some(opts) = data.get("compilerOptions") else {
        return Vec::new();
    };
    let base = opts
        .get("baseUrl")
        .and_then(Value::as_str)
        .unwrap_or(".")
        .trim_start_matches("./")
        .trim_end_matches('/');
    let mut aliases = Vec::new();
    if let Some(paths) = opts.get("paths").and_then(Value::as_object) {
        for (pattern, targets) in paths {
            let Some(first) = targets
                .as_array()
                .and_then(|a| a.first())
                .and_then(Value::as_str)
            else {
                continue;
            };
            let prefix = pattern.trim_end_matches('*').to_owned();
            if prefix.is_empty() {
                continue;
            }
            let raw_target = first.trim_end_matches('*').trim_start_matches("./");
            let resolved_target = if base.is_empty() || base == "." {
                raw_target.to_owned()
            } else {
                format!("{base}/{raw_target}")
            };
            aliases.push((prefix, resolved_target));
        }
    }
    aliases
}

pub fn rename_with_retry(from: &Path, to: &Path) -> io::Result<()> {
    let mut last_err = None;
    for wait_ms in [0u64, 10, 25, 50, 100, 150, 250] {
        if wait_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(wait_ms));
        }
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => last_err = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last_err.unwrap())
}

pub fn project_config(root: &Path) -> io::Result<Value> {
    let path = root.join(".gdarc.json");
    if !path.try_exists()? {
        return Ok(json!({}));
    }
    let meta = path.symlink_metadata()?;
    if crate::walk::is_redirected(&path, &meta) || !meta.is_file() {
        return Err(io::Error::other("Invalid .gdarc.json path"));
    }
    if meta.len() > 1_048_576 {
        return Err(io::Error::other(".gdarc.json exceeds 1 MiB limit"));
    }
    let text = crate::walk::read_bounded_string(&path, 1_048_576, ".gdarc.json")?;
    let data: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(io::Error::other)?;
    Ok(data)
}

impl AnalyzeConfig {
    pub fn load(root: &Path) -> io::Result<Self> {
        let mut cfg = Self {
            ts_aliases: load_tsconfig_aliases(root),
            ..Self::default()
        };
        let data = project_config(root)?;
        if let Some(pixel) = data.get("pixel_art") {
            cfg.pixel_art = pixel
                .as_bool()
                .ok_or_else(|| io::Error::other("pixel_art must be boolean"))?;
        }
        if let Some(rules) = data.get("slop_rules") {
            for (rule, severity) in rules
                .as_object()
                .ok_or_else(|| io::Error::other("slop_rules must be an object"))?
            {
                let level = severity.as_str().unwrap_or("");
                if !matches!(level, "off" | "warning" | "error")
                    || !crate::slop::RULES.contains(&rule.as_str())
                {
                    return Err(io::Error::other(format!(
                        "Invalid slop rule or severity: {rule}"
                    )));
                }
                cfg.rules.insert(rule.clone(), level.to_owned());
            }
        }
        if let Some(v) = data.get("max_lines").and_then(Value::as_u64) {
            if v > 0 {
                cfg.max_lines = v;
            }
        }
        if let Some(v) = data.get("max_texture_mib").and_then(Value::as_u64) {
            if v > 0 {
                cfg.max_texture_mib = v;
            }
        }
        if let Some(v) = data.get("max_audio_mib").and_then(Value::as_u64) {
            if v > 0 {
                cfg.max_audio_mib = v;
            }
        }
        if let Some(v) = data.get("god_object_threshold").and_then(Value::as_u64) {
            if v > 0 {
                cfg.god_object_threshold = usize::try_from(v).unwrap_or(3);
            }
        }
        if let Some(arr) = data.get("ignore_dirs").and_then(Value::as_array) {
            for item in arr.iter().filter_map(Value::as_str) {
                if !item.is_empty() {
                    cfg.ignore_dirs.insert(item.to_owned());
                }
            }
        }
        Ok(cfg)
    }
}

pub struct ScriptFacts {
    pub lines: u64,
    pub imports: Vec<String>,
    pub namespaces: Vec<String>,
    pub funcs: Vec<String>,
    pub roles: BTreeMap<String, usize>,
    pub len: u64,
    pub mtime: Option<u128>,
    pub lossy: bool,
}

impl ScriptFacts {
    pub fn from_value(value: &Value) -> Option<Self> {
        let stamp = value.get("stamp")?.as_array()?;
        if stamp.len() != 2 {
            return None;
        }
        let len = stamp[0].as_u64()?;
        let mtime = match &stamp[1] {
            Value::Null => None,
            Value::String(s) => Some(s.parse::<u128>().ok()?),
            _ => return None,
        };
        let lines = value.get("lines")?.as_u64()?;
        let imports = value
            .get("imports")?
            .as_array()?
            .iter()
            .map(|v| v.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        let namespaces = value
            .get("namespaces")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let funcs = value
            .get("funcs")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let mut roles = BTreeMap::new();
        for (k, v) in value.get("roles")?.as_object()? {
            roles.insert(k.clone(), usize::try_from(v.as_u64()?).ok()?);
        }
        let lossy = value.get("lossy").and_then(Value::as_bool).unwrap_or(false);
        Some(Self {
            lines,
            imports,
            namespaces,
            funcs,
            roles,
            len,
            mtime,
            lossy,
        })
    }

    pub fn to_value(&self) -> Value {
        json!({
            "lines": self.lines,
            "imports": self.imports,
            "namespaces": self.namespaces,
            "funcs": self.funcs,
            "roles": self.roles,
            "lossy": self.lossy,
            "stamp": [self.len, self.mtime.map(|n| n.to_string())],
        })
    }
}

fn resolve(file: &str, raw: &str) -> Option<String> {
    let mut parts: Vec<_> = file.split('/').collect();
    parts.pop();
    let path = if raw.starts_with("res://") {
        return Some(raw.to_owned());
    } else if raw.starts_with('.') {
        raw
    } else {
        return None;
    };
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            normal => parts.push(normal),
        }
    }
    Some(parts.join("/"))
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

pub fn contains_marker(line: &str, marker: &str) -> bool {
    let bytes = line.as_bytes();
    let mbytes = marker.as_bytes();
    let mut offset = 0;
    while let Some(pos) = line[offset..].find(marker) {
        let start = offset + pos;
        let end = start + mbytes.len();
        let left_ok = !is_ident_byte(mbytes[0]) || start == 0 || !is_ident_byte(bytes[start - 1]);
        let right_ok = !is_ident_byte(mbytes[mbytes.len() - 1])
            || end == bytes.len()
            || !is_ident_byte(bytes[end]);
        if left_ok && right_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

/// Strip comments (//, /* ... */, and # for GDScript) while preserving line numbers.
/// Returns (no_comments_with_strings, code_only_no_strings).
pub fn lex_strip(text: &str, hash_comments: bool) -> (String, String) {
    lex_strip_lang(text, hash_comments, !hash_comments)
}

pub fn lex_strip_lang(text: &str, hash_comments: bool, backtick_strings: bool) -> (String, String) {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut no_comments = String::with_capacity(len);
    let mut code_only = String::with_capacity(len);
    let mut last_sig: u8 = 0;
    let mut i = 0;
    while i < len {
        let b = bytes[i];
        if !hash_comments && b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if !hash_comments && b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            i += 2;
            while i < len {
                if bytes[i] == b'\n' {
                    no_comments.push('\n');
                    code_only.push('\n');
                }
                if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
                    i += 2;
                    break;
                }
                i += 1;
            }
            no_comments.push(' ');
            code_only.push(' ');
            continue;
        }
        if hash_comments && b == b'#' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // JS/TS regex literal `/.../` on a single line so quotes inside regex do not blank code.
        if !hash_comments
            && backtick_strings
            && b == b'/'
            && (last_sig == 0
                || matches!(
                    last_sig,
                    b'=' | b'('
                        | b'['
                        | b'{'
                        | b','
                        | b':'
                        | b';'
                        | b'!'
                        | b'?'
                        | b'&'
                        | b'|'
                        | b'^'
                        | b'~'
                        | b'+'
                        | b'-'
                        | b'*'
                        | b'%'
                        | b'<'
                        | b'>'
                        | b'\n'
                ))
        {
            let mut j = i + 1;
            let mut in_class = false;
            let mut closed = None;
            while j < len && bytes[j] != b'\n' && bytes[j] != b'\r' {
                let c = bytes[j];
                if c == b'\\' && j + 1 < len && bytes[j + 1] != b'\n' {
                    j += 2;
                    continue;
                }
                if c == b'[' {
                    in_class = true;
                } else if c == b']' {
                    in_class = false;
                } else if c == b'/' && !in_class {
                    closed = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(end_slash) = closed {
                let mut end = end_slash + 1;
                while end < len && bytes[end].is_ascii_alphabetic() {
                    end += 1;
                }
                no_comments.push_str(&text[i..end]);
                code_only.push(' ');
                last_sig = b')';
                i = end;
                continue;
            }
        }
        // C# verbatim and interpolated verbatim strings: @"...", @$"...", $@"..."
        let verbatim_prefix = if !hash_comments {
            if b == b'@' && i + 1 < len && bytes[i + 1] == b'"' {
                Some(2usize)
            } else if ((b == b'@' && i + 2 < len && bytes[i + 1] == b'$')
                || (b == b'$' && i + 2 < len && bytes[i + 1] == b'@'))
                && bytes[i + 2] == b'"'
            {
                Some(3usize)
            } else {
                None
            }
        } else {
            None
        };
        if let Some(prefix_len) = verbatim_prefix {
            no_comments.push_str(&text[i..i + prefix_len]);
            code_only.push(' ');
            last_sig = b'"';
            i += prefix_len;
            while i < len {
                let c = bytes[i];
                if c == b'"' {
                    no_comments.push('"');
                    i += 1;
                    if i < len && bytes[i] == b'"' {
                        no_comments.push('"');
                        i += 1;
                        continue;
                    }
                    break;
                }
                if c == b'\n' {
                    no_comments.push('\n');
                    code_only.push('\n');
                    i += 1;
                    continue;
                }
                let ch = text[i..].chars().next().unwrap();
                no_comments.push(ch);
                i += ch.len_utf8();
            }
            continue;
        }
        if matches!(b, b'"' | b'\'') || (backtick_strings && b == b'`') {
            let quote = b;
            if hash_comments && bytes[i..].starts_with(&[quote; 3]) {
                i += 3;
                while i < len && !bytes[i..].starts_with(&[quote; 3]) {
                    if bytes[i] == b'\n' {
                        no_comments.push('\n');
                        code_only.push('\n');
                    }
                    i += 1;
                }
                i = (i + 3).min(len);
                last_sig = quote;
                continue;
            }
            no_comments.push(quote as char);
            code_only.push(' ');
            last_sig = quote;
            i += 1;
            while i < len {
                let c = bytes[i];
                if c == b'\\' && i + 1 < len {
                    no_comments.push('\\');
                    let next = bytes[i + 1];
                    if next == b'\r' && i + 2 < len && bytes[i + 2] == b'\n' {
                        no_comments.push_str("\r\n");
                        code_only.push('\n');
                        i += 3;
                        continue;
                    }
                    if next == b'\n' {
                        no_comments.push('\n');
                        code_only.push('\n');
                    } else {
                        let escaped = text[i + 1..].chars().next().unwrap();
                        no_comments.push(escaped);
                        i += escaped.len_utf8() - 1;
                    }
                    i += 2;
                    continue;
                }
                if c == b'\n' {
                    no_comments.push('\n');
                    code_only.push('\n');
                    i += 1;
                    if quote != b'`' {
                        break;
                    }
                    continue;
                }
                if c == quote {
                    no_comments.push(quote as char);
                    i += 1;
                    break;
                }
                let ch = text[i..].chars().next().unwrap();
                no_comments.push(ch);
                i += ch.len_utf8();
            }
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        no_comments.push(ch);
        code_only.push(ch);
        if b == b'\n' || !b.is_ascii_whitespace() {
            last_sig = b;
        }
        i += ch.len_utf8();
    }
    (no_comments, code_only)
}

fn extract_quoted_after(s: &str) -> Option<&str> {
    let trimmed = s.trim_start();
    let quote = trimmed.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return None;
    }
    Some(trimmed[1..].split_once(quote)?.0)
}

fn extract_dependencies(
    file: &str,
    no_comments: &str,
    is_cs: bool,
    links: &mut BTreeSet<String>,
    namespaces: &mut BTreeSet<String>,
) {
    if is_cs {
        for line in no_comments.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("namespace ") {
                let ns = rest
                    .split(|c: char| c == '{' || c == ';' || c.is_whitespace())
                    .next()
                    .unwrap_or("")
                    .trim();
                if !ns.is_empty() {
                    namespaces.insert(ns.to_owned());
                }
            } else if let Some(rest) = trimmed.strip_prefix("using ") {
                let rest = rest.strip_prefix("static ").unwrap_or(rest).trim();
                if !rest.contains('=') {
                    let ns = rest.trim_end_matches(';').trim();
                    if !ns.is_empty()
                        && ns != "System"
                        && !ns.starts_with("System.")
                        && ns != "UnityEngine"
                        && !ns.starts_with("UnityEngine.")
                    {
                        links.insert(format!("cs:{ns}"));
                    }
                }
            }
        }
        return;
    }

    // Handle single-line and multiline JS/TS imports/exports and function-style loaders.
    for token in ["preload(", "load(", "require(", "import("] {
        let mut offset = 0usize;
        while let Some(rel) = no_comments[offset..].find(token) {
            let start = offset + rel;
            let before = &no_comments[..start];
            let prev = before.as_bytes().last().copied();
            let boundary_ok = match prev {
                None => true,
                Some(b'.') => token == "load(" && before.ends_with("ResourceLoader."),
                Some(b) => !is_ident_byte(b),
            };
            let tail = &no_comments[start + token.len()..];
            if boundary_ok {
                if let Some(raw) = extract_quoted_after(tail) {
                    if let Some(target) = resolve(file, raw) {
                        links.insert(target);
                    } else if !raw.is_empty() {
                        links.insert(format!("alias:{raw}"));
                    }
                }
            }
            offset = start + token.len();
        }
    }

    // Multiline `import ... from '...'` and `export { ... } / * from '...'`
    // Bounded to prevent O(N^2) blowup on semicolon-free files.
    let mut stmt_buf = String::new();
    let mut stmt_lines = 0usize;
    let mut in_import_export = false;
    for line in no_comments.lines() {
        let trimmed = line.trim();
        let starts_import = trimmed.starts_with("import ")
            || trimmed.starts_with("import{")
            || trimmed.starts_with("import*");
        let starts_reexport = trimmed.starts_with("export {")
            || trimmed.starts_with("export{")
            || trimmed.starts_with("export *")
            || trimmed.starts_with("export*")
            || trimmed.starts_with("export type {")
            || trimmed.starts_with("export type *");
        if starts_import || starts_reexport {
            in_import_export = true;
            stmt_buf.clear();
            stmt_lines = 0;
        } else if in_import_export
            && (trimmed.starts_with("export ")
                || trimmed.starts_with("function ")
                || trimmed.starts_with("class ")
                || trimmed.starts_with("const ")
                || trimmed.starts_with("let ")
                || trimmed.starts_with("var ")
                || trimmed.starts_with("interface "))
        {
            in_import_export = false;
            stmt_buf.clear();
            stmt_lines = 0;
        }
        if in_import_export {
            stmt_lines += 1;
            if stmt_lines > 32 || stmt_buf.len() + trimmed.len() > 4096 {
                in_import_export = false;
                stmt_buf.clear();
                stmt_lines = 0;
                continue;
            }
            stmt_buf.push_str(trimmed);
            stmt_buf.push(' ');
            let mut rest = trimmed;
            let mut matched = false;
            while let Some((before, tail)) = rest.split_once("from") {
                let prev_ok = before.as_bytes().last().is_none_or(|b| !is_ident_byte(*b));
                let next_ok = tail
                    .as_bytes()
                    .first()
                    .is_some_and(|b| b.is_ascii_whitespace() || matches!(*b, b'\'' | b'"'));
                if prev_ok && next_ok {
                    if let Some(raw) = extract_quoted_after(tail) {
                        if let Some(target) = resolve(file, raw) {
                            links.insert(target);
                        } else if !raw.is_empty() {
                            links.insert(format!("alias:{raw}"));
                        }
                        matched = true;
                    }
                }
                rest = tail;
            }
            if matched || trimmed.ends_with(';') {
                in_import_export = false;
                stmt_buf.clear();
                stmt_lines = 0;
            }
        }
    }

    // Side-effect imports: `import './b';`
    for line in no_comments.lines() {
        let trimmed = line.trim();
        if let Some(after) = trimmed.strip_prefix("import ") {
            if let Some(raw) = extract_quoted_after(after) {
                if let Some(target) = resolve(file, raw) {
                    links.insert(target);
                } else if !raw.is_empty() {
                    links.insert(format!("alias:{raw}"));
                }
            }
        }
    }
}

fn extract_gd_func_name(line: &str) -> Option<&str> {
    let mut rest = line.trim_start();
    // Skip leading GDScript annotations like `@rpc("any_peer") func foo(`.
    while let Some(after_at) = rest.strip_prefix('@') {
        let end_ident = after_at
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .unwrap_or(after_at.len());
        let tail = after_at[end_ident..].trim_start();
        if let Some(after_paren) = tail.strip_prefix('(') {
            let mut depth = 1usize;
            let mut pos = 0usize;
            for (idx, ch) in after_paren.char_indices() {
                match ch {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            pos = idx + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if depth != 0 {
                return None;
            }
            rest = after_paren[pos..].trim_start();
        } else {
            rest = tail;
        }
    }
    if let Some(after_static) = rest.strip_prefix("static ") {
        rest = after_static.trim_start();
    }
    let after_func = rest.strip_prefix("func ")?;
    let (name, _) = after_func.split_once('(')?;
    let name = name.trim();
    (!name.is_empty()).then_some(name)
}

pub fn facts(file: &str, text: &str, len: u64, mtime: Option<u128>) -> ScriptFacts {
    let lower = file.to_ascii_lowercase();
    if lower.ends_with(".rs") {
        return crate::rust_scan::facts(text, len, mtime);
    }
    let is_gd = lower.ends_with(".gd");
    let is_cs = lower.ends_with(".cs");
    let (no_comments, code_only) = lex_strip_lang(text, is_gd, !is_gd && !is_cs);
    let mut links = BTreeSet::new();
    let mut namespaces = BTreeSet::new();
    extract_dependencies(file, &no_comments, is_cs, &mut links, &mut namespaces);

    let mut groups: Vec<BTreeMap<String, usize>> = vec![BTreeMap::new()];
    let mut scope_stack: Vec<(i32, usize)> = vec![(0, 0)];
    let mut brace_depth: i32 = 0;
    let mut funcs = BTreeSet::new();
    let count = text.lines().count() as u64;
    for (i, line) in code_only.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if is_gd {
            if let Some(rest) = line.strip_prefix("class_name ") {
                let cname = rest
                    .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .next()
                    .unwrap_or("");
                if !cname.is_empty() {
                    namespaces.insert(format!("gd_class:{cname}"));
                }
            }
            if let Some(name) = extract_gd_func_name(line) {
                funcs.insert(name.to_owned());
            }
        }
        // Count responsibilities per declared type. Imports, generated code
        // and separate component classes are not combined into one object.
        if line.starts_with("import ") || line.starts_with("using ") || line.starts_with("export {")
        {
            continue;
        }
        if !line.starts_with("where ")
            && line
                .split_whitespace()
                .any(|w| matches!(w, "class" | "struct" | "interface"))
            && !line.contains(" : class")
            && !line.contains(" : struct")
        {
            let idx = groups.len();
            groups.push(BTreeMap::new());
            scope_stack.push((brace_depth, idx));
        }
        let active_group = scope_stack.last().map_or(0, |&(_, idx)| idx);
        let roles = &mut groups[active_group];
        for (role, markers) in [
            (
                "input",
                ["Input.", "InputAction", "input.keyboard", "onKeyDown("],
            ),
            (
                "physics",
                [
                    "move_and_slide(",
                    "Rigidbody2D",
                    "physics.add",
                    "move_and_collide(",
                ],
            ),
            (
                "audio",
                [
                    "AudioStreamPlayer",
                    "AudioSource",
                    "sound.play(",
                    "AudioServer.",
                ],
            ),
            (
                "ui",
                ["Label", "TextMeshPro", "getElementById(", "add.text("],
            ),
        ] {
            if !roles.contains_key(role) && markers.iter().any(|m| contains_marker(line, m)) {
                roles.insert(role.to_owned(), i + 1);
            }
        }
        if !is_gd {
            for ch in line.chars() {
                match ch {
                    '{' => brace_depth += 1,
                    '}' => {
                        brace_depth -= 1;
                        while scope_stack.len() > 1
                            && scope_stack.last().is_some_and(|&(d, _)| brace_depth <= d)
                        {
                            scope_stack.pop();
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let generated = lower.ends_with(".g.cs")
        || lower.ends_with(".generated.cs")
        || lower.ends_with(".d.ts")
        || text
            .lines()
            .take(5)
            .any(|line| line.trim_start().starts_with("// <auto-generated"));
    let roles = if generated {
        BTreeMap::new()
    } else {
        groups
            .into_iter()
            .max_by_key(|g| g.len())
            .unwrap_or_default()
    };
    ScriptFacts {
        lines: count,
        imports: links.into_iter().collect(),
        namespaces: namespaces.into_iter().collect(),
        funcs: funcs.into_iter().collect(),
        roles,
        len,
        mtime,
        lossy: false,
    }
}

pub fn godot_prefix(root: &Path, file: &str) -> String {
    let mut parent = Path::new(file).parent();
    while let Some(dir) = parent {
        if dir.as_os_str().is_empty() {
            break;
        }
        if root
            .join(dir)
            .join("project.godot")
            .symlink_metadata()
            .is_ok_and(|m| m.is_file())
        {
            return format!("{}/", dir.to_string_lossy().replace('\\', "/"));
        }
        parent = dir.parent();
    }
    String::new()
}

pub fn module_edges(files: &BTreeMap<String, ScriptFacts>) -> BTreeSet<(String, String)> {
    let mut edges = BTreeSet::new();
    for (file, facts) in files {
        if !file.ends_with(".rs") {
            continue;
        }
        for link in facts.imports.iter().filter(|l| l.starts_with("mod:")) {
            if let Some(target) = crate::rust_scan::resolve(file, link, files) {
                edges.insert((file.clone(), target.to_owned()));
            }
        }
    }
    edges
}

fn resolve_js_ts_target<'a>(
    base: &str,
    files: &'a BTreeMap<String, ScriptFacts>,
    candidate: &mut String,
) -> Option<&'a str> {
    for suffix in ["", ".ts", ".js", ".tsx", ".mjs", "/index.ts", "/index.js"] {
        candidate.clear();
        candidate.push_str(base);
        candidate.push_str(suffix);
        if let Some((key, _)) = files.get_key_value(candidate.as_str()) {
            return Some(key.as_str());
        }
    }
    if let Some(stem) = base
        .strip_suffix(".js")
        .or_else(|| base.strip_suffix(".mjs"))
    {
        for suffix in [".ts", ".tsx"] {
            candidate.clear();
            candidate.push_str(stem);
            candidate.push_str(suffix);
            if let Some((key, _)) = files.get_key_value(candidate.as_str()) {
                return Some(key.as_str());
            }
        }
    }
    None
}

pub fn build_graph(
    root: &Path,
    files: &BTreeMap<String, ScriptFacts>,
    ts_aliases: &[(String, String)],
) -> BTreeMap<String, BTreeSet<String>> {
    let mut ns_to_files: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (file, data) in files {
        for ns in &data.namespaces {
            ns_to_files
                .entry(ns.as_str())
                .or_default()
                .push(file.as_str());
        }
    }

    let mut graph = BTreeMap::new();
    let mut candidate = String::new();
    for (file, data) in files {
        let mut targets = BTreeSet::new();
        for name in &data.imports {
            if file.ends_with(".rs") {
                if name.starts_with("use:") {
                    if let Some(target) = crate::rust_scan::resolve(file, name, files) {
                        targets.insert(target.to_owned());
                    }
                }
                continue;
            }
            if let Some(resource) = name.strip_prefix("res://") {
                let path = format!("{}{resource}", godot_prefix(root, file));
                if files.contains_key(&path) {
                    targets.insert(path);
                }
                continue;
            }
            if let Some(ns) = name.strip_prefix("cs:") {
                if let Some(providers) = ns_to_files.get(ns) {
                    for &provider in providers {
                        if provider != file.as_str() {
                            targets.insert(provider.to_owned());
                        }
                    }
                }
                continue;
            }
            if let Some(raw_alias) = name.strip_prefix("alias:") {
                for (prefix, replacement) in ts_aliases {
                    if let Some(rest) = raw_alias.strip_prefix(prefix.as_str()) {
                        let mapped = format!("{replacement}{rest}");
                        if let Some(target) = resolve_js_ts_target(&mapped, files, &mut candidate) {
                            targets.insert(target.to_owned());
                        }
                    }
                }
                continue;
            }
            if let Some(target) = resolve_js_ts_target(name, files, &mut candidate) {
                targets.insert(target.to_owned());
            }
        }
        graph.insert(file.clone(), targets);
    }
    graph
}

fn is_entrypoint(file: &str) -> bool {
    let lower = file.to_ascii_lowercase();
    let base = lower.rsplit('/').next().unwrap_or(&lower);
    let first_dir = lower.split('/').next().unwrap_or("");
    base.starts_with("main.")
        || base.starts_with("index.")
        || base.starts_with("app.")
        || base.starts_with("boot.")
        || base.starts_with("entry.")
        || base.contains(".test.")
        || base.contains(".spec.")
        || base.contains(".config.")
        || matches!(first_dir, "tests" | "test" | "__tests__")
}

pub fn review(
    root: &Path,
    files: &BTreeMap<String, ScriptFacts>,
    cfg: &AnalyzeConfig,
    referenced: &BTreeSet<String>,
    findings: &mut Vec<String>,
) -> usize {
    for (file, data) in files {
        if file.ends_with(".rs") {
            for line in data.imports.iter().filter_map(|l| l.strip_prefix("parse:")) {
                findings.push(format!(
                    "{file}:{line}: Rust syntax not parsed; dependency coverage incomplete"
                ));
            }
        }
        if data.lines > cfg.max_lines {
            findings.push(format!(
                "{file}: {} lines, review responsibilities",
                data.lines
            ))
        }
        if data.roles.len() >= cfg.god_object_threshold {
            findings.push(format!(
                "{file}: possible God Object; responsibility markers at lines {}",
                json!(data.roles)
            ));
        }
    }
    let graph = build_graph(root, files, &cfg.ts_aliases);
    // Do not infer Rust orphans from imports. Cargo discovers binaries and tests separately.
    let declarations = module_edges(files);
    let extra = declarations
        .iter()
        .filter(|(src, dst)| !graph[src].contains(dst))
        .count();
    if files.len() >= 2 {
        let incoming: BTreeSet<&str> = graph
            .values()
            .flat_map(|targets| targets.iter().map(String::as_str))
            .collect();
        for (file, data) in files {
            let is_gd_class = file.to_ascii_lowercase().ends_with(".gd")
                && data.namespaces.iter().any(|n| n.starts_with("gd_class:"));
            if !file.to_ascii_lowercase().ends_with(".rs")
                && !is_gd_class
                && !incoming.contains(file.as_str())
                && !referenced.contains(file)
                && !is_entrypoint(file)
            {
                findings.push(format!(
                    "{file}: possible orphan script (not referenced by scenes or other scripts)"
                ));
            }
        }
    }
    let mut done = BTreeSet::new();
    let mut active = BTreeMap::new();
    let mut path = Vec::new();
    for start in graph.keys() {
        let mut stack = vec![(start.as_str(), false)];
        while let Some((node, exit)) = stack.pop() {
            if exit {
                path.pop();
                active.remove(node);
                done.insert(node);
                continue;
            }
            if done.contains(node) {
                continue;
            }
            if let Some(&position) = active.get(node) {
                findings.push(format!(
                    "Dependency cycle: {} -> {node}",
                    path[position..].join(" -> ")
                ));
                continue;
            }
            active.insert(node, path.len());
            path.push(node);
            stack.push((node, true));
            stack.extend(graph[node].iter().map(|child| (child.as_str(), false)));
        }
    }
    extra + graph.values().map(BTreeSet::len).sum::<usize>()
}

pub fn png(path: &Path) -> io::Result<Option<u64>> {
    Ok(png_header(&mut File::open(path)?)?.map(|(w, h)| rgba8_bytes(w, h)))
}

pub fn rgba8_bytes(w: u32, h: u32) -> u64 {
    u64::from(w) * u64::from(h) * 4
}

pub fn png_header(file: &mut impl Read) -> io::Result<Option<(u32, u32)>> {
    let mut bytes = [0u8; 24];
    if let Err(e) = file.read_exact(&mut bytes) {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            return Ok(None);
        }
        return Err(e);
    }
    if &bytes[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" {
        return Ok(None);
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    Ok((w > 0 && h > 0 && w <= 0x7fffffff && h <= 0x7fffffff).then_some((w, h)))
}
