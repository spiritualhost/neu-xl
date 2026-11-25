//Tool functions for folder watching and conversion
use std::path::Path;

pub fn watcher(input_pathbuf: &Path) {
    println!("Watcher function for incoming Excel files. Watching {:?}.", input_pathbuf);
}