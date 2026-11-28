pub mod http {
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, Response, StatusCode, header};
    use serde::Serialize;
    use serde_json::Value;

    const RESPONSE_BODY_LIMIT: usize = 1024 * 64;

    pub fn empty_request(method: Method, uri: &str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .expect("test request should be valid")
    }

    pub fn json_request<T>(method: Method, uri: &str, body: &T) -> Request<Body>
    where
        T: Serialize,
    {
        Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::to_vec(body).expect("test request body should serialize"),
            ))
            .expect("test request should be valid")
    }

    pub async fn response_json(response: Response<Body>) -> (StatusCode, Value) {
        let status = response.status();
        let body = to_bytes(response.into_body(), RESPONSE_BODY_LIMIT)
            .await
            .expect("test response body should be readable");
        let json = serde_json::from_slice(&body).expect("test response body should be valid JSON");
        (status, json)
    }
}

pub mod messaging {
    use ::messaging::MessageMetadata;

    pub fn message_metadata(
        event_type: &str,
        version: i32,
        message_id: Option<&str>,
        source: Option<&str>,
        tenant: Option<&str>,
    ) -> MessageMetadata {
        MessageMetadata {
            event_type: event_type.to_string(),
            version,
            message_id: message_id.map(str::to_string),
            source: source.map(str::to_string),
            tenant: tenant.map(str::to_string),
        }
    }
}
