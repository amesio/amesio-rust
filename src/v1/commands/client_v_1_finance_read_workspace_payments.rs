// Copyright (c) Amesio <support@amesio.com>

//! List a workspace&#39;s payments (paginated).
//!
//! See: https://amesio.com/business/docs/api/operation/client.v1.finance.listWorkspacePayments

use std::collections::HashMap;

use crate::v1::command::Command;

/// List a workspace&#39;s payments (paginated).
///
/// See: https://amesio.com/business/docs/api/operation/client.v1.finance.listWorkspacePayments
pub struct ClientV1FinanceReadWorkspacePaymentsCommand {
    pub extra_headers: Option<HashMap<String, String>>,
    pub params: HashMap<String, String>,
    pub query: Option<HashMap<String, String>>,
}

impl ClientV1FinanceReadWorkspacePaymentsCommand {
    /// Create a new `ClientV1FinanceReadWorkspacePaymentsCommand`.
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

impl Command for ClientV1FinanceReadWorkspacePaymentsCommand {
    fn method(&self) -> &str {
        "get"
    }

    fn path(&self) -> &str {
        "/v1/workspaces/{workspaceId}/payments"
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
