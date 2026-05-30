use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use super::config::Config;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConsultDirectory {
    // Map directory path to access count
    pub history: HashMap<String, usize>,
    // Maximum number of directories to keep in history
    pub max_entries: usize,
}

impl ConsultDirectory {
    pub fn new(max_entries: usize) -> Self {
        ConsultDirectory {
            history: HashMap::new(),
            max_entries,
        }
    }

    pub fn load_or_default(cache_path: &PathBuf, config: &Config) -> Self {
        if cache_path.exists() {
            match fs::read_to_string(cache_path) {
                Ok(content) => match serde_json::from_str(&content) {
                    Ok(history) => history,
                    Err(_) => {
                        eprintln!("Failed to parse directory history file, using empty history");
                        ConsultDirectory::new(config.max_recent_dirs)
                    }
                },
                Err(_) => {
                    eprintln!("Failed to read directory history file, using empty history");
                    ConsultDirectory::new(config.max_recent_dirs)
                }
            }
        } else {
            ConsultDirectory::new(config.max_recent_dirs)
        }
    }

    pub fn save(&self, cache_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(cache_path, content)?;
        Ok(())
    }

    pub fn add_directory(&mut self, path: String) {
        let count = self.history.entry(path).or_insert(0);
        *count += 1;

        // If we exceed max entries, remove the least accessed directory
        if self.history.len() > self.max_entries {
            if let Some((least_used_path, _)) = self.history.iter().min_by_key(|(_, count)| *count)
            {
                self.history.remove(&least_used_path.clone());
            }
        }
    }

    pub fn get_directories_sorted_by_frequency(&self) -> Vec<(&String, &usize)> {
        let mut dirs: Vec<(&String, &usize)> = self.history.iter().collect();
        dirs.sort_by(|a, b| b.1.cmp(a.1));
        dirs
    }

    pub fn remove_invalid_entries(&mut self) -> usize {
        let mut invalid_entries = Vec::new();

        for (path, _) in &self.history {
            if !std::path::Path::new(path).exists() {
                invalid_entries.push(path.clone());
            }
        }

        let cnt = invalid_entries.len();
        for path in invalid_entries {
            self.history.remove(&path);
        }

        cnt
    }
}
