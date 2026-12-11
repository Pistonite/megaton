
// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Contributors of https://github.com/Pistonite/megaton

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use cu::pre::*;

use crate::client::FtpClient;

/// A local file that should be uploaded to the target device.
pub struct UploadTask {
    pub local_path: PathBuf,
    pub target_path: String,
}

/// A directory on the target device that should be downloaded.
pub struct DownloadTask {
    pub local_path: PathBuf,
    pub target_path: String,
}

/// Convert a target-device path into a path relative to the mounted root.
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

// FTP backend
pub async fn ftp_upload(
    server: &str,
    profile: &str,
    tasks: &[UploadTask],
) -> cu::Result<()> {
    const BIG_FILE: usize = 0x4000000; // 64 MB
    let mut upload_path_maps = BTreeMap::<String, BTreeMap<String, Vec<u8>>>::new();
    let mut count = 0;
    for task in tasks {
        let local_path = &task.local_path;
        if !local_path.exists() {
            cu::bail!(
                "the file to upload does not exist; please ensure the '{profile}' profile is built: '{}'",
                local_path.display()
            );
        }

        let content = cu::fs::read(local_path)?;
        let target_path = Path::new(&task.target_path);

        let name = cu::check!(
            target_path.file_name_str(),
            "invalid target file path: '{}'",
            target_path.display()
        )?;

        let directory = cu::check!(
            target_path.parent(),
            "invalid target file path: '{}'",
            target_path.display()
        )?;

        let directory = directory.as_utf8()?;

        // Preserve the existing large-file handling.
        if content.len() >= BIG_FILE {
            let mut ftp = FtpClient::connect(server).await?;

            ftp.upload(
                directory,
                vec![(name.to_string(), content)],
            )
            .await?;

            ftp.quit().await;
            count += 1;
            continue;
        }

        upload_path_maps
            .entry(directory.to_string())
            .or_default()
            .insert(name.to_string(), content);
    }

    let mut ftp = FtpClient::connect(server).await?;

    for (directory, files) in upload_path_maps {
        let files = files.into_iter().collect::<Vec<_>>();
        count += files.len();

        ftp.upload(&directory, files).await?;
    }

    cu::info!("{count} files uploaded successfully");

    ftp.quit().await;
    Ok(())
}

pub async fn ftp_download(
    server: &str,
    tasks: &[DownloadTask],
    keep: bool,
) -> cu::Result<()> {
    let mut ftp = FtpClient::connect(server).await?;

    for task in tasks {
        ftp.download(
            &task.target_path,
            task.local_path.as_utf8()?,
            keep,
        )
        .await?;
    }

    ftp.quit().await;
    Ok(())
}

// Mounted-filesystem backend
pub fn copy_upload(
    root: &Path,
    profile: &str,
    tasks: &[UploadTask],
) -> cu::Result<()> {
    let mut count = 0;

    for task in tasks {
        if !task.local_path.exists() {
            cu::bail!(
                "the file to upload does not exist; please ensure the '{profile}' profile is built: '{}'",
                task.local_path.display()
            );
        }

        let relative = target_relative_path(&task.target_path)?;
        let destination = root.join(relative);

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

/// Recursively copy a directory into another directory.
///
/// This copies the contents of `source` into `destination`.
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

pub fn copy_download(
    root: &Path,
    tasks: &[DownloadTask],
    keep: bool,
) -> cu::Result<()> {
    let mut count = 0;

    for task in tasks {
        let relative = target_relative_path(&task.target_path)?;
        let source = root.join(relative);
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

        cu::info!(
            "copied {} -> {}",
            source.display(),
            destination.display()
        );

        count += 1;
    }

    cu::info!("{count} directories downloaded successfully");
    Ok(())
}
