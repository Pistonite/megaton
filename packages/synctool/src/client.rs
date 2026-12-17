use std::path::PathBuf;

mod file;
mod ftp;
mod mtp;

pub(crate) use file::FileConn;
pub(crate) use ftp::FtpConn;
pub(crate) use mtp::MtpConn;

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

pub(crate) trait Client {
    async fn upload(&self, profile: &str, tasks: &[UploadTask]) -> cu::Result<()>;
    async fn download(&self, tasks: &[DownloadTask], keep: bool) -> cu::Result<()>;
}