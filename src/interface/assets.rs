use std::path::PathBuf;

pub fn get_asset_path(path: &str) -> PathBuf {
    let exe_dir = std::env::current_exe()
        .expect("Failed to locate executable")
        .parent()
        .expect("Executable has no parent directory")
        .to_path_buf();

    exe_dir.join("assets").join(path)
}
