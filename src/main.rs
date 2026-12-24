mod cli;
mod config;
mod gist;
mod remote;

use anyhow::{Context, Result, bail};
use clap::Parser;
use cli::{Cli, Commands};
use config::{Kit, Manifest, Paths, Tool, atomic_write, validate_name};
use fs2::FileExt;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, process::Command};

fn main() {
    match execute() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("Error: {error:#}");
            std::process::exit(1);
        }
    }
}

fn execute() -> Result<i32> {
    let cli = Cli::parse();
    let paths = Paths::discover()?;
    fs::create_dir_all(&paths.config)?;
    // Serialize registry operations; release before executing user programs.
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(paths.config.join(".lock"))?;
    lock.lock_exclusive()?;
    if matches!(cli.command, Commands::Init) {
        if paths.manifest().exists() {
            paths.load()?;
            println!("Already initialized: {}", paths.manifest().display());
        } else {
            paths.save(&Manifest {
                kit: Kit {
                    name: "Personal toolkit".into(),
                    version: 1,
                },
                tools: BTreeMap::new(),
            })?;
            println!("Initialized {}", paths.manifest().display());
        }
        return Ok(0);
    }
    let mut manifest = paths.load()?;
    match cli.command {
        Commands::Add {
            local,
            name,
            runtime,
            description,
            gist,
            file,
            revision,
        } => {
            validate_name(&name)?;
            if manifest.tools.contains_key(&name) {
                bail!("tool already registered: {name}");
            }
            if runtime.trim().is_empty() {
                bail!("runtime cannot be empty");
            }
            if let Some(id) = gist {
                let file = file.context("--file is required for Gists")?;
                let downloaded = gist::Gists::new()?.download(&id, &file, revision.as_deref())?;
                let tool = Tool {
                    source: None,
                    gist: Some(id.to_lowercase()),
                    revision: Some(downloaded.revision),
                    file,
                    runtime,
                    sha256: hash(&downloaded.bytes),
                    description,
                };
                remote::install(&paths, &name, &tool, &downloaded.bytes)?;
                manifest.tools.insert(name.clone(), tool);
                paths.save(&manifest)?;
                println!(
                    "Registered {name}; no code executed. Inspect with `oldowan info {name}`."
                );
                return Ok(0);
            }
            let source = fs::canonicalize(local.context("--local or Gist ID required")?)
                .context("cannot locate source script")?;
            if !source.is_file() {
                bail!("source must be a regular file");
            }
            let file = source
                .file_name()
                .and_then(|s| s.to_str())
                .context("invalid filename")?
                .to_owned();
            validate_name(&file)?;
            let bytes = fs::read(&source)?;
            let directory = paths.cache.join(&name);
            fs::create_dir_all(&paths.cache)?;
            // Refuse stale or symlinked destinations rather than overwriting them.
            fs::create_dir(&directory)
                .context("cache destination already exists or is inaccessible")?;
            let result = (|| -> Result<()> {
                atomic_write(&directory.join(&file), &bytes)?;
                manifest.tools.insert(
                    name.clone(),
                    Tool {
                        source: Some(source),
                        gist: None,
                        revision: None,
                        file,
                        runtime,
                        sha256: hash(&bytes),
                        description,
                    },
                );
                paths.save(&manifest)
            })();
            if result.is_err() {
                let _ = fs::remove_dir_all(&directory);
            }
            result?;
            println!("Registered {name}; no code executed.");
        }
        Commands::List { names } => {
            if names {
                for name in manifest.tools.keys() {
                    println!("{name}");
                }
            } else {
                let rows: Vec<_> = manifest
                    .tools
                    .iter()
                    .map(|(name, tool)| {
                        (
                            name.to_string(),
                            tool.runtime.to_string(),
                            tool.description.to_string(),
                        )
                    })
                    .collect();
                print!("{}", format_tool_list(&rows));
            }
        }
        Commands::Info { name } => {
            let tool = manifest.tools.get(&name).context("tool not registered")?;
            print!("{}", toml::to_string_pretty(tool)?);
        }
        Commands::Run { name, args } => {
            let tool = manifest.tools.get(&name).context("tool not registered")?;
            let script = verified_path(&paths, &name, tool)?;
            let interpreter =
                which::which(&tool.runtime).context("interpreter not found or not executable")?;
            drop(lock);
            let status = Command::new(interpreter)
                .arg(script)
                .args(args)
                .status()
                .context("could not launch interpreter")?;
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                return Ok(status
                    .code()
                    .unwrap_or_else(|| 128 + status.signal().unwrap_or(1)));
            }
            #[cfg(not(unix))]
            return Ok(status.code().unwrap_or(1));
        }
        Commands::Remove { name } => {
            if manifest.tools.remove(&name).is_none() {
                bail!("tool not registered: {name}");
            }
            paths.save(&manifest)?;
            let directory = paths.cache.join(&name);
            match fs::symlink_metadata(&directory) {
                Ok(metadata) if metadata.file_type().is_symlink() => fs::remove_file(directory)?,
                Ok(_) => fs::remove_dir_all(directory)?,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
            println!("Removed {name}");
        }
        Commands::Doctor => {
            let mut failed = false;
            for (name, tool) in &manifest.tools {
                let result = verified_path(&paths, name, tool)
                    .and_then(|_| which::which(&tool.runtime).context("interpreter unavailable"));
                match result {
                    Ok(_) => println!("{name}: OK"),
                    Err(error) => {
                        eprintln!("{name}: {error:#}");
                        failed = true;
                    }
                }
            }
            if failed {
                return Ok(1);
            }
        }
        Commands::Sync => {
            let client = gist::Gists::new()?;
            let mut failed = false;
            for (name, tool) in &manifest.tools {
                match remote::sync(&paths, name, tool, &client) {
                    Ok(()) => println!("{name}: OK (pinned)"),
                    Err(error) => {
                        eprintln!("{name}: {error:#}");
                        failed = true;
                    }
                }
            }
            if failed {
                return Ok(1);
            }
        }
        Commands::Update {
            name,
            revision,
            yes,
        } => {
            let mut tool = manifest
                .tools
                .get(&name)
                .context("tool not registered")?
                .clone();
            let id = tool
                .gist
                .as_deref()
                .context("update supports Gists only; re-add local scripts explicitly")?;
            let downloaded = gist::Gists::new()?.download(id, &tool.file, revision.as_deref())?;
            if !yes {
                println!(
                    "Current revision: {}\nCandidate revision: {}\nSHA-256: {}\n--- candidate source (escaped) ---",
                    tool.revision.as_deref().unwrap_or(""),
                    downloaded.revision,
                    hash(&downloaded.bytes)
                );
                for line in String::from_utf8_lossy(&downloaded.bytes).lines() {
                    println!("{}", line.escape_debug());
                }
                println!(
                    "--- end ---\nAccept with: oldowan update {name} --revision {} --yes",
                    downloaded.revision
                );
                return Ok(0);
            }
            // Do not overwrite locally modified cached code during an update.
            remote::check_existing(&paths, &name, &tool)?;
            tool.revision = Some(downloaded.revision);
            tool.sha256 = hash(&downloaded.bytes);
            remote::install(&paths, &name, &tool, &downloaded.bytes)?;
            manifest.tools.insert(name.clone(), tool);
            paths.save(&manifest)?;
            println!("Updated {name}; no code executed.");
        }
        Commands::Init => unreachable!(),
    }
    Ok(0)
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn verified_path(paths: &Paths, name: &str, tool: &Tool) -> Result<std::path::PathBuf> {
    let path = remote::cache_path(paths, name, tool);
    let bytes = fs::read(&path).context("cached script missing or unreadable")?;
    if hash(&bytes) != tool.sha256 {
        bail!("integrity check failed for {name}; refusing execution");
    }
    Ok(path)
}

fn format_tool_list(rows: &[(String, String, String)]) -> String {
    let width = |s: &str| s.chars().count();
    let name_w = rows.iter().map(|r| width(&r.0)).max().unwrap_or(0);
    let runtime_w = rows.iter().map(|r| width(&r.1)).max().unwrap_or(0);

    let mut out = String::new();
    for (name, runtime, description) in rows {
        let line = format!("{name:<name_w$}  {runtime:<runtime_w$}  {description}");
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(n: &str, r: &str, d: &str) -> (String, String, String) {
        (n.into(), r.into(), d.into())
    }

    #[test]
    fn aligns_names_and_runtimes_of_different_lengths() {
        let out = format_tool_list(&[
            row("genpass", "python", "Generate a password"),
            row("httpcode", "bash", "Explain an HTTP status"),
        ]);
        assert_eq!(
            out,
            "genpass   python  Generate a password\n\
             httpcode  bash    Explain an HTTP status\n"
        );
    }

    #[test]
    fn keeps_tools_with_empty_descriptions() {
        let out = format_tool_list(&[
            row("genpass", "python", ""),
            row("httpcode", "bash", "Explain an HTTP status"),
        ]);
        assert_eq!(
            out,
            "genpass   python\n\
             httpcode  bash    Explain an HTTP status\n"
        );
    }

    #[test]
    fn empty_manifest_prints_nothing() {
        assert_eq!(format_tool_list(&[]), "");
    }
}
