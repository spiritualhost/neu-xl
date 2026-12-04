//Excel converter rewritten in pure Rust!
use std::{ffi::OsStr, path::Path};
use std::env;
use std::io::{self, Write};
use std::time::SystemTime;
use dotenvy;
use colored::Colorize;
use std::{thread, time::Duration};
use log::{debug, error, info, trace, warn};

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

//Set up logger
fn setup_logger() -> Result<(), fern::InitError> {
    fern::Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "[{} {} {}] {}",
                humantime::format_rfc3339_seconds(SystemTime::now()),
                record.level(),
                record.target(),
                message
            ))
        })
        .level(log::LevelFilter::Debug)
        .chain(std::io::stdout())
        .chain(fern::log_file("output.log")?)
        .apply()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //Initialize logger
    setup_logger()?;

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
                None => println!("{}", format!("{} has an unrecognized extension, please try again.", file.display()).red()),
            }
        }

        //Pause synchronously with countdown
        let countdown: u8 = 5;
        for remaining in (1..=countdown).rev() {
            println!("{}", format!("{} seconds left until next scan.", remaining).yellow());
            thread::sleep(Duration::from_secs(1)); //Wait one second per round of the loop
        }

        //Flush stdout so the frame renders now
        io::stdout().flush().unwrap();
    }
}
