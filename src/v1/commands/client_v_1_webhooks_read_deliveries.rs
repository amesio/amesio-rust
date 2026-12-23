// Copyright (c) Amesio <support@amesio.com>

//! List the delivery history of a webhook subscription (paginated).
//!
//! See: https://amesio.com/business/docs/api/operation/client.v1.webhooks.listWebhookDeliveries

use std::collections::HashMap;

use crate::v1::command::Command;

/// List the delivery history of a webhook subscription (paginated).
///
/// See: https://amesio.com/business/docs/api/operation/client.v1.webhooks.listWebhookDeliveries
pub struct ClientV1WebhooksReadDeliveriesCommand {
    pub extra_headers: Option<HashMap<String, String>>,
    pub params: HashMap<String, String>,
    pub query: Option<HashMap<String, String>>,
}

impl ClientV1WebhooksReadDeliveriesCommand {
    /// Create a new `ClientV1WebhooksReadDeliveriesCommand`.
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

impl Command for ClientV1WebhooksReadDeliveriesCommand {
    fn method(&self) -> &str {
        "get"
    }

    fn path(&self) -> &str {
        "/v1/integrations/webhooks/{webhookId}/deliveries"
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
