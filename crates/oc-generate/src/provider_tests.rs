use std::time::Duration;

use serde_json::json;

use crate::provider::{
    FakeProvider, GenerationRequest, HttpRequest, HttpResponse, HttpTransport, HttpTransportError,
    OpenAiCompatibleConfig, OpenAiCompatibleProvider, ProviderError, TextProvider,
};

#[test]
fn fake_provider_records_each_domain_request() {
    let provider = FakeProvider::from_responses([Ok("generated text".to_string())]);
    let request = GenerationRequest::new("Explain momentum", 1_024).unwrap();

    let response = provider.complete(&request).unwrap();

    assert_eq!(response.text, "generated text");
    assert_eq!(provider.requests(), vec![request]);
}

#[test]
fn openai_compatible_provider_maps_domain_request_without_leaking_key() {
    let transport = RecordingTransport::responding(
        200,
        json!({
            "choices": [{ "message": { "content": "course outline" } }]
        })
        .to_string(),
    );
    let config = OpenAiCompatibleConfig::new(
        "https://example.invalid/v1/chat/completions",
        "test-model",
        "sk-top-secret",
        Duration::from_secs(3),
        4_096,
    )
    .unwrap();
    let provider = OpenAiCompatibleProvider::new(config.clone(), transport.clone());

    let response = provider
        .complete(&GenerationRequest::new("Draft a lesson", 512).unwrap())
        .unwrap();

    assert_eq!(response.text, "course outline");
    let request = transport.only_request();
    assert_eq!(request.url, "https://example.invalid/v1/chat/completions");
    assert_eq!(
        request.headers.get("content-type").map(String::as_str),
        Some("application/json")
    );
    assert_eq!(
        request.headers.get("authorization").map(String::as_str),
        Some("Bearer sk-top-secret")
    );
    assert_eq!(request.body["model"], "test-model");
    assert_eq!(request.body["messages"][0]["role"], "user");
    assert_eq!(request.body["messages"][0]["content"], "Draft a lesson");
    assert!(!format!("{config:?}").contains("sk-top-secret"));
    assert!(!format!("{request:?}").contains("sk-top-secret"));
}

#[test]
fn provider_classifies_status_transport_and_response_failures() {
    let config = OpenAiCompatibleConfig::new(
        "https://example.invalid/v1/chat/completions",
        "test-model",
        "sk-top-secret",
        Duration::from_secs(3),
        16,
    )
    .unwrap();
    let request = GenerationRequest::new("Prompt", 16).unwrap();

    for (status, expected) in [
        (401, ProviderError::Authentication),
        (429, ProviderError::RateLimited),
        (500, ProviderError::ProviderResponse { status: 500 }),
    ] {
        let provider = OpenAiCompatibleProvider::new(
            config.clone(),
            RecordingTransport::responding(status, "ignored"),
        );
        assert_eq!(provider.complete(&request).unwrap_err(), expected);
    }

    let timeout = OpenAiCompatibleProvider::new(
        config.clone(),
        RecordingTransport::failing(HttpTransportError::Timeout),
    );
    assert_eq!(
        timeout.complete(&request).unwrap_err(),
        ProviderError::Timeout
    );

    let transport = OpenAiCompatibleProvider::new(
        config.clone(),
        RecordingTransport::failing(HttpTransportError::Transport),
    );
    assert_eq!(
        transport.complete(&request).unwrap_err(),
        ProviderError::Transport
    );

    let bad_json = OpenAiCompatibleProvider::new(
        config.clone(),
        RecordingTransport::responding(200, "not-json"),
    );
    assert_eq!(
        bad_json.complete(&request).unwrap_err(),
        ProviderError::InvalidResponse
    );

    let oversized =
        OpenAiCompatibleProvider::new(config, RecordingTransport::responding(200, "x".repeat(17)));
    assert_eq!(
        oversized.complete(&request).unwrap_err(),
        ProviderError::ResponseTooLarge { limit: 16 }
    );
}

#[derive(Clone)]
struct RecordingTransport {
    result: Result<HttpResponse, HttpTransportError>,
    requests: std::sync::Arc<std::sync::Mutex<Vec<HttpRequest>>>,
}

impl RecordingTransport {
    fn responding(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            result: Ok(HttpResponse {
                status,
                body: body.into(),
            }),
            requests: Default::default(),
        }
    }

    fn failing(error: HttpTransportError) -> Self {
        Self {
            result: Err(error),
            requests: Default::default(),
        }
    }

    fn only_request(&self) -> HttpRequest {
        let requests = self.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        requests[0].clone()
    }
}

impl HttpTransport for RecordingTransport {
    fn post_json(&self, request: HttpRequest) -> Result<HttpResponse, HttpTransportError> {
        self.requests.lock().unwrap().push(request);
        self.result.clone()
    }
}
