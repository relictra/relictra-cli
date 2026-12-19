use std::{ io, path };

use crate::{ directory };


pub fn dev_path() -> io::Result<path::PathBuf> {
    let dir = directory::ensure_app_dir()?;
    let dev_path = path::PathBuf::from(dir)
        .join("architecture")
        .join("ai")
        .join("level-development.mdc");
    Ok(dev_path)
}

pub fn dev_cursor_path() -> io::Result<path::PathBuf> {
    let dir = directory::ensure_app_dir()?;
    let dev_cursor_path = path::PathBuf::from(dir)
        .join("architecture")
        .join("ai")
        .join("cursor")
        .join("level-development.mdc");
    Ok(dev_cursor_path)
}