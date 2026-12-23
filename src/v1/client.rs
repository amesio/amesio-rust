// Copyright (c) Amesio <support@amesio.com>

//! HTTP client for communicating with the Amesio API.

use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use crate::v1::command::{Command, CommandResult};
use crate::v1::errors::AmesioError;
use reqwest::blocking::Client as HttpClient;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

/// The SDK's own product, last in the agent string.
const SDK_PRODUCT: &str = "amesio-rust/1.0.8";

const MAX_USER_AGENT_PRODUCTS: usize = 8;
const MAX_USER_AGENT_PRODUCT_LENGTH: usize = 64;

/// An RFC 9110 token character.
fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c)
}

/// One `name/version` product, both halves non-empty RFC 9110 tokens, at most
/// 64 characters in all.
fn is_user_agent_product(entry: &str) -> bool {
    if entry.len() > MAX_USER_AGENT_PRODUCT_LENGTH {
        return false;
    }

    match entry.split_once('/') {
        Some((name, version)) => {
            !name.is_empty()
                && !version.is_empty()
                && name.chars().all(is_token_char)
                && version.chars().all(is_token_char)
        }
        None => false,
    }
}

/// The agent string sent as `X-User-Agent`, built once per client:
/// `[<product>/<version> ...] amesio-rust/<version>`. An entry that is
/// not a valid product is dropped rather than failing the client, so a library
/// that passes an undefined version never breaks its users' requests; at most
/// the first 8 valid entries are kept, in the order given.
fn build_user_agent(products: &[String]) -> String {
    let mut parts: Vec<&str> = products
        .iter()
        .map(String::as_str)
        .filter(|entry| is_user_agent_product(entry))
        .take(MAX_USER_AGENT_PRODUCTS)
        .collect();

    parts.push(SDK_PRODUCT);

    parts.join(" ")
}

/// Whether `AMESIO_TELEMETRY_DISABLED` is `1` or `true` (any case, surrounding
/// whitespace ignored).
fn telemetry_disabled_by_environment() -> bool {
    std::env::var("AMESIO_TELEMETRY_DISABLED")
        .map(|value| {
            let flag = value.trim();

            flag == "1" || flag.eq_ignore_ascii_case("true")
        })
        .unwrap_or(false)
}

/// Configuration options for the API client.
pub struct ClientOptions {
    /// Base URL for the API.
    pub endpoint: String,
    /// Workspace API key, sent as the `X-API-Key` header.
    pub api_key: Option<String>,
    /// OAuth access token, sent as `Authorization: Bearer <token>`. Set
    /// `api_key` or `access_token`, not both: `Client::new` refuses both.
    pub access_token: Option<String>,
    /// Extra headers sent with every request.
    pub headers: HashMap<String, String>,
    /// Request timeout in seconds. Defaults to 30.
    pub timeout: u64,
    /// Maximum number of retries for retryable errors. Defaults to 3.
    pub max_retries: u32,
    /// Base delay in milliseconds for exponential backoff. Defaults to 500.
    pub retry_base_delay_ms: u64,
    /// `name/version` products that name what is built on the SDK, sent in
    /// front of it: `vec!["my-crm-sync/2.1.0".to_string()]` gives
    /// `my-crm-sync/2.1.0 amesio-rust/<version>`. An entry that is not a valid
    /// RFC 9110 token pair or is longer than 64 characters is ignored, and only
    /// the first 8 valid entries are kept. An `X-User-Agent` in `headers` still
    /// replaces the whole value.
    pub user_agent_products: Vec<String>,
    /// Send no `X-User-Agent`, and ignore `user_agent_products`; headers in
    /// `headers` still go out untouched. Setting the environment variable
    /// `AMESIO_TELEMETRY_DISABLED` to `1` or `true` (any case) has the same
    /// effect. Defaults to `false`. The SDK never sets `User-Agent` either
    /// way: only one given in `headers` is sent.
    pub telemetry_disabled: bool,
}

impl Default for ClientOptions {
    fn default() -> Self {
        Self {
            endpoint: "https://api.amesio.com".to_string(),
            api_key: None,
            access_token: None,
            headers: HashMap::new(),
            timeout: 30,
            max_retries: 3,
            retry_base_delay_ms: 500,
            user_agent_products: Vec::new(),
            telemetry_disabled: false,
        }
    }
}

/// Options for one `Client::send_with` call.
///
/// Set `api_key` or `access_token`, not both, to authenticate that request
/// with a credential other than the client's. An empty string counts as unset.
#[derive(Clone, Default)]
pub struct RequestOptions {
    /// Workspace API key for this request only, sent as the `X-API-Key` header.
    pub api_key: Option<String>,
    /// OAuth access token for this request only, sent as
    /// `Authorization: Bearer <token>`.
    pub access_token: Option<String>,
}

/// HTTP client for communicating with the Amesio API.
pub struct Client {
    pub endpoint: String,
    default_headers: HashMap<String, String>,
    http: HttpClient,
    max_retries: u32,
    retry_base_delay_ms: u64,
}

impl Client {
    /// Create a new Client with the given configuration options.
    ///
    /// # Errors
    ///
    /// Returns `AmesioError::InvalidOptions`, and builds nothing, when `opts`
    /// sets both `api_key` and `access_token`. An empty string counts as unset.
    pub fn new(opts: ClientOptions) -> Result<Self, AmesioError> {
        let has_api_key = opts.api_key.as_deref().filter(|key| !key.is_empty()).is_some();
        let has_access_token = opts.access_token.as_deref().filter(|token| !token.is_empty()).is_some();

        if has_api_key && has_access_token {
            return Err(AmesioError::InvalidOptions(
                "pass either api_key or access_token to the Amesio client, not both".to_string(),
            ));
        }

        Ok(Self::from_checked_options(opts))
    }

    /// The client for options that set at most one credential: checked by
    /// `new`, or built by a constructor that takes only one.
    fn from_checked_options(opts: ClientOptions) -> Self {
        let mut default_headers = opts.headers;

        if let Some(key) = opts.api_key.filter(|key| !key.is_empty()) {
            default_headers.insert("X-API-Key".to_string(), key);
        }

        if let Some(token) = opts.access_token.filter(|token| !token.is_empty()) {
            default_headers.insert("Authorization".to_string(), format!("Bearer {}", token));
        }

        let mut builder = HttpClient::builder().timeout(Duration::from_secs(opts.timeout));

        if !opts.telemetry_disabled && !telemetry_disabled_by_environment() {
            let agent_value = HeaderValue::from_str(&build_user_agent(&opts.user_agent_products))
                .expect("a user agent of RFC 9110 token characters is a valid header value");

            // Builder defaults fill only the headers a request leaves unset, so an
            // `X-User-Agent` in `opts.headers` (sent per request) wins.
            let mut agent_headers = HeaderMap::new();

            agent_headers.insert(HeaderName::from_static("x-user-agent"), agent_value);

            builder = builder.default_headers(agent_headers);
        }

        let http = builder.build().expect("Failed to build HTTP client");

        Self {
            endpoint: opts.endpoint,
            default_headers,
            http,
            max_retries: opts.max_retries,
            retry_base_delay_ms: opts.retry_base_delay_ms,
        }
    }

    /// Create a new Client that sends a workspace API key as `X-API-Key`.
    ///
    /// It takes one credential, which nothing can conflict with, so unlike
    /// `new` it cannot fail.
    pub fn with_api_key(endpoint: &str, api_key: &str) -> Self {
        Self::from_checked_options(ClientOptions {
            endpoint: endpoint.to_string(),
            api_key: Some(api_key.to_string()),
            ..Default::default()
        })
    }

    /// Create a new Client that sends an OAuth access token as `Authorization: Bearer`.
    ///
    /// It takes one credential, which nothing can conflict with, so unlike
    /// `new` it cannot fail.
    pub fn with_access_token(endpoint: &str, access_token: &str) -> Self {
        Self::from_checked_options(ClientOptions {
            endpoint: endpoint.to_string(),
            access_token: Some(access_token.to_string()),
            ..Default::default()
        })
    }

    /// Check if a status code is retryable.
    fn is_retryable(&self, status_code: u16) -> bool {
        status_code == 429 || status_code >= 500
    }

    /// Headers for one logical call, on a copy, so the client and concurrent
    /// calls never see another call's credential: the client's defaults, with
    /// a credential in `options` in place of every credential header the
    /// client would send (however it was spelled in `headers`), and, for a POST
    /// or PATCH, one `Idempotency-Key`, minted before the retry loop, so every
    /// attempt (a network error included) carries the same key and a retried
    /// request the server already applied is not applied twice. A key the
    /// caller set on the command is kept.
    fn headers_for_call(
        &self,
        command: &dyn Command,
        options: &RequestOptions,
    ) -> Result<HashMap<String, String>, AmesioError> {
        let api_key = options.api_key.as_deref().filter(|key| !key.is_empty());
        let access_token = options.access_token.as_deref().filter(|token| !token.is_empty());

        if api_key.is_some() && access_token.is_some() {
            return Err(AmesioError::InvalidOptions(
                "pass either api_key or access_token to send_with, not both".to_string(),
            ));
        }

        let mut headers = self.default_headers.clone();

        if api_key.is_some() || access_token.is_some() {
            headers.retain(|name, _| {
                !name.eq_ignore_ascii_case("x-api-key") && !name.eq_ignore_ascii_case("authorization")
            });
        }

        if let Some(key) = api_key {
            headers.insert("X-API-Key".to_string(), key.to_string());
        }

        if let Some(token) = access_token {
            headers.insert("Authorization".to_string(), format!("Bearer {}", token));
        }

        let method = command.method().to_ascii_uppercase();

        if method != "POST" && method != "PATCH" {
            return Ok(headers);
        }

        let has_key = command
            .headers()
            .map(|h| h.keys().any(|k| k.eq_ignore_ascii_case("idempotency-key")))
            .unwrap_or(false);

        if !has_key {
            headers.insert("Idempotency-Key".to_string(), uuid::Uuid::new_v4().to_string());
        }

        Ok(headers)
    }

    /// Send a command to the API with automatic retries.
    pub fn send(&self, command: &dyn Command) -> Result<CommandResult, AmesioError> {
        self.send_with(command, &RequestOptions::default())
    }

    /// Send a command to the API with automatic retries, authenticated with
    /// the credential in `options` instead of the client's.
    ///
    /// An `api_key` or `access_token` in `options` is sent with this request
    /// and every retry of it; the client's `X-API-Key` and `Authorization`
    /// headers, from its credential or its `headers`, are left out. Headers set
    /// on the command still win, and the client itself is unchanged. Both at
    /// once return `AmesioError::InvalidOptions` and send nothing.
    pub fn send_with(
        &self,
        command: &dyn Command,
        options: &RequestOptions,
    ) -> Result<CommandResult, AmesioError> {
        let mut last_result: Option<CommandResult> = None;
        let call_headers = self.headers_for_call(command, options)?;

        for attempt in 0..=self.max_retries {
            match command.send(&self.http, &self.endpoint, &call_headers) {
                Ok(result) => {
                    if result.success {
                        return Ok(result);
                    }

                    let status = result.status_code;

                    if !self.is_retryable(status) || attempt == self.max_retries {
                        last_result = Some(result);
                        break;
                    }

                    last_result = Some(result);
                }
                Err(e) => {
                    if attempt == self.max_retries {
                        return Err(AmesioError::Network(e));
                    }
                }
            }

            let delay = self.retry_base_delay_ms * 2u64.pow(attempt);
            thread::sleep(Duration::from_millis(delay));
        }

        if let Some(result) = last_result {
            let message = result.body.as_ref()
                .and_then(|b| b.get("message"))
                .and_then(|m| m.as_str())
                .unwrap_or("")
                .to_string();

            Err(AmesioError::from_status(result.status_code, message, result.body))
        } else {
            Err(AmesioError::Unknown {
                message: "Unknown error".to_string(),
                status_code: 0,
                body: None,
            })
        }
    }

    /// Send a command without raising errors on non-2xx responses.
    pub fn send_no_raise(&self, command: &dyn Command) -> Result<CommandResult, reqwest::Error> {
        command.send(&self.http, &self.endpoint, &self.default_headers)
    }
}
