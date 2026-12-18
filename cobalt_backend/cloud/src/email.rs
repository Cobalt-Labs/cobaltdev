// cloud/src/email.rs
use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
};
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    transport::smtp::authentication::Credentials,
    message::Mailbox,
    Address,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct ContactForm {
    pub name: String,
    pub email: String,
    pub message: String,
}

#[derive(Serialize, Debug)]
pub struct ApiResponse {
    pub message: String,
    pub success: bool,
}

pub async fn send_email_handler(
    Json(payload): Json<ContactForm>,
) -> Result<impl IntoResponse, (StatusCode, Json<ApiResponse>)> {
    match send_email(payload.name, payload.email, payload.message).await {
        Ok(_) => Ok((
            StatusCode::OK,
            Json(ApiResponse {
                message: "Email sent successfully".to_string(),
                success: true,
            }),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                message: format!("Failed to send email: {}", e),
                success: false,
            }),
        )),
    }
}

pub async fn send_email(name: String, email: String, message: String) -> Result<(), String> {
    let smtp_user = std::env::var("SMTP_USERNAME")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "SMTP_USERNAME environment variable is not set".to_string())?;
    let smtp_pass = std::env::var("SMTP_PASSWORD")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "SMTP_PASSWORD environment variable is not set".to_string())?;
    let smtp_host = std::env::var("SMTP_HOST")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "smtp.gmail.com".to_string());
    let recipient = std::env::var("CONTACT_RECIPIENT")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| smtp_user.clone());

    let from_addr: Address = smtp_user
        .parse()
        .map_err(|e| format!("Invalid SMTP_USERNAME address: {}", e))?;
    let to_addr: Address = recipient
        .parse()
        .map_err(|e| format!("Invalid CONTACT_RECIPIENT address: {}", e))?;

    let from = Mailbox::new(Some("CobaltDev".to_string()), from_addr);
    let to = Mailbox::new(None, to_addr);

    let email_msg = Message::builder()
        .from(from)
        .to(to)
        .subject("New Contact Form Submission from CobaltDev")
        .body(format!(
            "Name: {}\nEmail: {}\nMessage:\n\n{}",
            name, email, message
        ))
        .map_err(|e| format!("Failed to build email: {}", e))?;

    let creds = Credentials::new(smtp_user, smtp_pass);

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp_host)
        .map_err(|e| format!("Failed to create mailer: {}", e))?
        .credentials(creds)
        .build();

    mailer
        .send(email_msg)
        .await
        .map_err(|e| format!("Failed to send email: {}", e))?;

    println!("Email sent successfully from: {}", email);
    Ok(())
}