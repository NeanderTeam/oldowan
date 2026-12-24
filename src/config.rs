use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub kit: Kit,
    #[serde(default)]
    pub tools: BTreeMap<String, Tool>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    pub name: String,
    pub version: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gist: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    pub file: String,
    pub runtime: String,
    pub sha256: String,
    #[serde(default)]
    pub description: String,
}

pub struct Paths {
    pub config: PathBuf,
    pub cache: PathBuf,
}

impl Paths {
    pub fn discover() -> Result<Self> {
        if let Some(home) = env::var_os("OLDOWAN_HOME") {
            let home = env::current_dir()?.join(home);
            return Ok(Self {
                config: home.join("config"),
                cache: home.join("cache/tools"),
            });
        }
        Ok(Self {
            config: dirs::config_dir()
                .context("cannot locate config directory")?
                .join("oldowan"),
            cache: dirs::cache_dir()
                .context("cannot locate cache directory")?
                .join("oldowan/tools"),
        })
    }

    pub fn manifest(&self) -> PathBuf {
        self.config.join("oldowan.toml")
    }

    pub fn load(&self) -> Result<Manifest> {
        let manifest: Manifest = toml::from_str(
            &fs::read_to_string(self.manifest())
                .context("cannot read manifest; run `oldowan init` first")?,
        )?;
        if manifest.kit.version != 1 {
            bail!("unsupported manifest version");
        }
        for (name, tool) in &manifest.tools {
            validate_name(name)?;
            validate_name(&tool.file)?;
            match (&tool.source, &tool.gist, &tool.revision) {
                (Some(_), None, None) => {}
                (None, Some(id), Some(revision)) => {
                    crate::gist::validate_id(id)?;
                    crate::gist::validate_revision(revision)?;
                }
                _ => bail!("{name}: expected local source OR gist with pinned revision"),
            }
            if tool.runtime.trim().is_empty() {
                bail!("empty runtime for {name}");
            }
            if tool.sha256.len() != 64 || !tool.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
                bail!("invalid SHA-256 for {name}");
            }
        }
        Ok(manifest)
    }

    pub fn save(&self, manifest: &Manifest) -> Result<()> {
        atomic_write(
            &self.manifest(),
            toml::to_string_pretty(manifest)?.as_bytes(),
        )
    }
}

pub fn validate_name(name: &str) -> Result<()> {
    if name.is_empty()
        || !name.as_bytes()[0].is_ascii_alphanumeric()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        bail!(
            "invalid name: {name}; use ASCII letters, numbers, dots, hyphens or underscores, starting with a letter or number"
        );
    }
    Ok(())
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut temporary = tempfile::NamedTempFile::new_in(path.parent().context("missing parent")?)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path)?;
    Ok(())
}
