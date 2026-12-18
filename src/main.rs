use game_metrics_service::{build_report, review_gate, usage_timeseries_plan, GameSnapshot};

fn main() {
    let snapshot = GameSnapshot {
        published_assets: 240,
        live_events: 3,
        pending_moderation: 18,
    };
    println!("decision={}", review_gate(&snapshot));
    match build_report(&snapshot) {
        Ok(plans) => {
            for plan in plans {
                println!("{} {}\n{}", plan.method, plan.path, plan.body);
            }
        }
        Err(error) => println!("request plan unavailable: {:?}", error),
    }
    if let Ok(usage) = usage_timeseries_plan() {
        println!("{} {}", usage.method, usage.path);
    }
}
