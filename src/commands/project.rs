use super::CommandContext;
use crate::consult::project::ConsultProject;
use crate::consult::utils::normalize_path;
use std::env;
use std::path::Path;

pub fn list_projects(ctx: &CommandContext) {
    let cwd = env::current_dir().unwrap().to_string_lossy().to_string();

    for (name, path) in ctx.project_cache.list_projects() {
        if path != &cwd {
            println!("{}:{}", name, path);
        }
    }
}

pub fn add_project(
    ctx: &mut CommandContext,
    path: &str,
    alias: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let normalized_path = normalize_path(path)?;
    ctx.project_cache.add_project(&normalized_path, alias)?;
    ctx.project_cache.save(&ctx.project_cache_path)?;
    Ok(())
}

pub fn auto_add_project(
    ctx: &mut CommandContext,
    path: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    // Try to resolve the project root
    let project_path = std::path::Path::new(path);
    if let Some(project_root) =
        ConsultProject::discover_project_root(project_path, &ctx.config.project_identifiers)
    {
        let normalized_path = normalize_path(&project_root)?;

        // Check if path is in exclude list
        for excluded_path in &ctx.config.exclude_as_project {
            if let Ok(normalized_excluded) = normalize_path(&excluded_path)
                && &normalized_path == &normalized_excluded
            {
                return Ok(None);
            }
        }

        // Also exclude home directory
        if let Some(home_dir) = dirs::home_dir() {
            if &normalized_path == &home_dir.to_string_lossy().to_string() {
                return Ok(None);
            }
        }

        ctx.project_cache.add_project(&normalized_path, None)?;
        ctx.project_cache.save(&ctx.project_cache_path)?;
        Ok(Some(normalized_path))
    } else {
        // No project root found, this is fine
        Ok(None)
    }
}

pub fn try_resolve_project_root(
    ctx: &CommandContext,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let normalized_path = normalize_path(path)?;

    // 1. try project cache
    for (_, project_root) in ctx.project_cache.list_projects() {
        // Avoid such condition:
        // filePath: /path/to/dir_xxx/file
        // projectPath: /path/to/dir
        let project_root_slash = if project_root.ends_with('/') {
            project_root.clone()
        } else {
            format!("{}/", project_root)
        };

        if normalized_path.starts_with(&project_root_slash) {
            println!("{}", project_root);
            return Ok(());
        }
    }

    // 2. try to discover project root
    if let Some(project_root) = ConsultProject::discover_project_root(
        Path::new(&normalized_path),
        &ctx.config.project_identifiers,
    ) {
        println!("{}", project_root);
        return Ok(());
    }

    Err(format!("No project root found for path: {}", path).into())
}

pub fn list_dir_files(ctx: &CommandContext, dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    let normalized_dir = normalize_path(dir)?;

    let ret = ctx
        .project_files_cache
        .list_dir_files(&normalized_dir, &ctx.config);

    match ret {
        Ok(files) => {
            let dir_prefix = format!("{}/", normalized_dir);
            for file in files {
                // Strip the directory prefix
                let stripped_file = if file.starts_with(&dir_prefix) {
                    &file[dir_prefix.len()..]
                } else {
                    &file
                };
                println!("{}\t{}", stripped_file, file);
            }
            Ok(())
        }
        Err(e) => Err(format!("Error listing files in directory {}: {}", dir, e).into()),
    }
}
