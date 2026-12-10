use reqwest::Client;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::env;
use std::time::Duration;
use marketplace_dlq_worker::OrderHandoff;

#[derive(Debug)]
pub enum InfraiError { Transport(String), Api(String) }

impl std::fmt::Display for InfraiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for InfraiError {}

pub struct Infrai { http: Client, key: String }

impl Infrai {
    pub fn from_env() -> Result<Self, InfraiError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError::Api("INFRAI_API_KEY is required".into()))?;
        Ok(Self { http: Client::new(), key })
    }

    async fn post<T: Serialize, R: DeserializeOwned>(&self, path: &str, body: &T) -> Result<R, InfraiError> {
        let mut delay = Duration::from_millis(250);
        for attempt in 0..4 {
            let response = self.http.post(format!("https://api.infrai.cc{path}"))
                .header("Authorization", format!("Bearer {}", self.key))
                .json(body).send().await.map_err(|e| InfraiError::Transport(e.to_string()))?;
            let status = response.status();
            let envelope: serde_json::Value = response.json().await.map_err(|e| InfraiError::Transport(e.to_string()))?;
            if envelope.get("ok").and_then(|v| v.as_bool()) == Some(true) {
                return serde_json::from_value(envelope.get("data").cloned().unwrap_or(serde_json::Value::Null)).map_err(|e| InfraiError::Api(e.to_string()));
            }
            if status.as_u16() == 429 && attempt < 3 { tokio::time::sleep(delay).await; delay *= 2; continue; }
            return Err(InfraiError::Api(envelope.get("error").map(ToString::to_string).unwrap_or_else(|| status.to_string())));
        }
        unreachable!()
    }

    // Infrai capability: queue.publish
    pub async fn publish(&self, queue: &str, payload: &OrderHandoff) -> Result<serde_json::Value, InfraiError> { self.post("/v1/queue/publish", &serde_json::json!({"queue": queue, "payload": payload})).await }
    pub async fn consume(&self, queue: &str, max_messages: u32, visibility_timeout: u32) -> Result<serde_json::Value, InfraiError> { self.post("/v1/queue/consume", &serde_json::json!({"queue": queue, "max_messages": max_messages, "visibility_timeout": visibility_timeout})).await }
    pub async fn ack(&self, queue: &str, message_id: &str) -> Result<serde_json::Value, InfraiError> { self.post("/v1/queue/ack", &serde_json::json!({"queue": queue, "message_id": message_id})).await }
}
