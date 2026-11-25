//Excel converter rewritten in pure Rust!
use std::path::Path;
use std::{env};
use dotenvy;

mod panopticon; 

fn main() {
    println!("Hello, world!");
    //Load environment variables
    dotenvy::dotenv().expect("Failed to load .env file.");
    let input_folder = env::var("IN").expect("Input folder value must be set.");
    let output_folder= env::var("OUT").expect("Output folder value must be set.");

    //Convert environment variables to useable Pathbufs
    let input_pathbuf: &Path = Path::new(&input_folder);
    let output_pathbuf: &Path = Path::new(&output_folder);

    //Watch the specified folder on a loop
    loop {
        panopticon::watcher(input_pathbuf);
    }
}
