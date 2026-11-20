use anyhow::Result;
use blake3::Hasher;
use bytes::Bytes;
use object_store::{local::LocalFileSystem, path::Path as ObjectPath, ObjectStoreExt, PutPayload};
use std::{sync::Arc, path::PathBuf};
use tokio::fs::File;
use tokio::io::AsyncReadExt;

pub struct StorageService {
    pub store: Arc<LocalFileSystem>,
    pub base_path: String,
}

impl StorageService {
    pub fn new(base_path: String) -> Self {
        let store = Arc::new(
            LocalFileSystem::new_with_prefix(&base_path).expect("Failed to create local store"),
        );
        Self { store, base_path }
    }

    pub fn get_user_dir(&self, username: &str) -> PathBuf {
        let mut path = PathBuf::from(&self.base_path);
        path.push("users");
        path.push(username);
        path
    }

    pub async fn upload_bytes(
        &self,
        username: &str,
        filename: &str,
        bytes: Bytes,
    ) -> Result<(String, String, i64)> {
        let user_dir = format!("users/{}", username);
        let full_path = format!("{}/{}", user_dir, filename);
        let object_path = ObjectPath::from(full_path.as_str());

        let size_bytes = bytes.len() as i64;
        let mut hasher = Hasher::new();
        hasher.update(&bytes);
        let checksum = hasher.finalize().to_hex().to_string();

        let payload = PutPayload::from(bytes);
        self.store.put(&object_path, payload).await?;

        println!(
            "File written: {} ({} bytes, checksum: {})",
            full_path, size_bytes, checksum
        );

        Ok((full_path, checksum, size_bytes))
    }

    pub async fn upload_file(
        &self,
        username: &str,
        filename: &str,
        mut file: File,
    ) -> Result<(String, String, i64)> {
        let user_dir = format!("users/{}", username);
        let full_path = format!("{}/{}", user_dir, filename);
        let object_path = ObjectPath::from(full_path.as_str());

        let mut hasher = Hasher::new();
        let mut size_bytes: i64 = 0;
        let mut data = Vec::new();

        let mut buffer = vec![0u8; 8192];

        loop {
            let n = file.read(&mut buffer).await?;
            if n == 0 {
                break;
            }
            let chunk = &buffer[..n];
            hasher.update(chunk);
            data.extend_from_slice(chunk);
            size_bytes += n as i64;
        }

        let checksum = hasher.finalize().to_hex().to_string();
        let payload = PutPayload::from(Bytes::from(data));

        self.store.put(&object_path, payload).await?;

        println!(
            "File written: {} ({} bytes, checksum: {})",
            full_path, size_bytes, checksum
        );

        Ok((full_path, checksum, size_bytes))
    }
}
