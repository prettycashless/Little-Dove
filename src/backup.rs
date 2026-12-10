use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use zip::{write::SimpleFileOptions, ZipWriter};

/// Packs the database (and anything else worth keeping) into a single
/// zip. Written to a temporary file first so a download is always a
/// complete archive, never a half-written one.
pub fn backup_archive(db_path: &Path) -> Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let out_path = std::env::temp_dir().join(format!("dove-whisper-{stamp}.zip"));

    let file = fs::File::create(&out_path).context("could not create backup archive")?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for path in snapshot_files(db_path)? {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "file".to_string());
        zip.start_file(name, options)?;
        let bytes = fs::read(&path)?;
        std::io::Write::write_all(&mut zip, &bytes)?;
    }

    zip.finish()?;
    Ok(out_path)
}

/// SQLite in WAL mode keeps recent writes in a side file, so a plain copy
/// of the database could miss data. Taking the chance to checkpoint the
/// WAL first means the main file alone is complete.
fn snapshot_files(db_path: &Path) -> Result<Vec<PathBuf>> {
    let conn = rusqlite::Connection::open(db_path)?;
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_row| Ok(()))?;
    drop(conn);

    let mut files = vec![db_path.to_path_buf()];
    for suffix in ["-wal", "-shm"] {
        let side = PathBuf::from(format!("{}{suffix}", db_path.display()));
        if side.exists() {
            files.push(side);
        }
    }
    Ok(files)
}
