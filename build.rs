use std::{env, io};
use winresource::WindowsResource;

//Embed an icon to the compiled binary
fn main() -> io::Result<()> {
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        WindowsResource::new()
            //Relative path to .ico
            .set_icon("assets/excel_converter.ico")
            .compile()?; //Links the resource after calling the right crates
    }
    Ok(())
}