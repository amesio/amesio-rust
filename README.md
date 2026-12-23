# Amesio

[![crates.io](https://img.shields.io/crates/v/amesio)](https://crates.io/crates/amesio)

Official Amesio Rust SDK.

📖 **[Documentation](https://amesio.com/business/docs/sdks/rust)** · 📦 **[crates.io](https://crates.io/crates/amesio)** · 🐙 **[Source](https://github.com/amesio/amesio-rust)**

## Install

On **crates.io**: [`amesio`](https://crates.io/crates/amesio)

```bash
cargo add amesio
```

The crate's library is `amesio_sdk`.

## Supported runtimes

Stable Rust, edition 2021.

## Quick start

```rust
use std::collections::HashMap;

use amesio_sdk::{Client, ClientOptions, ClientV1UsersWhoamiCommand};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(ClientOptions {
        api_key: Some(std::env::var("AMESIO_API_KEY")?),
        ..Default::default()
    })?;

    let result = client.send(&ClientV1UsersWhoamiCommand::new(HashMap::new(), None))?;

    println!("{:?}", result.body);

    Ok(())
}
```

`amesio_sdk` gives the latest API version, the same as `amesio_sdk::v1` today. Use `amesio_sdk::v1` to stay on
that version when a later one ships.

## Authentication

| Option | Sent as | For |
|---|---|---|
| `Client::with_api_key` | `X-API-Key: <key>` | Server-side code acting for your own workspace. Never ship a key to a browser or an app. |
| `Client::with_access_token` | `Authorization: Bearer <token>` | An app's OAuth access token, for workspaces and people who installed it. |

`Client::new(ClientOptions { .. })` takes either one (`api_key` or `access_token`, not both: both return `AmesioError::InvalidOptions`) along with `endpoint`, `headers`, `timeout` and `max_retries`. An API key cannot book, move or cancel a booking, charge, or add a client: those take an app's access token.

To send one request with another credential, pass `RequestOptions` with `api_key` or `access_token` to `send_with`,
which otherwise works like `send`:

```rust
use amesio_sdk::RequestOptions;

let result = client.send_with(
    &ClientV1UsersWhoamiCommand::new(HashMap::new(), None),
    &RequestOptions {
        access_token: Some("<user-access-token>".to_string()),
        ..Default::default()
    },
)?;
```

A credential given to `send_with` replaces the client's for that request only.

## Errors

`send` returns `Err(AmesioError)` on a non-2xx answer (`send_no_raise` returns the result instead):
`Validation` (400), `Unauthorized` (401), `Forbidden` (403), `NotFound` (404), `Conflict` (409), `RateLimit` (429),
`Server` (5xx), `Unknown` for any other status, and `Network` for a transport failure.

```rust
use amesio_sdk::{AmesioError, ClientV1WorkspacesReadWorkspaceBookingCommand};

let params = HashMap::from([
    ("workspaceId".to_string(), "<workspace-id>".to_string()),
    ("bookingId".to_string(), "<booking-id>".to_string()),
]);

match client.send(&ClientV1WorkspacesReadWorkspaceBookingCommand::new(params, None)) {
    Err(AmesioError::NotFound { status_code, .. }) => println!("not found ({status_code})"),
    Err(error) => return Err(error.into()),
    Ok(result) => println!("{:?}", result.body),
}
```

## Pagination

A list answers `{ "items": [...], "nextCursor": "..." }`. Send the same command again with `cursor` set to
`nextCursor` until it is absent:

```rust
use amesio_sdk::ClientV1WorkspacesReadWorkspaceBookingsCommand;

let mut cursor: Option<String> = None;

loop {
    let params = HashMap::from([("workspaceId".to_string(), "<workspace-id>".to_string())]);
    let mut query = HashMap::from([("limit".to_string(), "100".to_string())]);

    if let Some(next) = &cursor {
        query.insert("cursor".to_string(), next.clone());
    }

    let page = client
        .send(&ClientV1WorkspacesReadWorkspaceBookingsCommand::new(params, Some(query)))?
        .body
        .unwrap_or_default();

    for booking in page["items"].as_array().into_iter().flatten() {
        println!("{}", booking["id"]);
    }

    cursor = page["nextCursor"].as_str().map(str::to_string);

    if cursor.is_none() {
        break;
    }
}
```

For every operation, see the [documentation](https://amesio.com/business/docs/sdks/rust).

## Telemetry

Every request this SDK sends carries an `X-User-Agent` header naming the SDK and its version, for example
`amesio-rust/1.0.0`. Nothing else about the
machine it runs on is collected: never host names, internal IP addresses, directory paths, environment variables,
installed package lists, the language or runtime version, the operating system or the user.

Amesio uses this header only for maintaining API compatibility, debugging, and planning SDK deprecations. It keeps
only aggregate counts per software name and version, never stored with your account, API key or IP address. See the
[Privacy Policy](https://amesio.com/legal/privacy).

To turn it off, set `telemetry_disabled: true` in `ClientOptions` when you create the client, or set the environment
variable `AMESIO_TELEMETRY_DISABLED=1`.

```rust
let client = Client::new(ClientOptions {
    api_key: Some(std::env::var("AMESIO_API_KEY")?),
    telemetry_disabled: true,
    ..Default::default()
})?;
```

## License

[Apache 2.0](https://github.com/amesio/amesio-rust/blob/main/LICENSE)
