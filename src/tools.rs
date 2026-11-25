//Tool functions for folder watching and conversion
use std::{fs, io};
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

//Convert files from .xlsx and .xls to .csv
pub fn converter(file_path: PathBuf, output_path: &Path) {
    println!("Converting file {}", file_path.display());

    //Move file to output directory
    if let Some(file_name) = file_path.file_name() {
        //Convert files to csv
        

        //Create destination path with filename
        let final_destination = output_path.join(file_name);

        //Copy the file from the input directory to the output directory
        fs::copy(&file_path, final_destination).expect("Error copying file {file_path.display()}");

        //Remove the original file
        fs::remove_file(file_path).expect("Error removing file {file_path.display()}");
    }
}