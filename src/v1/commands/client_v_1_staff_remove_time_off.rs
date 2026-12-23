// Copyright (c) Amesio <support@amesio.com>

//! Withdraw time off the app wrote.
//!
//! See: https://amesio.com/business/docs/api/operation/client.v1.staff.removeStaffTimeOff

use std::collections::HashMap;

use crate::v1::command::Command;

/// Withdraw time off the app wrote.
///
/// See: https://amesio.com/business/docs/api/operation/client.v1.staff.removeStaffTimeOff
pub struct ClientV1StaffRemoveTimeOffCommand {
    pub extra_headers: Option<HashMap<String, String>>,
    pub params: HashMap<String, String>,
    pub query: Option<HashMap<String, String>>,
}

impl ClientV1StaffRemoveTimeOffCommand {
    /// Create a new `ClientV1StaffRemoveTimeOffCommand`.
    pub fn new(
        params: HashMap<String, String>,
        query: Option<HashMap<String, String>>,
    ) -> Self {
        Self {
            extra_headers: None,
            params,
            query,
        }
    }

    /// Create a new command with extra headers.
    pub fn with_headers(mut self, headers: HashMap<String, String>) -> Self {
        self.extra_headers = Some(headers);
        self
    }
}

impl Command for ClientV1StaffRemoveTimeOffCommand {
    fn method(&self) -> &str {
        "delete"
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
}
