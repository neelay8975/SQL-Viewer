use crate::config::Config;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Session {
    pub id: Uuid,
    pub filename: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub created_at: SystemTime,
    pub created_instant: Instant,
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub sessions: Arc<Mutex<HashMap<Uuid, Session>>>,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        Self {
            config: Arc::new(config),
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn get_session(&self, id: Uuid) -> Option<Session> {
        let map = self.sessions.lock().await;
        map.get(&id).cloned()
    }

    pub async fn insert_session(&self, s: Session) {
        self.sessions.lock().await.insert(s.id, s);
    }

    pub async fn remove_session(&self, id: Uuid) -> Option<Session> {
        self.sessions.lock().await.remove(&id)
    }

    pub fn spawn_cleanup(self) {
        let ttl = self.config.session_ttl_secs;
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(60));
            loop {
                tick.tick().await;
                let expired: Vec<Session> = {
                    let mut map = self.sessions.lock().await;
                    let now = Instant::now();
                    let keys: Vec<Uuid> = map
                        .iter()
                        .filter(|(_, s)| now.duration_since(s.created_instant).as_secs() >= ttl)
                        .map(|(k, _)| *k)
                        .collect();
                    keys.iter().filter_map(|k| map.remove(k)).collect()
                };
                for s in expired {
                    tracing::info!(session = %s.id, "expiring session");
                    let _ = tokio::fs::remove_file(&s.path).await;
                    if let Some(dir) = s.path.parent() {
                        let _ = tokio::fs::remove_dir(dir).await;
                    }
                }
            }
        });
    }
}
