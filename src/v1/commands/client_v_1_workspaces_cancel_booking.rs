// Copyright (c) Amesio <support@amesio.com>

//! Cancel a booking of the workspace.
//!
//! See: https://amesio.com/business/docs/api/operation/client.v1.workspaces.cancelWorkspaceBooking

use std::collections::HashMap;

use crate::v1::command::Command;

/// Cancel a booking of the workspace.
///
/// See: https://amesio.com/business/docs/api/operation/client.v1.workspaces.cancelWorkspaceBooking
pub struct ClientV1WorkspacesCancelBookingCommand {
    pub extra_headers: Option<HashMap<String, String>>,
    pub params: HashMap<String, String>,
    pub query: Option<HashMap<String, String>>,
}

impl ClientV1WorkspacesCancelBookingCommand {
    /// Create a new `ClientV1WorkspacesCancelBookingCommand`.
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

impl Command for ClientV1WorkspacesCancelBookingCommand {
    fn method(&self) -> &str {
        "post"
    }

    fn path(&self) -> &str {
        "/v1/workspaces/{workspaceId}/bookings/{bookingId}/cancel"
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
