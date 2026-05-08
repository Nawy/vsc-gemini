use gitg::commands;
use gitg::repo::Repository;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_status_empty_repo() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    commands::init(repo_path).unwrap();

    // Should be clean
    let repo = Repository::find_from(repo_path).unwrap();
    let head_tree = repo.get_head_tree().unwrap();
    let index_entries = repo.get_index_entries().unwrap();
    let working_entries = repo.get_working_entries().unwrap();

    assert!(head_tree.is_empty());
    assert!(index_entries.is_empty());
    assert!(working_entries.is_empty());
}

#[test]
fn test_status_untracked_file() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    commands::init(repo_path).unwrap();
    fs::write(repo_path.join("test.txt"), "hello").unwrap();

    let repo = Repository::find_from(repo_path).unwrap();
    let working_entries = repo.get_working_entries().unwrap();
    assert!(working_entries.contains_key("test.txt"));

    let index_entries = repo.get_index_entries().unwrap();
    assert!(!index_entries.contains_key("test.txt"));
}

#[test]
fn test_status_staged_file() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    commands::init(repo_path).unwrap();
    let file_path = repo_path.join("test.txt");
    fs::write(&file_path, "hello").unwrap();

    let repo = Repository::find_from(repo_path).unwrap();
    // We need to use paths relative to the current dir if we use the CLI or commands directly
    // But since we are calling commands::add, it expects paths relative to the process CWD
    // This is still a bit tricky if we don't change CWD.

    // Let's change CWD for this test but wrap it to be careful, or better, 
    // update commands::add to take paths relative to something.
    
    // Actually, if we use tempdir and stay in CWD, we can pass absolute paths to add.
    let paths = vec![file_path.to_str().unwrap().to_string()];
    commands::add(&repo, paths).unwrap();

    let index_entries = repo.get_index_entries().unwrap();
    // The index stores the path as passed to add.
    assert!(index_entries.values().any(|e| e.path.contains("test.txt")));

    let head_tree = repo.get_head_tree().unwrap();
    assert!(head_tree.is_empty());
}
