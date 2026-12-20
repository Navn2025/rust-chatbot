use axum::{
    Json, Router,
    routing::{get, post},http::StatusCode
};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use serde_json::json;
use axum::extract::State;
async fn health() -> &'static str {
    "Chatbot is running"
}
#[derive(Clone)]
struct AppState {
    client: reqwest::Client,
    api_key: String,
    model: String,
}

#[derive(Deserialize)]
struct ChatRequest {
    message: String,
    #[serde(default)]
    history: Vec<Message>,
}
#[derive(Serialize)]
struct ChatResponse {
    reply: String,
}
#[derive(Deserialize)]
struct OpenRouterResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: AssistantMessage,
}

#[derive(Deserialize)]
struct AssistantMessage {
    content: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}
async fn chat(State(state):State<AppState>,Json(payload): Json<ChatRequest>) -> Result<Json<ChatResponse>,StatusCode> {
    
    

    let mut messages=payload.history;
    messages.push(Message{
        role:String::from("user"),
        content:payload.message
    });
    let body=json!({
        "model":state.model,
        "messages":messages

        });
    let resonse= state.client
    .post("https://openrouter.ai/api/v1/chat/completions")
    .bearer_auth(&state.api_key)
    .json(&body)
    .send()
    .await
    .map_err(|_| StatusCode::BAD_GATEWAY)?
    .error_for_status()
    .map_err(|_| StatusCode::BAD_GATEWAY)?
    .json::<OpenRouterResponse>()
    .await.map_err(|_| StatusCode::BAD_GATEWAY)?;

    let reply= resonse.choices.into_iter().next().and_then(|choice| choice.message.content).ok_or(StatusCode::BAD_GATEWAY)?;
    
    Ok(Json(ChatResponse { reply }))
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let state = AppState {
        client: reqwest::Client::new(),
        api_key: std::env::var("OPENROUTER_API_KEY").unwrap(),
        model: std::env::var("OPENROUTER_MODEL").unwrap(),
    };
    let app = Router::new()
        .route("/health", get(health))
        .route("/chat", post(chat))
        .with_state(state);
    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
