# gitg history Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the `history` command to display a chronological log of commits.

**Architecture:** Traverse the commit graph starting from `HEAD` by following `parent` pointers. Use the `Repository` abstraction to read objects.

**Tech Stack:** Rust (2024 Edition), `clap` (v4).

---

### Task 1: CLI & Repository Support

**Files:**
- Modify: `gitg/src/main.rs`
- Modify: `gitg/src/repo.rs`

- [ ] **Step 1: Add History subcommand to main.rs**

```rust
#[derive(Subcommand)]
enum Commands {
    // ...
    /// View the commit history
    History {
        /// Limit the number of commits shown
        #[arg(short = 'n', long)]
        limit: Option<usize>,
    },
}

// In main match:
Commands::History { limit } => {
    if let Err(e) = commands::history(limit) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
```

- [ ] **Step 2: Add object reading to Repository in repo.rs**

```rust
impl Repository {
    pub fn read_object(&self, hash: &str) -> io::Result<String> {
        let object_path = self.objects_dir().join(hash);
        fs::read_to_string(object_path)
    }
}
```

- [ ] **Step 3: Verify build**

Run: `cd gitg; cargo build`
Expected: PASS

- [ ] **Step 4: Commit**

```bash
git add src/main.rs src/repo.rs
git commit -m "feat: add history subcommand and object reading"
```

---

### Task 2: Implement History Logic

**Files:**
- Modify: `gitg/src/commands.rs`

- [ ] **Step 1: Implement history traversal in commands.rs**

```rust
pub fn history(limit: Option<usize>) -> io::Result<()> {
    let repo = Repository::find()?;
    let mut current_hash = repo.get_head_hash()?;
    let mut count = 0;

    while let Some(hash) = current_hash {
        if let Some(l) = limit {
            if count >= l { break; }
        }

        let content = repo.read_object(&hash)?;
        let mut lines = content.lines();
        
        let mut parent = None;
        let mut message = String::new();
        let mut in_message = false;

        for line in lines {
            if in_message {
                if !line.trim().is_empty() {
                    message = line.trim().to_string();
                    break;
                }
            } else if line.starts_with("parent ") {
                parent = Some(line.trim_start_matches("parent ").trim().to_string());
            } else if line.is_empty() {
                in_message = true;
            }
        }

        println!("{} {}", &hash[..7], message);
        
        current_hash = parent;
        count += 1;
    }

    Ok(())
}
```

- [ ] **Step 2: Verify manually**

Run: `cd gitg; cargo run -- history`
Expected: Shows recent commits in the project.

- [ ] **Step 3: Commit**

```bash
git add src/commands.rs
git commit -m "feat: implement history traversal logic"
```

---

### Task 3: Integration Testing

**Files:**
- Create: `gitg/tests/history_test.rs`

- [ ] **Step 1: Write history integration tests**

```rust
use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_history_multi_commit() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("init").current_dir(repo_path).output().unwrap();

    // 2. Commit 1
    fs::write(repo_path.join("f1.txt"), "1").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("f1.txt").current_dir(repo_path).output().unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("commit").arg("-m").arg("first").current_dir(repo_path).output().unwrap();

    // 3. Commit 2
    fs::write(repo_path.join("f1.txt"), "2").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("f1.txt").current_dir(repo_path).output().unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("commit").arg("-m").arg("second").current_dir(repo_path).output().unwrap();

    // 4. History
    let output = Command::new(env!("CARGO_BIN_EXE_gitg")).arg("history").current_dir(repo_path).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("second"));
    assert!(lines[1].contains("first"));
}

#[test]
fn test_history_limit() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("init").current_dir(repo_path).output().unwrap();
    
    for i in 0..5 {
        fs::write(repo_path.join("f.txt"), i.to_string()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("f.txt").current_dir(repo_path).output().unwrap();
        Command::new(env!("CARGO_BIN_EXE_gitg")).arg("commit").arg("-m").arg(format!("c{}", i)).current_dir(repo_path).output().unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_gitg")).arg("history").arg("-n").arg("3").current_dir(repo_path).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.lines().count(), 3);
}
```

- [ ] **Step 2: Run all tests**

Run: `cd gitg; cargo test`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/history_test.rs
git commit -m "test: add integration tests for history command"
```
