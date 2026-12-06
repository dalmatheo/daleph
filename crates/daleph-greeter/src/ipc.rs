use crate::secret::{zeroize_bytes, zeroize_string, SecretString};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

const MAX_FRAME_LEN: usize = 1_048_576;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    CreateSession { username: String },
    PostAuthMessageResponse { response: Option<String> },
    StartSession { cmd: Vec<String>, env: Vec<String> },
    CancelSession,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AuthMessageType {
    Visible,
    Secret,
    Info,
    Error,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorType {
    AuthError,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Success,
    Error {
        error_type: ErrorType,
        description: String,
    },
    AuthMessage {
        auth_message_type: AuthMessageType,
        auth_message: String,
    },
}

pub fn encode_request(req: &Request) -> Result<Vec<u8>, String> {
    let payload = serde_json::to_vec(req).map_err(|e| format!("encode greetd request: {e}"))?;
    let len = u32::try_from(payload.len()).map_err(|_| "greetd request too large".to_string())?;
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&len.to_ne_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

pub fn decode_response(payload: &[u8]) -> Result<Response, String> {
    serde_json::from_slice::<Response>(payload).map_err(|e| format!("decode greetd response: {e}"))
}

pub struct GreetdClient {
    stream: UnixStream,
}

impl GreetdClient {
    pub async fn connect() -> Result<Self, String> {
        let sock = std::env::var("GREETD_SOCK").map_err(|_| {
            "GREETD_SOCK is not set (run under greetd or use --preview)".to_string()
        })?;
        Self::connect_path(Path::new(&sock)).await
    }

    pub async fn connect_path(path: &Path) -> Result<Self, String> {
        let stream = UnixStream::connect(path)
            .await
            .map_err(|e| format!("Failed connecting to {}: {e}", path.display()))?;
        Ok(Self { stream })
    }

    pub async fn send(&mut self, req: &Request) -> Result<Response, String> {
        let mut frame = encode_request(req)?;
        let write_res = self
            .stream
            .write_all(&frame)
            .await
            .map_err(|e| format!("greetd write failed: {e}"));
        zeroize_bytes(&mut frame);
        write_res?;
        self.read_response().await
    }

    async fn read_response(&mut self) -> Result<Response, String> {
        let mut len_buf = [0u8; 4];
        self.stream
            .read_exact(&mut len_buf)
            .await
            .map_err(|e| format!("greetd read length failed: {e}"))?;
        let len = u32::from_ne_bytes(len_buf) as usize;
        if len == 0 || len > MAX_FRAME_LEN {
            return Err(format!("invalid greetd frame size: {len}"));
        }
        let mut buf = vec![0u8; len];
        self.stream
            .read_exact(&mut buf)
            .await
            .map_err(|e| format!("greetd read payload failed: {e}"))?;
        decode_response(&buf)
    }

    pub async fn create_session(&mut self, username: String) -> Result<Response, String> {
        self.send(&Request::CreateSession { username }).await
    }

    pub async fn post_auth_response(
        &mut self,
        response: Option<String>,
    ) -> Result<Response, String> {
        let mut req = Request::PostAuthMessageResponse { response };
        let res = self.send(&req).await;
        if let Request::PostAuthMessageResponse {
            response: Some(ref mut s),
        } = req
        {
            zeroize_string(s);
        }
        res
    }

    pub async fn post_auth_secret(
        &mut self,
        response: Option<SecretString>,
    ) -> Result<Response, String> {
        let raw = response.map(|s| s.into_inner_copy());
        self.post_auth_response(raw).await
    }

    pub async fn start_session(
        &mut self,
        cmd: Vec<String>,
        env: Vec<String>,
    ) -> Result<Response, String> {
        self.send(&Request::StartSession { cmd, env }).await
    }

    pub async fn cancel_session(&mut self) -> Result<Response, String> {
        self.send(&Request::CancelSession).await
    }
}
