# gitg add & commit Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the `add` command for staging and the `commit` command for snapshotting changes using BLAKE3 hashing and a tree-based object model.

**Architecture:** Introduce a `Repository` abstraction to manage the `.rvcs` directory and objects. Use BLAKE3 for content-addressable storage. Implement a simple text-based index for staging.

**Tech Stack:** Rust (2024 Edition), `clap` (v4), `blake3`, `chrono`.

---

### Task 1: Dependencies & Repository Abstraction

**Files:**
- Modify: `gitg/Cargo.toml`
- Create: `gitg/src/repo.rs`
- Modify: `gitg/src/main.rs`

- [ ] **Step 1: Add dependencies to Cargo.toml**

```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
blake3 = "1.5"
chrono = "0.4"
```

- [ ] **Step 2: Implement Repository discovery and base structure in repo.rs**

```rust
use std::path::{Path, PathBuf};
use std::{fs, io, env};

pub struct Repository {
    pub root: PathBuf,
    pub rvcs_dir: PathBuf,
}

impl Repository {
    pub fn find() -> io::Result<Self> {
        let current_dir = env::current_dir()?;
        let mut path: &Path = &current_dir;

        loop {
            let rvcs_dir = path.join(".rvcs");
            if rvcs_dir.is_dir() {
                return Ok(Repository {
                    root: path.to_path_buf(),
                    rvcs_dir,
                });
            }
            path = path.parent().ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "Not a gitg repository (or any parent up to mount point)")
            })?;
        }
    }

    pub fn objects_dir(&self) -> PathBuf {
        self.rvcs_dir.join("objects")
    }

    pub fn index_path(&self) -> PathBuf {
        self.rvcs_dir.join("index")
    }
}
```

- [ ] **Step 3: Register repo module in main.rs**

```rust
mod commands;
mod repo;
```

- [ ] **Step 4: Verify build**

Run: `cd gitg; cargo build`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml src/repo.rs src/main.rs
git commit -m "refactor: add Repository abstraction and discovery"
```

---

### Task 2: Implement `gitg add`

**Files:**
- Modify: `gitg/src/main.rs`
- Modify: `gitg/src/commands.rs`
- Modify: `gitg/src/repo.rs`

- [ ] **Step 1: Update main.rs with Add subcommand**

```rust
#[derive(Subcommand)]
enum Commands {
    /// Initialize a new gitg repository
    Init,
    /// Add file contents to the staging area
    Add {
        /// Files to add
        paths: Vec<String>,
    },
}

// In main match:
Commands::Add { paths } => {
    if let Err(e) = commands::add(paths) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
```

- [ ] **Step 2: Add hashing and blob storage to Repository in repo.rs**

```rust
impl Repository {
    pub fn hash_and_store_blob(&self, path: &Path) -> io::Result<String> {
        let content = fs::read(path)?;
        let hash = blake3::hash(&content).to_hex().to_string();
        let object_path = self.objects_dir().join(&hash);
        
        if !object_path.exists() {
            fs::write(object_path, content)?;
        }
        Ok(hash)
    }
}
```

- [ ] **Step 3: Implement add logic in commands.rs**

```rust
use crate::repo::Repository;
use std::fs::{OpenOptions};
use std::io::{self, Write};
use std::path::Path;

pub fn add(paths: Vec<String>) -> io::Result<()> {
    let repo = Repository::find()?;
    
    for path_str in paths {
        let path = Path::new(&path_str);
        if !path.exists() {
            return Err(io::Error::new(io::ErrorKind::NotFound, format!("File not found: {}", path_str)));
        }
        
        let hash = repo.hash_and_store_blob(path)?;
        
        // Simple index update: [hash] [path]
        // Note: For now, we append. Real implementation should update existing paths.
        let mut index_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(repo.index_path())?;
            
        writeln!(index_file, "{} {}", hash, path_str)?;
    }
    
    Ok(())
}
```

- [ ] **Step 4: Verify manually**

Run: `echo "hello" > test.txt; cd gitg; cargo run -- add ../test.txt`
Expected: `.rvcs/index` contains hash and path. `.rvcs/objects/[hash]` exists.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs src/commands.rs src/repo.rs
git commit -m "feat: implement gitg add with BLAKE3 hashing"
```

---

### Task 3: Implement `gitg commit`

**Files:**
- Modify: `gitg/src/main.rs`
- Modify: `gitg/src/commands.rs`
- Modify: `gitg/src/repo.rs`

- [ ] **Step 1: Update main.rs with Commit subcommand**

```rust
#[derive(Subcommand)]
enum Commands {
    // ...
    /// Record changes to the repository
    Commit {
        /// The commit message
        #[arg(short, long)]
        message: String,
    },
}

// In main match:
Commands::Commit { message } => {
    if let Err(e) = commands::commit(message) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
```

- [ ] **Step 2: Implement Tree and Commit object creation in repo.rs**

```rust
use chrono::Local;

impl Repository {
    pub fn store_object(&self, content: &str) -> io::Result<String> {
        let hash = blake3::hash(content.as_bytes()).to_hex().to_string();
        let object_path = self.objects_dir().join(&hash);
        fs::write(object_path, content)?;
        Ok(hash)
    }

    pub fn get_head_hash(&self) -> io::Result<Option<String>> {
        let head_path = self.rvcs_dir.join("HEAD");
        if !head_path.exists() { return Ok(None); }
        let content = fs::read_to_string(head_path)?;
        if content.starts_with("ref: ") {
            let ref_path = self.rvcs_dir.join(content.trim_start_matches("ref: ").trim());
            if ref_path.exists() {
                return Ok(Some(fs::read_to_string(ref_path)?.trim().to_string()));
            }
        }
        Ok(None)
    }

    pub fn update_head(&self, commit_hash: &String) -> io::Result<()> {
        let head_path = self.rvcs_dir.join("HEAD");
        let content = fs::read_to_string(&head_path)?;
        if content.starts_with("ref: ") {
            let ref_relative_path = content.trim_start_matches("ref: ").trim();
            let ref_path = self.rvcs_dir.join(ref_relative_path);
            if let Some(parent) = ref_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(ref_path, commit_hash)?;
        } else {
            fs::write(head_path, commit_hash)?;
        }
        Ok(())
    }
}
```

- [ ] **Step 3: Implement commit logic in commands.rs**

```rust
pub fn commit(message: String) -> io::Result<()> {
    let repo = Repository::find()?;
    let index_content = fs::read_to_string(repo.index_path())?;
    
    // 1. Create Tree
    let mut tree_content = String::new();
    for line in index_content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() == 2 {
            tree_content.push_str(&format!("blob {} {}\n", parts[0], parts[1]));
        }
    }
    let tree_hash = repo.store_object(&tree_content)?;
    
    // 2. Create Commit
    let mut commit_content = format!("tree {}\n", tree_hash);
    if let Some(parent_hash) = repo.get_head_hash()? {
        commit_content.push_str(&format!("parent {}\n", parent_hash));
    }
    commit_content.push_str(&format!("author Anonymous\n"));
    commit_content.push_str(&format!("date {}\n\n", chrono::Local::now()));
    commit_content.push_str(&message);
    commit_content.push('\n');
    
    let commit_hash = repo.store_object(&commit_content)?;
    
    // 3. Update Ref
    repo.update_head(&commit_hash)?;
    
    // 4. Clear index
    fs::write(repo.index_path(), "")?;
    
    println!("[main {}] {}", &commit_hash[..7], message);
    Ok(())
}
```

- [ ] **Step 4: Verify manually**

Run: `cd gitg; cargo run -- commit -m "Initial commit"`
Expected: `HEAD` updated, `index` cleared, commit object created in `objects/`.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs src/commands.rs src/repo.rs
git commit -m "feat: implement gitg commit with tree-based model"
```

---

### Task 4: Integration Testing

**Files:**
- Create: `gitg/tests/commit_test.rs`

- [ ] **Step 1: Write full lifecycle integration test**

```rust
use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_add_commit_lifecycle() {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();

    // 1. Init
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("init").current_dir(repo_path).output().unwrap();

    // 2. Add
    fs::write(repo_path.join("file1.txt"), "hello").unwrap();
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("add").arg("file1.txt").current_dir(repo_path).output().unwrap();
    
    let index = fs::read_to_string(repo_path.join(".rvcs/index")).unwrap();
    assert!(index.contains("file1.txt"));

    // 3. Commit
    Command::new(env!("CARGO_BIN_EXE_gitg")).arg("commit").arg("-m").arg("first").current_dir(repo_path).output().unwrap();
    
    let head_content = fs::read_to_string(repo_path.join(".rvcs/HEAD")).unwrap();
    assert!(head_content.contains("refs/heads/main"));
    
    let ref_path = repo_path.join(".rvcs/refs/heads/main");
    assert!(ref_path.exists());
    let commit_hash = fs::read_to_string(ref_path).unwrap();
    
    let commit_obj = fs::read_to_string(repo_path.join(".rvcs/objects").join(&commit_hash)).unwrap();
    assert!(commit_obj.contains("tree"));
    assert!(commit_obj.contains("first"));
}
```

- [ ] **Step 2: Run all tests**

Run: `cd gitg; cargo test`
Expected: All tests (init and commit) PASS.

- [ ] **Step 3: Commit**

```bash
git add tests/commit_test.rs
git commit -m "test: add integration test for add/commit lifecycle"
```
