use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

pub struct CrateWriter {
    output_dir: PathBuf,
}

/// Reject absolute paths and `..` components so a preset name or template
/// path cannot escape `output_dir` when joined.
fn validate_relative(path: &Path, what: &str) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{what} must not be empty"),
        ));
    }
    if path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{what} must be relative, got {path:?}"),
        ));
    }
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{what} must not contain '..' components, got {path:?}"),
            ));
        }
    }
    Ok(())
}

impl CrateWriter {
    pub fn new(output_dir: &Path) -> Self {
        Self {
            output_dir: output_dir.to_path_buf(),
        }
    }

    pub fn write(
        &self,
        design_name: &str,
        manifest: String,
        files: Vec<(PathBuf, String)>,
    ) -> io::Result<PathBuf> {
        validate_relative(Path::new(design_name), "design name")?;
        let crate_dir = self.output_dir.join(design_name);
        let src_dir = crate_dir.join("src");

        fs::create_dir_all(&src_dir)?;

        fs::write(crate_dir.join("Cargo.toml"), manifest)?;

        for (relative_path, content) in files {
            validate_relative(&relative_path, "file path")?;
            let full_path = crate_dir.join(&relative_path);
            if let Some(parent) = full_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&full_path, content)?;
        }

        Ok(crate_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_rejects_design_name_with_parent_dir() {
        let dir = tempfile::tempdir().unwrap();
        let writer = CrateWriter::new(dir.path());
        let err = writer.write("../escape", String::new(), vec![]).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        assert!(!dir.path().join("escape").exists());
    }

    #[test]
    fn write_rejects_absolute_design_name() {
        let dir = tempfile::tempdir().unwrap();
        let writer = CrateWriter::new(dir.path());
        let err = writer
            .write("/etc/passwd", String::new(), vec![])
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn write_rejects_file_path_with_parent_dir() {
        let dir = tempfile::tempdir().unwrap();
        let writer = CrateWriter::new(dir.path());
        let err = writer
            .write(
                "ok",
                String::new(),
                vec![(PathBuf::from("../escape/Cargo.toml"), "x".into())],
            )
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn write_accepts_normal_names() {
        let dir = tempfile::tempdir().unwrap();
        let writer = CrateWriter::new(dir.path());
        let out = writer
            .write(
                "my-crate",
                "[package]\n".to_string(),
                vec![(PathBuf::from("src/lib.rs"), "pub fn f() {}\n".to_string())],
            )
            .unwrap();
        assert_eq!(out, dir.path().join("my-crate"));
        assert!(out.join("Cargo.toml").exists());
        assert!(out.join("src").join("lib.rs").exists());
    }
}