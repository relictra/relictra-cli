use std::{env, fs, io};

pub fn ensure_app_dir() -> io::Result<std::path::PathBuf>{
    let home = env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Unable to determine the home directory"
            )
        })?;

    let dir = std::path::PathBuf::from(home).join(".relictra");

    if !dir.is_dir() {
        fs::create_dir_all(&dir)?
    }

    Ok(dir)
}