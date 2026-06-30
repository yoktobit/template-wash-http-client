use serde_json::json;
use wstd::http::{Body, Client, Request, Response, StatusCode};

const UPSTREAM_URL: &str = "http://localhost:11434/api/generate";

#[derive(serde::Deserialize)]
struct OllamaResponse {
    response: String,
}

#[wstd::http_server]
async fn main(_req: Request<Body>) -> Result<Response<Body>, wstd::http::Error> {
    let prompt = "Hello? Can you help me?";
    let request_body = json!({
        "model": "llama3.2",
        "prompt": prompt,
        "stream": false
    });
    let request_body_str = match serde_json::to_string(&request_body) {
        Ok(body) => body,
        Err(e) => {
            return Ok(Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .body(Body::from(e.to_string()))?);
        }
    };
    let client = Client::new();
    let upstream_req = Request::post(UPSTREAM_URL).body(Body::from(request_body_str))?;

    match client.send(upstream_req).await {
        Ok(upstream_resp) => {
            let (parts, mut body) = upstream_resp.into_parts();
            let bytes = body.contents().await?.to_vec();
            let response: OllamaResponse = match serde_json::from_slice(&bytes) {
                Ok(json) => json,
                Err(e) => {
                    return Ok(Response::builder()
                        .status(StatusCode::BAD_REQUEST)
                        .body(Body::from(e.to_string()))?);
                }
            };
            Ok(Response::builder()
                .status(parts.status)
                .body(Body::from(response.response))?)
        }
        Err(e) => Ok(Response::builder()
            .status(StatusCode::BAD_GATEWAY)
            .body(Body::from(format!("upstream request failed: {e}\n")))?),
    }
}
