use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub struct Migrator {
    pub dir: String,
    pub applied: HashSet<String>,
}

impl Migrator {
    pub fn new(dir: &str) -> Self {
        Self { dir: dir.to_string(), applied: HashSet::new() }
    }

    pub fn pending(&self) -> Vec<String> {
        let mut files = Vec::new();
        if let Ok(entries) = fs::read_dir(Path::new(&self.dir)) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".sql") && !self.applied.contains(&name) {
                    files.push(name);
                }
            }
        }
        files.sort();
        files
    }

    pub fn migrate<F>(&mut self, mut exec_fn: F) -> Vec<String>
    where
        F: FnMut(&str, &str),
    {
        let mut ran = Vec::new();
        for name in self.pending() {
            let path = Path::new(&self.dir).join(&name);
            if let Ok(sql) = fs::read_to_string(path) {
                exec_fn(&name, &sql);
                self.applied.insert(name.clone());
                ran.push(name);
            }
        }
        ran
    }
}
