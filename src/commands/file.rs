use super::CommandContext;
use crate::consult::utils::normalize_path;

pub fn list_recent_files(ctx: &CommandContext) {
    let files = ctx.recent_files.get_files_sorted_by_frequency();
    for file in files {
        println!("{}", file);
    }
}

pub fn add_recent_file(
    ctx: &mut CommandContext,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let normalized_path = normalize_path(path)?;

    // Add file to recent files history
    ctx.recent_files.add_file(normalized_path.clone());
    if let Err(e) = ctx.recent_files.save(&ctx.recent_files_path) {
        return Err(format!("Failed to save recent files history: {}", e).into());
    }

    // Also try to add project and project file
    if let Some(parent_dir) = std::path::Path::new(&normalized_path).parent() {
        let parent_path = parent_dir.to_string_lossy().to_string();
        let add_project_res = super::project::auto_add_project(ctx, &parent_path)?;

        if let Some(project_root) = add_project_res {
            ctx.project_files_cache.add_file(&project_root, normalized_path);
            if let Err(e) = ctx.project_files_cache.save(&ctx.project_files_cache_path) {
                return Err(format!("Failed to save project files cache: {}", e).into());
            }
        }
    }

    Ok(())
}
