// Copyright (c) Amesio <support@amesio.com>

//! Base command trait and types for API requests.

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;

/// Everything but the RFC 3986 unreserved characters, so a path value carrying
/// `/`, `?` or `#` stays one segment instead of adding a segment, starting a
/// query or starting a fragment.
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Result of an API command execution.
#[derive(Debug)]
pub struct CommandResult {
    pub success: bool,
    pub status_code: u16,
    pub headers: HashMap<String, String>,
    pub body: Option<Value>,
}

/// Trait that all API commands must implement.
pub trait Command {
    /// The HTTP method for this command.
    fn method(&self) -> &str;

    /// The URL path template for this command.
    fn path(&self) -> &str;

    /// Optional path parameters to interpolate into the path.
    fn params(&self) -> Option<&HashMap<String, String>> {
        None
    }

    /// Optional extra headers for this request.
    fn headers(&self) -> Option<&HashMap<String, String>> {
        None
    }

    /// Optional query string parameters.
    fn query(&self) -> Option<&HashMap<String, String>> {
        None
    }

    /// Optional request body.
    fn body(&self) -> Option<&Value> {
        None
    }

    /// Compile the path by replacing parameter placeholders with percent-encoded values.
    fn compile_path(&self) -> String {
        let path = self.path().to_string();

        match self.params() {
            Some(params) => {
                let re = Regex::new(r"\{([a-zA-Z0-9]+)\}").unwrap();
                re.replace_all(&path, |caps: &regex::Captures| {
                    let key = &caps[1];
                    params
                        .get(key)
                        .map(|value| utf8_percent_encode(value, PATH_SEGMENT).to_string())
                        .unwrap_or_else(|| caps[0].to_string())
                })
                .to_string()
            }
            None => path,
        }
    }

    /// Execute the command against the API. `headers` are the client's for
    /// this call (credentials, the retry loop's `Idempotency-Key`); the
    /// command's own headers are applied after them.
    fn send(
        &self,
        client: &reqwest::blocking::Client,
        endpoint: &str,
        headers: &HashMap<String, String>,
    ) -> Result<CommandResult, reqwest::Error> {
        let url = format!("{}{}", endpoint, self.compile_path());

        let mut request = match self.method() {
            "post" => client.post(&url),
            "put" => client.put(&url),
            "patch" => client.patch(&url),
            "delete" => client.delete(&url),
            _ => client.get(&url),
        };

        // A command header replaces the client's of the same name, in any case:
        // `header` appends a value rather than replacing one, so both would go out.
        let command_headers = self.headers();

        for (key, value) in headers {
            let is_overridden = command_headers
                .map(|own| own.keys().any(|name| name.eq_ignore_ascii_case(key)))
                .unwrap_or(false);

            if !is_overridden {
                request = request.header(key.as_str(), value.as_str());
            }
        }

        if let Some(extra_headers) = command_headers {
            for (key, value) in extra_headers {
                request = request.header(key.as_str(), value.as_str());
            }
        }

        if let Some(query) = self.query() {
            request = request.query(query);
        }

        if let Some(body) = self.body() {
            request = request.json(body);
        }

        let response = request.send()?;
        let status_code = response.status().as_u16();
        let success = (200..300).contains(&status_code);

        let mut headers = HashMap::new();
        for (key, value) in response.headers().iter() {
            if let Ok(v) = value.to_str() {
                headers.insert(key.to_string(), v.to_string());
            }
        }

        let body: Option<Value> = response.json().ok();

        Ok(CommandResult {
            success,
            status_code,
            headers,
            body,
        })
    }
}
