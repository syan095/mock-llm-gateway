# mock-llm-gateway

A minimal Rust HTTP gateway for learning API/AI gateway patterns (auth, token quotas, upstream proxy). Built with [Axum](https://github.com/tokio-rs/axum) and Tokio.

## Run

```bash
cargo run
```

Server listens on `http://127.0.0.1:3000`.

## API

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/user/register` | Create a consumer; returns `api_key` and token balance |
| `GET` | `/user/info` | Consumer info (`Authorization: Bearer <api-key>`) |
| `POST` | `/llm/v1/chat` | Chat completion via mock upstream (Bearer auth, token billing) |

### Example

```bash
# Register
curl -s -X POST http://127.0.0.1:3000/user/register \
  -H 'Content-Type: application/json' \
  -d '{"name":"alice"}'

# Chat (use api_key from register response)
curl -s -X POST http://127.0.0.1:3000/llm/v1/chat \
  -H 'Content-Type: application/json' \
  -H 'Authorization: Bearer api-key-<hash>' \
  -d '{"model":"mock","messages":["hello"]}'
```

## Layout

- `src/http/` — gateway routes, auth, token accounting, mock LLM worker
