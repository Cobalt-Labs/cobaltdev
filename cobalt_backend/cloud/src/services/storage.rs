use crate::utils::security::{decrypt_bytes, encrypt_bytes};
use anyhow::Result;
use blake3::Hasher;
use bytes::Bytes;
use object_store::{local::LocalFileSystem, path::Path as ObjectPath, ObjectStoreExt, PutPayload};
use std::{path::PathBuf, sync::Arc};
use tokio::fs::File;
use tokio::io::AsyncReadExt;

pub fn sanitize_filename(raw: &str) -> Result<String> {
    let stripped = raw.replace('\\', "/");
    let base = stripped
        .rsplit('/')
        .next()
        .unwrap_or("")
        .trim();

    if base.is_empty() || base == "." || base == ".." || base.contains('\0') {
        anyhow::bail!("Invalid filename");
    }
    if base.len() > 255 {
        anyhow::bail!("Filename is too long");
    }
    Ok(base.to_string())
}

pub struct StorageService {
    pub store: Arc<LocalFileSystem>,
    pub base_path: String,
    encryption_key: Option<[u8; 32]>,
}

impl StorageService {
    pub fn new(base_path: String) -> Self {
        let store = Arc::new(
            LocalFileSystem::new_with_prefix(&base_path).expect("Failed to create local store"),
        );
        Self {
            store,
            base_path,
            encryption_key: None,
        }
    }

    pub fn with_key(base_path: String, encryption_key: [u8; 32]) -> Self {
        let mut s = Self::new(base_path);
        s.encryption_key = Some(encryption_key);
        s
    }

    pub fn get_user_dir(&self, username: &str) -> PathBuf {
        let mut path = PathBuf::from(&self.base_path);
        path.push("users");
        path.push(username);
        path
    }

    pub fn ensure_user_dir(&self, username: &str) -> Result<PathBuf> {
        let user_dir = self.get_user_dir(username);
        if !user_dir.exists() {
            std::fs::create_dir_all(&user_dir)?;
        }
        Ok(user_dir)
    }

    pub async fn upload_bytes(
        &self,
        username: &str,
        filename: &str,
        bytes: Bytes,
    ) -> Result<(String, String, String, i64)> {
        let safe_name = sanitize_filename(filename)?;
        let user_dir = format!("users/{}", username);
        let full_path = format!("{}/{}", user_dir, safe_name);
        let object_path = ObjectPath::from(full_path.as_str());

        let size_bytes = bytes.len() as i64;
        let mut hasher = Hasher::new();
        hasher.update(&bytes);
        let checksum = hasher.finalize().to_hex().to_string();

        let stored_bytes = match &self.encryption_key {
            Some(key) => Bytes::from(encrypt_bytes(key, &bytes).map_err(|e| anyhow::anyhow!(e))?),
            None => bytes,
        };

        let payload = PutPayload::from(stored_bytes);
        self.store.put(&object_path, payload).await?;

        println!(
            "File written: {} ({} bytes, checksum: {})",
            full_path, size_bytes, checksum
        );

        Ok((safe_name, full_path, checksum, size_bytes))
    }

    pub async fn get_bytes(&self, storage_path: &str) -> Result<Vec<u8>> {
        let object_path = ObjectPath::from(storage_path);
        let result = self.store.get(&object_path).await?;
        let raw = result.bytes().await?;
        match &self.encryption_key {
            Some(key) => decrypt_bytes(key, &raw).map_err(|e| anyhow::anyhow!(e)),
            None => Ok(raw.to_vec()),
        }
    }

    pub async fn delete_file(&self, storage_path: &str) -> Result<()> {
        let object_path = ObjectPath::from(storage_path);
        self.store.delete(&object_path).await?;
        Ok(())
    }

    pub async fn upload_file(
        &self,
        username: &str,
        filename: &str,
        mut file: File,
    ) -> Result<(String, String, i64)> {
        let mut data = Vec::new();
        let mut buffer = vec![0u8; 8192];

        loop {
            let n = file.read(&mut buffer).await?;
            if n == 0 {
                break;
            }
            data.extend_from_slice(&buffer[..n]);
        }

        let (_, full_path, checksum, size_bytes) = self
            .upload_bytes(username, filename, Bytes::from(data))
            .await?;
        Ok((full_path, checksum, size_bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_filename_strips_traversal() {
        assert_eq!(sanitize_filename("../../etc/passwd").unwrap(), "passwd");
        assert_eq!(sanitize_filename("C:\\Users\\a\\secret.txt").unwrap(), "secret.txt");
        assert_eq!(sanitize_filename("  notes.md  ").unwrap(), "notes.md");
        assert!(sanitize_filename("..").is_err());
        assert!(sanitize_filename(".").is_err());
        assert!(sanitize_filename("").is_err());
        assert!(sanitize_filename("bad\0name").is_err());
    }

    #[tokio::test]
    async fn storage_encrypted_roundtrip_and_delete() {
        let dir = std::env::temp_dir().join(format!("cobalt_storage_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let key = [42u8; 32];
        let storage = StorageService::with_key(dir.to_string_lossy().to_string(), key);

        let (name, path, checksum, size) = storage
            .upload_bytes("alice", "../hello.txt", Bytes::from_static(b"top secret"))
            .await
            .unwrap();
        assert_eq!(name, "hello.txt");
        assert_eq!(path, "users/alice/hello.txt");
        assert_eq!(size, 10);
        assert!(!checksum.is_empty());

        // On-disk contents must not be plaintext
        let on_disk = std::fs::read(dir.join("users/alice/hello.txt")).unwrap();
        assert_ne!(on_disk, b"top secret");

        // Decrypted read matches plaintext
        let read_back = storage.get_bytes(&path).await.unwrap();
        assert_eq!(read_back, b"top secret");

        // Delete removes file
        storage.delete_file(&path).await.unwrap();
        assert!(storage.get_bytes(&path).await.is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
