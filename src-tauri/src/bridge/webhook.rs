//! Webhook Bridge Implementation
//! 
//! Provides HTTP webhook endpoints for receiving messages
//! and sending responses.

use async_trait::async_trait;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

use crate::bridge::{Bridge, BridgeMessage, BridgeResponse, BridgeSource};

/// Webhook Bridge
pub struct WebhookBridge {
    message_tx: mpsc::Sender<BridgeMessage>,
    running: bool,
    port: u16,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl WebhookBridge {
    /// Create a new webhook bridge
    pub fn new(message_tx: mpsc::Sender<BridgeMessage>) -> Self {
        Self {
            message_tx,
            running: false,
            port: 8765,
            shutdown_tx: None,
        }
    }

    /// Start the HTTP server
    async fn start_server(
        &mut self,
    ) -> crate::Result<()> {
        use std::convert::Infallible;
        use std::net::SocketAddr;
        use hyper::{Body, Request, Response, Server, StatusCode};
        use hyper::service::{make_service_fn, service_fn};
        use hyper::Method;

        let message_tx = self.message_tx.clone();
        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));

        let make_svc = make_service_fn(move |_conn| {
            let message_tx = message_tx.clone();
            async move {
                Ok::<_, Infallible>(service_fn(move |req: Request<Body>| {
                    let message_tx = message_tx.clone();
                    async move {
                        match (req.method(), req.uri().path()) {
                            (&Method::POST, "/webhook/message") => {
                                Self::handle_message(req, message_tx).await
                            }
                            (&Method::GET, "/webhook/health") => {
                                Ok(Response::builder()
                                    .status(StatusCode::OK)
                                    .body(Body::from(r#"{"status":"ok"}"#))
                                    .unwrap())
                            }
                            _ => {
                                Ok(Response::builder()
                                    .status(StatusCode::NOT_FOUND)
                                    .body(Body::from("Not Found"))
                                    .unwrap())
                            }
                        }
                    }
                }))
            }
        });

        let server = Server::bind(&addr).serve(make_svc);
        
        info!("Webhook server listening on http://{}", addr);

        // Create shutdown channel
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
        self.shutdown_tx = Some(shutdown_tx);

        let graceful = server.with_graceful_shutdown(async {
            let _ = shutdown_rx.await;
        });

        if let Err(e) = graceful.await {
            error!("Webhook server error: {}", e);
        }

        Ok(())
    }

    /// Handle incoming message webhook
    async fn handle_message(
        req: Request<Body>,
        message_tx: mpsc::Sender<BridgeMessage>,
    ) -> Result<Response<Body>, Infallible> {
        use hyper::StatusCode;

        let body_bytes = match hyper::body::to_bytes(req.into_body()).await {
            Ok(bytes) => bytes,
            Err(e) => {
                error!("Failed to read body: {}", e);
                return Ok(Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .body(Body::from("Bad Request"))
                    .unwrap());
            }
        };

        #[derive(serde::Deserialize)]
        struct WebhookPayload {
            user_id: String,
            user_name: String,
            content: String,
            chat_id: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            signature: Option<String>,
        }

        let payload: WebhookPayload = match serde_json::from_slice(&body_bytes) {
            Ok(p) => p,
            Err(e) => {
                error!("Failed to parse payload: {}", e);
                return Ok(Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .body(Body::from("Invalid JSON"))
                    .unwrap());
            }
        };

        // Verify signature if configured
        if let Some(expected_sig) = std::env::var("WEBHOOK_SIGNATURE").ok() {
            let provided_sig = payload.signature.unwrap_or_default();
            if provided_sig != expected_sig {
                return Ok(Response::builder()
                    .status(StatusCode::UNAUTHORIZED)
                    .body(Body::from("Unauthorized"))
                    .unwrap());
            }
        }

        let bridge_msg = BridgeMessage {
            id: format!("webhook_{}_{}", payload.chat_id, uuid::Uuid::new_v4()),
            source: BridgeSource::Webhook,
            user_id: payload.user_id,
            user_name: payload.user_name,
            content: payload.content,
            chat_id: payload.chat_id,
            timestamp: chrono::Utc::now(),
        };

        if let Err(e) = message_tx.send(bridge_msg).await {
            error!("Failed to queue message: {}", e);
            return Ok(Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(Body::from("Internal Server Error"))
                .unwrap());
        }

        Ok(Response::builder()
            .status(StatusCode::OK)
            .body(Body::from(r#"{"status":"received"}"#))
            .unwrap())
    }
}

#[async_trait]
impl Bridge for WebhookBridge {
    fn name(&self) -> &str {
        "webhook"
    }

    async fn start(&mut self) -> crate::Result<()> {
        info!("Starting Webhook bridge on port {}", self.port);
        self.running = true;

        // Start server in background
        let mut server_self = Self {
            message_tx: self.message_tx.clone(),
            running: true,
            port: self.port,
            shutdown_tx: None,
        };

        tokio::spawn(async move {
            if let Err(e) = server_self.start_server().await {
                error!("Webhook server error: {}", e);
            }
        });

        Ok(())
    }

    async fn stop(&mut self) -> crate::Result<()> {
        info!("Stopping Webhook bridge");
        self.running = false;

        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }

        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running
    }

    async fn send_response(
        &self,
        _chat_id: &str,
        _response: BridgeResponse,
    ) -> crate::Result<()> {
        // Webhook responses are handled via HTTP response
        // This would typically involve storing the response
        // and making it available via a separate endpoint
        debug!("Webhook response would be stored for retrieval");
        Ok(())
    }

    fn message_channel(&self) -> Option<mpsc::Receiver<BridgeMessage>> {
        None
    }
}

use std::convert::Infallible;
use hyper::{Body, Response};
