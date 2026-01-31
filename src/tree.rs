use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct DirEntry {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub children: Vec<DirEntry>,
}

impl DirEntry {
    pub fn new(name: String, path: PathBuf) -> Self {
        Self {
            name,
            path,
            size: 0,
            children: Vec::new(),
        }
    }

    pub fn sort_children_by_size(&mut self) {
        self.children.sort_by(|a, b| b.size.cmp(&a.size));
        for child in &mut self.children {
            child.sort_children_by_size();
        }
    }

    pub fn sort_children_by_name(&mut self) {
        self.children.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        for child in &mut self.children {
            child.sort_children_by_name();
        }
    }
}

/// Build a tree from a flat list of (path, size) entries.
/// `root_path` is the scanned root directory.
pub fn build_tree(root_path: &Path, entries: HashMap<PathBuf, u64>) -> DirEntry {
    let root_name = root_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| root_path.to_string_lossy().to_string());

    let mut root = DirEntry::new(root_name, root_path.to_path_buf());

    // Collect and sort paths so parents are processed before children
    let mut paths: Vec<(PathBuf, u64)> = entries.into_iter().collect();
    paths.sort_by(|a, b| a.0.cmp(&b.0));

    for (path, size) in paths {
        insert_into_tree(&mut root, root_path, &path, size);
    }

    // Recompute sizes bottom-up (directories = sum of children + own files)
    recompute_sizes(&mut root);
    root
}

fn insert_into_tree(root: &mut DirEntry, root_path: &Path, path: &Path, size: u64) {
    let rel = match path.strip_prefix(root_path) {
        Ok(r) => r,
        Err(_) => return,
    };

    let components: Vec<&str> = rel
        .components()
        .map(|c| c.as_os_str().to_str().unwrap_or("?"))
        .collect();

    if components.is_empty() {
        root.size += size;
        return;
    }

    let mut current = root;
    for (i, comp) in components.iter().enumerate() {
        let is_last = i == components.len() - 1;

        let idx = current
            .children
            .iter()
            .position(|c| c.name == *comp);

        let idx = match idx {
            Some(idx) => idx,
            None => {
                let child_path = root_path.join(
                    components[..=i].iter().collect::<PathBuf>(),
                );
                let child = DirEntry::new(comp.to_string(), child_path);
                current.children.push(child);
                current.children.len() - 1
            }
        };

        if is_last {
            current.children[idx].size += size;
        } else {
            current = &mut current.children[idx];
        }
    }
}

fn recompute_sizes(entry: &mut DirEntry) {
    if entry.children.is_empty() {
        return;
    }

    for child in &mut entry.children {
        recompute_sizes(child);
    }

    let children_size: u64 = entry.children.iter().map(|c| c.size).sum();
    if children_size > entry.size {
        entry.size = children_size;
    }
}
