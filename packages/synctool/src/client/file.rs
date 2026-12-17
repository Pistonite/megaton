// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Contributors of https://github.com/Pistonite/megaton

use std::fs;
use std::path::{Component, Path, PathBuf};

use cu::pre::*;

use crate::client::{Client, DownloadTask, UploadTask};

pub(crate) struct FileConn {
    root: PathBuf,
}

impl FileConn {
    pub(crate) fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl Client for FileConn {
    async fn upload(&self, profile: &str, tasks: &[UploadTask]) -> cu::Result<()> {
        let mut count = 0;

        for task in tasks {
            if !task.local_path.exists() {
                cu::bail!(
                    "the file to upload does not exist; please ensure the '{profile}' profile is built: '{}'",
                    task.local_path.display()
                );
            }

            let relative = target_relative_path(&task.target_path)?;
            let destination = self.root.join(relative);

            if let Some(parent) = destination.parent() {
                cu::check!(
                    fs::create_dir_all(parent),
                    "failed to create destination directory '{}'",
                    parent.display()
                )?;
            }

            cu::check!(
                fs::copy(&task.local_path, &destination),
                "failed to copy '{}' to '{}'",
                task.local_path.display(),
                destination.display()
            )?;

            cu::info!(
                "copied {} -> {}",
                task.local_path.display(),
                destination.display()
            );

            count += 1;
        }

        cu::info!("{count} files copied to the target filesystem");
        Ok(())
    }

    async fn download(&self, tasks: &[DownloadTask], keep: bool) -> cu::Result<()> {
        let mut count = 0;

        for task in tasks {
            let relative = target_relative_path(&task.target_path)?;
            let source = self.root.join(relative);
            let destination = &task.local_path;

            if !source.is_dir() {
                cu::warn!(
                    "skipping '{}': source directory does not exist",
                    source.display()
                );
                continue;
            }

            copy_directory(&source, destination)?;

            if !keep {
                cu::check!(
                    fs::remove_dir_all(&source),
                    "failed to remove source directory '{}'",
                    source.display()
                )?;
            }

            cu::info!("copied {} -> {}", source.display(), destination.display());

            count += 1;
        }

        cu::info!("{count} directories downloaded successfully");
        Ok(())
    }
}

fn target_relative_path(path: &str) -> cu::Result<PathBuf> {
    let mut result = PathBuf::new();

    for component in Path::new(path).components() {
        match component {
            Component::RootDir | Component::CurDir => {}
            Component::Normal(part) => result.push(part),
            Component::ParentDir | Component::Prefix(_) => {
                cu::bail!("invalid target path: '{}'", path);
            }
        }
    }

    Ok(result)
}

fn copy_directory(source: &Path, destination: &Path) -> cu::Result<()> {
    cu::check!(
        fs::create_dir_all(destination),
        "failed to create directory '{}'",
        destination.display()
    )?;

    let entries = cu::check!(
        fs::read_dir(source),
        "failed to read directory '{}'",
        source.display()
    )?;

    for entry in entries {
        let entry = cu::check!(
            entry,
            "failed to read an entry in '{}'",
            source.display()
        )?;

        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());

        let file_type = cu::check!(
            entry.file_type(),
            "failed to inspect '{}'",
            source_path.display()
        )?;

        if file_type.is_dir() {
            copy_directory(&source_path, &destination_path)?;
        } else if file_type.is_file() {
            if let Some(parent) = destination_path.parent() {
                cu::check!(
                    fs::create_dir_all(parent),
                    "failed to create '{}'",
                    parent.display()
                )?;
            }

            cu::check!(
                fs::copy(&source_path, &destination_path),
                "failed to copy '{}' to '{}'",
                source_path.display(),
                destination_path.display()
            )?;
        } else {
            cu::bail!(
                "unsupported filesystem entry: '{}'",
                source_path.display()
            );
        }
    }

    Ok(())
}
