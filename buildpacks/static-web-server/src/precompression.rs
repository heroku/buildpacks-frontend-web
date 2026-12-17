use brotli::CompressorReader;
use flate2::{write::GzEncoder, Compression};
use std::collections::HashSet;
use std::fs::{self, File, Metadata};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

const MIN_FILE_SIZE: u64 = 4 * 1024;

pub(crate) fn precompress_files(
    app_dir: &Path,
    doc_root: &Path,
    runtime_targets: &[String],
) -> io::Result<()> {
    let doc_root = app_dir.join(doc_root).canonicalize()?;
    let mut exclusions = HashSet::new();
    for target in runtime_targets {
        let target = app_dir.join(target.trim());
        reject_runtime_sidecars(&target)?;
        match target.canonicalize() {
            Ok(canonical) => {
                reject_runtime_sidecars(&canonical)?;
                exclusions.insert(canonical);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(error),
        }
    }
    precompress_directory(&doc_root, &exclusions)
}

fn reject_runtime_sidecars(target: &Path) -> io::Result<()> {
    for suffix in [".br", ".gz"] {
        let sidecar = sidecar_path(target, suffix);
        match fs::symlink_metadata(&sidecar) {
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    format!(
                        "remove sidecar for runtime config target: {}",
                        sidecar.display()
                    ),
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn precompress_directory(directory: &Path, exclusions: &HashSet<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            precompress_directory(&path, exclusions)?;
        } else if kind.is_file() && is_compressible(&path) && !exclusions.contains(&path) {
            let metadata = entry.metadata()?;
            if metadata.len() >= MIN_FILE_SIZE {
                write_sidecars(directory, &path, &metadata).map_err(|error| {
                    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
                })?;
            }
        }
    }
    Ok(())
}

fn is_compressible(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "css" | "html" | "js" | "json" | "mjs" | "svg" | "txt" | "wasm" | "xml"
            )
        })
}

fn write_sidecars(directory: &Path, source: &Path, metadata: &Metadata) -> io::Result<()> {
    let mut br = NamedTempFile::new_in(directory)?;
    let mut gzip = NamedTempFile::new_in(directory)?;
    let mut brotli = CompressorReader::new(File::open(source)?, 16 * 1024, 11, 22);
    let mut output = BufWriter::new(br.as_file_mut());
    io::copy(&mut brotli, &mut output)?;
    output.flush()?;
    drop(output);

    let mut input = BufReader::new(File::open(source)?);
    let mut gzip_encoder = GzEncoder::new(gzip.as_file_mut(), Compression::best());
    io::copy(&mut input, &mut gzip_encoder)?;
    gzip_encoder.finish()?;

    br.as_file().set_permissions(metadata.permissions())?;
    gzip.as_file().set_permissions(metadata.permissions())?;
    br.persist(sidecar_path(source, ".br"))?;
    gzip.persist(sidecar_path(source, ".gz"))?;
    Ok(())
}

fn sidecar_path(source: &Path, suffix: &str) -> PathBuf {
    let mut name = source.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn writes_and_refreshes_sidecars_only_for_eligible_files() {
        let app = tempfile::tempdir().expect("temporary app directory");
        let root = app.path().join("dist");
        fs::create_dir_all(root.join("assets")).expect("create assets directory");
        let eligible = root.join("assets/app.js");
        let runtime = root.join("index.html");
        let image = root.join("assets/image.png");
        let small = root.join("assets/short.css");
        let original = "let example = true;\n".repeat(1024);
        for file in [&eligible, &runtime, &image] {
            fs::write(file, &original).expect("write fixture");
        }
        fs::write(&small, "short").expect("write small fixture");

        let targets = ["dist/assets/../index.html".to_string()];
        precompress_files(app.path(), Path::new("dist"), &targets).expect("generate sidecars");
        let changed = original.replace("true", "false");
        fs::write(&eligible, &changed).expect("change original");
        precompress_files(app.path(), Path::new("dist"), &targets).expect("generate sidecars");

        let mut br = String::new();
        brotli::Decompressor::new(
            File::open(sidecar_path(&eligible, ".br")).expect("Brotli sidecar"),
            4096,
        )
        .read_to_string(&mut br)
        .expect("decode Brotli sidecar");
        let mut gzip = String::new();
        flate2::read::GzDecoder::new(
            File::open(sidecar_path(&eligible, ".gz")).expect("gzip sidecar"),
        )
        .read_to_string(&mut gzip)
        .expect("decode gzip sidecar");
        assert_eq!(br, changed);
        assert_eq!(gzip, changed);
        for skipped in [&runtime, &image, &small] {
            assert!(!sidecar_path(skipped, ".br").exists());
            assert!(!sidecar_path(skipped, ".gz").exists());
        }
    }

    #[test]
    fn rejects_existing_sidecars_for_runtime_targets() {
        let app = tempfile::tempdir().expect("temporary app directory");
        fs::write(app.path().join("index.html"), "runtime").expect("write runtime target");
        fs::write(app.path().join("index.html.br"), "stale").expect("write stale sidecar");
        let result = precompress_files(app.path(), Path::new("."), &["index.html".to_string()]);
        assert_eq!(
            result
                .expect_err("stale sidecar should fail the build")
                .kind(),
            io::ErrorKind::AlreadyExists
        );
    }
}
