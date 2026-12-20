# Rust Chatbot

A lightweight, asynchronous conversational AI backend built with Rust, Axum, and OpenRouter. It supports multi-turn conversations, configurable system prompts, in-memory session storage, and LLM-powered summarization to retain context across longer conversations.

## Features

- REST API for interacting with an LLM through OpenRouter
- Independent conversations identified by a conversation ID
- In-memory conversation history with thread-safe shared state
- Configurable system prompt
- Sliding-window memory with incremental summarization
- Reusable asynchronous HTTP client
- Strongly typed JSON responses and basic HTTP error handling

## Tech Stack

| Technology | Purpose |
| --- | --- |
| Rust | Application language |
| Axum | HTTP routing and API handlers |
| Tokio | Asynchronous runtime and synchronization |
| Reqwest | Outgoing HTTP requests |
| Serde / Serde JSON | JSON serialization and deserialization |
| Dotenvy | Environment configuration |
| OpenRouter | LLM API provider |

## Architecture

```mermaid
flowchart TD
    A[Client] -->|POST /chat| B[Axum API]
    B --> C[Conversation Memory]
    C --> D{History limit reached?}
    D -->|Yes| E[Summarize older messages]
    E --> F[Build LLM context]
    D -->|No| F
    F --> G[OpenRouter API]
    G --> H[Assistant reply]
    H --> I[Update conversation memory]
    I --> J[JSON response]
    E -->|LLM call| K[OpenRouter API]
```

## Getting Started

### Prerequisites

- Rust and Cargo installed
- An OpenRouter API key
- An OpenRouter model ID

### Configuration

Create a `.env` file in the project root:

```env
OPENROUTER_API_KEY=your_api_key
OPENROUTER_MODEL=your_model_id
```

Keep the `.env` file out of version control by adding it to `.gitignore`.

### Run locally

From the project directory:

```bash
cargo run
```

The server runs at `http://127.0.0.1:3000`.

## API Reference

### GET /health

Check whether the server is running.

**Response**

```text
Chatbot is running
```

### POST /chat

Send a user message and receive an AI-generated reply.

**Request**

```json
{
  "conversation_id": "chat-1",
  "message": "My name is Navneet."
}
```

**Example response**

```json
{
  "reply": "Nice to meet you, Navneet!"
}
```

Send another request with the same conversation ID:

```json
{
  "conversation_id": "chat-1",
  "message": "What is my name?"
}
```

The chatbot can use the stored history to answer. Using a different conversation ID starts an independent conversation.

### Test using PowerShell

```powershell
Invoke-RestMethod -Uri "http://127.0.0.1:3000/chat" -Method Post -ContentType "application/json" -Body '{"conversation_id":"chat-1","message":"Explain Rust ownership."}'
```

## Conversation Memory

Each conversation stores two components:

- **Summary:** A compact representation of older conversation turns.
- **Recent messages:** A sliding window of original user and assistant messages.

When the stored history reaches the configured threshold, older messages are summarized together with the previous summary, and only recent messages are retained.

```rust
const MAX_HISTORY: usize = 10;
const KEEP_RECENT: usize = 6;
```

The LLM receives the system prompt, accumulated summary, recent messages, and current user message. Conversation memory is updated after a successful AI response.

Shared state is backed by a `HashMap`, `Arc`, and asynchronous `Mutex` locks. Each conversation has its own lock, allowing independent sessions to make progress concurrently.

## Current Limitations

- Conversations are stored in RAM and lost when the server restarts.
- Conversation IDs are not authenticated or access-controlled.
- The history threshold counts messages rather than tokens.
- Summarization is lossy and requires an additional LLM request.
- Upstream API failures are returned as generic HTTP 502 responses.

## Roadmap

- [ ] Persistent conversation storage with PostgreSQL
- [ ] Streaming responses using Server-Sent Events (SSE)
- [ ] Token usage and latency tracking
- [ ] Structured error responses
- [ ] Authentication and rate limiting
- [ ] Automated tests
- [ ] Docker deployment

## Learning Goals

This project explores practical Rust backend development, asynchronous programming, shared state, HTTP API integration, and context engineering for conversational AI.

