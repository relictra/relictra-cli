use std::{ fs, io, path };

use crate::{ Level, dev, learn, directory };

pub fn cursor_init(level: Level) -> io::Result<()>{
    let dir = path::PathBuf::from(".cursor").join("rules");
    if !dir.is_dir() {
        fs::create_dir_all(dir)?;
    }

    let _ = create_core();

    create_level(level)?;
    
    Ok(())
}

fn create_level(level: Level) -> io::Result<()>{
    let learn_path = learn::learn_cursor_path()?;
    let dev_path = dev::dev_cursor_path()?;
    
    match level {
        Level::Learn => {
            let destination = path::PathBuf::from("rules").join("relictra-level.mdc");
            fs::copy(learn_path, destination)?;
        },
        Level::Dev => {
            let destination = path::PathBuf::from("rules").join("relictra-level.mdc");
            fs::copy(dev_path, destination)?;
        },
    }
    Ok(())
}

fn create_core() -> io::Result<()> {
    let destination = path::PathBuf::from("relictra-core.mdc");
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