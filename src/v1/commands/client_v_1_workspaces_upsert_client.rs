// Copyright (c) Amesio <support@amesio.com>

//! Find a client by email, phone or external reference, and fill it or create it.
//!
//! See: https://amesio.com/business/docs/api/operation/client.v1.workspaces.upsertWorkspaceClient

use serde_json::Value;
use std::collections::HashMap;

use crate::v1::command::Command;

/// Find a client by email, phone or external reference, and fill it or create it.
///
/// See: https://amesio.com/business/docs/api/operation/client.v1.workspaces.upsertWorkspaceClient
pub struct ClientV1WorkspacesUpsertClientCommand {
    pub extra_headers: Option<HashMap<String, String>>,
    pub params: HashMap<String, String>,
    pub query: Option<HashMap<String, String>>,
    pub body: Option<Value>,
}

impl ClientV1WorkspacesUpsertClientCommand {
    /// Create a new `ClientV1WorkspacesUpsertClientCommand`.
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

impl Command for ClientV1WorkspacesUpsertClientCommand {
    fn method(&self) -> &str {
        "post"
    }

    fn path(&self) -> &str {
        "/v1/workspaces/{workspaceId}/clients/upsert"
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
