# gitg status Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the `status` command to show staged, unstaged, and untracked changes using a three-way comparison and metadata cache.

**Architecture:** Update the index format to include `size` and `mtime`. Compare the HEAD tree, the Index, and the Working Directory. Use `walkdir` for scanning and `colored` for output.

**Tech Stack:** Rust (2024 Edition), `clap`, `colored`, `walkdir`, `blake3`.

---

### Task 1: Metadata Support & Dependencies

**Files:**
- Modify: `gitg/Cargo.toml`
- Modify: `gitg/src/repo.rs`
- Modify: `gitg/src/commands.rs`

- [ ] **Step 1: Add dependencies to Cargo.toml**

```toml
[dependencies]
# ... existing
colored = "2.1"
walkdir = "2.5"
```

- [ ] **Step 2: Update Repository and IndexEntry in repo.rs**

```rust
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone)]
pub struct IndexEntry {
    pub hash: String,
    pub size: u64,
    pub mtime: u64,
    pub path: String,
}

impl Repository {
    // Update to return metadata
    pub fn hash_and_store_blob(&self, path: &Path) -> io::Result<IndexEntry> {
        let metadata = fs::metadata(path)?;
        let content = fs::read(path)?;
        let hash = blake3::hash(&content).to_hex().to_string();
        let mtime = metadata.modified()?
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let object_path = self.objects_dir().join(&hash);
        if !object_path.exists() {
            fs::write(object_path, content)?;
        }

        Ok(IndexEntry {
            hash,
            size: metadata.len(),
            mtime,
            path: path.to_string_lossy().to_string(),
        })
    }
}
```

- [ ] **Step 3: Update `add` command to write new index format in commands.rs**

```rust
// In commands::add
let entry = repo.hash_and_store_blob(path)?;

let mut index_file = OpenOptions::new()
    .create(true)
    .append(true) // Note: Still appending for now, but format is updated
    .open(repo.index_path())?;

writeln!(index_file, "{} {} {} {}", entry.hash, entry.size, entry.mtime, entry.path)?;
```

- [ ] **Step 4: Verify build**

Run: `cd gitg; cargo build`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml src/repo.rs src/commands.rs
git commit -m "feat: add metadata support to index and repository"
```

---

### Task 2: State Collection Helpers

**Files:**
- Modify: `gitg/src/repo.rs`

- [ ] **Step 1: Add state collection methods to repo.rs**

```rust
use std::collections::HashMap;
use walkdir::WalkDir;

impl Repository {
    pub fn get_index_entries(&self) -> io::Result<HashMap<String, IndexEntry>> {
        let mut entries = HashMap::new();
        let path = self.index_path();
        if !path.exists() { return Ok(entries); }
        
        let content = fs::read_to_string(path)?;
        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                entries.insert(parts[3].to_string(), IndexEntry {
                    hash: parts[0].to_string(),
                    size: parts[1].parse().unwrap_or(0),
                    mtime: parts[2].parse().unwrap_or(0),
                    path: parts[3].to_string(),
                });
            }
        }
        Ok(entries)
    }

    pub fn get_head_tree(&self) -> io::Result<HashMap<String, String>> {
        let mut entries = HashMap::new();
        if let Some(commit_hash) = self.get_head_hash()? {
            let commit_content = self.read_object(&commit_hash)?;
            if let Some(tree_line) = commit_content.lines().find(|l| l.starts_with("tree ")) {
                let tree_hash = tree_line.trim_start_matches("tree ").trim();
                let tree_content = self.read_object(tree_hash)?;
                for line in tree_content.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() == 3 {
                        entries.insert(parts[2].to_string(), parts[1].to_string());
                    }
                }
            }
        }
        Ok(entries)
    }

    pub fn get_working_entries(&self) -> io::Result<HashMap<String, (u64, u64)>> {
        let mut entries = HashMap::new();
        for entry in WalkDir::new(&self.root)
            .into_iter()
            .filter_entry(|e| !e.file_name().to_str().map(|s| s == ".rvcs" || s == ".git").unwrap_or(false))
            .filter_map(|e| e.ok()) 
        {
            if entry.file_type().is_file() {
                let rel_path = entry.path().strip_prefix(&self.root).unwrap();
                let path_str = rel_path.to_string_lossy().to_string();
                let metadata = entry.metadata()?;
                let mtime = metadata.modified()?.duration_since(UNIX_EPOCH).unwrap().as_secs();
                entries.insert(path_str, (metadata.len(), mtime));
            }
        }
        Ok(entries)
    }
}
```

- [ ] **Step 2: Commit**

```bash
git add src/repo.rs
git commit -m "feat: add index, tree, and working dir collection helpers"
```

---

### Task 3: Implement `gitg status`

**Files:**
- Modify: `gitg/src/main.rs`
- Modify: `gitg/src/commands.rs`

- [ ] **Step 1: Register Status subcommand in main.rs**

```rust
#[derive(Subcommand)]
enum Commands {
    // ...
    /// Show the working tree status
    Status,
}

// In main match:
Commands::Status => {
    if let Err(e) = commands::status() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
```

- [ ] **Step 2: Implement status logic in commands.rs**

```rust
use colored::*;
use std::collections::HashSet;

pub fn status() -> io::Result<()> {
    let repo = Repository::find()?;
    let head_tree = repo.get_head_tree()?;
    let index_entries = repo.get_index_entries()?;
    let working_entries = repo.get_working_entries()?;

    let mut staged = Vec::new();
    let mut unstaged = Vec::new();
    let mut untracked = Vec::new();

    let all_paths: HashSet<_> = head_tree.keys()
        .chain(index_entries.keys())
        .chain(working_entries.keys())
        .collect();

    for path in all_paths {
        let in_head = head_tree.get(path);
        let in_index = index_entries.get(path);
        let in_working = working_entries.get(path);

        // Staged Changes
        match (in_head, in_index) {
            (Some(h), Some(i)) if h != &i.hash => staged.push(format!("modified: {}", path)),
            (None, Some(_)) => staged.push(format!("new file: {}", path)),
            (Some(_), None) => staged.push(format!("deleted:  {}", path)),
            _ => {}
        }

        // Unstaged Changes
        if let Some(idx) = in_index {
            if let Some((w_size, w_mtime)) = in_working {
                if w_size != &idx.size || w_mtime != &idx.mtime {
                    // Potential change, check hash
                    let content = fs::read(repo.root.join(path))?;
                    let current_hash = blake3::hash(&content).to_hex().to_string();
                    if current_hash != idx.hash {
                        unstaged.push(format!("modified: {}", path));
                    }
                }
            } else {
                unstaged.push(format!("deleted:  {}", path));
            }
        } else if in_working.is_some() && in_head.is_none() {
            untracked.push(path.to_string());
        }
    }

    // Display
    if !staged.is_empty() {
        println!("Changes to be committed:");
        for s in staged { println!("\t{}", s.green()); }
        println!();
    }
    if !unstaged.is_empty() {
        println!("Changes not staged for commit:");
        for u in unstaged { println!("\t{}", u.red()); }
        println!();
    }
    if !untracked.is_empty() {
        println!("Untracked files:");
        for t in untracked { println!("\t{}", t.red()); }
        println!();
    }
    
    if staged.is_empty() && unstaged.is_empty() && untracked.is_empty() {
        println!("nothing to commit, working tree clean");
    }

    Ok(())
}
```

- [ ] **Step 3: Verify build and manual test**

Run: `cd gitg; cargo build; cargo run -- status`
Expected: Correct categorization and colors.

- [ ] **Step 4: Commit**

```bash
git add src/main.rs src/commands.rs
git commit -m "feat: implement gitg status with three-way comparison"
```

---

### Task 4: Integration Testing

**Files:**
- Create: `gitg/tests/status_test.rs`

- [ ] **Step 1: Write status integration tests**

```rust
use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_status_categories() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // Init
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("init").current_dir(repo_path).output().unwrap();

    // 1. Untracked
    fs::write(repo_path.join("untracked.txt"), "new").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_gitg")).arg("status").current_dir(repo_path).output().unwrap();
    assert!(String::from_utf8_lossy(&output.stdout).contains("Untracked files"));

    // 2. Staged
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("untracked.txt").current_dir(repo_path).output().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_gitg")).arg("status").current_dir(repo_path).output().unwrap();
    assert!(String::from_utf8_lossy(&output.stdout).contains("Changes to be committed"));

    // 3. Unstaged
    fs::write(repo_path.join("untracked.txt"), "modified").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_gitg")).arg("status").current_dir(repo_path).output().unwrap();
    assert!(String::from_utf8_lossy(&output.stdout).contains("Changes not staged for commit"));
}
```

- [ ] **Step 2: Run all tests**

Run: `cd gitg; cargo test`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/status_test.rs
git commit -m "test: add integration tests for status command"
```
