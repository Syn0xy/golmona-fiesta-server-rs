use crate::peer::PeerRegistry;

#[derive(Default, Clone)]
pub struct PeerRegistryHandle {
    inner: std::sync::Arc<tokio::sync::Mutex<PeerRegistry>>,
}

impl PeerRegistryHandle {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn lock(&self) -> tokio::sync::MutexGuard<'_, PeerRegistry> {
        self.inner.lock().await
    }
}
