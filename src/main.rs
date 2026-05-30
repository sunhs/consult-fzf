use std::process::exit;

use clap::{Parser, Subcommand};

mod commands;
mod consult;

use commands::CommandContext;
use consult::config::Config;
use consult::directory::ConsultDirectory;
use consult::file::ConsultFile;
use consult::project::{ConsultProject, ConsultProjectFiles};
use consult::utils::*;

/// Project, project files, recent files, and recent directories management and navigation.
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// List recent directories
    ListRecentDirs,

    /// Add a directory to history
    AddRecentDir {
        /// The path to the directory
        path: String,
    },

    /// List all projects
    ListProjects,

    /// Add a project
    AddProject {
        /// The path to the project
        path: String,
        /// Optional alias for the project
        #[arg(short, long)]
        alias: Option<String>,
    },

    /// Try to resolve the project root for a given path
    TryResolveProjectRoot {
        /// The path to resolve the project root for
        path: String,
    },

    /// Show recently accessed files
    ListRecentFiles,

    /// Add a file to recent files history
    AddRecentFile {
        /// The path to the file
        path: String,
    },

    /// List files in a directory with cached files prioritized
    ListDirFiles {
        /// The directory to list files in
        dir: String,
    },

    /// Clean up invalid cache entries
    CleanCache,
}

fn main() {
    let cli = Cli::parse();

    // Initialize configuration and caches
    let config_path = get_config_path();
    let config = Config::load_or_default(&config_path);

    let dir_history_path = get_directory_history_path();
    let dir_history = ConsultDirectory::load_or_default(&dir_history_path, &config);

    let project_cache_path = get_project_cache_path();
    let project_cache = ConsultProject::load_or_default(&project_cache_path);

    let project_files_cache_path = get_project_files_cache_path();
    let project_files_cache =
        ConsultProjectFiles::load_or_default(&project_files_cache_path, &config);

    let recent_files_path = get_recent_files_path();
    let recent_files = ConsultFile::load_or_default(&recent_files_path, &config);

    // Create command context
    let mut ctx = CommandContext {
        config,
        project_cache,
        project_files_cache,
        dir_history,
        recent_files,
        project_cache_path,
        project_files_cache_path,
        dir_history_path,
        recent_files_path,
    };

    // Dispatch commands
    match &cli.command {
        Some(Commands::ListRecentDirs) => {
            commands::directory::list_recent_dirs(&ctx);
        }
        Some(Commands::AddRecentDir { path }) => {
            if let Err(e) = commands::directory::add_recent_dir(&mut ctx, path) {
                eprintln!("Error: {}", e);
                exit(1);
            }
        }
        Some(Commands::ListProjects) => {
            commands::project::list_projects(&ctx);
        }
        Some(Commands::AddProject { path, alias }) => {
            if let Err(e) = commands::project::add_project(&mut ctx, path, alias.as_deref()) {
                eprintln!("Error: {}", e);
                exit(1);
            }
        }
        Some(Commands::TryResolveProjectRoot { path }) => {
            if let Err(e) = commands::project::try_resolve_project_root(&ctx, path) {
                eprintln!("{}", e);
                exit(1);
            }
        }
        Some(Commands::ListRecentFiles) => {
            commands::file::list_recent_files(&ctx);
        }
        Some(Commands::AddRecentFile { path }) => {
            if let Err(e) = commands::file::add_recent_file(&mut ctx, path) {
                eprintln!("Error: {}", e);
                exit(1);
            }
        }
        Some(Commands::ListDirFiles { dir }) => {
            if let Err(e) = commands::project::list_dir_files(&ctx, dir) {
                eprintln!("Error: {}", e);
                exit(1);
            }
        }
        Some(Commands::CleanCache) => {
            commands::cache::clean_cache(&mut ctx);
        }
        None => {
            println!("Use --help for more information");
        }
    }
}
