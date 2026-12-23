// Copyright (c) Amesio <support@amesio.com>

//! Write a staff member&#39;s time off under the app&#39;s own reference.
//!
//! See: https://amesio.com/business/docs/api/operation/client.v1.staff.upsertStaffTimeOff

use serde_json::Value;
use std::collections::HashMap;

use crate::v1::command::Command;

/// Write a staff member&#39;s time off under the app&#39;s own reference.
///
/// See: https://amesio.com/business/docs/api/operation/client.v1.staff.upsertStaffTimeOff
pub struct ClientV1StaffUpsertTimeOffCommand {
    pub extra_headers: Option<HashMap<String, String>>,
    pub params: HashMap<String, String>,
    pub query: Option<HashMap<String, String>>,
    pub body: Option<Value>,
}

impl ClientV1StaffUpsertTimeOffCommand {
    /// Create a new `ClientV1StaffUpsertTimeOffCommand`.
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

impl Command for ClientV1StaffUpsertTimeOffCommand {
    fn method(&self) -> &str {
        "put"
    }

    fn path(&self) -> &str {
        "/v1/workspaces/{workspaceId}/staff/{memberId}/time-off/{externalRef}"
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
