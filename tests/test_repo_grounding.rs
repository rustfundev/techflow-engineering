/// Unit tests: repository grounding extraction (T018).
use std::io::Write;
use techflow_simulator::repo::{grounding::extract_grounding_refs, scanner::scan_repository};
use tempfile::tempdir;

fn setup_repo_with_file(
    filename: &str,
) -> (
    tempfile::TempDir,
    techflow_simulator::repo::scanner::RepositoryWorkspace,
) {
    let dir = tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    let mut f = std::fs::File::create(dir.path().join(format!("src/{}", filename))).unwrap();
    writeln!(f, "pub fn verify() {{}}").unwrap();
    let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
    writeln!(cargo, "[package]\nname=\"t\"\nversion=\"0.1.0\"").unwrap();
    let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
    (dir, ws)
}

#[test]
fn finds_ref_when_full_path_mentioned() {
    let (_dir, ws) = setup_repo_with_file("auth.rs");
    let refs = extract_grounding_refs("The auth logic is in src/auth.rs line 42.", &ws);
    assert!(!refs.is_empty());
}

#[test]
fn finds_ref_when_filename_mentioned() {
    let (_dir, ws) = setup_repo_with_file("session.rs");
    let refs = extract_grounding_refs("session.rs handles the lifecycle.", &ws);
    assert!(!refs.is_empty());
}

#[test]
fn returns_empty_for_unrelated_text() {
    let (_dir, ws) = setup_repo_with_file("main.rs");
    let refs = extract_grounding_refs("Generally speaking this is fine.", &ws);
    assert!(refs.is_empty());
}
