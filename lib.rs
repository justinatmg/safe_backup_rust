use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn sanitize_basename(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("filename is empty".into());
    }
    if trimmed.len() > 100 {
        return Err("filename too long (max 100)".into());
    }
    if trimmed.contains(std::path::MAIN_SEPARATOR) {
        return Err("path separators not allowed".into());
    }
    if trimmed.contains("..") {
        return Err("parent directory segments not allowed".into());
    }
    if trimmed.chars().any(|c| {
        !(c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    }) {
        return Err("only [A-Za-z0-9._-] allowed".into());
    }
    Ok(trimmed.to_string())
}

pub fn resolve_safe_path(basename: &str) -> PathBuf {
    Path::new(basename).to_path_buf()
}

fn log_action(action: &str, target: &Path, outcome: &str) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("logfile.txt")?;

    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let line = format!("{ts},action={action},target={},result={outcome}\n", target.display());
    file.write_all(line.as_bytes())
}

pub fn backup_file(name: &str) -> Result<PathBuf, String> {
    let clean = sanitize_basename(name)?;
    let src = resolve_safe_path(&clean);
    let dst = Path::new(&format!("{}.bak", clean)).to_path_buf();

    if !src.is_file() {
        log_action("backup", &src, "source_missing").ok();
        return Err("source file does not exist".into());
    }
    if dst.exists() {
        log_action("backup", &dst, "dest_exists").ok();
        return Err("backup destination already exists".into());
    }

    fs::copy(&src, &dst).map_err(|e| format!("copy failed: {e}"))?;
    if let Ok(mut f) = OpenOptions::new().write(true).open(&dst) {
        f.sync_all().ok();
    }

    log_action("backup", &dst, "ok").ok();
    Ok(dst)
}

pub fn restore_file(name: &str) -> Result<PathBuf, String> {
    let clean: String = sanitize_basename(name)?;
    let dst: PathBuf = resolve_safe_path(&clean);
    // OWN the path for "<name>.bak" so no temporary reference issues
    let bak: PathBuf = PathBuf::from(format!("{}.bak", &clean));

    if !bak.is_file() {
        log_action("restore", &bak, "backup_missing").ok();
        return Err("backup file does not exist".into());
    }
    if dst.exists() {
        log_action("restore", &dst, "dest_exists").ok();
        return Err("destination file already exists".into());
    }

    std::fs::copy(&bak, &dst).map_err(|e| format!("copy failed: {e}"))?;
    if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(&dst) {
        f.sync_all().ok();
    }
    log_action("restore", &dst, "ok").ok();
    Ok(dst)
}


pub fn delete_file(name: &str) -> Result<PathBuf, String> {
    let clean = sanitize_basename(name)?;
    let src = resolve_safe_path(&clean);
    if !src.is_file() {
        log_action("delete", &src, "missing").ok();
        return Err("file does not exist".into());
    }

    let trash_dir = Path::new("trash");
    fs::create_dir_all(trash_dir).map_err(|e| format!("cannot create trash dir: {e}"))?;

    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let trashed = trash_dir.join(format!("{clean}.{ts}.deleted"));

    fs::rename(&src, &trashed).map_err(|e| format!("move to trash failed: {e}"))?;
    log_action("delete", &trashed, "ok").ok();
    Ok(trashed)
}

pub fn read_to_string(name: &str) -> Result<String, String> {
    let clean = sanitize_basename(name)?;
    let path = resolve_safe_path(&clean);
    let mut s = String::new();
    let mut f = File::open(&path).map_err(|e| format!("open failed: {e}"))?;
    f.read_to_string(&mut s).map_err(|e| format!("read failed: {e}"))?;
    Ok(s)
}
