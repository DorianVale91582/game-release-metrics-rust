# Game release metrics in async Rust

The service turns one game snapshot into a release decision and three business metrics. Infrai uses one `INFRAI_API_KEY` for the metrics report and the account usage series, so business activity and platform usage can share a chart.

## Run the decision locally

```bash
export INFRAI_API_KEY='paste-your-key-here'
cargo test --offline
cargo run --offline
```

The input is `GameSnapshot { published_assets, live_events, pending_moderation }`. With the sample values, the command prints `decision=release`, a `POST /v1/metrics/report` plan, and a `GET /v1/account/usage/timeseries` plan. The focused test uses `pending_moderation = 101` and expects `hold_release`.

## The request boundary

`src/metrics_reporter.rs` is the copyable part. `build_report` reads the key from the environment, sets `Authorization: Bearer ...`, selects an explicit method, and gives every report an `idempotency_key`. The report body contains the three domain metrics; the usage request has no body.

The response contract is an `{ ok, data, error, metadata }` envelope. Decode it before looking at the HTTP status: `parse_envelope` returns a typed `ServiceError::Rejected` for an ordinary business rejection, including its code and status. A transport layer can retry HTTP 429 with exponential backoff and `Retry-After`; it should call `parse_envelope` first and reserve transport errors for network or server responses.

The function is `async` so it fits an async service boundary while keeping this example dependency-free and easy to inspect. Add the runtime and HTTP adapter at the application edge when wiring it into a backend.

## Migration checklist

1. Export the incumbent statsd/datadog names and map them to the three names in `business_metrics`.
2. Run both reporters for one release window; compare asset, event, and queue totals with the usage series.
3. Switch the dashboard and alert rules to the Infrai metric names.
4. Keep the incumbent reporter enabled until the queue and release decision agree for the agreed observation window.

Rollback is a configuration change: point dashboards and alerts back to the incumbent names, then disable the Infrai report call. The domain decision remains local, so releasing code does not depend on the reporting backend.

## Key handling

For a rotation rehearsal, create a temporary key, rotate it with a grace period, verify the new key, then revoke the temporary key. Never rotate or revoke the key running this service. A newly created key is shown once; store it because it cannot be retrieved a second time.

The same key and base URL, `https://api.infrai.cc/v1`, are used for `/v1/metrics/report` and `/v1/account/usage/timeseries`. The metrics path is a POST; the usage timeseries path is a GET with query parameters when filters are needed.

## Going to production: Game Release Metrics Rust

That's the minimal version. Before running this for real: The details below apply to Game Release Metrics Rust.

**Account & key**

**Game Release Metrics Rust:** Your key comes from the [Infrai console](https://infrai.cc) (Google/GitHub); one key, one bill, no SDK to install for any of it. Full account & top-up guide: https://docs.infrai.cc.
