//Tool functions for folder watching and conversion
use std::path::Path;
use walkdir::WalkDir;

//Watch the input folder for new files
pub fn watcher(input_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    println!("Watcher function for incoming Excel files. Watching {:?}.", input_path);

    for entry in WalkDir::new(input_path) {
        let entry = entry?;
        println!("{}", entry.path().display());
    }

    Ok(())
}