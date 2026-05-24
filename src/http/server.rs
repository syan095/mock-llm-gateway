use anyhow::Result;
use axum::{http::HeaderMap, response::IntoResponse, Json};
use std::collections::HashMap;
use tokio::{
    sync::RwLock,
    sync::{mpsc, oneshot},
};

use super::{types::*, user::User};

const BEARER_PREFIX: &str = "Bearer ";
const INITIAL_TOKEN_BALANCE: u32 = 1000;

#[derive(Debug, Default)]
struct Inner {
    users: HashMap<UserId, User>,
    api_keys: HashMap<String, UserId>,
    next_user_id: UserId,
}

impl Inner {
    fn authenticate(&self, headers: &HeaderMap) -> Result<UserId, ServerError> {
        match headers.get("Authorization") {
            Some(header) => {
                let api_key = header
                    .to_str()
                    .map_err(|_| ServerError::InvalidAuthHeader)?
                    .strip_prefix(BEARER_PREFIX)
                    .ok_or_else(|| ServerError::InvalidAuthHeader)?
                    .to_string();

                let user_id = *self
                    .api_keys
                    .get(&api_key)
                    .ok_or_else(|| ServerError::Unauthorized)?;

                if !self.users.contains_key(&user_id) {
                    return Err(ServerError::InvalidApiKey);
                }

                Ok(user_id)
            }
            None => Err(ServerError::Unauthorized),
        }
    }

    fn register_user(&mut self, body: NewUserRequest) -> NewUserResponse {
        let mut user = User::new(self.next_user_id(), body.name);
        user.set_token_balance(INITIAL_TOKEN_BALANCE);

        let user_id = user.get_id();
        let api_key = user.get_api_key();
        let response: NewUserResponse = user.clone().into();
        self.users.insert(user_id, user);
        self.api_keys.insert(api_key, user_id);

        response
    }

    fn next_user_id(&mut self) -> UserId {
        let id = self.next_user_id;
        self.next_user_id += 1;
        id
    }
}

#[derive(Debug)]
pub struct HttpServer {
    inner: RwLock<Inner>,
    llm_client: mpsc::Sender<LlmRequest>,
}

impl HttpServer {
    pub fn new(llm_client: mpsc::Sender<LlmRequest>) -> Self {
        Self {
            inner: RwLock::new(Inner::default()),
            llm_client,
        }
    }

    pub async fn handle_llm_chat(
        &self,
        headers: HeaderMap,
        body: ChatRequest,
    ) -> impl IntoResponse {
        let user_id = match self.inner.read().await.authenticate(&headers) {
            Ok(user_id) => user_id,
            Err(e) => return e.into_response(),
        };

        // Preflight-check
        {
            let mut inner_lock = self.inner.write().await;

            let user = inner_lock.users.get_mut(&user_id).expect("User must exist");
            let balance = user.get_token_balance();
            let input_tokens = TokenCalculator::input_tokens(&body.messages.join("\n"));
            if user.get_token_balance() < input_tokens + 1 {
                return ServerError::OutOfTokens(balance).into_response();
            }
            user.set_token_balance(balance - input_tokens);
            println!("Message from user: {}", user.get_name());
        }

        // Send the request to LLM
        let (response_tx, response_rx) = oneshot::channel();
        if let Err(_) = self
            .llm_client
            .send(LlmRequest {
                user_id,
                model: body.model,
                messages: body.messages,
                response_tx,
            })
            .await
        {
            return ServerError::FailedToSendToLlmServer.into_response();
        }
        // Wait for LLM to respond
        let response = response_rx.await.unwrap();

        // Post-flight check
        {
            let mut inner_lock = self.inner.write().await;
            let user = inner_lock.users.get_mut(&user_id).expect("User must exist");
            let balance = user.get_token_balance();
            if user.get_token_balance() < response.tokens {
                return ServerError::OutOfTokens(balance).into_response();
            }
            user.set_token_balance(balance - response.tokens);
        }

        Json(ChatResponse {
            choices: vec![Choice {
                message: ResponseMessage {
                    role: Role::Assistant,
                    content: response.response,
                },
            }],
        })
        .into_response()
    }

    pub async fn register_user(&self, body: NewUserRequest) -> impl IntoResponse {
        let mut inner = self.inner.write().await;
        let response = inner.register_user(body);
        Json(response)
    }

    pub async fn info(&self, headers: HeaderMap) -> impl IntoResponse {
        let user_id = match self.inner.read().await.authenticate(&headers) {
            Ok(user_id) => user_id,
            Err(e) => return e.into_response(),
        };

        self.inner
            .read()
            .await
            .users
            .get(&user_id)
            .expect("User must exist")
            .info()
            .into_response()
    }
}
