use anyhow::Result;
use reqwest::multipart::{Form, Part};
use reqwest::{Client, Response};

#[cfg(target_os = "android")]
const DEFAULT_BACKEND_URL: &str = "http://10.0.2.2:8001"; 

#[cfg(not(target_os = "android"))]
const DEFAULT_BACKEND_URL: &str = "http://127.0.0.1:8001";

pub fn backend_url() -> String {
    if let Ok(url) = std::env::var("COBALT_BACKEND_URL") {
        let trimmed = url.trim();
        if !trimmed.is_empty() {
            return trimmed.trim_end_matches('/').to_string();
        }
    }
    if let Some(url) = option_env!("COBALT_BACKEND_URL") {
        let trimmed = url.trim();
        if !trimmed.is_empty() {
            return trimmed.trim_end_matches('/').to_string();
        }
    }
    DEFAULT_BACKEND_URL.to_string()
}

pub async fn upload_file_bytes(filename: String, file_bytes: Vec<u8>, token: Option<String>) -> Result<()> {
    let client = Client::new();
    let base = backend_url();
    let full_url = format!("{}/api/upload", base);

    let part = Part::bytes(file_bytes)
        .file_name(filename.clone())
        .mime_str("application/octet-stream")
        .map_err(|e| anyhow::anyhow!("Mime error: {}", e))?;

    let form = Form::new().part("file", part);

    let mut req = client.post(&full_url).multipart(form);

    if let Some(t) = token {
        req = req.bearer_auth(t);
    }

    let resp: Response = req.send().await
        .map_err(|e| anyhow::anyhow!("Upload connection error: {}. (Target: {})", e, full_url))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let err_text = resp.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(anyhow::anyhow!("Upload failed ({}): {}", status, err_text));
    }

    Ok(())
}

pub async fn list_files(token: Option<String>) -> Result<Vec<crate::models::FileMetadata>> {
    let client = Client::new();
    let base = backend_url();
    let full_url = format!("{}/api/files", base);
    let mut req = client.get(&full_url);

    if let Some(t) = token {
        req = req.bearer_auth(t);
    }

    let resp: Response = req.send().await
        .map_err(|e| anyhow::anyhow!("Connection error: {}. (Target: {})", e, full_url))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let err_text = resp.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(anyhow::anyhow!("Fetch failed ({}): {}", status, err_text));
    }

    let data: serde_json::Value = resp.json().await?;
    let files = serde_json::from_value::<Vec<crate::models::FileMetadata>>(
        data["files"].clone()
    ).map_err(|e| anyhow::anyhow!("JSON parse error: {}. Raw: {}", e, data))?;

    Ok(files)
}

pub async fn login(username: String, password: String) -> Result<crate::hooks::use_auth::AuthState> {
    let u = username.trim().to_string();
    let p = password.trim().to_string();

    if u.is_empty() || p.is_empty() {
        return Err(anyhow::anyhow!("Username and password cannot be empty"));
    }

    let client = Client::new();
    let base = backend_url();
    let full_url = format!("{}/auth/login", base);

    let resp = client
        .post(&full_url)
        .json(&serde_json::json!({
            "username": u,
            "password": p,
        }))
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("Cannot connect to backend ({}): {}. Make sure the server is running.", full_url, e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let err_text = resp.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(anyhow::anyhow!("Login failed ({}): {}", status, err_text));
    }

    // Backend returns { token: "...", username: "..." }
    let data: serde_json::Value = resp.json().await?;
    let token = data["token"].as_str()
        .ok_or_else(|| anyhow::anyhow!("No token in response"))?
        .to_string();
    let username_resp = data["username"].as_str().unwrap_or(&u).to_string();

    Ok(crate::hooks::use_auth::AuthState {
        token: Some(token),
        username: Some(username_resp),
    })
}

pub async fn signup(username: String, password: String) -> Result<()> {
    let u = username.trim().to_string();
    let p = password.trim().to_string();

    if u.is_empty() || p.is_empty() {
        return Err(anyhow::anyhow!("Username and password cannot be empty"));
    }

    let client = Client::new();
    let base = backend_url();
    let full_url = format!("{}/auth/register", base);

    let resp = client
        .post(&full_url)
        .json(&serde_json::json!({
            "username": u,
            "password": p,
        }))
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("Cannot connect to backend ({}): {}. Make sure the server is running.", full_url, e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let err_text = resp.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(anyhow::anyhow!("Registration failed ({}): {}", status, err_text));
    }

    Ok(())
}

pub async fn forgot_password(username: String) -> Result<String> {
    let u = username.trim().to_string();

    if u.is_empty() {
        return Err(anyhow::anyhow!("Username cannot be empty"));
    }

    let client = Client::new();
    let base = backend_url();
    let full_url = format!("{}/auth/forgot-password", base);

    let resp = client
        .post(&full_url)
        .json(&serde_json::json!({ "username": u }))
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("Cannot connect to backend ({}): {}. Make sure the server is running.", full_url, e))?;

    if !resp.status().is_success() {
        return Err(anyhow::anyhow!("Request failed: {}", resp.status()));
    }

    let data: serde_json::Value = resp.json().await?;
    let message = data["message"].as_str().unwrap_or("Reset instructions dispatched").to_string();
    Ok(message)
}
