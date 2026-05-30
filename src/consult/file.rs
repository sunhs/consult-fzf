use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConsultFile {
    // List of file paths in LRU order (most recent first)
    pub files: Vec<String>,
    // Maximum number of files to keep in history
    pub max_entries: usize,
}

impl ConsultFile {
    pub fn new(max_entries: usize) -> Self {
        ConsultFile {
            files: Vec::new(),
            max_entries,
        }
    }

    pub fn load_or_default(cache_path: &PathBuf, config: &super::config::Config) -> Self {
        if cache_path.exists() {
            match fs::read_to_string(cache_path) {
                Ok(content) => match serde_json::from_str(&content) {
                    Ok(files) => files,
                    Err(_) => {
                        eprintln!("Failed to parse recent files cache file, using empty cache");
                        ConsultFile::new(config.max_recent_files)
                    }
                },
                Err(_) => {
                    eprintln!("Failed to read recent files cache file, using empty cache");
                    ConsultFile::new(config.max_recent_files)
                }
            }
        } else {
            ConsultFile::new(config.max_recent_files)
        }
    }

    pub fn save(&self, cache_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(cache_path, content)?;
        Ok(())
    }

    pub fn add_file(&mut self, path: String) {
        if let Some(pos) = self.files.iter().position(|x| x == &path) {
            self.files.remove(pos);
        }

        self.files.insert(0, path);
        self.files.truncate(self.max_entries);
    }

    pub fn get_files_sorted_by_frequency(&self) -> Vec<&String> {
        self.files.iter().collect()
    }

    pub fn remove_invalid_entries(&mut self) -> usize {
        let mut invalid_entries = Vec::new();

        // Collect invalid entries
        for path in &self.files {
            if !std::path::Path::new(path).exists() {
                invalid_entries.push(path.clone());
            }
        }

        // Remove invalid entries
        let count = invalid_entries.len();
        for path in invalid_entries {
            if let Some(pos) = self.files.iter().position(|x| x == &path) {
                self.files.remove(pos);
            }
        }

        count
    }
}
