//Excel converter rewritten in pure Rust!
use std::{ffi::OsStr, path::Path};
use std::time::Duration;
use std::env;
use std::io::{self, Write};
use dotenvy;
use tokio::time;
use colored::Colorize;

mod tools; 

//Print the title to the terminal
fn title() {
    //Print title
    let title = r#"
██████   █████ ██████████ █████  █████            █████ █████ █████      
▒▒██████ ▒▒███ ▒▒███▒▒▒▒▒█▒▒███  ▒▒███            ▒▒███ ▒▒███ ▒▒███       
 ▒███▒███ ▒███  ▒███  █ ▒  ▒███   ▒███             ▒▒███ ███   ▒███       
 ▒███▒▒███▒███  ▒██████    ▒███   ▒███  ██████████  ▒▒█████    ▒███       
 ▒███ ▒▒██████  ▒███▒▒█    ▒███   ▒███ ▒▒▒▒▒▒▒▒▒▒    ███▒███   ▒███       
 ▒███  ▒▒█████  ▒███ ▒   █ ▒███   ▒███              ███ ▒▒███  ▒███      █
 █████  ▒▒█████ ██████████ ▒▒████████              █████ █████ ███████████
▒▒▒▒▒    ▒▒▒▒▒ ▒▒▒▒▒▒▒▒▒▒   ▒▒▒▒▒▒▒▒              ▒▒▒▒▒ ▒▒▒▒▒ ▒▒▒▒▒▒▒▒▒▒▒                                           
    "#;
    println!("{}", title.green());
}

#[tokio::main]
async fn main() {
    //Set sleep interval for loop
    let mut interval = time::interval(Duration::from_secs(5));

    //To handle colorization in legacy terminals
    #[cfg(windows)]
    let _ = colored::control::set_virtual_terminal(true);

    //Load environment variables
    dotenvy::dotenv().expect("Failed to load .env file.");
    let input_folder = env::var("IN").expect("Input folder value must be set.");
    let output_folder= env::var("OUT").expect("Output folder value must be set.");

    //Convert environment variables to useable Pathbufs
    let input_path: &Path = Path::new(&input_folder);
    let output_path: &Path = Path::new(&output_folder);

    //Watch the specified folder on a loop
    loop {
        //Clear terminal by moving cursor to top-left (1, 1) and clearing from cursor to end of screen
        print!("\x1b[H\x1b[J");
        
        //Print title
        title();

        //List of files in provided path
        let files = tools::watcher(input_path);
        for file in &files {
            println!("Found a file: {}", file.display())
        }

        //Loop through the files vector to determine next steps for each file
        for file in files {
            match file.extension().and_then(OsStr::to_str) {
                Some(ext) if ext.eq_ignore_ascii_case("xls") => tools::converter(file, output_path),
                Some(ext) if ext.eq_ignore_ascii_case("xlsx") => tools::converter(file, output_path),
                //Different types of excel files could also be added here
                Some(ext) => println!("Other extension: {ext}"),
                None => println!("{} has an unrecognized extension, please try again.", file.display()),
            }
        }

        //Pause execution temporarily
        println!("Waiting five seconds until next scan...");
        interval.tick().await;

        //Flush stdout so the frame renders now
        io::stdout().flush().unwrap();
    }
}
