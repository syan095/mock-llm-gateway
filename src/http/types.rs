use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;

pub type UserId = u32;

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseMessage {
    pub role: Role,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<Choice>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Choice {
    pub message: ResponseMessage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    Assistant,
    User,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewUserRequest {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewUserResponse {
    pub user_id: UserId,
    pub name: String,
    pub api_key: String,
    pub token_balance: u32,
}

#[derive(Debug)]
pub struct LlmRequest {
    pub user_id: UserId,
    pub model: String,
    pub messages: Vec<String>,
    pub response_tx: oneshot::Sender<LlmResponse>,
}

#[derive(Debug)]
pub struct LlmResponse {
    pub response: String,
    pub tokens: u32,
}

// Mock calculator for how much token to charge the user
pub struct TokenCalculator;

impl TokenCalculator {
    pub fn input_tokens(_messages: &String) -> u32 {
        1
    }

    pub fn response_tokens(_response: &String) -> u32 {
        10
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerError {
    OutOfTokens(u32),
    InvalidAuthHeader,
    Unauthorized,
    FailedToSendToLlmServer,
    InvalidApiKey,
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        match self {
            ServerError::OutOfTokens(balance) => (
                StatusCode::PAYMENT_REQUIRED,
                format!("Not enough tokens: {}", balance),
            ),
            ServerError::InvalidAuthHeader => (
                StatusCode::UNAUTHORIZED,
                "Invalid Authorization header".to_string(),
            ),
            ServerError::Unauthorized => (StatusCode::UNAUTHORIZED, "Invalid Api Key".to_string()),
            ServerError::FailedToSendToLlmServer => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to send request to the LLM server".to_string(),
            ),
            ServerError::InvalidApiKey => (StatusCode::UNAUTHORIZED, "Invalid Api Key".to_string()),
        }
        .into_response()
    }
}
