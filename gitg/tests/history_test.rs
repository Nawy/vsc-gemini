use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_history_multi_commit() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    let status = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("init")
        .current_dir(repo_path)
        .status()
        .expect("Failed to execute gitg init");
    assert!(status.success());

    // 2. First commit
    fs::write(repo_path.join("file1.txt"), "hello").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("add")
        .arg("file1.txt")
        .current_dir(repo_path)
        .status()
        .unwrap();
    
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("commit")
        .arg("-m")
        .arg("first")
        .current_dir(repo_path)
        .status()
        .unwrap();

    // 3. Second commit
    fs::write(repo_path.join("file2.txt"), "world").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("add")
        .arg("file2.txt")
        .current_dir(repo_path)
        .status()
        .unwrap();
    
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("commit")
        .arg("-m")
        .arg("second")
        .current_dir(repo_path)
        .status()
        .unwrap();

    // 4. Check history
    let output = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("history")
        .current_dir(repo_path)
        .output()
        .expect("Failed to execute gitg history");
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = stdout.trim().lines().collect();
    
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("second"));
    assert!(lines[1].contains("first"));
}

#[test]
fn test_history_limit() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("init")
        .current_dir(repo_path)
        .status()
        .unwrap();

    // 2. Create 5 commits
    for i in 1..=5 {
        let filename = format!("file{}.txt", i);
        fs::write(repo_path.join(&filename), "content").unwrap();
        Command::new(env!("CARGO_BIN_EXE_gitg"))
            .arg("add")
            .arg(&filename)
            .current_dir(repo_path)
            .status()
            .unwrap();
        
        Command::new(env!("CARGO_BIN_EXE_gitg"))
            .arg("commit")
            .arg("-m")
            .arg(format!("commit {}", i))
            .current_dir(repo_path)
            .status()
            .unwrap();
    }

    // 3. Check history with limit 3
    let output = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("history")
        .arg("-n")
        .arg("3")
        .current_dir(repo_path)
        .output()
        .expect("Failed to execute gitg history -n 3");
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = stdout.trim().lines().collect();
    
    assert_eq!(lines.len(), 3);
    assert!(lines[0].contains("commit 5"));
    assert!(lines[1].contains("commit 4"));
    assert!(lines[2].contains("commit 3"));
}
