//! Provider-agnostic text generation and the first OpenAI-compatible adapter.
//!
//! The public [`TextProvider`] seam speaks only in generation-domain values.
//! HTTP and OpenAI-compatible wire shapes stay inside this module, allowing
//! the generation state machine to use a deterministic fake in every test.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use thiserror::Error;

/// A provider-neutral request for one generated text response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationRequest {
    /// The complete prompt selected by the caller.
    pub prompt: String,
    /// Maximum number of response bytes the caller will accept.
    pub max_output_bytes: usize,
}

impl GenerationRequest {
    /// Construct a bounded text-generation request.
    pub fn new(prompt: impl Into<String>, max_output_bytes: usize) -> Result<Self, RequestError> {
        let prompt = prompt.into();
        if prompt.trim().is_empty() {
            return Err(RequestError::EmptyPrompt);
        }
        if max_output_bytes == 0 {
            return Err(RequestError::ZeroOutputLimit);
        }
        Ok(Self {
            prompt,
            max_output_bytes,
        })
    }
}

/// A provider-neutral text completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationResponse {
    /// The text returned by the model.
    pub text: String,
}

/// A transport-free text-generation seam.
pub trait TextProvider: Send + Sync {
    /// Generate one text response for `request`.
    fn complete(&self, request: &GenerationRequest) -> Result<GenerationResponse, ProviderError>;
}

/// Errors caused by invalid generation-domain input.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RequestError {
    /// A model cannot generate useful content from an empty prompt.
    #[error("oc-generate: prompt must not be empty")]
    EmptyPrompt,

    /// A response-size limit must permit at least one byte.
    #[error("oc-generate: max output bytes must be greater than zero")]
    ZeroOutputLimit,
}

/// Stable, secret-safe provider failure categories.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProviderError {
    /// The endpoint rejected the configured credential.
    #[error("oc-generate: provider authentication failed")]
    Authentication,

    /// The endpoint rate-limited the request.
    #[error("oc-generate: provider rate limited the request")]
    RateLimited,

    /// The request exceeded its configured timeout.
    #[error("oc-generate: provider request timed out")]
    Timeout,

    /// The connection, TLS negotiation, or response-body read failed.
    #[error("oc-generate: provider transport failed")]
    Transport,

    /// The provider returned a non-success status not otherwise classified.
    #[error("oc-generate: provider returned HTTP status {status}")]
    ProviderResponse {
        /// The HTTP status without the potentially sensitive response body.
        status: u16,
    },

    /// The response was not a usable OpenAI-compatible completion envelope.
    #[error("oc-generate: provider returned an invalid completion response")]
    InvalidResponse,

    /// The response exceeded the configured safety limit.
    #[error("oc-generate: provider response exceeded {limit} bytes")]
    ResponseTooLarge {
        /// Maximum permitted response bytes.
        limit: usize,
    },

    /// A fake provider had no scripted result available.
    #[error("oc-generate: fake provider script is exhausted")]
    ScriptExhausted,
}

/// OpenAI-compatible provider configuration.
#[derive(Clone)]
pub struct OpenAiCompatibleConfig {
    endpoint: String,
    model: String,
    api_key: String,
    timeout: Duration,
    max_response_bytes: usize,
}

impl OpenAiCompatibleConfig {
    /// Validate configuration without exposing its secret in errors.
    pub fn new(
        endpoint: impl Into<String>,
        model: impl Into<String>,
        api_key: impl Into<String>,
        timeout: Duration,
        max_response_bytes: usize,
    ) -> Result<Self, ConfigurationError> {
        let endpoint = endpoint.into();
        let model = model.into();
        let api_key = api_key.into();
        if endpoint.trim().is_empty() {
            return Err(ConfigurationError::EmptyEndpoint);
        }
        if model.trim().is_empty() {
            return Err(ConfigurationError::EmptyModel);
        }
        if api_key.is_empty() {
            return Err(ConfigurationError::EmptyApiKey);
        }
        if timeout.is_zero() {
            return Err(ConfigurationError::ZeroTimeout);
        }
        if max_response_bytes == 0 {
            return Err(ConfigurationError::ZeroResponseLimit);
        }
        Ok(Self {
            endpoint,
            model,
            api_key,
            timeout,
            max_response_bytes,
        })
    }
}

impl fmt::Debug for OpenAiCompatibleConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenAiCompatibleConfig")
            .field("endpoint", &self.endpoint)
            .field("model", &self.model)
            .field("api_key", &"[redacted]")
            .field("timeout", &self.timeout)
            .field("max_response_bytes", &self.max_response_bytes)
            .finish()
    }
}

/// Errors raised while validating provider configuration.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigurationError {
    /// The endpoint is absent.
    #[error("oc-generate: provider endpoint must not be empty")]
    EmptyEndpoint,
    /// The model identifier is absent.
    #[error("oc-generate: provider model must not be empty")]
    EmptyModel,
    /// The credential is absent; its value is never included in errors.
    #[error("oc-generate: provider API key must not be empty")]
    EmptyApiKey,
    /// A request timeout must be finite and non-zero.
    #[error("oc-generate: provider timeout must be greater than zero")]
    ZeroTimeout,
    /// A response limit must permit at least one byte.
    #[error("oc-generate: provider response limit must be greater than zero")]
    ZeroResponseLimit,
}

/// HTTP request data used internally by an OpenAI-compatible adapter.
#[derive(Clone, PartialEq)]
pub struct HttpRequest {
    /// Full endpoint URL.
    pub url: String,
    /// Header names are normalized to lowercase.
    pub headers: BTreeMap<String, String>,
    /// JSON body.
    pub body: Value,
    /// Per-request timeout.
    pub timeout: Duration,
    /// Maximum response body bytes accepted by the transport.
    pub max_response_bytes: usize,
}

impl fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let headers: BTreeMap<_, _> = self
            .headers
            .iter()
            .map(|(name, value)| {
                let value = if name.eq_ignore_ascii_case("authorization") {
                    "[redacted]"
                } else {
                    value.as_str()
                };
                (name, value)
            })
            .collect();
        f.debug_struct("HttpRequest")
            .field("url", &self.url)
            .field("headers", &headers)
            .field("body", &self.body)
            .field("timeout", &self.timeout)
            .field("max_response_bytes", &self.max_response_bytes)
            .finish()
    }
}

/// HTTP response data retained by the adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    /// HTTP response status.
    pub status: u16,
    /// Bounded response-body bytes.
    pub body: Vec<u8>,
}

/// Transport failures that can be safely mapped to provider-domain errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpTransportError {
    /// The transport timed out.
    Timeout,
    /// The response exceeded its caller-provided bound.
    ResponseTooLarge,
    /// Any other transport failure; details remain inside the transport.
    Transport,
}

/// Injectable HTTP transport used only by the OpenAI-compatible adapter.
pub trait HttpTransport: Send + Sync {
    /// Send one bounded JSON POST request.
    fn post_json(&self, request: HttpRequest) -> Result<HttpResponse, HttpTransportError>;
}

/// Production blocking HTTPS transport for the OpenAI-compatible adapter.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReqwestTransport;

impl HttpTransport for ReqwestTransport {
    fn post_json(&self, request: HttpRequest) -> Result<HttpResponse, HttpTransportError> {
        let client = reqwest::blocking::Client::builder()
            .timeout(request.timeout)
            .build()
            .map_err(|_| HttpTransportError::Transport)?;
        let mut builder = client.post(&request.url);
        for (name, value) in &request.headers {
            builder = builder.header(name, value);
        }
        let mut response = builder
            .body(request.body.to_string())
            .send()
            .map_err(|error| {
                if error.is_timeout() {
                    HttpTransportError::Timeout
                } else {
                    HttpTransportError::Transport
                }
            })?;
        let mut body = Vec::new();
        response
            .by_ref()
            .take(request.max_response_bytes.saturating_add(1) as u64)
            .read_to_end(&mut body)
            .map_err(|_| HttpTransportError::Transport)?;
        if body.len() > request.max_response_bytes {
            return Err(HttpTransportError::ResponseTooLarge);
        }
        Ok(HttpResponse {
            status: response.status().as_u16(),
            body,
        })
    }
}

/// OpenAI-compatible implementation of [`TextProvider`].
pub struct OpenAiCompatibleProvider<T = ReqwestTransport> {
    config: OpenAiCompatibleConfig,
    transport: T,
}

impl<T> OpenAiCompatibleProvider<T> {
    /// Assemble the adapter with a production or test transport.
    pub fn new(config: OpenAiCompatibleConfig, transport: T) -> Self {
        Self { config, transport }
    }
}

impl OpenAiCompatibleProvider<ReqwestTransport> {
    /// Assemble a production provider using blocking HTTPS transport.
    pub fn production(config: OpenAiCompatibleConfig) -> Self {
        Self::new(config, ReqwestTransport)
    }
}

impl<T: HttpTransport> TextProvider for OpenAiCompatibleProvider<T> {
    fn complete(&self, request: &GenerationRequest) -> Result<GenerationResponse, ProviderError> {
        let response = self.transport.post_json(HttpRequest {
            url: self.config.endpoint.clone(),
            headers: BTreeMap::from([
                (
                    "authorization".to_string(),
                    format!("Bearer {}", self.config.api_key),
                ),
                ("content-type".to_string(), "application/json".to_string()),
            ]),
            body: json!({
                "model": self.config.model,
                "messages": [{ "role": "user", "content": request.prompt }],
                "stream": false,
            }),
            timeout: self.config.timeout,
            max_response_bytes: self.config.max_response_bytes.min(request.max_output_bytes),
        });
        let response = response.map_err(|error| match error {
            HttpTransportError::Timeout => ProviderError::Timeout,
            HttpTransportError::ResponseTooLarge => ProviderError::ResponseTooLarge {
                limit: self.config.max_response_bytes.min(request.max_output_bytes),
            },
            HttpTransportError::Transport => ProviderError::Transport,
        })?;
        match response.status {
            200..=299 => {}
            401 | 403 => return Err(ProviderError::Authentication),
            429 => return Err(ProviderError::RateLimited),
            status => return Err(ProviderError::ProviderResponse { status }),
        }
        let limit = self.config.max_response_bytes.min(request.max_output_bytes);
        if response.body.len() > limit {
            return Err(ProviderError::ResponseTooLarge { limit });
        }
        let value: Value =
            serde_json::from_slice(&response.body).map_err(|_| ProviderError::InvalidResponse)?;
        let text = value
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| choices.first())
            .and_then(|choice| choice.get("message"))
            .and_then(|message| message.get("content"))
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .ok_or(ProviderError::InvalidResponse)?;
        Ok(GenerationResponse {
            text: text.to_string(),
        })
    }
}

/// Deterministic in-memory provider for pipeline and adapter tests.
#[derive(Clone, Default)]
pub struct FakeProvider {
    responses: Arc<Mutex<VecDeque<Result<String, ProviderError>>>>,
    requests: Arc<Mutex<Vec<GenerationRequest>>>,
}

impl FakeProvider {
    /// Build a fake from ordered text responses or typed failures.
    pub fn from_responses(
        responses: impl IntoIterator<Item = Result<String, ProviderError>>,
    ) -> Self {
        Self {
            responses: Arc::new(Mutex::new(responses.into_iter().collect())),
            requests: Default::default(),
        }
    }

    /// Snapshot recorded generation-domain requests in call order.
    pub fn requests(&self) -> Vec<GenerationRequest> {
        self.requests
            .lock()
            .expect("fake provider mutex poisoned")
            .clone()
    }
}

impl TextProvider for FakeProvider {
    fn complete(&self, request: &GenerationRequest) -> Result<GenerationResponse, ProviderError> {
        self.requests
            .lock()
            .expect("fake provider mutex poisoned")
            .push(request.clone());
        match self
            .responses
            .lock()
            .expect("fake provider mutex poisoned")
            .pop_front()
        {
            Some(Ok(text)) => Ok(GenerationResponse { text }),
            Some(Err(error)) => Err(error),
            None => Err(ProviderError::ScriptExhausted),
        }
    }
}
