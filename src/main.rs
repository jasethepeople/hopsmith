use hopsmith::monitoring::Monitoring;
use tracing_subscriber::{fmt, EnvFilter};

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("hopsmith=info".parse().unwrap()))
        .init();

    // Initialize monitoring
    let db_path = "hopsmith_events.db";
    let monitoring = Monitoring::new(db_path).unwrap();

    // Log some events
    monitoring.log_event("INFO", "Application started").await;
    monitoring.log_event("DEBUG", "Performing some operation").await;
    monitoring.log_event("ERROR", "An error occurred").await;

    // Fetch and print all events
    let events = monitoring.fetch_events(None).await.unwrap();
    for event in events {
        println!("{} - {} - {}", event.timestamp, event.level, event.message);
    }
}
