use std::path::PathBuf;

use crate::consult::config::Config;
use crate::consult::directory::ConsultDirectory;
use crate::consult::file::ConsultFile;
use crate::consult::project::{ConsultProject, ConsultProjectFiles};

pub mod cache;
pub mod directory;
pub mod file;
pub mod project;

pub struct CommandContext {
    pub config: Config,
    pub project_cache: ConsultProject,
    pub project_files_cache: ConsultProjectFiles,
    pub dir_history: ConsultDirectory,
    pub recent_files: ConsultFile,
    pub project_cache_path: PathBuf,
    pub project_files_cache_path: PathBuf,
    pub dir_history_path: PathBuf,
    pub recent_files_path: PathBuf,
}
