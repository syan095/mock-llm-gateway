use tokio::{
    sync::{mpsc, watch},
    task::JoinHandle,
};

use super::types::*;

pub struct MockLlmServer {
    llm_rx: mpsc::Receiver<LlmRequest>,
    shutdown_rx: watch::Receiver<()>,
}

impl MockLlmServer {
    pub fn new(llm_rx: mpsc::Receiver<LlmRequest>, shutdown_rx: watch::Receiver<()>) -> Self {
        Self {
            llm_rx,
            shutdown_rx,
        }
    }

    pub fn launch(mut self) -> JoinHandle<()> {
        println!("Launching LLM server");
        let handle = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = self.shutdown_rx.changed() => {
                        println!("Shutting down LLM server");
                        break;
                    }
                    Some(request) = self.llm_rx.recv() => {
                        println!("LLM request");
                        Self::serve_request(request);
                    }
                }
            }
        });
        handle
    }

    fn serve_request(request: LlmRequest) {
        println!("Serving request: {:?}", request);
        let LlmRequest {
            user_id,
            model,
            messages,
            response_tx,
        } = request;
        let response =
            format!("Server Response: \nuser: {user_id}, model: {model}, messages: {messages:?}");
        let tokens = TokenCalculator::response_tokens(&response);
        let _ = response_tx.send(LlmResponse { response, tokens });
    }
}
