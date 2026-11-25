//Tool functions for folder watching and conversion
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

//Watch the input folder for new files
pub fn watcher(input_path: &Path) -> Vec<PathBuf> {
    println!("Watcher function for incoming Excel files. Watching {:?}.", input_path);

    //Keep only a list of the files present in the input path
    WalkDir::new(input_path)
        .into_iter()
        .filter_map(|e| e.ok()) //ignore entries with permission/IO errors
        .filter(|e| e.file_type().is_file()) //keep only files
        .map(|e| e.into_path())
        .collect()
}

