use crate::{
    config::{Paths, Tool, atomic_write},
    gist::Gists,
    hash,
};
use anyhow::{Context, Result, bail};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn cache_path(paths: &Paths, name: &str, tool: &Tool) -> PathBuf {
    let directory = paths.cache.join(name);
    match &tool.revision {
        Some(revision) => directory.join(revision).join(&tool.file),
        None => directory.join(&tool.file),
    }
}

// Fail on symlinked tool/revision directories, rather than writing through them.
fn directory(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(()),
        Ok(_) => bail!(
            "cache directory is not a regular directory: {}",
            path.display()
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(fs::create_dir(path)?),
        Err(error) => Err(error.into()),
    }
}

pub fn check_existing(paths: &Paths, name: &str, tool: &Tool) -> Result<bool> {
    let path = cache_path(paths, name, tool);
    match fs::symlink_metadata(&path) {
        Ok(metadata) => {
            if !metadata.file_type().is_file() {
                bail!("cached script is not a regular file");
            }
            if hash(&fs::read(path)?) != tool.sha256 {
                bail!("cached script modified; refusing to overwrite {name}");
            }
            Ok(true)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

pub fn install(paths: &Paths, name: &str, tool: &Tool, bytes: &[u8]) -> Result<()> {
    if hash(bytes) != tool.sha256 {
        bail!("download does not match pinned SHA-256");
    }
    fs::create_dir_all(&paths.cache)?;
    directory(&paths.cache.join(name))?;
    if let Some(revision) = &tool.revision {
        directory(&paths.cache.join(name).join(revision))?;
    }
    if !check_existing(paths, name, tool)? {
        atomic_write(&cache_path(paths, name, tool), bytes)?;
    }
    Ok(())
}

pub fn sync(paths: &Paths, name: &str, tool: &Tool, client: &Gists) -> Result<()> {
    if check_existing(paths, name, tool)? {
        return Ok(());
    }
    let bytes = if let Some(id) = &tool.gist {
        client
            .download(id, &tool.file, tool.revision.as_deref())?
            .bytes
    } else {
        fs::read(tool.source.as_ref().context("missing local source")?)
            .context("local source unavailable")?
    };
    install(paths, name, tool, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn install_preserves_old_revision_and_rejects_tampering() {
        let home = tempfile::tempdir().unwrap();
        let paths = Paths {
            config: home.path().join("config"),
            cache: home.path().join("cache"),
        };
        let mut tool = Tool {
            source: None,
            gist: Some("abc123".into()),
            revision: Some("a".repeat(40)),
            file: "tool.py".into(),
            runtime: "python3".into(),
            description: String::new(),
            sha256: hash(b"old"),
        };
        install(&paths, "demo", &tool, b"old").unwrap();
        let old = cache_path(&paths, "demo", &tool);
        tool.revision = Some("b".repeat(40));
        tool.sha256 = hash(b"new");
        install(&paths, "demo", &tool, b"new").unwrap();
        assert_eq!(fs::read(old).unwrap(), b"old");
        assert!(install(&paths, "demo", &tool, b"wrong").is_err());
        fs::write(cache_path(&paths, "demo", &tool), b"tampered").unwrap();
        assert!(install(&paths, "demo", &tool, b"new").is_err());
    }
}
