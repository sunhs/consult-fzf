use super::CommandContext;

pub fn clean_cache(ctx: &mut CommandContext) {
    println!("Cleaning up invalid cache entries...");

    // Clean directory history
    println!("\nCleaning directory history:");
    let dir_count_before = ctx.dir_history.get_directories_sorted_by_frequency().len();
    let removed_dirs = ctx.dir_history.remove_invalid_entries();
    let dir_count_after = ctx.dir_history.get_directories_sorted_by_frequency().len();
    println!(
        "  ✅ Removed {} invalid directory entries ({} -> {} entries)",
        removed_dirs, dir_count_before, dir_count_after
    );

    if removed_dirs > 0 {
        if let Err(e) = ctx.dir_history.save(&ctx.dir_history_path) {
            eprintln!("Failed to save directory history: {}", e);
        } else {
            println!("  Directory history saved successfully.");
        }
    }

    // Clean project cache
    println!("\nCleaning project cache:");
    let project_count_before = ctx.project_cache.list_projects().len();
    let removed_projects = ctx.project_cache.remove_invalid_entries();
    let project_count_after = ctx.project_cache.list_projects().len();
    println!(
        "  ✅ Removed {} invalid project entries ({} -> {} entries)",
        removed_projects, project_count_before, project_count_after
    );

    if removed_projects > 0 {
        if let Err(e) = ctx.project_cache.save(&ctx.project_cache_path) {
            eprintln!("Failed to save project cache: {}", e);
        } else {
            println!("  Project cache saved successfully.");
        }
    }

    // Clean project files cache
    println!("\nCleaning project files cache:");
    let project_files_count_before = ctx.project_files_cache.project_files.len();
    let removed_project_files = ctx.project_files_cache.remove_invalid_entries();
    let project_files_count_after = ctx.project_files_cache.project_files.len();
    println!(
        "  ✅ Removed {} invalid project file entries ({} -> {} entries)",
        removed_project_files, project_files_count_before, project_files_count_after
    );

    if removed_project_files > 0 {
        if let Err(e) = ctx.project_files_cache.save(&ctx.project_files_cache_path) {
            eprintln!("Failed to save project files cache: {}", e);
        } else {
            println!("  Project files cache saved successfully.");
        }
    }

    // Clean recent files
    println!("\nCleaning recent files:");
    let file_count_before = ctx.recent_files.get_files_sorted_by_frequency().len();
    let removed_files = ctx.recent_files.remove_invalid_entries();
    let file_count_after = ctx.recent_files.get_files_sorted_by_frequency().len();
    println!(
        "  ✅ Removed {} invalid recent file entries ({} -> {} entries)",
        removed_files, file_count_before, file_count_after
    );

    if removed_files > 0 {
        if let Err(e) = ctx.recent_files.save(&ctx.recent_files_path) {
            eprintln!("Failed to save recent files cache: {}", e);
        } else {
            println!("  Recent files cache saved successfully.");
        }
    }
}
