use std::fs;
use std::process::Command;
use tempfile::tempdir;

fn gitg_cmd(dir: &std::path::Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gitg"));
    cmd.current_dir(dir);
    cmd
}

#[test]
fn test_revert_discard_changes() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    assert!(gitg_cmd(repo_path).arg("init").status().unwrap().success());

    // 2. Commit a file
    let file1_path = repo_path.join("file1.txt");
    fs::write(&file1_path, "original content").unwrap();
    assert!(gitg_cmd(repo_path).arg("add").arg("file1.txt").status().unwrap().success());
    assert!(gitg_cmd(repo_path).arg("commit").arg("-m").arg("first").status().unwrap().success());

    // 3. Modify the file
    fs::write(&file1_path, "modified content").unwrap();
    
    // 4. Revert
    assert!(gitg_cmd(repo_path).arg("revert").status().unwrap().success());

    // 5. Check content is back to original
    let content = fs::read_to_string(&file1_path).unwrap();
    assert_eq!(content, "original content");
}

#[test]
fn test_revert_to_id() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    assert!(gitg_cmd(repo_path).arg("init").status().unwrap().success());

    // 2. Commit V1
    let file1_path = repo_path.join("file1.txt");
    fs::write(&file1_path, "v1").unwrap();
    assert!(gitg_cmd(repo_path).arg("add").arg("file1.txt").status().unwrap().success());
    assert!(gitg_cmd(repo_path).arg("commit").arg("-m").arg("v1 commit").status().unwrap().success());
    
    let v1_id = fs::read_to_string(repo_path.join(".rvcs/refs/heads/main")).unwrap().trim().to_string();

    // 3. Commit V2
    fs::write(&file1_path, "v2").unwrap();
    assert!(gitg_cmd(repo_path).arg("add").arg("file1.txt").status().unwrap().success());
    assert!(gitg_cmd(repo_path).arg("commit").arg("-m").arg("v2 commit").status().unwrap().success());

    // 4. Revert to V1
    assert!(gitg_cmd(repo_path).arg("revert").arg(&v1_id).status().unwrap().success());

    // 5. Check content is V1
    let content = fs::read_to_string(&file1_path).unwrap();
    assert_eq!(content, "v1");
    
    // 6. Check HEAD is V1
    let head_id = fs::read_to_string(repo_path.join(".rvcs/refs/heads/main")).unwrap().trim().to_string();
    assert_eq!(head_id, v1_id);
}

#[test]
fn test_revert_preserves_untracked() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    assert!(gitg_cmd(repo_path).arg("init").status().unwrap().success());

    // 2. Commit a file
    let file1_path = repo_path.join("file1.txt");
    fs::write(&file1_path, "original content").unwrap();
    assert!(gitg_cmd(repo_path).arg("add").arg("file1.txt").status().unwrap().success());
    assert!(gitg_cmd(repo_path).arg("commit").arg("-m").arg("first").status().unwrap().success());

    // 3. Create untracked file
    let untracked_path = repo_path.join("untracked.txt");
    fs::write(&untracked_path, "untracked content").unwrap();
    
    // 4. Revert
    assert!(gitg_cmd(repo_path).arg("revert").status().unwrap().success());

    // 5. Check untracked file still exists
    assert!(untracked_path.exists());
    let content = fs::read_to_string(&untracked_path).unwrap();
    assert_eq!(content, "untracked content");
}
