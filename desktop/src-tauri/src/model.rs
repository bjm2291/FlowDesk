use reqwest::{redirect::Policy, Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{collections::HashMap, sync::Mutex, time::Duration};
use tauri::State;
use tokio::sync::oneshot;

pub struct DesktopModel {
    client: Client,
    requests: Mutex<HashMap<String, oneshot::Sender<()>>>,
}

impl DesktopModel {
    pub fn new() -> Result<Self, reqwest::Error> {
        Ok(Self {
            client: Client::builder()
                .redirect(Policy::none())
                .connect_timeout(Duration::from_secs(15))
                .timeout(Duration::from_secs(110))
                .build()?,
            requests: Mutex::new(HashMap::new()),
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelRequest {
    id: String,
    endpoint: String,
    api_key: String,
    #[serde(default)]
    allow_http_key: bool,
    model: String,
    system: String,
    prompt: String,
    #[serde(default)]
    image: String,
    max_tokens: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelResponse {
    text: Option<String>,
    code: &'static str,
    upstream_status: Option<u16>,
}

impl ModelResponse {
    fn failure(code: &'static str, upstream_status: Option<u16>) -> Self {
        Self { text: None, code, upstream_status }
    }
}

fn validated_endpoint(request: &ModelRequest) -> Result<Url, &'static str> {
    let url = Url::parse(&request.endpoint).map_err(|_| "invalid_request")?;
    let host = url.host_str().ok_or("invalid_request")?;
    let loopback = matches!(host, "localhost" | "127.0.0.1" | "[::1]");
    if request.endpoint.len() > 2048
        || !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !url.path().ends_with("/chat/completions")
        || request.api_key.len() > 2048
        || !request.api_key.bytes().all(|byte| (0x21..=0x7e).contains(&byte))
        || request.model.trim().is_empty()
        || request.model.chars().count() > 200
        || request.system.len() > 9600
        || request.prompt.trim().is_empty()
        || request.image.len() > 900_000
        || (!request.image.is_empty()
            && !request.image.strip_prefix("data:image/jpeg;base64,").is_some_and(|data| {
                !data.is_empty() && data.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='))
            }))
        || request.prompt.len() > 104_000
        || ![128, 1024, 2048].contains(&request.max_tokens)
    {
        return Err("invalid_request");
    }
    if !request.api_key.is_empty() && url.scheme() == "http" && !loopback && !request.allow_http_key {
        return Err("http_key_confirmation_required");
    }
    Ok(url)
}

async fn send_model(client: &Client, url: Url, request: &ModelRequest) -> ModelResponse {
    let mut messages = Vec::with_capacity(2);
    if !request.system.is_empty() {
        messages.push(json!({"role": "system", "content": request.system}));
    }
    let content = if request.image.is_empty() {
        json!(request.prompt)
    } else {
        json!([
            {"type":"text", "text":request.prompt},
            {"type":"image_url", "image_url":{"url":request.image}}
        ])
    };
    messages.push(json!({"role": "user", "content": content}));
    let mut body = json!({
        "model": request.model,
        "messages": messages,
        "stream": false
    });
    let limit_field = if url.host_str() == Some("api.openai.com") {
        "max_completion_tokens"
    } else {
        "max_tokens"
    };
    body[limit_field] = json!(request.max_tokens);

    let mut outgoing = client.post(url).header("Accept", "application/json").json(&body);
    if !request.api_key.is_empty() {
        outgoing = outgoing.bearer_auth(&request.api_key);
    }
    let mut response = match outgoing.send().await {
        Ok(response) => response,
        Err(error) if error.is_timeout() => return ModelResponse::failure("upstream_timeout", None),
        Err(_) => return ModelResponse::failure("upstream_unreachable", None),
    };
    let status = response.status();
    if !status.is_success() {
        return ModelResponse::failure("upstream_error", Some(status.as_u16()));
    }
    const MAX_RESPONSE: usize = 4 * 1024 * 1024;
    let mut bytes = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) if bytes.len() + chunk.len() <= MAX_RESPONSE => bytes.extend_from_slice(&chunk),
            Ok(None) => break,
            Err(error) if error.is_timeout() => return ModelResponse::failure("upstream_timeout", None),
            _ => return ModelResponse::failure("invalid_response", None),
        }
    }
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return ModelResponse::failure("invalid_response", None);
    };
    let Some(text) = json.pointer("/choices/0/message/content").and_then(|item| item.as_str()) else {
        return ModelResponse::failure("invalid_response", None);
    };
    if text.trim().is_empty() {
        return ModelResponse::failure("invalid_response", None);
    }
    ModelResponse { text: Some(text.to_owned()), code: "", upstream_status: None }
}

#[tauri::command]
pub async fn desktop_model_chat(state: State<'_, DesktopModel>, request: ModelRequest) -> Result<ModelResponse, String> {
    let url = match validated_endpoint(&request) {
        Ok(url) => url,
        Err(code) => return Ok(ModelResponse::failure(code, None)),
    };
    if request.id.len() > 80 || request.id.is_empty() {
        return Ok(ModelResponse::failure("invalid_request", None));
    }
    let (cancel, cancelled) = oneshot::channel();
    {
        let mut active = state.requests.lock().map_err(|_| "无法启动模型请求".to_owned())?;
        if active.contains_key(&request.id) || active.len() >= 2 {
            return Err("已有模型请求正在进行".to_owned());
        }
        active.insert(request.id.clone(), cancel);
    }
    let result = tokio::select! {
        response = send_model(&state.client, url, &request) => response,
        _ = cancelled => ModelResponse::failure("cancelled", None)
    };
    if let Ok(mut active) = state.requests.lock() {
        active.remove(&request.id);
    }
    Ok(result)
}

#[tauri::command]
pub fn desktop_cancel_model(state: State<'_, DesktopModel>, id: String) {
    if let Ok(mut active) = state.requests.lock() {
        if let Some(cancel) = active.remove(&id) {
            let _ = cancel.send(());
        }
    }
}
