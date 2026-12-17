// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Contributors of https://github.com/Pistonite/megaton

use std::collections::BTreeMap;
use std::path::Path;

use cu::pre::*;

use crate::client::{Client, DownloadTask, UploadTask};

use mtp_rs::{ObjectHandle, Storage, mtp::MtpDevice};

pub(crate) struct MtpConn {

}

impl MtpConn {
    pub(crate) fn new() -> Self {
        Self { }
    }
}

impl Client for MtpConn {
    async fn upload(&self, profile: &str, tasks: &[UploadTask]) -> cu::Result<()> {
        // Open the first MTP device
        let device = MtpDevice::open_first().await?;
        let storages = device.storages().await?;
        let card = cu::check!(
            storages.first(),
            "There are no storages on this device"
        );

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

            let directory = cu::check!(
                target_path.parent(),
                "invalid target file path: '{}'",
                target_path.display()
            )?;
        }

        // Get storages
        for storage in device.storages().await? {
            println!("Storage: {} ({} free)",
                    storage.info().description,
                    storage.info().free_space);

            // List root folder
            for obj in storage.list_objects(None).await? {
                let kind = if obj.is_folder() { "DIR " } else { "FILE" };
                println!("  {} {} ({} bytes)", kind, obj.filename, obj.size);
            }
        }
        Ok(())
    }

    async fn download(&self, tasks: &[DownloadTask], keep: bool) -> cu::Result<()> {
        Ok(())
    }
}

async fn resolve_dir_handle(
    storage: &Storage,
    dir_path: &Path,
    create_missing: bool,
) -> cu::Result<Option<ObjectHandle>> {
    let mut current_parent: Option<ObjectHandle> = None;

    for component in dir_path.components() {
        let name = component.as_os_str().to_string_lossy();
        if name == "/" || name.is_empty() {
            continue;
        }

        // List objects in the current folder
        let objects = storage.list_objects(current_parent).await?;

        // Find an existing subfolder matching this path segment
        let existing_folder = objects
            .iter()
            .find(|obj| obj.is_folder() && obj.filename == name);

        current_parent = match existing_folder {
            Some(folder) => Some(folder.handle),
            None if create_missing => {
                // Create the folder if your device/mtp-rs version exposes create_folder
                let new_handle = storage.create_folder(current_parent, &name).await?;
                Some(new_handle)
            }
            None => return Err(format!("Directory not found on device: {name}").into()),
        };
    }

    Ok(current_parent)
}