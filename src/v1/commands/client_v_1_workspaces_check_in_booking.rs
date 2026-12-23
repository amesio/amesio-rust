// Copyright (c) Amesio <support@amesio.com>

//! Check a booking in at the front desk.
//!
//! See: https://amesio.com/business/docs/api/operation/client.v1.workspaces.checkInBooking

use std::collections::HashMap;

use crate::v1::command::Command;

/// Check a booking in at the front desk.
///
/// See: https://amesio.com/business/docs/api/operation/client.v1.workspaces.checkInBooking
pub struct ClientV1WorkspacesCheckInBookingCommand {
    pub extra_headers: Option<HashMap<String, String>>,
    pub params: HashMap<String, String>,
    pub query: Option<HashMap<String, String>>,
}

impl ClientV1WorkspacesCheckInBookingCommand {
    /// Create a new `ClientV1WorkspacesCheckInBookingCommand`.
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

impl Command for ClientV1WorkspacesCheckInBookingCommand {
    fn method(&self) -> &str {
        "post"
    }

    fn path(&self) -> &str {
        "/v1/workspaces/{workspaceId}/bookings/{bookingId}/check-in"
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
