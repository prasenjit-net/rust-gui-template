//! Reading and writing files without ever leaving half of one behind.
use crate::Checklist;
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error("cannot read {}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("cannot open {}: {source}", path.display())]
    Format {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("cannot save {}: {source}", path.display())]
    Write { path: PathBuf, source: io::Error },
}

pub fn load(path: &Path) -> Result<Checklist, FileError> {
    let text = fs::read_to_string(path).map_err(|source| FileError::Read {
        path: path.into(),
        source,
    })?;
    Checklist::from_json(&text).map_err(|source| FileError::Format {
        path: path.into(),
        source,
    })
}

pub fn save(path: &Path, list: &Checklist) -> Result<(), FileError> {
    let text = list.to_json().map_err(io::Error::from);
    text.and_then(|text| write_atomically(path, text.as_bytes()))
        .map_err(|source| FileError::Write {
            path: path.into(),
            source,
        })
}

/// Save data of the app itself, such as its settings, readable by the user only.
pub fn save_private(path: &Path, bytes: &[u8]) -> Result<(), FileError> {
    let write = || {
        let directory = path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(directory)?;
        // Temporary files are private, and keep that when renamed.
        let mut staged = tempfile::NamedTempFile::new_in(directory)?;
        staged.write_all(bytes)?;
        staged.persist(path)?;
        Ok(())
    };
    write().map_err(|source| FileError::Write {
        path: path.into(),
        source,
    })
}

/// Replace the file in one step, so a crash or full disk leaves the old one.
fn write_atomically(path: &Path, bytes: &[u8]) -> io::Result<()> {
    // Write through a symlink instead of replacing the link itself.
    let target = match fs::canonicalize(path) {
        Ok(target) => target,
        Err(error) if error.kind() == io::ErrorKind::NotFound => path.to_path_buf(),
        Err(error) => return Err(error),
    };
    let directory = match target.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let mut builder = tempfile::Builder::new();
    builder.prefix(".saving-");
    // Temporary files are private by default; a new document should follow the
    // umask like any other file.
    #[cfg(unix)]
    let ordinary = {
        use std::os::unix::fs::PermissionsExt;
        fs::Permissions::from_mode(0o666)
    };
    #[cfg(unix)]
    builder.permissions(ordinary);
    let mut staged = builder.tempfile_in(directory)?;
    staged.write_all(bytes)?;
    if let Ok(metadata) = fs::metadata(&target) {
        if metadata.permissions().readonly() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the file is read-only",
            ));
        }
        staged.as_file().set_permissions(metadata.permissions())?;
    }
    staged.as_file().sync_all()?;
    staged.persist(&target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_reloads_without_leftovers() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("list.json");
        let list = Checklist::sample();
        save(&path, &list).unwrap();
        save(&path, &list).unwrap();
        assert_eq!(load(&path).unwrap(), list);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn errors_name_the_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("missing.json");
        assert!(
            load(&path)
                .unwrap_err()
                .to_string()
                .contains("missing.json")
        );
        fs::write(&path, "[]").unwrap();
        assert!(matches!(load(&path), Err(FileError::Format { .. })));
    }

    #[test]
    fn private_files_get_their_folder() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("new/settings.json");
        save_private(&path, b"{}").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"{}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[cfg(unix)]
    #[test]
    fn saving_keeps_permissions_and_symlinks() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let directory = tempfile::tempdir().unwrap();
        let real = directory.path().join("real.json");
        let link = directory.path().join("link.json");
        fs::write(&real, "{}").unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o640)).unwrap();
        symlink(&real, &link).unwrap();
        save(&link, &Checklist::sample()).unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        let mode = fs::metadata(&real).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640);

        fs::set_permissions(&real, fs::Permissions::from_mode(0o440)).unwrap();
        assert!(save(&real, &Checklist::sample()).is_err());
    }
}
