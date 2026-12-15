use std::{fs::File, path::Path};

use anyhow::Result;

use crate::cli::ReleaseArgs;

/// Require a single top-level index before creating the update file.
fn validate_index(zip: &zip::ZipArchive<File>, path: &Path) -> Result<()> {
    // zip 9 can fail to decode a filename. Don't silently skip unreadable entries.
    let mut index_count = 0;
    for name in zip.file_names() {
        if name? == "index.json" {
            index_count += 1;
        }
    }
    anyhow::ensure!(
        index_count == 1,
        "There should be exactly one index per dictionary @ {}",
        path.display()
    );
    Ok(())
}

/// Extract indexes from dictionary zips to support dictionary updates.
///
/// Paths look like:
///   `{dict_dir}/nb/ru/wtr-nb-ru.zip`
///
/// Extracted to:
///   `{index_dir}/wtr-nb-ru-index.json`
///
/// The `nb/ru` folders are dropped since indexes are intended to be used
/// as direct URLs for the Rikaitan upgrade machinery.
pub fn extract_indexes(rargs: &ReleaseArgs) -> Result<()> {
    let dict_dir = rargs.root_dir.join("dict");
    let index_dir = rargs.root_dir.join("index");

    std::fs::create_dir_all(&index_dir)?;
    println!("[index] Extracting indexes...");

    let mut n_indexes = 0;

    for entry in walkdir::WalkDir::new(&dict_dir)
        .max_depth(3)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "zip"))
    {
        let zip_path = entry.path();
        let stem = zip_path.file_stem().unwrap().to_string_lossy();
        let index_path = index_dir.join(format!("{stem}-index.json"));

        let file = File::open(zip_path)?;
        let mut zip = zip::ZipArchive::new(file)?;

        validate_index(&zip, zip_path)?;

        let mut src = zip.by_name("index.json")?;
        let mut dst = File::create(&index_path)?;
        std::io::copy(&mut src, &mut dst)?;
        n_indexes += 1;
    }

    println!("[index] Extracted {n_indexes} indexes");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, io::Write, process};
    use zip::{ZipWriter, write::SimpleFileOptions};

    /// Only a root index can supply the update URL, even if a nested index exists.
    #[test]
    fn extract_root_index() -> Result<()> {
        let root_dir = env::temp_dir().join(format!("wtr-index-{}", process::id()));
        fs::create_dir(&root_dir)?;
        let args = ReleaseArgs {
            root_dir,
            formats: vec![],
            editions: vec![],
        };
        let dir = args.root_dir.join("dict/ja/en");
        fs::create_dir_all(&dir)?;
        let output = args.root_dir.join("index/wtr-ja-en-index.json");
        let archive = dir.join("wtr-ja-en.zip");
        let mut zip = ZipWriter::new(File::create(&archive)?);
        zip.start_file("nested/index.json", SimpleFileOptions::default())?;
        zip.finish()?;
        assert!(extract_indexes(&args).is_err());
        assert!(!output.exists());

        let mut zip = ZipWriter::new(File::create(archive)?);
        zip.start_file("index.json", SimpleFileOptions::default())?;
        zip.write_all(b"{}")?;
        zip.finish()?;
        extract_indexes(&args)?;
        assert_eq!(fs::read(output)?, b"{}");
        fs::remove_dir_all(args.root_dir)?;
        Ok(())
    }
}
