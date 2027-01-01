//! Static Rust syntax only. Never execute build scripts or expand macros.
use crate::architecture::ScriptFacts;
use std::collections::{BTreeMap, BTreeSet};
use syn::{
    visit::{self, Visit},
    Expr, FnArg, Item, Pat, Type, UseTree,
};

const MAX_SYN_NESTING: usize = 128;
const MAX_DOT_CHAIN: usize = 128;
const MAX_USE_DEPTH: usize = 64;

fn exceeds_parse_limits(text: &str) -> bool {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut depth = 0usize;
    let mut dots = 0usize;
    while i < len {
        let b = bytes[i];
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let mut comment_depth = 1usize;
            i += 2;
            while i < len && comment_depth > 0 {
                if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                    comment_depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
                    comment_depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        // Raw string r#"..."#
        if b == b'r' {
            let mut j = i + 1;
            while j < len && bytes[j] == b'#' {
                j += 1;
            }
            if j < len && bytes[j] == b'"' {
                let hashes = j - (i + 1);
                i = j + 1;
                while i < len {
                    if bytes[i] == b'"'
                        && i + 1 + hashes <= len
                        && bytes[i + 1..i + 1 + hashes].iter().all(|&c| c == b'#')
                    {
                        i += 1 + hashes;
                        break;
                    }
                    i += 1;
                }
                continue;
            }
        }
        if b == b'"' {
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        // Char literal 'x' or '\x' without consuming Rust lifetimes like 'a.
        if b == b'\'' {
            if i + 2 < len && bytes[i + 1] != b'\\' && bytes[i + 2] == b'\'' {
                i += 3;
                continue;
            }
            if i + 3 < len && bytes[i + 1] == b'\\' && bytes[i + 3] == b'\'' {
                i += 4;
                continue;
            }
        }
        match b {
            b'(' | b'[' | b'{' => {
                depth += 1;
                if depth > MAX_SYN_NESTING {
                    return true;
                }
            }
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
            }
            b'.' => {
                dots += 1;
                if dots > MAX_DOT_CHAIN {
                    return true;
                }
            }
            b';' | b',' => {
                dots = 0;
            }
            _ => {}
        }
        i += 1;
    }
    false
}

fn uses(tree: &UseTree, prefix: &str, links: &mut BTreeSet<String>, depth: usize) {
    if depth > MAX_USE_DEPTH {
        return;
    }
    match tree {
        UseTree::Path(p) => uses(&p.tree, &format!("{prefix}{}::", p.ident), links, depth + 1),
        UseTree::Group(g) => {
            for item in &g.items {
                uses(item, prefix, links, depth + 1)
            }
        }
        _ => {
            let name = match tree {
                UseTree::Name(n) => n.ident.to_string(),
                UseTree::Rename(n) => n.ident.to_string(),
                _ => "*".into(),
            };
            if matches!(prefix.split("::").next(), Some("crate" | "self" | "super")) {
                links.insert(format!("use:{prefix}{name}"));
            }
        }
    }
}

pub fn facts(text: &str, len: u64, mtime: Option<u128>) -> ScriptFacts {
    let mut links = BTreeSet::new();
    if exceeds_parse_limits(text) {
        links.insert("parse:1".to_owned());
    } else {
        match syn::parse_file(text) {
            Ok(file) => {
                for item in file.items {
                    match item {
                        Item::Mod(m)
                            if m.content.is_none()
                                && !m.attrs.iter().any(|a| a.path().is_ident("path")) =>
                        {
                            links.insert(format!("mod:{}", m.ident));
                        }
                        Item::Use(u) => uses(&u.tree, "", &mut links, 0),
                        _ => {}
                    }
                }
            }
            Err(e) => {
                links.insert(format!("parse:{}", e.span().start().line));
            }
        }
    }
    ScriptFacts {
        lines: text.lines().count() as u64,
        imports: links.into_iter().collect(),
        namespaces: vec![],
        funcs: vec![],
        roles: BTreeMap::new(),
        len,
        mtime,
        lossy: false,
    }
}

// Resolve conventional src/main.rs, src/lib.rs, foo.rs and foo/mod.rs layouts.
// A use path may end in an item. Match its longest local module prefix.
pub fn resolve<'a>(
    file: &str,
    link: &str,
    files: &'a BTreeMap<String, ScriptFacts>,
) -> Option<&'a str> {
    let (kind, raw) = link.split_once(':')?;
    let mut parts: Vec<_> = file.split('/').collect();
    let base = parts.pop()?;
    let boundary = parts.iter().rposition(|p| *p == "src").map_or(0, |i| i + 1);
    if !matches!(base, "main.rs" | "lib.rs" | "mod.rs" | "build.rs") {
        parts.push(base.strip_suffix(".rs")?);
    }
    let mut names = raw.split("::").peekable();
    if kind == "use" {
        match *names.peek()? {
            "crate" => {
                parts.truncate(boundary);
                names.next();
            }
            "self" => {
                names.next();
            }
            _ => {
                while names.peek() == Some(&"super") {
                    if parts.len() <= boundary {
                        return None;
                    }
                    parts.pop();
                    names.next();
                }
            }
        }
    } else if kind != "mod" {
        return None;
    }
    let minimum = parts.len().max(boundary + 1);
    parts.extend(names.take_while(|s| !matches!(*s, "*" | "self")));
    while parts.len() >= minimum {
        let stem = parts.join("/");
        for path in [format!("{stem}.rs"), format!("{stem}/mod.rs")] {
            if let Some((key, _)) = files.get_key_value(&path) {
                return (key != file).then_some(key.as_str());
            }
        }
        parts.pop();
    }
    None
}

fn meta_has_test(meta: &syn::Meta, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    match meta {
        syn::Meta::Path(p) => p.is_ident("test"),
        syn::Meta::List(list) => {
            if list.path.is_ident("not") {
                return false;
            }
            if list.path.is_ident("all") || list.path.is_ident("any") {
                if let Ok(nested) = list.parse_args_with(
                    syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                ) {
                    return nested.iter().any(|m| meta_has_test(m, depth + 1));
                }
            }
            false
        }
        syn::Meta::NameValue(_) => false,
    }
}

fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .parse_args::<syn::Meta>()
                .is_ok_and(|meta| meta_has_test(&meta, 0))
    })
}

fn is_test_fn(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path()
            .segments
            .last()
            .is_some_and(|seg| seg.ident == "test")
    })
}

#[derive(Default)]
struct BevyChecks {
    query: BTreeSet<String>,
    asset_servers: BTreeSet<String>,
    issues: Vec<(&'static str, usize)>,
}

fn is_asset_server_res(t: &syn::TypePath) -> bool {
    let Some(last) = t.path.segments.last() else {
        return false;
    };
    if last.ident != "Res" {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return false;
    };
    args.args.iter().any(|arg| {
        matches!(
            arg,
            syn::GenericArgument::Type(Type::Path(inner))
                if inner.path.segments.last().is_some_and(|s| s.ident == "AssetServer")
        )
    })
}

impl BevyChecks {
    fn collect_params(&mut self, sig: &syn::Signature) {
        for input in &sig.inputs {
            let FnArg::Typed(arg) = input else { continue };
            let (Pat::Ident(p), Type::Path(t)) = (&*arg.pat, &*arg.ty) else {
                continue;
            };
            if t.path.segments.last().is_some_and(|s| s.ident == "Query") {
                self.query.insert(p.ident.to_string());
            } else if is_asset_server_res(t) {
                self.asset_servers.insert(p.ident.to_string());
            }
        }
    }
}

impl<'ast> Visit<'ast> for BevyChecks {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if is_cfg_test(&m.attrs) {
            return;
        }
        visit::visit_item_mod(self, m);
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if is_test_fn(&f.attrs) || is_cfg_test(&f.attrs) {
            return;
        }
        let prev_query = std::mem::take(&mut self.query);
        let prev_assets = std::mem::take(&mut self.asset_servers);
        self.collect_params(&f.sig);
        visit::visit_item_fn(self, f);
        self.query = prev_query;
        self.asset_servers = prev_assets;
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if is_test_fn(&f.attrs) || is_cfg_test(&f.attrs) {
            return;
        }
        let prev_query = std::mem::take(&mut self.query);
        let prev_assets = std::mem::take(&mut self.asset_servers);
        self.collect_params(&f.sig);
        visit::visit_impl_item_fn(self, f);
        self.query = prev_query;
        self.asset_servers = prev_assets;
    }
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if call.method == "unwrap" || call.method == "expect" {
            if let Expr::MethodCall(inner) = &*call.receiver {
                if matches!(
                    inner.method.to_string().as_str(),
                    "single" | "single_mut" | "get_single" | "get_single_mut"
                ) {
                    if let Expr::Path(q) = &*inner.receiver {
                        if q.path
                            .get_ident()
                            .is_some_and(|id| self.query.contains(&id.to_string()))
                        {
                            self.issues
                                .push(("bevy-hot-unwrap", call.method.span().start().line));
                        }
                    }
                }
            }
        } else if !self.query.is_empty() && call.method == "load" {
            if let Expr::Path(srv) = &*call.receiver {
                if srv
                    .path
                    .get_ident()
                    .is_some_and(|id| self.asset_servers.contains(&id.to_string()))
                {
                    self.issues
                        .push(("bevy-hot-loop-load", call.method.span().start().line));
                }
            }
        }
        visit::visit_expr_method_call(self, call);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if !self.query.is_empty() && m.path.is_ident("println") {
            self.issues
                .push(("hot-loop-log", m.path.segments[0].ident.span().start().line));
        }
    }
}

fn use_tree_mentions_bevy(tree: &UseTree, depth: usize) -> bool {
    if depth > MAX_USE_DEPTH {
        return false;
    }
    match tree {
        UseTree::Path(p) => {
            let name = p.ident.to_string();
            name == "bevy"
                || name.starts_with("bevy_")
                || use_tree_mentions_bevy(&p.tree, depth + 1)
        }
        UseTree::Name(n) => {
            let name = n.ident.to_string();
            name == "bevy" || name.starts_with("bevy_")
        }
        UseTree::Rename(r) => {
            let name = r.ident.to_string();
            name == "bevy" || name.starts_with("bevy_")
        }
        UseTree::Group(g) => g.items.iter().any(|t| use_tree_mentions_bevy(t, depth + 1)),
        UseTree::Glob(_) => false,
    }
}

fn items_mention_bevy(items: &[Item], depth: usize) -> bool {
    if depth > 16 {
        return false;
    }
    items.iter().any(|item| match item {
        Item::Use(u) => use_tree_mentions_bevy(&u.tree, 0),
        Item::Mod(m) => {
            !is_cfg_test(&m.attrs)
                && m.content
                    .as_ref()
                    .is_some_and(|(_, inner)| items_mention_bevy(inner, depth + 1))
        }
        Item::Fn(f) => {
            !is_cfg_test(&f.attrs)
                && f.sig.inputs.iter().any(|arg| {
                    matches!(arg, FnArg::Typed(t) if matches!(&*t.ty, Type::Path(tp) if tp.path.segments.last().is_some_and(|s| s.ident == "Query")))
                })
        }
        _ => false,
    })
}

pub fn checks(text: &str) -> Result<Vec<(&'static str, usize)>, usize> {
    if exceeds_parse_limits(text) {
        return Err(1);
    }
    let file = syn::parse_file(text).map_err(|e| e.span().start().line)?;
    let mut checks = BevyChecks::default();
    if items_mention_bevy(&file.items, 0) {
        checks.visit_file(&file);
    }
    Ok(checks.issues)
}
