use std::fs::{self, File};
use std::io;
use std::path::Path;

// Everything is under %APPDATA%, which other users of the computer cannot open.
pub fn create_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)
}

pub fn create_file(path: &Path) -> io::Result<File> {
    File::create(path)
}
