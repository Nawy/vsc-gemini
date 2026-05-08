use crate::repo::Repository;
use colored::Colorize;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

pub fn init(path: &Path) -> io::Result<()> {
    let rvcs_dir = path.join(".rvcs");

    if rvcs_dir.exists() {
        println!(
            "gitg repository already exists in {}/",
            rvcs_dir.display()
        );
        return Ok(());
    }

    let objects_dir = rvcs_dir.join("objects");
    fs::create_dir_all(&objects_dir)?;

    let head_path = rvcs_dir.join("HEAD");
    fs::write(head_path, "ref: refs/heads/main\n")?;

    println!(
        "Initialized empty gitg repository in {}/",
        rvcs_dir.display()
    );

    Ok(())
}

pub fn add(repo: &Repository, paths: Vec<String>) -> io::Result<()> {
    let mut entries = repo.get_index_entries()?;

    for path_str in paths {
        let path = Path::new(&path_str);
        if !path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("File not found: {}", path_str),
            ));
        }

        let entry = repo.hash_and_store_blob(path)?;
        entries.insert(entry.path.clone(), entry);
    }

    repo.write_index(&entries)?;

    Ok(())
}

pub fn commit(repo: &Repository, message: String) -> io::Result<()> {
    let index_content = fs::read_to_string(repo.index_path())?;

    // 1. Create Tree
    let mut tree_content = String::new();
    for line in index_content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 4 {
            let hash = parts[0];
            let path = parts[3..].join(" ");
            tree_content.push_str(&format!("blob {} {}\n", hash, path));
        }
    }
    let tree_hash = repo.store_object(&tree_content)?;

    // 2. Create Commit
    let mut commit_content = format!("tree {}\n", tree_hash);
    if let Some(parent_hash) = repo.get_head_hash()? {
        commit_content.push_str(&format!("parent {}\n", parent_hash));
    }
    commit_content.push_str("author Anonymous\n");
    commit_content.push_str(&format!("date {}\n\n", chrono::Local::now()));
    commit_content.push_str(&message);
    commit_content.push('\n');

    let commit_hash = repo.store_object(&commit_content)?;

    // 3. Update Ref
    repo.update_head(&commit_hash)?;

    println!("[main {}] {}", &commit_hash[..7], message);
    Ok(())
}

pub fn history(repo: &Repository, limit: Option<usize>) -> io::Result<()> {
    let mut current_hash = repo.get_head_hash()?;
    let mut count = 0;

    while let Some(hash) = current_hash {
        if let Some(l) = limit {
            if count >= l {
                break;
            }
        }

        let content = repo.read_object(&hash)?;
        let mut parent_hash = None;
        let mut message = String::new();
        let mut in_message = false;

        for line in content.lines() {
            if in_message {
                if message.is_empty() {
                    message = line.to_string();
                }
            } else if line.is_empty() {
                in_message = true;
            } else if line.starts_with("parent ") {
                parent_hash = Some(line["parent ".len()..].to_string());
            }
        }

        println!("{} {}", &hash[..7], message);

        current_hash = parent_hash;
        count += 1;
    }

    Ok(())
}

pub fn status(repo: &Repository) -> io::Result<()> {
    let head_tree = repo.get_head_tree()?;
    let index_entries = repo.get_index_entries()?;
    let working_entries = repo.get_working_entries()?;

    let mut all_paths: HashSet<String> = HashSet::new();
    for path in head_tree.keys() {
        all_paths.insert(path.clone());
    }
    for path in index_entries.keys() {
        all_paths.insert(path.clone());
    }
    for path in working_entries.keys() {
        all_paths.insert(path.clone());
    }

    let mut staged_changes = Vec::new();
    let mut unstaged_changes = Vec::new();
    let mut untracked_files = Vec::new();

    let mut sorted_paths: Vec<_> = all_paths.into_iter().collect();
    sorted_paths.sort();

    for path in sorted_paths {
        let head_hash = head_tree.get(&path);
        let index_entry = index_entries.get(&path);
        let working_entry = working_entries.get(&path);

        // Check Staged Changes (Index vs HEAD)
        match (head_hash, index_entry) {
            (None, Some(_)) => staged_changes.push(format!("new file:   {}", path)),
            (Some(h), Some(i)) if h != &i.hash => {
                staged_changes.push(format!("modified:   {}", path))
            }
            (Some(_), None) => staged_changes.push(format!("deleted:    {}", path)),
            _ => {}
        }

        // Check Unstaged Changes (Working vs Index)
        match (index_entry, working_entry) {
            (Some(i), Some((size, mtime))) => {
                if i.size != *size || i.mtime != *mtime {
                    // Potential change, re-hash to be sure
                    let full_path = repo.root.join(&path);
                    if let Ok(content) = fs::read(full_path) {
                        let current_hash = blake3::hash(&content).to_hex().to_string();
                        if current_hash != i.hash {
                            unstaged_changes.push(format!("modified:   {}", path));
                        }
                    }
                }
            }
            (Some(_), None) => {
                // If it's in index but not in working, it's deleted
                if head_hash.is_some() {
                    unstaged_changes.push(format!("deleted:    {}", path));
                }
            }
            (None, Some(_)) => {
                // Not in index, but in working
                if head_hash.is_none() {
                    untracked_files.push(path);
                }
            }
            _ => {}
        }
    }

    println!("On branch main\n");

    if !staged_changes.is_empty() {
        println!("Changes to be committed:");
        println!("  (use \"gitg commit\" to commit)");
        for change in &staged_changes {
            println!("\t{}", change.green());
        }
        println!();
    }

    if !unstaged_changes.is_empty() {
        println!("Changes not staged for commit:");
        println!("  (use \"gitg add <file>...\" to update what will be committed)");
        for change in &unstaged_changes {
            println!("\t{}", change.red());
        }
        println!();
    }

    if !untracked_files.is_empty() {
        println!("Untracked files:");
        println!("  (use \"gitg add <file>...\" to include in what will be committed)");
        for file in &untracked_files {
            println!("\t{}", file.red());
        }
        println!();
    }

    if staged_changes.is_empty()
        && unstaged_changes.is_empty()
        && untracked_files.is_empty()
    {
        println!("nothing to commit, working tree clean");
    }

    Ok(())
}

pub fn revert(repo: &Repository, commit_id: Option<String>) -> io::Result<()> {
    let target_hash = match commit_id {
        Some(id) => repo.resolve_hash(&id)?,
        None => repo.get_head_hash()?.ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "No HEAD commit found")
        })?,
    };

    // 1. Get the tree from the target commit
    let commit_content = repo.read_object(&target_hash)?;
    let mut tree_hash = None;
    for line in commit_content.lines() {
        if line.starts_with("tree ") {
            tree_hash = Some(line["tree ".len()..].to_string());
            break;
        }
    }

    let tree_hash = tree_hash.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Invalid commit object: tree not found")
    })?;

    let target_tree = repo.get_tree_entries(&tree_hash)?;


    // 2. Synchronize working directory
    let current_index = repo.get_index_entries()?;
    let head_tree = repo.get_head_tree()?;

    // Track which files are in the target tree to update the index later
    let mut new_index_entries = std::collections::HashMap::new();

    // Files to keep/update
    for (path, blob_hash) in &target_tree {
        let blob_content = fs::read(repo.objects_dir().join(blob_hash))?;
        let full_path = repo.root.join(path);

        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(&full_path, blob_content)?;

        // Update index entry
        let metadata = fs::metadata(&full_path)?;
        new_index_entries.insert(
            path.clone(),
            crate::repo::IndexEntry {
                hash: blob_hash.clone(),
                size: metadata.len(),
                mtime: metadata
                    .modified()?
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                path: path.clone(),
            },
        );
    }

    // Files to delete (in HEAD or index but NOT in target tree)
    let mut all_tracked: HashSet<String> = HashSet::new();
    for path in head_tree.keys() {
        all_tracked.insert(path.clone());
    }
    for path in current_index.keys() {
        all_tracked.insert(path.clone());
    }

    for path in all_tracked {
        if !target_tree.contains_key(&path) {
            let full_path = repo.root.join(&path);
            if full_path.exists() {
                fs::remove_file(full_path)?;
            }
        }
    }

    // 3. Update index
    repo.write_index(&new_index_entries)?;

    // 4. Update HEAD if it's a rollback
    repo.update_head(&target_hash)?;

    println!("Reverted to commit {}", &target_hash[..7]);

    Ok(())
}
