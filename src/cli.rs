use clap::{Parser, Subcommand};
use std::{ffi::OsString, path::PathBuf};

#[derive(Parser)]
#[command(
    name = "oldowan",
    version,
    about = "Your personal toolkit, powered by GitHub Gists"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize the local toolkit.
    Init,
    /// Cache one local script or public Gist file, without executing it.
    Add {
        #[arg(
            required_unless_present = "local",
            conflicts_with = "local",
            requires = "file"
        )]
        gist: Option<String>,
        #[arg(long, conflicts_with_all = ["file", "revision"])]
        local: Option<PathBuf>,
        #[arg(long, requires = "gist")]
        file: Option<String>,
        #[arg(long, requires = "gist")]
        revision: Option<String>,
        #[arg(long)]
        name: String,
        /// Interpreter executable, not a shell command.
        #[arg(long)]
        runtime: String,
        #[arg(long, default_value = "")]
        description: String,
    },
    /// List registered tools.
    List {
        #[arg(long)]
        names: bool,
    },
    /// Show registration details as TOML.
    Info { name: String },
    /// Execute the verified local copy, forwarding arguments and standard I/O.
    Run {
        name: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
    /// Unregister a tool and remove its cached copy.
    Remove { name: String },
    /// Check cached scripts and interpreter availability without running them.
    Doctor,
    /// Restore missing cached files at their pinned revision; never update.
    Sync,
    /// Preview a Gist revision; accept with --revision SHA --yes.
    Update {
        name: String,
        #[arg(long)]
        revision: Option<String>,
        #[arg(long, requires = "revision")]
        yes: bool,
    },
}
