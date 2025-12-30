use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast;
use crate::worker::{Worker, WorkerConfig, WorkerEvent, MissionStatus, MissionId};

/// The Supervisor manages mission queue and worker lifecycle
pub struct Supervisor {
    /// Active workers indexed by mission ID
    pub workers: HashMap<MissionId, Worker>,
    /// Event receiver for worker events
    pub event_rx: broadcast::Receiver<WorkerEvent>,
    /// Sender to create new broadcast channels
    pub _event_tx: broadcast::Sender<WorkerEvent>,
    /// Configuration for all workers
    pub config: Arc<WorkerConfig>,
    /// Maximum concurrent missions
    pub max_concurrent: usize,
    /// Currently running missions count
    pub running_count: usize,
}

impl Supervisor {
    /// Create a new Supervisor
    pub fn new(config: WorkerConfig, max_concurrent: usize) -> Self {
        let (event_tx, event_rx) = broadcast::channel(100);
        Self {
            workers: HashMap::new(),
            event_rx,
            _event_tx: event_tx,
            config: Arc::new(config),
            max_concurrent,
            running_count: 0,
        }
    }

    /// Get the event transmitter to spawn workers
    pub fn event_tx(&self) -> broadcast::Sender<WorkerEvent> {
        self._event_tx.clone()
    }

    /// Get worker configuration
    pub fn config(&self) -> &WorkerConfig {
        &self.config
    }

    /// Check if we can start a new mission
    pub fn can_start_mission(&self) -> bool {
        self.running_count < self.max_concurrent
    }

    /// Queue a new mission for execution
    pub async fn queue_mission(&mut self, mission_id: MissionId) {
        let worker = Worker::new(
            mission_id.clone(),
            (*self.config).clone(),
            self.event_tx(),
        );
        self.workers.insert(mission_id, worker);
    }

    /// Start a queued mission (spawns the worker task)
    pub async fn start_mission(&mut self, mission_id: &MissionId) -> Result<()> {
        if let Some(worker) = self.workers.get_mut(mission_id) {
            self.running_count += 1;
            let mission_id_for_spawn = mission_id.clone();
            let event_tx = worker.event_tx().clone();

            tokio::spawn(async move {
                let _ = event_tx.send(WorkerEvent::Started(mission_id_for_spawn));
            });

            // Remove from queued workers - it will send its own completion events
            self.workers.remove(mission_id);
        }
        Ok(())
    }

    /// Handle incoming worker events
    pub async fn handle_event(&mut self, event: WorkerEvent) {
        match event {
            WorkerEvent::StatusChanged(id, status) => {
                tracing::debug!("Mission {} status: {:?}", id, status);
                if status == MissionStatus::Done || matches!(status, MissionStatus::Failed(_)) {
                    self.running_count = self.running_count.saturating_sub(1);
                }
            }
            WorkerEvent::Log(id, message) => {
                tracing::info!("[{}] {}", id, message);
            }
            WorkerEvent::Started(id) => {
                tracing::info!("Mission {} started", id);
            }
            WorkerEvent::Completed(id) => {
                tracing::info!("Mission {} completed", id);
                self.running_count = self.running_count.saturating_sub(1);
            }
            WorkerEvent::Failed(id, reason) => {
                tracing::error!("Mission {} failed: {}", id, reason);
                self.running_count = self.running_count.saturating_sub(1);
            }
        }
    }

    /// Run the supervisor event loop
    pub async fn run(&mut self) -> Result<()> {
        loop {
            tokio::select! {
                result = self.event_rx.recv() => {
                    match result {
                        Ok(event) => self.handle_event(event).await,
                        Err(_) => break,
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supervisor_new_initializes_correctly() {
        let config = WorkerConfig::default();
        let supervisor = Supervisor::new(config, 5);

        assert_eq!(supervisor.max_concurrent, 5);
        assert_eq!(supervisor.running_count, 0);
        assert!(supervisor.workers.is_empty());
    }

    #[test]
    fn supervisor_can_start_mission_returns_true_when_under_capacity() {
        let config = WorkerConfig::default();
        let supervisor = Supervisor::new(config, 5);

        assert!(supervisor.can_start_mission());
    }

    #[test]
    fn supervisor_can_start_mission_returns_false_when_at_capacity() {
        let config = WorkerConfig::default();
        let mut supervisor = Supervisor::new(config, 2);
        supervisor.running_count = 2;

        assert!(!supervisor.can_start_mission());
    }

    #[test]
    fn supervisor_can_start_mission_returns_true_with_available_capacity() {
        let config = WorkerConfig::default();
        let mut supervisor = Supervisor::new(config, 3);
        supervisor.running_count = 2;

        assert!(supervisor.can_start_mission());
    }

    #[test]
    fn supervisor_config_returns_reference() {
        let config = WorkerConfig::default();
        let supervisor = Supervisor::new(config.clone(), 5);

        let supervisor_config = supervisor.config();
        assert_eq!(supervisor_config.worktree_base, config.worktree_base);
    }

    #[test]
    fn supervisor_event_tx_returns_sender() {
        let config = WorkerConfig::default();
        let supervisor = Supervisor::new(config, 5);

        let tx = supervisor.event_tx();
        assert!(tx.receiver_count() > 0);
    }

    #[test]
    fn supervisor_max_concurrent_is_stored() {
        let config = WorkerConfig::default();
        let supervisor = Supervisor::new(config, 10);

        assert_eq!(supervisor.max_concurrent, 10);
    }

    #[test]
    fn supervisor_running_count_starts_at_zero() {
        let config = WorkerConfig::default();
        let supervisor = Supervisor::new(config, 5);

        assert_eq!(supervisor.running_count, 0);
    }
}
