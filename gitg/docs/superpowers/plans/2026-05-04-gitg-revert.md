# gitg revert Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the `revert` command to restore the repository state, supporting both full rollback to a commit ID and discarding uncommitted local changes.

**Architecture:** Use a staging-based synchronization approach. Define the target state in the Index first, then synchronize the Working Directory by adding/updating target blobs and deleting files that were tracked but are no longer in the target state. Preserve untracked files.

**Tech Stack:** Rust (2024 Edition), `clap`.

---

### Task 1: Repository Enhancements

**Files:**
- Modify: `gitg/src/repo.rs`

- [ ] **Step 1: Implement tree entry extraction and index writing in repo.rs**

```rust
impl Repository {
    pub fn get_tree_entries(&self, tree_hash: &str) -> io::Result<HashMap<String, String>> {
        let mut tree_map = HashMap::new();
        let tree_content = self.read_object(tree_hash)?;
        for line in tree_content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 && parts[0] == "blob" {
                let blob_hash = parts[1].to_string();
                let path = parts[2..].join(" ");
                tree_map.insert(path, blob_hash);
            }
        }
        Ok(tree_map)
    }

    pub fn write_index(&self, entries: &HashMap<String, IndexEntry>) -> io::Result<()> {
        let mut content = String::new();
        let mut sorted_paths: Vec<_> = entries.keys().collect();
        sorted_paths.sort();
        
        for path in sorted_paths {
            let e = &entries[path];
            content.push_str(&format!("{} {} {} {}\n", e.hash, e.size, e.mtime, e.path));
        }
        fs::write(self.index_path(), content)
    }
}
```

- [ ] **Step 2: Verify build**

Run: `cd gitg; cargo build`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add src/repo.rs
git commit -m "feat: add tree extraction and index writing to Repository"
```

---

### Task 2: Implement `gitg revert`

**Files:**
- Modify: `gitg/src/main.rs`
- Modify: `gitg/src/commands.rs`

- [ ] **Step 1: Register Revert subcommand in main.rs**

```rust
#[derive(Subcommand)]
enum Commands {
    // ...
    /// Restore the repository to a previous state
    Revert {
        /// The commit ID to revert to (defaults to HEAD)
        commit_id: Option<String>,
    },
}

// In main match:
Commands::Revert { commit_id } => {
    let repo = Repository::find().expect("Not in a gitg repository");
    if let Err(e) = commands::revert(&repo, commit_id) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
```

- [ ] **Step 2: Implement revert logic in commands.rs**

```rust
pub fn revert(repo: &Repository, commit_id: Option<String>) -> io::Result<()> {
    // 1. Resolve Target Tree
    let target_commit_hash = match commit_id {
        Some(id) => id,
        None => repo.get_head_hash()?.ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "No HEAD commit found. Cannot revert an empty repository.")
        })?,
    };

    let commit_content = repo.read_object(&target_commit_hash)?;
    let tree_hash = commit_content.lines()
        .find(|l| l.starts_with("tree "))
        .map(|l| l["tree ".len()..].to_string())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid commit object: no tree hash found"))?;

    let target_tree = repo.get_tree_entries(&tree_hash)?;
    let current_index = repo.get_index_entries()?;

    // 2. Synchronize Working Directory
    // A. Add/Update target files
    for (path, hash) in &target_tree {
        let content = repo.read_object(hash)?;
        let full_path = repo.root.join(path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&full_path, content)?;
    }

    // B. Delete files that were tracked but are NOT in target tree
    for path in current_index.keys() {
        if !target_tree.contains_key(path) {
            let full_path = repo.root.join(path);
            if full_path.exists() {
                fs::remove_file(full_path)?;
            }
        }
    }

    // 3. Finalize State
    // A. Update HEAD if rollback
    if let Some(_) = commit_id {
        repo.update_head(&target_commit_hash)?;
    }

    // B. Re-build Index with new metadata
    let mut new_index = HashMap::new();
    for (path, hash) in target_tree {
        let entry = repo.hash_and_store_blob(&repo.root.join(&path))?;
        new_index.insert(path, entry);
    }
    repo.write_index(&new_index)?;

    println!("Successfully reverted to {}", &target_commit_hash[..7]);
    Ok(())
}
```

- [ ] **Step 3: Verify build and manual test**

Run: `cd gitg; cargo build; cargo run -- revert`
Expected: Local changes discarded, index updated.

- [ ] **Step 4: Commit**

```bash
git add src/main.rs src/commands.rs
git commit -m "feat: implement gitg revert with atomic synchronization"
```

---

### Task 3: Integration Testing

**Files:**
- Create: `gitg/tests/revert_test.rs`

- [ ] **Step 1: Write revert integration tests**

```rust
use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_revert_discard_changes() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("init").current_dir(repo_path).output().unwrap();
    
    fs::write(repo_path.join("file1.txt"), "original").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("file1.txt").current_dir(repo_path).output().unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("commit").arg("-m").arg("first").current_dir(repo_path).output().unwrap();

    // Modify file
    fs::write(repo_path.join("file1.txt"), "modified").unwrap();
    
    // Revert (Discard)
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("revert").current_dir(repo_path).output().unwrap();
    
    let content = fs::read_to_string(repo_path.join("file1.txt")).unwrap();
    assert_eq!(content, "original");
}

#[test]
fn test_revert_to_id() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("init").current_dir(repo_path).output().unwrap();
    
    // Commit 1
    fs::write(repo_path.join("file1.txt"), "v1").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("file1.txt").current_dir(repo_path).output().unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("commit").arg("-m").arg("c1").current_dir(repo_path).output().unwrap();
    
    let head1 = fs::read_to_string(repo_path.join(".rvcs/refs/heads/main")).unwrap().trim().to_string();

    // Commit 2
    fs::write(repo_path.join("file1.txt"), "v2").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("file1.txt").current_dir(repo_path).output().unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("commit").arg("-m").arg("c2").current_dir(repo_path).output().unwrap();

    // Revert to Commit 1
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("revert").arg(&head1).current_dir(repo_path).output().unwrap();
    
    let content = fs::read_to_string(repo_path.join("file1.txt")).unwrap();
    assert_eq!(content, "v1");
    
    let current_head = fs::read_to_string(repo_path.join(".rvcs/refs/heads/main")).unwrap().trim().to_string();
    assert_eq!(current_head, head1);
}

#[test]
fn test_revert_preserves_untracked() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("init").current_dir(repo_path).output().unwrap();
    
    fs::write(repo_path.join("tracked.txt"), "original").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("tracked.txt").current_dir(repo_path).output().unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("commit").arg("-m").arg("first").current_dir(repo_path).output().unwrap();

    // Create untracked file
    fs::write(repo_path.join("untracked.txt"), "dont touch me").unwrap();
    
    // Revert
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("revert").current_dir(repo_path).output().unwrap();
    
    assert!(repo_path.join("untracked.txt").exists());
}
```

- [ ] **Step 2: Run all tests**

Run: `cd gitg; cargo test`
Expected: All tests (init, add, commit, history, status, revert) PASS.

- [ ] **Step 3: Commit**

```bash
git add tests/revert_test.rs
git commit -m "test: add integration tests for revert command"
```
