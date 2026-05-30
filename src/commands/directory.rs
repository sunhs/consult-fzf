use super::CommandContext;
use crate::consult::utils;
use std::env;

pub fn list_recent_dirs(ctx: &CommandContext) {
    let cwd = env::current_dir().unwrap().to_string_lossy().to_string();

    for (dir, _) in ctx.dir_history.get_directories_sorted_by_frequency() {
        if dir != &cwd {
            println!("{}", dir);
        }
    }
}

pub fn add_recent_dir(
    ctx: &mut CommandContext,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let normalized_path = utils::normalize_path(path)?;

    // Check if the path exists and is a directory
    let path_obj = std::path::Path::new(&normalized_path);
    if !path_obj.exists() || !path_obj.is_dir() {
        return Err(format!("Path does not exist or is not a directory: {}", path).into());
    }

    // Add directory to history
    ctx.dir_history.add_directory(normalized_path.clone());
    if let Err(e) = ctx.dir_history.save(&ctx.dir_history_path) {
        return Err(format!("Failed to save directory history: {}", e).into());
    }

    // Try to auto-add project
    super::project::auto_add_project(ctx, &normalized_path)?;

    Ok(())
}
