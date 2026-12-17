// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Contributors of https://github.com/Pistonite/megaton

use std::path::PathBuf;

use crate::client::{Client, DownloadTask, FileConn, FtpConn, MtpConn, UploadTask};

enum Backend {
    Ftp(FtpConn),
    File(FileConn),
    Mtp(MtpConn),
}

pub(crate) struct TransferConn(Backend);

impl TransferConn {
    pub(crate) fn ftp(server: String) -> Self {
        Self(Backend::Ftp(FtpConn::new(server)))
    }

    pub(crate) fn file(root: PathBuf) -> Self {
        Self(Backend::File(FileConn::new(root)))
    }

    pub(crate) fn mtp() -> Self {
        Self(Backend::Mtp(MtpConn::new()))
    }
}

impl Client for TransferConn {
    async fn upload(&self, profile: &str, tasks: &[UploadTask]) -> cu::Result<()> {
        match &self.0 {
            Backend::Ftp(conn) => conn.upload(profile, tasks).await,
            Backend::File(conn) => conn.upload(profile, tasks).await,
            Backend::Mtp(conn) => conn.upload(profile, tasks).await,
        }
    }

    async fn download(&self, tasks: &[DownloadTask], keep: bool) -> cu::Result<()> {
        match &self.0 {
            Backend::Ftp(conn) => conn.download(tasks, keep).await,
            Backend::File(conn) => conn.download(tasks, keep).await,
            Backend::Mtp(conn) => conn.download(tasks, keep).await,
        }
    }
}
