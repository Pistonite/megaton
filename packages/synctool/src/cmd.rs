// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Contributors of https://github.com/Pistonite/megaton

use cu::pre::*;

use megaton_config::cmd::AsProfileFlag;
use megaton_config::config_file::{Config, ConfigLoadOpts };

use std::path::PathBuf;

use clap::ValueEnum;
use crate::transfer::{
    self,
    DownloadTask,
    UploadTask,
};

/// The `sync` command
#[derive(clap::Parser)]
pub struct Cmd {
    #[clap(subcommand)]
    command: SubCmd,
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum Transport {
    #[default]
    Ftp,
    Copy,
}

impl Cmd {
    pub fn run(self, dir: Option<String>) -> cu::Result<()> {
        cu::co::spawn(async move { self.run_async(dir.as_deref()).await }).join()??;
        Ok(())
    }
    pub async fn run_async(self, dir: Option<&str>) -> cu::Result<()> {
        match self.command {
            SubCmd::Upload { common } => {
                let config = common.load_config(dir)?;
                let ftp_config = config.ftp_config()?;

                let profile = &config.project.profile;
                let tasks = make_upload_tasks(ftp_config);

                match common.transport {
                    Transport::Ftp => {
                let server = get_server(common.server)?;

                        cu::check!(
                            transfer::ftp_upload(&server, profile, &tasks).await,
                            "upload failed"
                        )?;
                    }

                    Transport::Copy => {
                        let root = require_root(common.root)?;

                cu::check!(
                            transfer::copy_upload(&root, profile, &tasks),
                    "upload failed"
                )?;
            }
                }
            }

            SubCmd::Download { delete, common } => {
                let config = common.load_config(dir)?;
                let ftp_config = config.ftp_config()?;

                let tasks = make_download_tasks(ftp_config);
                let keep = !delete;

                match common.transport {
                    Transport::Ftp => {
                let server = get_server(common.server)?;

                        cu::check!(
                            transfer::ftp_download(&server, &tasks, keep).await,
                            "download failed"
                        )?;
                    }

                    Transport::Copy => {
                        let root = require_root(common.root)?;

                cu::check!(
                            transfer::copy_download(&root, &tasks, keep),
                    "download failed"
                )?;
            }
        }
            }
        }

        Ok(())
    }
}

impl AsRef<cu::cli::Flags> for Cmd {
    fn as_ref(&self) -> &cu::cli::Flags {
        match &self.command {
            SubCmd::Upload { common } => &common.common,
            SubCmd::Download { common, .. } => &common.common,
        }
    }
}

/// Subcommands for the `ftp` command
#[derive(clap::Parser)]
pub enum SubCmd {
    /// Upload the configured files [default: the built artifacts]
    Upload {
        #[clap(flatten)]
        common: CommonOpts,
    },
    /// Download the configured files [default: crash reports and logs]
    Download {
        /// Also delete the logs on the remote after downloading them
        #[clap(short = 'd', long)]
        delete: bool,

        #[clap(flatten)]
        common: CommonOpts,
    },
}

impl AsProfileFlag for SubCmd {
    fn as_profile_mut(&mut self) -> Option<&mut Option<String>> {
        match self {
            SubCmd::Upload { common } => common.as_profile_mut(),
            SubCmd::Download { common, .. } => common.as_profile_mut(),
        }
    }
}

#[derive(clap::Parser, AsRef)]
pub struct CommonOpts {
    /// The profile for selecting what to upload or download
    #[clap(short = 'p', long)]
    profile: Option<String>,

    /// Transfer mechanism to use
    #[clap(long, value_enum, default_value_t = Transport::Ftp)]
    transport: Transport,

    /// The FTP server location, in the form of <hostname>[:<port>].
    ///
    /// If port is omitted, it defaults to 5000, which is the default for ftpd.
    /// You can also use the MEGATON_NS_SERVER environment variable to set this
    #[clap(short = 's', long)]
    server: Option<String>,

    /// Root directory of the mounted target filesystem
    #[clap(long)]
    root: Option<PathBuf>,

    #[clap(flatten)]
    #[as_ref]
    common: cu::cli::Flags,
}
impl CommonOpts {
    fn load_config(&self, config_path: Option<&str>) -> cu::Result<Config> {
        let opts = ConfigLoadOpts {
            resolve: true,
            validate: true,
            cli_profile: self.profile.as_deref(),
            toolchain: None, // ftp tool does not need the toolchain to be resolved
        };
        Config::new_from_project(config_path, opts)
    }
}

impl AsProfileFlag for CommonOpts {
    fn as_profile_mut(&mut self) -> Option<&mut Option<String>> {
        Some(&mut self.profile)
    }
}

fn make_upload_tasks(
    config: &megaton_config::config_file::FtpConfig,
) -> Vec<UploadTask> {
    config
        .resolved_upload_tasks()
        .iter()
        .map(|task| UploadTask {
            local_path: task.local_path.clone(),
            target_path: task.server_path.clone(),
        })
        .collect()
}

fn make_download_tasks(
    config: &megaton_config::config_file::FtpConfig,
) -> Vec<DownloadTask> {
    config
        .resolved_download_tasks()
        .iter()
        .map(|task| DownloadTask {
            local_path: task.local_path.clone(),
            target_path: task.server_path.clone(),
        })
        .collect()
}

#[cu::context("failed to get server address")]
fn get_server(server: Option<String>) -> cu::Result<String> {
    let mut server = server.unwrap_or_default();
    if server.is_empty() {
        server = cu::env_var("MEGATON_NS_SERVER")?;
        if server.is_empty() {
            cu::bail!(
                "please set the server (hostname[:port]) using the --server flag or MEGATON_NS_SERVER environment variable"
            );
        }
    }
    // parse the optional port if any
    let (hostname, port) = match server.rfind(':') {
        None => (server.as_str(), None),
        Some(i) => {
            let port = &server[i + 1..];
            if port.chars().any(|c| !c.is_numeric()) {
                (server.as_str(), None)
            } else {
                (&server[..i], Some(port))
            }
        }
    };
    let port = port.unwrap_or("5000");
    Ok(format!("{hostname}:{port}"))
}

fn require_root(root: Option<PathBuf>) -> cu::Result<PathBuf> {
    let root = cu::check!(
        root,
        "file-copy transport requires --root"
    )?;

    if !root.is_dir() {
        cu::bail!(
            "target filesystem root does not exist or is not a directory: '{}'",
            root.display()
        );
    }

    Ok(root)
}