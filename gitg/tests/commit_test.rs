use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_add_commit_lifecycle() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    let status = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("init")
        .current_dir(repo_path)
        .status()
        .expect("Failed to execute gitg init");
    assert!(status.success());

    // 2. Add
    let file1_path = repo_path.join("file1.txt");
    fs::write(&file1_path, "hello").unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("add")
        .arg("file1.txt")
        .current_dir(repo_path)
        .status()
        .expect("Failed to execute gitg add");
    assert!(status.success());
    
    let index = fs::read_to_string(repo_path.join(".rvcs/index")).expect("Failed to read index");
    assert!(index.contains("file1.txt"));

    // 3. Commit
    let status = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("commit")
        .arg("-m")
        .arg("first")
        .current_dir(repo_path)
        .status()
        .expect("Failed to execute gitg commit");
    assert!(status.success());
    
    let head_content = fs::read_to_string(repo_path.join(".rvcs/HEAD")).expect("Failed to read HEAD");
    assert!(head_content.contains("refs/heads/main"));
    
    let ref_path = repo_path.join(".rvcs/refs/heads/main");
    assert!(ref_path.exists());
    let commit_hash = fs::read_to_string(ref_path).expect("Failed to read ref").trim().to_string();
    
    let commit_obj_path = repo_path.join(".rvcs/objects").join(&commit_hash);
    let commit_obj = fs::read_to_string(commit_obj_path).expect("Failed to read commit object");
    assert!(commit_obj.contains("tree"));
    assert!(commit_obj.contains("first"));

    // 4. Verify index is NOT cleared (it should match the new commit)
    let index_after = fs::read_to_string(repo_path.join(".rvcs/index")).expect("Failed to read index after commit");
    assert!(!index_after.trim().is_empty());
    assert!(index_after.contains("file1.txt"));
}
