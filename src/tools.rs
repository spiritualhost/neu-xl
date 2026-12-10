//Tool functions for folder watching and conversion
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use calamine::{Reader, open_workbook_auto, Data};
use log::{info, warn};

//Watch the input folder for new files
pub fn watcher(input_path: &Path) -> Vec<PathBuf> {
    info!("Walking directory {}.", input_path.display());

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
    info!("Converting file {}", file_path.display());

    //Convert file to csv
    let mut excel = match open_workbook_auto(&file_path) {
        Ok(wb) => {
            info!("File opened successfully by calamine");
            wb
        }
        Err(e) => {
            warn!("Fatal calamine error: {:?}", e);
            return; //Something better should go here
        } 
    };

    //Only one sheet for csv
    let Some(Ok(sheet)) = excel.worksheet_range_at(0) else {
        warn!("Skipping file {:?}, could not read first sheet", file_path);
        return; //Something better should go here
    };
    
    let csv_path = file_path.with_extension("csv"); //Same filepath with .csv
    let mut wtr = csv::Writer::from_path(&csv_path).unwrap();

    for row in sheet.rows() {
        wtr.write_record(row.iter().map(|cell| match cell {
            Data::DateTime(dt) => dt.as_datetime().map_or(cell.to_string(), |d| d.format("%m/%d/%Y").to_string()),
            _ => cell.to_string(),
        })).unwrap();
    }
    wtr.flush().unwrap();

    info!("File successfully converted to CSV. Continuing to move to output.");

    //Move file to output directory
    if let Some(file_name) = csv_path.file_name() {

        //Create destination path with filename
        let final_destination = output_path.join(file_name);

        //Copy the file from the input directory to the output directory
        fs::copy(&csv_path, final_destination).expect("Error copying file {file_path.display()}");

        //Remove the original file and the original csv
        fs::remove_file(csv_path).expect("Error removing file {csv_path.display()}");
        fs::remove_file(file_path).expect("Error removing file {file_path.display()}");

        info!("File successfully moved into output directory.");
    }

}