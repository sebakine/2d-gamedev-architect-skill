use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=runtime-files.txt");
    let mut code = String::from("const BUNDLE: &[(&str, &[u8])] = &[");
    for path in include_str!("runtime-files.txt").lines() {
        println!("cargo:rerun-if-changed={path}");
        assert!(path
            .split('/')
            .all(|s| !s.is_empty() && s != "." && s != ".." && !s.contains(['\\', ':'])));
        code.push_str(&format!(
            "({path:?},include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"),\"/\",{path:?}))),"
        ));
    }
    code.push_str("];");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("bundle.rs"),
        code,
    )
    .unwrap();
}
