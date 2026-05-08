use std::path::{Path, PathBuf};
use std::{fs, io, env};
use std::time::UNIX_EPOCH;
use std::collections::HashMap;
use walkdir::WalkDir;

pub struct IndexEntry {
    pub hash: String,
    pub size: u64,
    pub mtime: u64,
    pub path: String,
}

pub struct Repository {
    pub root: PathBuf,
    pub rvcs_dir: PathBuf,
}

impl Repository {
    pub fn find() -> io::Result<Self> {
        let current_dir = env::current_dir()?;
        Self::find_from(&current_dir)
    }

    pub fn find_from(start_path: &Path) -> io::Result<Self> {
        let mut path = start_path;
        loop {
            let rvcs_dir = path.join(".rvcs");
            if rvcs_dir.is_dir() {
                return Ok(Repository {
                    root: path.to_path_buf(),
                    rvcs_dir,
                });
            }
            path = path.parent().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!(
                        "Not a gitg repository: .rvcs not found in {} or any parent",
                        start_path.display()
                    ),
                )
            })?;
        }
    }

    pub fn objects_dir(&self) -> PathBuf {
        self.rvcs_dir.join("objects")
    }

    pub fn resolve_hash(&self, short_hash: &str) -> io::Result<String> {
        if short_hash.len() == 64 {
            return Ok(short_hash.to_string());
        }

        let mut matches = Vec::new();
        let objects_dir = self.objects_dir();
        if !objects_dir.exists() {
            return Ok(short_hash.to_string());
        }

        for entry in fs::read_dir(objects_dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(short_hash) {
                matches.push(name);
            }
        }

        match matches.len() {
            0 => Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("No object found starting with {}", short_hash),
            )),
            1 => Ok(matches[0].clone()),
            _ => Err(io::Error::new(
                io::ErrorKind::Other,
                format!(
                    "Ambiguous hash {}: {} matches found",
                    short_hash,
                    matches.len()
                ),
            )),
        }
    }

    pub fn read_object(&self, hash: &str) -> io::Result<String> {
        let object_path = self.objects_dir().join(hash);
        fs::read_to_string(object_path)
    }

    pub fn index_path(&self) -> PathBuf {
        self.rvcs_dir.join("index")
    }

    pub fn hash_and_store_blob(&self, path: &Path) -> io::Result<IndexEntry> {
        let content = fs::read(path)?;
        let metadata = fs::metadata(path)?;
        let size = metadata.len();
        let mtime = metadata.modified()?
            .duration_since(UNIX_EPOCH)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
            .as_secs();

        let hash = blake3::hash(&content).to_hex().to_string();
        let object_path = self.objects_dir().join(&hash);

        if !object_path.exists() {
            fs::write(object_path, content)?;
        }

        Ok(IndexEntry {
            hash,
            size,
            mtime,
            path: path.to_string_lossy().into_owned(),
        })
    }

    pub fn store_object(&self, content: &str) -> io::Result<String> {
        let hash = blake3::hash(content.as_bytes()).to_hex().to_string();
        let object_path = self.objects_dir().join(&hash);
        fs::write(object_path, content)?;
        Ok(hash)
    }

    pub fn get_head_hash(&self) -> io::Result<Option<String>> {
        let head_path = self.rvcs_dir.join("HEAD");
        if !head_path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(head_path)?;
        if content.starts_with("ref: ") {
            let ref_path = self.rvcs_dir
                .join(content.trim_start_matches("ref: ").trim());
            if ref_path.exists() {
                return Ok(Some(fs::read_to_string(ref_path)?.trim().to_string()));
            }
        } else if !content.trim().is_empty() {
            return Ok(Some(content.trim().to_string()));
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

    pub fn get_index_entries(&self) -> io::Result<HashMap<String, IndexEntry>> {
        let mut entries = HashMap::new();
        let index_path = self.index_path();
        if !index_path.exists() {
            return Ok(entries);
        }

        let content = fs::read_to_string(index_path)?;
        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                let hash = parts[0].to_string();
                let size = parts[1].parse().unwrap_or(0);
                let mtime = parts[2].parse().unwrap_or(0);
                let path = parts[3..].join(" ");
                entries.insert(path.clone(), IndexEntry {
                    hash,
                    size,
                    mtime,
                    path,
                });
            }
        }
        Ok(entries)
    }

    pub fn write_index(&self, entries: &HashMap<String, IndexEntry>) -> io::Result<()> {
        let mut paths: Vec<&String> = entries.keys().collect();
        paths.sort();

        let mut content = String::new();
        for path in paths {
            let entry = entries.get(path).unwrap();
            content.push_str(&format!(
                "{} {} {} {}\n",
                entry.hash, entry.size, entry.mtime, entry.path
            ));
        }

        fs::write(self.index_path(), content)
    }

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

    pub fn get_head_tree(&self) -> io::Result<HashMap<String, String>> {
        let head_hash = match self.get_head_hash()? {
            Some(hash) => hash,
            None => return Ok(HashMap::new()),
        };

        let commit_content = self.read_object(&head_hash)?;
        let mut tree_hash = None;
        for line in commit_content.lines() {
            if line.starts_with("tree ") {
                tree_hash = Some(line["tree ".len()..].to_string());
                break;
            }
        }

        if let Some(hash) = tree_hash {
            self.get_tree_entries(&hash)
        } else {
            Ok(HashMap::new())
        }
    }

    pub fn get_working_entries(&self) -> io::Result<HashMap<String, (u64, u64)>> {
        let mut entries = HashMap::new();
        for entry in WalkDir::new(&self.root)
            .into_iter()
            .filter_entry(|e| {
                let name = e.file_name().to_string_lossy();
                name != ".rvcs" && name != ".git"
            })
        {
            let entry = entry.map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
            if entry.file_type().is_file() {
                let path = entry.path().strip_prefix(&self.root).unwrap();
                let path_str = path.to_string_lossy().into_owned();
                
                if path_str.is_empty() {
                    continue;
                }

                let metadata = entry.metadata().map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
                let size = metadata.len();
                let mtime = metadata.modified()?
                    .duration_since(UNIX_EPOCH)
                    .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
                    .as_secs();
                
                entries.insert(path_str, (size, mtime));
            }
        }
        Ok(entries)
    }
}

