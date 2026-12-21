use std::{ fs, io, path };

use crate::{ Level, dev, learn, directory };

pub fn cursor_init(level: &Option<Level>) -> io::Result<()>{
    let dir = path::PathBuf::from(".cursor").join("rules");
    if !dir.is_dir() {
        fs::create_dir_all(dir)?;
    }

    create_core()?;

    create_level(level)?;
    
    Ok(())
}

fn create_level(level: &Option<Level>) -> io::Result<()>{
    let learn_path = learn::learn_cursor_path()?;
    let dev_path = dev::dev_cursor_path()?;
    let destination = path::PathBuf::from(".cursor")
        .join("rules")
        .join("relictra-level.mdc");
    
    match level {
        Some(Level::Learn) => {
            fs::copy(learn_path, destination)?;
        },
        Some(Level::Dev) => {
            fs::copy(dev_path, destination)?;
        },
        None => {}
    }
    Ok(())
}

fn create_core() -> io::Result<()> {
    let destination = path::PathBuf::from(".cursor")
        .join("rules")
        .join("relictra-core.mdc");
    let relictra_path = relictra_path()?;
    fs::copy(relictra_path, destination)?;
    Ok(())
}

fn relictra_path() -> io::Result<path::PathBuf> {
    let dir = directory::ensure_app_dir()?;
    let relictra_path = path::PathBuf::from(dir)
        .join("architecture")
        .join("ai")
        .join("cursor")
        .join("relictra-core.mdc");
    Ok(relictra_path)
}