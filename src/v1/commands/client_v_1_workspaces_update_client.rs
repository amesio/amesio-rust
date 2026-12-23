// Copyright (c) Amesio <support@amesio.com>

//! Change a client.
//!
//! See: https://amesio.com/business/docs/api/operation/client.v1.workspaces.updateClient

use serde_json::Value;
use std::collections::HashMap;

use crate::v1::command::Command;

/// Change a client.
///
/// See: https://amesio.com/business/docs/api/operation/client.v1.workspaces.updateClient
pub struct ClientV1WorkspacesUpdateClientCommand {
    pub extra_headers: Option<HashMap<String, String>>,
    pub params: HashMap<String, String>,
    pub query: Option<HashMap<String, String>>,
    pub body: Option<Value>,
}

impl ClientV1WorkspacesUpdateClientCommand {
    /// Create a new `ClientV1WorkspacesUpdateClientCommand`.
    pub fn new(
        params: HashMap<String, String>,
        query: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Self {
        Self {
            extra_headers: None,
            params,
            query,
            body,
        }
    }

    /// Create a new command with extra headers.
    pub fn with_headers(mut self, headers: HashMap<String, String>) -> Self {
        self.extra_headers = Some(headers);
        self
    }
}

impl Command for ClientV1WorkspacesUpdateClientCommand {
    fn method(&self) -> &str {
        "patch"
    }

    fn path(&self) -> &str {
        "/v1/workspaces/{workspaceId}/clients/{clientId}"
    }

    fn headers(&self) -> Option<&HashMap<String, String>> {
        self.extra_headers.as_ref()
    }

    fn params(&self) -> Option<&HashMap<String, String>> {
        Some(&self.params)
    }

    fn query(&self) -> Option<&HashMap<String, String>> {
        self.query.as_ref()
    }

    fn body(&self) -> Option<&Value> {
        self.body.as_ref()
    }
}
