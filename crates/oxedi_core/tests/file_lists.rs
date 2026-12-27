//! The lists of fixtures and samples that the suites iterate hold every file
//! of their directories, so a new file cannot be skipped by them unnoticed.

mod common;

use std::collections::BTreeSet;
use std::path::Path;

/// The entries of `dir`, as `(name, is a file)`.
fn entries_in(dir: &Path) -> Vec<(String, bool)> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()))
        .map(|entry| {
            let entry = entry.unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()));
            let is_file = entry
                .file_type()
                .unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()))
                .is_file();
            (entry.file_name().to_string_lossy().into_owned(), is_file)
        })
        .collect()
}

/// The names of the files in `dir`, but the README; a folder has its own list.
fn files_in(dir: &Path) -> BTreeSet<String> {
    entries_in(dir)
        .into_iter()
        .filter(|(name, is_file)| *is_file && name != "README.md")
        .map(|(name, _)| name)
        .collect()
}

fn listed(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// Fails naming the files of `dir` that `names` leaves out and the names that
/// are not on disk; `what` says which folder and which list.
fn assert_lists_every_file(dir: &Path, names: &[&str], what: &str) {
    let expected = listed(names);
    let on_disk = files_in(dir);
    let missing: Vec<_> = on_disk.difference(&expected).collect();
    let stale: Vec<_> = expected.difference(&on_disk).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "{what}: files missing from the list: {missing:?}; listed but not on disk: {stale:?}"
    );
}

#[test]
fn every_fixture_is_in_the_list() {
    let mut names = common::FIXTURES.to_vec();
    names.push(common::NO_ISA_FIXTURE);
    assert_lists_every_file(
        &common::fixtures_dir(),
        &names,
        "tests/fixtures and common::FIXTURES",
    );
}

#[test]
fn every_837p_fixture_is_in_its_list() {
    let names = [common::FIXTURES_837P, common::FIXTURES_837P_FAULTS].concat();
    assert_lists_every_file(
        &common::fixtures_837p_dir(),
        &names,
        "tests/fixtures/837p and common::FIXTURES_837P with FIXTURES_837P_FAULTS",
    );
}

#[test]
fn every_guide_fixture_is_in_its_list() {
    assert_lists_every_file(
        &common::fixtures_dir().join("guides"),
        common::FIXTURES_GUIDES,
        "tests/fixtures/guides and common::FIXTURES_GUIDES",
    );
    let folders: BTreeSet<String> = entries_in(&common::fixtures_dir())
        .into_iter()
        .filter(|(_, is_file)| !is_file)
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        folders,
        listed(&["837p", "guides"]),
        "tests/fixtures holds a folder no list covers"
    );
}

#[test]
fn every_sample_is_in_the_list() {
    assert_lists_every_file(
        &common::samples_dir(),
        common::SAMPLES,
        "tests/samples and common::SAMPLES",
    );
}

/// The quoted names in the bench workload list.
fn bench_samples() -> Vec<String> {
    let source = include_str!("../benches/common/mod.rs");
    let start = source
        .find("pub const SAMPLES: &[&str] = &[")
        .expect("benches/common/mod.rs lists SAMPLES");
    let body = &source[start..];
    let body = &body[..body.find("];").expect("the SAMPLES list ends")];
    body.split('"')
        .skip(1)
        .step_by(2)
        .map(String::from)
        .collect()
}

/// The benches run the engine on the largest samples, so their list must be the
/// largest samples by size, not an arbitrary subset.
#[test]
fn the_bench_list_is_the_largest_samples() {
    let dir = common::samples_dir();
    let mut sizes: Vec<(u64, String)> = files_in(&dir)
        .into_iter()
        .map(|name| {
            let len = std::fs::metadata(dir.join(&name))
                .unwrap_or_else(|e| panic!("cannot stat {name}: {e}"))
                .len();
            (len, name)
        })
        .collect();
    sizes.sort_by(|a, b| b.cmp(a));
    let mut largest: Vec<String> = sizes.into_iter().take(3).map(|(_, name)| name).collect();
    largest.sort();
    let mut listed = bench_samples();
    listed.sort();
    assert_eq!(
        listed, largest,
        "benches/common SAMPLES must be the three largest files of tests/samples"
    );
}
