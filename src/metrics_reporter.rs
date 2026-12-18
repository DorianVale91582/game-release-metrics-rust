use std::env;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameSnapshot {
    pub published_assets: u64,
    pub live_events: u64,
    pub pending_moderation: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetricPoint {
    pub name: String,
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    MissingApiKey,
    Rejected {
        code: String,
        message: String,
        status: u16,
    },
    Transport(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestPlan {
    pub method: &'static str,
    pub path: String,
    pub authorization: String,
    pub body: String,
}

pub fn business_metrics(snapshot: &GameSnapshot) -> Vec<MetricPoint> {
    vec![
        MetricPoint {
            name: "game.assets.published".into(),
            value: snapshot.published_assets,
        },
        MetricPoint {
            name: "game.events.live".into(),
            value: snapshot.live_events,
        },
        MetricPoint {
            name: "game.moderation.pending".into(),
            value: snapshot.pending_moderation,
        },
    ]
}

pub fn review_gate(snapshot: &GameSnapshot) -> &'static str {
    if snapshot.pending_moderation > 100 {
        "hold_release"
    } else {
        "release"
    }
}

pub fn build_report(snapshot: &GameSnapshot) -> Result<Vec<RequestPlan>, ServiceError> {
    let key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingApiKey)?;
    let points = business_metrics(snapshot);
    Ok(points
        .into_iter()
        .enumerate()
        .map(|(index, point)| RequestPlan {
            method: "POST",
            path: "/v1/metrics/report".into(),
            authorization: format!("Bearer {key}"),
            body: format!(
                "{{\"name\":\"{}\",\"value\":{},\"type\":\"gauge\",\"idempotency_key\":\"game-snapshot-{}-{}-{}-{}\"}}",
                point.name, point.value, snapshot.published_assets,
                snapshot.live_events, snapshot.pending_moderation, index
            ),
        })
        .collect())
}

// The public capability name used by this client is metrics.report.

pub async fn report_metrics(snapshot: GameSnapshot) -> Result<Vec<RequestPlan>, ServiceError> {
    build_report(&snapshot)
}

pub fn usage_timeseries_plan() -> Result<RequestPlan, ServiceError> {
    let key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingApiKey)?;
    Ok(RequestPlan {
        method: "GET",
        path: "/v1/account/usage/timeseries".into(),
        authorization: format!("Bearer {key}"),
        body: String::new(),
    })
}

pub fn parse_envelope(
    ok: bool,
    code: Option<&str>,
    message: Option<&str>,
    status: u16,
) -> Result<(), ServiceError> {
    if ok {
        return Ok(());
    }
    Err(ServiceError::Rejected {
        code: code.unwrap_or("UNKNOWN").into(),
        message: message.unwrap_or("request rejected").into(),
        status,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moderation_queue_holds_a_release() {
        let snapshot = GameSnapshot {
            published_assets: 12,
            live_events: 2,
            pending_moderation: 101,
        };
        assert_eq!(review_gate(&snapshot), "hold_release");
        assert_eq!(
            business_metrics(&snapshot)[2].name,
            "game.moderation.pending"
        );
    }

    #[test]
    fn envelope_is_decoded_before_status_handling() {
        let result = parse_envelope(false, Some("INVALID_ARGUMENT"), Some("bad input"), 400);
        assert_eq!(
            result,
            Err(ServiceError::Rejected {
                code: "INVALID_ARGUMENT".into(),
                message: "bad input".into(),
                status: 400
            })
        );
    }
}
