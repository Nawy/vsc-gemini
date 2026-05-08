use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_init_creates_structure() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let output = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("init")
        .current_dir(root)
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Initialized empty gitg repository"));

    let rvcs_dir = root.join(".rvcs");
    assert!(rvcs_dir.exists());
    assert!(rvcs_dir.join("objects").exists());
    assert!(rvcs_dir.join("HEAD").exists());

    let head_content = fs::read_to_string(rvcs_dir.join("HEAD")).unwrap();
    assert_eq!(head_content, "ref: refs/heads/main\n");
}

#[test]
fn test_init_idempotency() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // First run
    let output1 = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("init")
        .current_dir(root)
        .output()
        .expect("Failed to execute command");
    assert!(output1.status.success());

    // Second run
    let output2 = Command::new(env!("CARGO_BIN_EXE_gitg"))
        .arg("init")
        .current_dir(root)
        .output()
        .expect("Failed to execute command");
    
    assert!(output2.status.success());
    let stdout = String::from_utf8_lossy(&output2.stdout);
    assert!(stdout.contains("already exists"));
}
