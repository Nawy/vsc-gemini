use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_revert_short_hash() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("init")
        .current_dir(repo_path)
        .status()
        .unwrap();

    // 2. Commit 1
    fs::write(repo_path.join("file1.txt"), "v1").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .args(["add", "file1.txt"])
        .current_dir(repo_path)
        .status()
        .unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .args(["commit", "--message", "c1"])
        .current_dir(repo_path)
        .status()
        .unwrap();

    // Get full hash and short hash
    let output = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("history")
        .current_dir(repo_path)
        .output()
        .unwrap();
    let history = String::from_utf8_lossy(&output.stdout);
    let short_hash = history.split_whitespace().next().unwrap();
    
    // 3. Commit 2
    fs::write(repo_path.join("file1.txt"), "v2").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .args(["add", "file1.txt"])
        .current_dir(repo_path)
        .status()
        .unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .args(["commit", "--message", "c2"])
        .current_dir(repo_path)
        .status()
        .unwrap();

    // 4. Revert using short hash
    let status = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .args(["revert", short_hash])
        .current_dir(repo_path)
        .status()
        .unwrap();
    assert!(status.success());

    // 5. Verify content
    let content = fs::read_to_string(repo_path.join("file1.txt")).unwrap();
    assert_eq!(content, "v1");
}
