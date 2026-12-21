//Tool functions for folder watching and conversion
use std::{fs::{self, File}, io::{self, BufReader, Write}, path::{Path, PathBuf}, error};
use walkdir::WalkDir;
use calamine::{Data, Error, Reader, Sheets, Xls, XlsError, Xlsx, XlsxError, open_workbook, open_workbook_auto};
use log::{info, warn};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};
use csv; 
use csv::ReaderBuilder;

use crate::constants::{DEFAULT_XML_THEME, THEME_PATH, CFB_XLS, CFB_XLSX};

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
    info!("Converting file {}", file_path.display());

    //Convert file to csv -> attempt fix if possible
    let mut excel = match open_workbook_auto(&file_path)
        .or_else(|err| file_fix(&file_path, err, output_path)) 
        {
            Ok(wb) => {
                info!("File opened successfully by calamine");
                wb
            }
            Err(e) => {
                warn!("Fatal calamine error: {:?}", e);
                return;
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
        fs::copy(&csv_path, final_destination).expect(&format!("Error copying file {}", &csv_path.display()));

        //Remove the original file and the original csv
        fs::remove_file(&csv_path).expect(&format!("Error removing file {}", &csv_path.display()));
        fs::remove_file(&file_path).expect(&format!("Error removing file {}", &file_path.display()));

        info!("File successfully moved into output directory.");
    }

}

//Attempt to fix a broken input file, split by type of error
fn file_fix(file_path: &PathBuf, err: Error, output_path: &Path) -> Result<Sheets<BufReader<File>>, Error> {

    //Attempt to open as CSV without conversion to catch files with misleading extensions
    //The movement lines are pretty much 1:1 with the CSV branch in main, could be a function at some point
    info!("Attempting to open file {:?} as CSV and TSV to test if misleading extension", file_path.display());
    if open_as_csv(file_path).is_ok() || open_as_tsv(file_path).is_ok() {
        warn!("File is a CSV or TSV with misleading extension. Moving to output -- no conversion necessary");
        let misleading_file_extension = file_path.file_name().expect("Error getting filename.");
        let final_destination = output_path.join(misleading_file_extension);
        fs::copy(&file_path, final_destination).expect(&format!("Error copying {}", &file_path.display()));
        fs::remove_file(&file_path).expect(&format!("Error removing {}", &file_path.display()));
        info!("Transferred file unchanged to output directory.");
        return Err(Error::Msg("Workbook already a CSV or TSV. No conversion needed."))
    }

    info!("Attempting fix for file {:?} with error {:?}", file_path.display(), err);
    match &err {
        //Broken XML theme in XLSX archive
        Error::Xlsx(XlsxError::Zip(zip_err)) => {
            info!("Zip layer error: {}.\nChecking x1/theme/theme1.xml...", zip_err);

            let result = inject_theme(file_path);

            if let Err(fix_err) = result {
                warn!("Theme injection failed, try resaving manually: {}", fix_err);
                return Err(err);
            }

            //Only reach after a successful fix
            open_workbook_auto(file_path)
        }

        //Invalid CFB header
        Error::Xls(XlsError::Cfb(cfb_err)) => {
            info!("Invalid CFB header: {}.\nAttempting fallback format detection...", cfb_err);

            let result = cfb_fallback(file_path);

            if let Err(fix_err) = result {
                warn!("CFB fallback failed, try resaving manually: {}", fix_err);
                return Err(err);
            }

            return result;
        }

        _ => {
            return Err(err); //Return original error untouched if all else fails
        }
    }

}

//Inject a default XLSX theme into a malformed workbook
fn inject_theme(path: &Path) -> io::Result<()> {
    let mut zip_archive = ZipArchive::new(File::open(path)?)?;

    //Write to a temporary file
    let tmp_path = path.with_extension("tmp");
    let mut writer = ZipWriter::new(File::create(&tmp_path)?);

    //Copy the existing contents
    for i in 0..zip_archive.len() {
        let entry = zip_archive.by_index_raw(i)?;
        let name = entry.name()?.replace('\\', "/");

        //Skip any existing theme
        if !name.eq_ignore_ascii_case(THEME_PATH) {
            writer.raw_copy_file(entry)?;
        }
    }

    //Write the theme to the temp file
    writer.start_file(THEME_PATH, SimpleFileOptions::default())?;
    writer.write_all(DEFAULT_XML_THEME.as_bytes())?;
    writer.finish()?;

    drop(zip_archive); //release the original before replacing it
    fs::rename(&tmp_path, path)
}

//CFB header fallback attempt
fn cfb_fallback(path: &Path) -> Result<Sheets<BufReader<File>>, Error> { 
    //Get the file header
    let bytes = fs::read(path)?;

    //Get the first four bytes to check 
    let Some(first_four_bytes) = bytes.first_chunk::<4>() else {
        warn!("File incompatible with CFB fallback.");
        return Err(Error::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "File shorter than 4 bytes",
        )));
    };

    match first_four_bytes {
        &CFB_XLS => {
            info!("First four bytes match XLS: {:02X?}. Opening as XLS.", first_four_bytes);
            open_workbook::<Xls<_>, _>(path)
                .map(Sheets::Xls)
                .map_err(Error::Xls)
        }

        &CFB_XLSX => {
            info!("First four bytes match XLSX: {:02X?}. Opening as XLSX.", first_four_bytes);
            open_workbook::<Xlsx<_>, _>(path)
                .map(Sheets::Xlsx)
                .map_err(Error::Xlsx)
        }

        //Return an error
        _ => {
            Err(Error::Io(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Unrecognized file header: {:02X?}", first_four_bytes),
            )))
        }
    }
}

//Open as a CSV
fn open_as_csv(path: &Path) -> Result<(), Box<dyn error::Error>> {
    let mut rdr = csv::Reader::from_path(path)?;

    for result in rdr.records() {
        let record = result?;
        println!("{:?}", record);
    }
    Ok(())
}

//Open as a TSV
fn open_as_tsv(path: &Path) -> Result<(), Box<dyn error::Error>> {
    let mut rdr = ReaderBuilder::new()
        .delimiter(b'\t')
        .from_path(path)?;

    for result in rdr.records() {
        let record = result?;
        println!("{:?}", record);
    }
    Ok(())
}