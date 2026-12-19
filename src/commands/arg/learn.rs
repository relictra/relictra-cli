use std::{ io, path };

use crate::{ directory };


pub fn learn_path() -> io::Result<path::PathBuf> {
    let dir = directory::ensure_app_dir()?;
    let learn_path = path::PathBuf::from(dir)
        .join("architecture")
        .join("ai")
        .join("level-learning.md");
    Ok(learn_path)
}

pub fn learn_cursor_path() -> io::Result<path::PathBuf> {
    let dir = directory::ensure_app_dir()?;
    let learn_cursor_path = path::PathBuf::from(dir)
        .join("architecture")
        .join("ai")
        .join("cursor")
        .join("level-learning.mdc");
    Ok(learn_cursor_path)
}