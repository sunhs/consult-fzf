use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
    pub project_identifiers: Vec<String>,
    pub exclude_as_project: Vec<String>,

    pub max_recent_dirs: usize,
    pub max_projects: usize,
    pub max_project_files: usize,
    pub max_recent_files: usize,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            project_identifiers: vec![
                ".git".to_string(),
                ".svn".to_string(),
                ".hg".to_string(),
                ".projectile".to_string(),
                "CMakeLists.txt".to_string(),
                "Makefile".to_string(),
                "setup.py".to_string(),
                "Cargo.toml".to_string(),
                "package.json".to_string(),
                "pyproject.toml".to_string(),
                "go.mod".to_string(),
                "pom.xml".to_string(),
            ],
            exclude_as_project: vec![
                "/".to_string(),
                "/usr".to_string(),
                "/usr/local".to_string(),
                "/opt".to_string(),
                "/System".to_string(),
                "/Applications".to_string(),
                "/Library".to_string(),
                "/private".to_string(),
                "/tmp".to_string(),
                "/var".to_string(),
            ],

            max_recent_dirs: 200,
            max_projects: 100,
            max_project_files: 100,
            max_recent_files: 200,
        }
    }
}

impl Config {
    pub fn load_or_default(config_path: &PathBuf) -> Self {
        if config_path.exists() {
            match fs::read_to_string(config_path) {
                Ok(content) => match serde_json::from_str(&content) {
                    Ok(config) => config,
                    Err(_) => {
                        eprintln!("Failed to parse config file, using default config");
                        Config::default()
                    }
                },
                Err(_) => {
                    eprintln!("Failed to read config file, using default config");
                    Config::default()
                }
            }
        } else {
            // Create default config file if it doesn't exist
            let default_config = Config::default();
            if let Err(e) = default_config.save(config_path) {
                eprintln!("Failed to create default config file: {}", e);
            } else {
                eprintln!("Created default config file at {:?}", config_path);
            }
            default_config
        }
    }

    pub fn save(&self, config_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        // Ensure the parent directory exists
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(self)?;
        fs::write(config_path, content)?;
        Ok(())
    }
}
