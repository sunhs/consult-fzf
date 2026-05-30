use directories::ProjectDirs;
use std::path::PathBuf;

/// Normalize an external path for cache keys and CLI output.
///
/// Steps: expand `~`, make absolute (join with CWD when relative), trim trailing `/`.
///
/// **Does not** call `fs::canonicalize` — symlink paths stay as the user/agent
/// provided them (see AGENTS.md). Do not add canonicalize here without updating
/// that doc and reconsidering cache dedup across symlink aliases.
pub fn normalize_path(path: &str) -> Result<String, std::io::Error> {
    // Expand ~
    let expanded_path = if path.starts_with("~/") || path == "~" {
        if let Some(home_dir) = dirs::home_dir() {
            if path == "~" {
                home_dir.to_string_lossy().to_string()
            } else {
                format!("{}{}", home_dir.to_string_lossy(), &path[1..])
            }
        } else {
            path.to_string()
        }
    } else {
        path.to_string()
    };

    // Absolute path (relative segments are not symlink-resolved)
    let absolute_path = if std::path::Path::new(&expanded_path).is_absolute() {
        expanded_path
    } else {
        let cwd = std::env::current_dir()?;
        cwd.join(&expanded_path).to_string_lossy().to_string()
    };

    // Trim trailing slashes (keep root `/`)
    let trimmed_path = if absolute_path.ends_with('/') && absolute_path.len() > 1 {
        absolute_path.trim_end_matches('/').to_string()
    } else {
        absolute_path
    };

    Ok(trimmed_path)
}

pub fn get_project_dir() -> ProjectDirs {
    ProjectDirs::from("", "", "consult-fzf").expect("Unable to determine project directory")
}

pub fn get_config_path() -> PathBuf {
    let project_dirs = get_project_dir();
    let config_dir = project_dirs.config_dir();
    std::fs::create_dir_all(config_dir).expect("Unable to create config directory");
    config_dir.join("config.json")
}

pub fn get_project_cache_path() -> PathBuf {
    let project_dirs = get_project_dir();
    let cache_dir = project_dirs.cache_dir();
    std::fs::create_dir_all(cache_dir).expect("Unable to create cache directory");
    cache_dir.join("projects.json")
}

pub fn get_project_files_cache_path() -> PathBuf {
    let project_dirs = get_project_dir();
    let cache_dir = project_dirs.cache_dir();
    std::fs::create_dir_all(cache_dir).expect("Unable to create cache directory");
    cache_dir.join("project_files.json")
}

pub fn get_directory_history_path() -> PathBuf {
    let project_dirs = get_project_dir();
    let cache_dir = project_dirs.cache_dir();
    std::fs::create_dir_all(cache_dir).expect("Unable to create cache directory");
    cache_dir.join("directory_history.json")
}

pub fn get_recent_files_path() -> PathBuf {
    let project_dirs = get_project_dir();
    let cache_dir = project_dirs.cache_dir();
    std::fs::create_dir_all(cache_dir).expect("Unable to create cache directory");
    cache_dir.join("recent_files.json")
}
