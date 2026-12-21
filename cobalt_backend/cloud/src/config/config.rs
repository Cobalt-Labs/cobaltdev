use anyhow::Result;
use dotenvy::dotenv;
use std::env;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Config {
    pub storage_base_path: String,
    pub db_path: String,
    pub server_port: u16,
    pub _default_user: String,
    pub jwt_secret: String,
    pub encryption_key: String,
}

impl Config {
    pub fn load() -> Result<Self> {
        dotenv().ok();

        let storage_base_path = env::var("STORAGE_BASE_PATH").unwrap_or_else(|_| {
            let home = env::var("USERPROFILE")
                .or_else(|_| env::var("HOME"))
                .unwrap_or_else(|_| ".".to_string());
            let path = Path::new(&home).join("cloud_storage");
            path.to_string_lossy().to_string()
        });

        println!("Using storage path: {}", storage_base_path);

        if !Path::new(&storage_base_path).exists() {
            std::fs::create_dir_all(&storage_base_path)
                .map_err(|e| anyhow::anyhow!("Failed to create storage dir: {}", e))?;
            println!("Created storage directory: {}", storage_base_path);
        }

        let user_dir = Path::new(&storage_base_path)
            .join("users")
            .join("ibrahim3595");
        if !user_dir.exists() {
            std::fs::create_dir_all(&user_dir)
                .map_err(|e| anyhow::anyhow!("Failed to create user dir: {}", e))?;
            println!("Created user directory for ibrahim3595: {}", user_dir.display());
        }

        let port = env::var("SERVER_PORT")
            .unwrap_or("8001".to_string())
            .parse()
            .unwrap_or(8001);

        let is_production = env::var("COBALT_ENV")
            .or_else(|_| env::var("RUST_ENV"))
            .map(|v| v.eq_ignore_ascii_case("production"))
            .unwrap_or(false);

        let jwt_secret = match env::var("JWT_SECRET") {
            Ok(s) if !s.trim().is_empty() => s,
            _ if is_production => {
                anyhow::bail!("JWT_SECRET must be set in production mode");
            }
            _ => {
                eprintln!(
                    "WARNING: Using default JWT secret. Set JWT_SECRET in .env for production!"
                );
                "super-secret-change-in-production-32-chars-min".to_string()
            }
        };

        let encryption_key = match env::var("ENCRYPTION_KEY") {
            Ok(s) if !s.trim().is_empty() => s,
            _ if is_production => {
                anyhow::bail!("ENCRYPTION_KEY must be set in production mode");
            }
            _ => {
                eprintln!("WARNING: Using default encryption key. Set ENCRYPTION_KEY in .env!");
                "dev-only-32-byte-aes-gcm-key-000".to_string()
            }
        };

        if jwt_secret.len() < 32 {
            if is_production {
                anyhow::bail!("JWT_SECRET must be at least 32 characters in production");
            }
            eprintln!("JWT_SECRET is too short! Use at least 32 characters in production.");
        }
        if encryption_key.len() != 32 {
            if is_production {
                anyhow::bail!("ENCRYPTION_KEY must be exactly 32 bytes for AES-256-GCM");
            }
            eprintln!(
                "ENCRYPTION_KEY is {} bytes (expected 32); deriving 32-byte key via BLAKE3 for dev.",
                encryption_key.len()
            );
        }

        let config = Self {
            storage_base_path,
            db_path: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://cobalt.db?mode=rwc".to_string()),
            server_port: port,
            _default_user: "ibrahim3595".to_string(),
            jwt_secret,
            encryption_key,
        };

        Ok(config)
    }

    pub fn encryption_key_bytes(&self) -> [u8; 32] {
        let raw = self.encryption_key.as_bytes();
        if raw.len() == 32 {
            let mut key = [0u8; 32];
            key.copy_from_slice(raw);
            key
        } else {
            *blake3::hash(raw).as_bytes()
        }
    }
}
