use super::config::Config;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConsultProject {
    pub projects: HashMap<String, String>, // project_name -> project_path
    pub project_order: Vec<String>,        // project names in LRU order (most recent first)
}

impl ConsultProject {
    pub fn new() -> Self {
        ConsultProject {
            projects: HashMap::new(),
            project_order: Vec::new(),
        }
    }

    pub fn load_or_default(cache_path: &PathBuf) -> Self {
        if cache_path.exists() {
            match fs::read_to_string(cache_path) {
                Ok(content) => match serde_json::from_str::<ConsultProject>(&content) {
                    Ok(mut cache) => {
                        // For backward compatibility, populate project_order if it's empty
                        if cache.project_order.is_empty() {
                            cache.project_order = cache.projects.keys().cloned().collect();
                        }
                        cache
                    }
                    Err(_) => {
                        eprintln!("Failed to parse project cache file, using empty cache");
                        ConsultProject::new()
                    }
                },
                Err(_) => {
                    eprintln!("Failed to read project cache file, using empty cache");
                    ConsultProject::new()
                }
            }
        } else {
            ConsultProject::new()
        }
    }

    pub fn save(&self, cache_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(cache_path, content)?;
        Ok(())
    }

    pub fn add_project(
        &mut self,
        path: &str,
        alias: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Use alias if provided, otherwise try to use directory name
        let project_name = if let Some(alias) = alias {
            alias.to_string()
        } else {
            match std::path::Path::new(&path)
                .file_name()
                .and_then(|name| name.to_str())
            {
                Some(name) => name.to_string(),
                None => {
                    return Err(format!(
                        "Could not determine project name from path: {}. Please specify an alias with --alias option.",
                        path
                    ).into());
                }
            }
        };

        // Check if project already exists
        let already_exists = self
            .list_projects()
            .iter()
            .any(|(name, p)| *name == &project_name || p == &path);

        if !already_exists {
            self.projects.insert(project_name.clone(), path.to_string());
            self.project_order.insert(0, project_name);
        } else {
            if let Some(pos) = self.project_order.iter().position(|x| x == &project_name) {
                self.project_order.remove(pos);
                self.project_order.insert(0, project_name);
            }
        }

        Ok(())
    }

    pub fn list_projects(&self) -> Vec<(&String, &String)> {
        let mut projects: Vec<(&String, &String)> = Vec::new();

        // Add projects in LRU order (most recent first)
        for project_name in &self.project_order {
            if let Some(project_path) = self.projects.get(project_name) {
                projects.push((project_name, project_path));
            }
        }

        // Add any projects that might not be in the order list (for backward compatibility)
        for (project_name, project_path) in &self.projects {
            if !self.project_order.contains(project_name) {
                projects.push((project_name, project_path));
            }
        }

        projects
    }

    pub fn remove_invalid_entries(&mut self) -> usize {
        let mut invalid_entries = Vec::new();

        // Collect invalid entries
        for (name, path) in &self.projects {
            if !std::path::Path::new(path).exists() {
                invalid_entries.push(name.clone());
            }
        }

        // Remove invalid entries
        let count = invalid_entries.len();
        for name in invalid_entries {
            self.projects.remove(&name);
            // Also remove from project_order
            if let Some(pos) = self.project_order.iter().position(|x| x == &name) {
                self.project_order.remove(pos);
            }
        }

        count
    }

    pub fn is_project_root(path: &Path, config_files: &[String]) -> bool {
        if !path.is_dir() {
            return false;
        }

        for conf_file in config_files {
            let conf_path = path.join(conf_file);
            if conf_path.exists() {
                return true;
            }
        }

        false
    }

    pub fn discover_project_root(start_path: &Path, config_files: &[String]) -> Option<String> {
        let mut current_path = start_path;

        loop {
            if Self::is_project_root(current_path, config_files) {
                return Some(current_path.to_string_lossy().to_string());
            }

            // Move to parent directory
            match current_path.parent() {
                Some(parent) => {
                    // If we've reached the root directory, stop
                    if parent == current_path {
                        break;
                    }
                    current_path = parent;
                }
                None => break,
            }
        }

        None
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConsultProjectFiles {
    // Map of project path -> list of recently accessed files in LRU order (most recent first)
    pub project_files: HashMap<String, Vec<String>>,
    // Maximum number of files to keep per project
    pub max_files_per_project: usize,
}

impl ConsultProjectFiles {
    pub fn new(max_files_per_project: usize) -> Self {
        ConsultProjectFiles {
            project_files: HashMap::new(),
            max_files_per_project,
        }
    }

    pub fn load_or_default(cache_path: &PathBuf, config: &Config) -> Self {
        if cache_path.exists() {
            match fs::read_to_string(cache_path) {
                Ok(content) => match serde_json::from_str(&content) {
                    Ok(cache) => cache,
                    Err(_) => {
                        eprintln!("Failed to parse project files cache file, using empty cache");
                        ConsultProjectFiles::new(config.max_project_files)
                    }
                },
                Err(_) => {
                    eprintln!("Failed to read project files cache file, using empty cache");
                    ConsultProjectFiles::new(config.max_project_files)
                }
            }
        } else {
            ConsultProjectFiles::new(config.max_project_files)
        }
    }

    pub fn save(&self, cache_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(cache_path, content)?;
        Ok(())
    }

    pub fn add_file(&mut self, project_path: &str, file_path: String) {
        // Get or create the file list for this project
        let files = self
            .project_files
            .entry(project_path.to_string())
            .or_insert_with(Vec::new);

        if let Some(pos) = files.iter().position(|x| x == &file_path) {
            files.remove(pos);
        }

        files.insert(0, file_path);

        // Trim to max_files_per_project
        files.truncate(self.max_files_per_project);
    }

    pub fn get_recent_files(&self, project_path: &str) -> Vec<String> {
        if let Some(files) = self.project_files.get(project_path) {
            files.clone()
        } else {
            Vec::new()
        }
    }

    pub fn has_cache_for_project(&self, project_path: &str) -> bool {
        self.project_files.contains_key(project_path)
    }

    pub fn list_dir_files(
        &self,
        dir: &str,
        config: &Config,
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        // Get all files using ripgrep
        let output = Command::new("rg").arg("--files").arg(&dir).output()?;
        if !output.status.success() {
            return Err(format!(
                "Failed to run rg --files: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }

        let all_files_output = String::from_utf8(output.stdout)?;
        let all_files: Vec<&str> = all_files_output.lines().collect();

        // Only merge cached files if this directory is **ITSELF** a project root and we have cache for it
        if ConsultProject::is_project_root(std::path::Path::new(&dir), &config.project_identifiers)
            && self.has_cache_for_project(&dir)
        {
            let cached_files = self.get_recent_files(&dir);

            // Separate files into cached and non-cached
            let cached_matches = cached_files
                .iter()
                .filter(|cf| all_files.contains(&cf.as_str()))
                .map(|s| s.as_str())
                .collect::<Vec<&str>>();
            let other_files = all_files
                .iter()
                .filter(|f| !cached_matches.contains(f))
                .map(|s| *s)
                .collect::<Vec<&str>>();

            let ret = cached_matches
                .iter()
                .chain(other_files.iter())
                .map(|s| s.to_string())
                .collect();
            return Ok(ret);
        }

        // If directory is not a project root or no project cache, just returns all files from rg
        Ok(all_files.iter().map(|s| s.to_string()).collect())
    }

    pub fn remove_invalid_entries(&mut self) -> usize {
        let mut project_paths: Vec<String> = self.project_files.keys().cloned().collect();
        let mut total_removed = 0;

        // Process each project
        for project_path in project_paths.drain(..) {
            // Check if project path exists
            if !std::path::Path::new(&project_path).exists() {
                // Remove the entire project entry
                total_removed += self
                    .project_files
                    .remove(&project_path)
                    .map_or(0, |files| files.len());
                continue;
            }

            // Check individual files for this project
            if let Some(files) = self.project_files.get_mut(&project_path) {
                let mut valid_files = Vec::new();
                for file_path in files.iter() {
                    if std::path::Path::new(file_path).exists() {
                        valid_files.push(file_path.clone());
                    } else {
                        total_removed += 1;
                    }
                }

                // Update the files list with only valid entries
                *files = valid_files;
            }
        }

        total_removed
    }
}
