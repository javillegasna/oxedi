//! Lists the packages under `specs/`, so embedding one is adding its file.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// The package files under `dir`, folders walked in name order.
fn packages(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    entries.sort();
    let mut found = Vec::new();
    for path in entries {
        if path.is_dir() {
            found.extend(packages(&path)?);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            found.push(path);
        }
    }
    Ok(found)
}

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=specs");
    let variable = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .ok_or(io::ErrorKind::NotFound)
    };
    let texts: String = packages(&variable("CARGO_MANIFEST_DIR")?.join("specs"))?
        .iter()
        .map(|path| format!("include_str!({path:?}),\n"))
        .collect();
    fs::write(
        variable("OUT_DIR")?.join("packages.rs"),
        format!("[\n{texts}]\n"),
    )
}
