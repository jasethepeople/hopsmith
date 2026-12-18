use tracing::{info, error, warn};
use std::sync::Arc;
use tokio::sync::RwLock;
use rusqlite::{Connection, Result as SqlResult, params};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct Event {
    pub timestamp: i64,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct Monitoring {
    db: Arc<RwLock<Connection>>,
}

impl Monitoring {
    pub fn new(db_path: &str) -> SqlResult<Self> {
        let conn = Connection::open(db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                level TEXT NOT NULL,
                message TEXT NOT NULL
            )",
            [],
        )?;
        Ok(Monitoring {
            db: Arc::new(RwLock::new(conn)),
        })
    }

    pub async fn log_event(&self, level: &str, message: &str) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_secs() as i64;
        let event = Event {
            timestamp,
            level: level.to_string(),
            message: message.to_string(),
        };
        self.store_event(event).await;
    }

    async fn store_event(&self, event: Event) {
        let mut conn = self.db.write().await;
        match conn.execute(
            "INSERT INTO events (timestamp, level, message) VALUES (?1, ?2, ?3)",
            params![event.timestamp, event.level, event.message],
        ) {
            Ok(_) => info!("Event logged successfully."),
            Err(e) => error!("Failed to log event: {}", e),
        }
    }

    pub async fn fetch_events(&self, level: Option<&str>) -> SqlResult<Vec<Event>> {
        let conn = self.db.read().await;
        // The level argument must actually filter: the original code bound the
        // parameter to a query with no WHERE clause, so filtered fetches
        // returned every event (its own unit test caught this).
        let mut stmt = match level {
            Some(_) => conn.prepare(
                "SELECT timestamp, level, message FROM events WHERE level = ?1",
            )?,
            None => conn.prepare("SELECT timestamp, level, message FROM events")?,
        };
        let mut rows = if let Some(level) = level {
            stmt.query(params![level])?
        } else {
            stmt.query([])?
        };

        let mut events = Vec::new();
        while let Some(row) = rows.next()? {
            events.push(Event {
                timestamp: row.get(0)?,
                level: row.get(1)?,
                message: row.get(2)?,
            });
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_log_and_fetch_events() {
        let db_file = NamedTempFile::new().unwrap();
        let db_path = db_file.path().to_str().unwrap();
        let monitoring = Monitoring::new(db_path).unwrap();

        monitoring.log_event("INFO", "This is an info event").await;
        monitoring.log_event("ERROR", "This is an error event").await;

        let events = monitoring.fetch_events(None).await.unwrap();
        assert_eq!(events.len(), 2);

        let info_events = monitoring.fetch_events(Some("INFO")).await.unwrap();
        assert_eq!(info_events.len(), 1);
        assert_eq!(info_events[0].message, "This is an info event");

        let error_events = monitoring.fetch_events(Some("ERROR")).await.unwrap();
        assert_eq!(error_events.len(), 1);
        assert_eq!(error_events[0].message, "This is an error event");
    }
}
