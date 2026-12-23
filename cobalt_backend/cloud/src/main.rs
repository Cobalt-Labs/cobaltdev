use anyhow::Result;
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::SqlitePool,
    pub config: Arc<config::config::Config>,
}
mod cli;
mod config;
mod email;
mod handlers;
mod middleware;
mod models;
mod routes;
mod services;
mod utils;

#[derive(Serialize)]
struct ResponseMsg {
    status: String,
}

#[derive(Deserialize)]
struct Contact {
    name: String,
    email: String,
    message: String,
}

#[derive(Parser)]
#[command(author, version, about = "Cobalt Backend - Cloud Storage + API")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(clap::Subcommand)]
pub enum Commands {
    Server,
    Upload {
        file_path: String,
        #[arg(short, long, default_value = "ibrahim3595")]
        user: String,
    },
    List {
        #[arg(short, long, default_value = "ibrahim3595")]
        user: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_thread_ids(true)
        .with_level(true)
        .init();

    dotenvy::dotenv().ok();

    let cli = Cli::parse();
    let config = config::config::Config::load()?;

    let db_pool = services::database::init_db(&config.db_path).await?;

    match cli.command {
        Commands::Server => {
            println!(
                "Starting Cobalt Backend on http://0.0.0.0:{}",
                config.server_port
            );

            let addr = SocketAddr::from(([0, 0, 0, 0], config.server_port));
            let state = AppState {
                db: db_pool,
                config: Arc::new(config),
            };
            let app = routes::create_router(state);

            println!("Server listening on {}", addr);

            axum::serve(
                tokio::net::TcpListener::bind(addr).await?,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await?;
        }

        Commands::Upload { file_path, user } => {
            println!("Uploading {} for user: {}", file_path, user);

            let storage = services::storage::StorageService::with_key(
                config.storage_base_path.clone(),
                config.encryption_key_bytes(),
            );
            let _ = storage.ensure_user_dir(&user);

            let file = tokio::fs::File::open(&file_path).await?;
            let filename = std::path::Path::new(&file_path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            let (storage_path, checksum, _) = storage.upload_file(&user, &filename, file).await?;

            println!("Upload successful!");
            println!("User: {}", user);
            println!("Storage path: {}", storage_path);
            println!("Checksum: {}", checksum);
        }

        Commands::List { user } => {
            println!("Listing files for user: {}", user);

            let storage = services::storage::StorageService::new(config.storage_base_path.clone());
            let user_dir = storage.get_user_dir(&user);

            if !user_dir.exists() {
                println!("No files found for user: {}", user);
            } else {
                let mut entries = tokio::fs::read_dir(user_dir).await?;
                println!("Files:");
                while let Some(entry) = entries.next_entry().await? {
                    let metadata = entry.metadata().await?;
                    if metadata.is_file() {
                        let file_name = entry.file_name();
                        let size = metadata.len();
                        println!("  - {} ({} bytes)", file_name.to_string_lossy(), size);
                    }
                }
            }
        }
    }

    Ok(())
}
