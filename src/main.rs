//Excel converter rewritten in pure Rust!
use std::{ffi::OsStr, path::Path, fs};
use std::env;
use std::io::{self, Write};
use std::time::SystemTime;
use dotenvy;
use colored::Colorize;
use file_rotate::{compression::Compression, suffix::AppendCount, ContentLimit, FileRotate};
use std::{thread, time::Duration};
use log::{error, info, warn, LevelFilter};

mod tools;
mod constants;

const VERSION: &str = env!("CARGO_PKG_VERSION");

//Disable Windows QuickEdit
fn disable_quickedit() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Console::{
            GetConsoleMode, GetStdHandle, SetConsoleMode, CONSOLE_MODE,
            ENABLE_EXTENDED_FLAGS, ENABLE_QUICK_EDIT_MODE, STD_INPUT_HANDLE,
        };

        let input_handle = GetStdHandle(STD_INPUT_HANDLE);
        let mut mode: CONSOLE_MODE = 0;

        if GetConsoleMode(input_handle, &mut mode) != 0 {
            mode &= !ENABLE_QUICK_EDIT_MODE;
            mode |= ENABLE_EXTENDED_FLAGS;
            SetConsoleMode(input_handle, mode);
        }
    }
}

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
    //Configure rotating file writer
    let log_rotator = FileRotate::new(
        "logs/neu-xl.log",
        AppendCount::new(5), //Max log files - 5
        ContentLimit::Bytes(10 * 1024 * 1024), //Rotate when file reaches 10MB
        Compression::OnRotate(1), //Gzip compression upon rotation
        None, //Default file permissions
    );

    //Set up fern dispatch 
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
        .level(LevelFilter::Info)
        .chain(std::io::stdout())
        //Add in file rotation to prevent log file from becoming too large
        .chain(Box::new(log_rotator) as Box<dyn std::io::Write + Send>)
        .apply()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //Initialize logger
    setup_logger()?;
    info!("Logger initializaed.");

    //Disable QuickEdit
    disable_quickedit();

    //To handle colorization in legacy terminals
    #[cfg(windows)]
    let _ = colored::control::set_virtual_terminal(true);
    info!("Colorization set up.");

    //Load environment variables
    dotenvy::dotenv().expect("Failed to load .env file.");
    let input_folder = env::var("IN").expect("Input folder value must be set.");
    let output_folder= env::var("OUT").expect("Output folder value must be set.");
    info!("Environment variables loaded.");

    //Convert environment variables to useable Pathbufs
    let input_path: &Path = Path::new(&input_folder);
    let output_path: &Path = Path::new(&output_folder);
    info!("Env variable paths converted to useable &Path variables.");

    //Watch the specified folder on a loop
    loop {
        //Clear terminal by moving cursor to top-left (1, 1) and clearing from cursor to end of screen
        print!("\x1b[H\x1b[J");
        
        //Print title and version number
        title();
        println!("Running version {}", VERSION.purple());

        //List of files in provided path
        let files = tools::watcher(input_path);

        if files.len() > 0 {
            info!("Files in input path scanned: {:?}", files);
            //Loop through the files vector to determine next steps for each file
            for file in files {
                info!("Matching file extension for {}", file.display());
                match file.extension().and_then(OsStr::to_str) {
                    Some(ext) if ext.eq_ignore_ascii_case("xls") => {
                        info!("File {} has extension {}. Converting to CSV.", file.display(), ext);
                        tools::converter(file, output_path);
                    }
                    
                    Some(ext) if ext.eq_ignore_ascii_case("xlsx") => {
                        info!("File {} has extension {}. Converting to CSV.", file.display(), ext);
                        tools::converter(file, output_path);
                    }
                    
                    //Different types of excel files could also be added here
                    
                    //Account for csv files put into the input directory
                    Some(ext) if ext.eq_ignore_ascii_case("csv") => {
                        info!("File {} is already a CSV file, moving to output directory.", file.display());
                        let csv_filename = file.file_name().expect("Error getting CSV filename.");
                        let final_destination = output_path.join(csv_filename);
                        fs::copy(&file, final_destination).expect(&format!("Error copying {}", &file.display()));
                        fs::remove_file(&file).expect(&format!("Error removing {}", &file.display()));
                        info!("Successful transfer to output directory.");
                    }

                    Some(ext) => {
                        warn!("Invalid extension provided for file {}: {}", file.display(), ext);
                    }
                    
                    None => {
                        error!("File {} has an unrecognized extension.", file.display());
                    }
                }
            }
        } else {
            info!("Input directory is empty.");
        }

        //Pause synchronously with countdown
        info!("Starting countdown to next scan.");
        let countdown: u8 = 5;
        for remaining in (1..=countdown).rev() {
            println!("{}", format!("{} seconds left until next scan.", remaining).yellow());
            thread::sleep(Duration::from_secs(1)); //Wait one second per round of the loop
        }

        //Flush stdout so the frame renders now
        info!("Flushing terminal.");
        io::stdout().flush().unwrap();
    }
}
