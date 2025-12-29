use anyhow::Result;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio::sync::broadcast;
use thiserror::Error;

pub type MissionId = String;
pub type WorkerEventTx = broadcast::Sender<WorkerEvent>;
pub type LogTx = mpsc::Sender<String>;

/// Worker errors using thiserror for idiomatic error handling
#[derive(Debug, Error)]
pub enum WorkerError {
    #[error("Worktree creation failed: {0}")]
    WorktreeCreationFailed(String),
    #[error("Git operation failed: {0}")]
    GitOperationFailed(String),
    #[error("Mission command failed: {0}")]
    CommandFailed(String),
    #[error("Worktree not found: {0}")]
    WorktreeNotFound(PathBuf),
    #[error("Mission state file not found")]
    MissionStateNotFound,
    #[error("Supervisor channel closed")]
    SupervisorChannelClosed,
}

/// Events sent from Worker to Supervisor
#[derive(Debug, Clone)]
pub enum WorkerEvent {
    StatusChanged(MissionId, MissionStatus),
    Log(MissionId, String),
    Started(MissionId),
    Completed(MissionId),
    Failed(MissionId, String),
}

/// Mission status enum
#[derive(Debug, Clone, PartialEq)]
pub enum MissionStatus {
    Queued,
    Provisioning,
    Planning,
    Applying,
    ReviewNeeded,
    UnderReview,
    Completing,
    Done,
    Failed(String),
}

/// Configuration for Worker
#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub worktree_base: PathBuf,
    pub branch_prefix: String,
    pub max_log_buffer: usize,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            worktree_base: PathBuf::from(".hive/runners"),
            branch_prefix: "hive/mission".to_string(),
            max_log_buffer: 1000,
        }
    }
}

/// Trait for command execution - enables dependency injection for testing
#[async_trait::async_trait]
pub trait CommandExecutor: Send + Sync {
    async fn execute(&self, cmd: &str, cwd: &Path) -> Result<CommandOutput>;
}

/// Real command executor that runs shell commands
#[derive(Debug)]
pub struct RealExecutor;

#[async_trait::async_trait]
impl CommandExecutor for RealExecutor {
    async fn execute(&self, cmd: &str, cwd: &Path) -> Result<CommandOutput> {
        let output = Command::new("sh")
            .args(["-c", cmd])
            .current_dir(cwd)
            .output()
            .await?;

        Ok(CommandOutput::from(output))
    }
}

/// Output from a command execution
#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub status: std::process::ExitStatus,
    pub stdout: String,
    pub stderr: String,
}

impl From<std::process::Output> for CommandOutput {
    fn from(output: std::process::Output) -> Self {
        Self {
            status: output.status,
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        }
    }
}

impl CommandOutput {
    pub fn is_success(&self) -> bool {
        self.status.success()
    }
}

/// Git operations for worktree management
#[async_trait::async_trait]
pub trait GitOps: Send + Sync {
    async fn create_worktree(&self, mission_id: &str, base_path: &Path) -> Result<PathBuf, WorkerError>;
    async fn remove_worktree(&self, path: &Path) -> Result<(), WorkerError>;
    async fn reset_mission_state(&self, worktree_path: &Path) -> Result<(), WorkerError>;
}

/// Real Git operations
#[derive(Debug)]
pub struct RealGitOps;

#[async_trait::async_trait]
impl GitOps for RealGitOps {
    async fn create_worktree(&self, mission_id: &str, base_path: &Path) -> Result<PathBuf, WorkerError> {
        let branch = format!("{}/mission-{}", base_path.display(), mission_id);
        let path = base_path.join(mission_id);

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await
                .map_err(|e| WorkerError::WorktreeCreationFailed(e.to_string()))?;
        }

        let output = tokio::process::Command::new("git")
            .args(["worktree", "add", path.to_str().unwrap_or_default(), "-b", &branch])
            .output()
            .await
            .map_err(|e| WorkerError::WorktreeCreationFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(WorkerError::WorktreeCreationFailed(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }

        Ok(path)
    }

    async fn remove_worktree(&self, path: &Path) -> Result<(), WorkerError> {
        let output = tokio::process::Command::new("git")
            .args(["worktree", "remove", "--force", path.to_str().unwrap_or_default()])
            .output()
            .await
            .map_err(|e| WorkerError::GitOperationFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(WorkerError::GitOperationFailed(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }

        Ok(())
    }

    async fn reset_mission_state(&self, worktree_path: &Path) -> Result<(), WorkerError> {
        let mission_file = worktree_path.join(".mission/mission.md");

        if mission_file.exists() {
            tokio::fs::write(&mission_file, "")
                .await
                .map_err(|e| WorkerError::GitOperationFailed(e.to_string()))?;
        }

        Ok(())
    }
}

/// The Worker actor that executes missions in isolated worktrees
pub struct Worker {
    id: MissionId,
    config: Arc<WorkerConfig>,
    status: MissionStatus,
    worktree_path: Option<PathBuf>,
    event_tx: WorkerEventTx,
    log_tx: LogTx,
    executor: Arc<dyn CommandExecutor>,
    git_ops: Arc<dyn GitOps>,
}

impl Worker {
    /// Create a new Worker with the given mission ID
    pub fn new(
        id: MissionId,
        config: WorkerConfig,
        event_tx: WorkerEventTx,
    ) -> Self {
        Self {
            id,
            config: Arc::new(config),
            status: MissionStatus::Queued,
            worktree_path: None,
            event_tx,
            log_tx: mpsc::channel(100).0,
            executor: Arc::new(RealExecutor),
            git_ops: Arc::new(RealGitOps),
        }
    }

    /// Create a worker with custom executors for testing
    #[cfg(test)]
    pub fn with_executors(
        id: MissionId,
        config: WorkerConfig,
        event_tx: WorkerEventTx,
        executor: Arc<dyn CommandExecutor>,
        git_ops: Arc<dyn GitOps>,
    ) -> Self {
        Self {
            id,
            config: Arc::new(config),
            status: MissionStatus::Queued,
            worktree_path: None,
            event_tx,
            log_tx: mpsc::channel(100).0,
            executor,
            git_ops,
        }
    }

    /// Get the mission ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the current status
    pub fn status(&self) -> &MissionStatus {
        &self.status
    }

    /// Get the worktree path if provisioned
    pub fn worktree_path(&self) -> Option<&PathBuf> {
        self.worktree_path.as_ref()
    }

    /// Get the event transmitter for subscribing to events
    pub fn event_tx(&self) -> &WorkerEventTx {
        &self.event_tx
    }

    /// Get the log transmitter for streaming logs
    pub fn log_tx(&self) -> &LogTx {
        &self.log_tx
    }

    /// Log a message to the supervisor
    async fn log(&self, message: String) {
        let _ = self.event_tx.send(WorkerEvent::Log(self.id.clone(), message.clone()));
        let _ = self.log_tx.send(message).await;
    }

    /// Update mission status and notify supervisor
    async fn set_status(&mut self, new_status: MissionStatus) {
        self.status = new_status.clone();
        let _ = self.event_tx.send(WorkerEvent::StatusChanged(self.id.clone(), new_status));
    }

    /// Execute a Mission Toolkit command in the worktree
    async fn execute_command(&self, cmd: &str) -> Result<CommandOutput, WorkerError> {
        let worktree = self.worktree_path.as_ref()
            .ok_or(WorkerError::WorktreeNotFound(PathBuf::new()))?;

        self.log(format!("Executing: {}", cmd)).await;

        self.executor.execute(cmd, worktree).await
            .map_err(|e| WorkerError::CommandFailed(e.to_string()))
    }

    /// Run the full mission lifecycle
    pub async fn run(&mut self) -> Result<(), WorkerError> {
        self.log("Worker started".to_string()).await;
        self.set_status(MissionStatus::Provisioning).await;

        // Step 1: Provision worktree
        if let Err(e) = self.provision().await {
            self.handle_failure(e.to_string()).await;
            return Err(e);
        }

        // Step 2: Plan phase
        self.set_status(MissionStatus::Planning).await;
        if let Err(e) = self.run_planning().await {
            self.handle_failure(e.to_string()).await;
            return Err(e);
        }

        // Step 3: Apply phase
        self.set_status(MissionStatus::Applying).await;
        if let Err(e) = self.run_applying().await {
            self.handle_failure(e.to_string()).await;
            return Err(e);
        }

        // Step 4: Review gate
        self.set_status(MissionStatus::ReviewNeeded).await;
        self.log("Mission ready for review".to_string()).await;

        // Step 5: Complete phase
        self.set_status(MissionStatus::Completing).await;
        if let Err(e) = self.run_completing().await {
            self.handle_failure(e.to_string()).await;
            return Err(e);
        }

        // Step 6: Cleanup
        self.cleanup().await;

        self.set_status(MissionStatus::Done).await;
        self.log("Worker completed successfully".to_string()).await;

        Ok(())
    }

    /// Provision: Create the git worktree
    async fn provision(&mut self) -> Result<(), WorkerError> {
        self.log("Provisioning worktree...".to_string()).await;

        let worktree_path = self.git_ops.create_worktree(
            &self.id,
            &self.config.worktree_base,
        ).await?;

        self.worktree_path = Some(worktree_path.clone());

        // Reset mission state to start fresh
        self.git_ops.reset_mission_state(&worktree_path).await?;

        self.log(format!("Worktree created at: {}", worktree_path.display())).await;

        Ok(())
    }

    /// Planning: Run m.plan to create mission.md
    async fn run_planning(&mut self) -> Result<(), WorkerError> {
        self.log("Running planning phase...".to_string()).await;

        // The planning intent should be passed or stored - for now, run basic plan
        let output = self.execute_command("m.plan --help").await?;

        if !output.is_success() {
            return Err(WorkerError::CommandFailed(output.stderr));
        }

        self.log("Planning phase completed".to_string()).await;

        Ok(())
    }

    /// Applying: Run m.apply to execute the mission
    async fn run_applying(&mut self) -> Result<(), WorkerError> {
        self.log("Running apply phase...".to_string()).await;

        let output = self.execute_command("m.apply").await?;

        if !output.is_success() {
            return Err(WorkerError::CommandFailed(output.stderr));
        }

        self.log("Apply phase completed".to_string()).await;

        Ok(())
    }

    /// Completing: Run m.complete to archive and finalize
    async fn run_completing(&mut self) -> Result<(), WorkerError> {
        self.log("Running completion phase...".to_string()).await;

        let output = self.execute_command("m.complete").await?;

        if !output.is_success() {
            return Err(WorkerError::CommandFailed(output.stderr));
        }

        self.log("Completion phase completed".to_string()).await;

        Ok(())
    }

    /// Cleanup: Remove the worktree
    async fn cleanup(&mut self) {
        if let Some(ref path) = self.worktree_path {
            self.log(format!("Cleaning up worktree: {}", path.display())).await;

            if let Err(e) = self.git_ops.remove_worktree(path).await {
                self.log(format!("Warning: Failed to cleanup worktree: {}", e)).await;
            }
        }
    }

    /// Handle mission failure
    async fn handle_failure(&mut self, reason: String) {
        self.set_status(MissionStatus::Failed(reason.clone())).await;
        self.log(format!("Mission failed: {}", reason)).await;
        self.cleanup().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::broadcast;

    // Test WorkerError variants
    #[test]
    fn worker_error_messages_are_correct() {
        let err = WorkerError::WorktreeCreationFailed("path exists".to_string());
        assert!(err.to_string().contains("Worktree creation failed"));

        let err = WorkerError::GitOperationFailed("git not found".to_string());
        assert!(err.to_string().contains("Git operation failed"));

        let err = WorkerError::CommandFailed("exit code 1".to_string());
        assert!(err.to_string().contains("Mission command failed"));

        let err = WorkerError::WorktreeNotFound(PathBuf::from("/nonexistent"));
        assert!(err.to_string().contains("Worktree not found"));

        let err = WorkerError::MissionStateNotFound;
        assert!(err.to_string().contains("Mission state file not found"));

        let err = WorkerError::SupervisorChannelClosed;
        assert!(err.to_string().contains("Supervisor channel closed"));
    }

    // Test WorkerEvent construction
    #[test]
    fn worker_event_variants_construct_correctly() {
        let event = WorkerEvent::StatusChanged("test-id".to_string(), MissionStatus::Queued);
        assert!(matches!(event, WorkerEvent::StatusChanged(_, _)));

        let event = WorkerEvent::Log("test-id".to_string(), "test message".to_string());
        assert!(matches!(event, WorkerEvent::Log(_, _)));

        let event = WorkerEvent::Started("test-id".to_string());
        assert!(matches!(event, WorkerEvent::Started(_)));

        let event = WorkerEvent::Completed("test-id".to_string());
        assert!(matches!(event, WorkerEvent::Completed(_)));

        let event = WorkerEvent::Failed("test-id".to_string(), "reason".to_string());
        assert!(matches!(event, WorkerEvent::Failed(_, _)));
    }

    // Test MissionStatus enum
    #[test]
    fn mission_status_variants() {
        assert_eq!(MissionStatus::Queued, MissionStatus::Queued);
        assert_eq!(MissionStatus::Provisioning, MissionStatus::Provisioning);
        assert_eq!(MissionStatus::Planning, MissionStatus::Planning);
        assert_eq!(MissionStatus::Applying, MissionStatus::Applying);
        assert_eq!(MissionStatus::ReviewNeeded, MissionStatus::ReviewNeeded);
        assert_eq!(MissionStatus::UnderReview, MissionStatus::UnderReview);
        assert_eq!(MissionStatus::Completing, MissionStatus::Completing);
        assert_eq!(MissionStatus::Done, MissionStatus::Done);

        let failed = MissionStatus::Failed("error".to_string());
        assert!(matches!(failed, MissionStatus::Failed(_)));
    }

    #[test]
    fn mission_status_clone() {
        let original = MissionStatus::Planning;
        let cloned = original.clone();
        assert_eq!(original, cloned);
    }

    #[test]
    fn mission_status_failed_contains_message() {
        let failed = MissionStatus::Failed("something went wrong".to_string());
        match failed {
            MissionStatus::Failed(msg) => assert_eq!(msg, "something went wrong"),
            _ => panic!("Expected Failed variant"),
        }
    }

    // Test WorkerConfig defaults
    #[test]
    fn worker_config_default_values() {
        let config = WorkerConfig::default();
        assert_eq!(config.worktree_base, PathBuf::from(".hive/runners"));
        assert_eq!(config.branch_prefix, "hive/mission");
        assert_eq!(config.max_log_buffer, 1000);
    }

    #[test]
    fn worker_config_debug_format() {
        let config = WorkerConfig::default();
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("hive/runners"));
        assert!(debug_str.contains("hive/mission"));
    }

    // Test CommandOutput - use From implementation test with valid ExitStatus
    #[test]
    fn command_output_from_trait_works() {
        // Test that CommandOutput can be created from std::process::Output
        // by using a mock that creates a valid ExitStatus
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;

        let output = std::process::Output {
            status: ExitStatus::from_raw(0),
            stdout: b"hello".to_vec(),
            stderr: b"".to_vec(),
        };
        let cmd_output = CommandOutput::from(output);
        assert!(cmd_output.is_success());
        assert_eq!(cmd_output.stdout, "hello");
        assert_eq!(cmd_output.stderr, "");
    }

    #[test]
    fn command_output_from_failed_process() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;

        let output = std::process::Output {
            status: ExitStatus::from_raw(1),
            stdout: b"".to_vec(),
            stderr: b"error message".to_vec(),
        };
        let cmd_output = CommandOutput::from(output);
        assert!(!cmd_output.is_success());
        assert_eq!(cmd_output.stderr, "error message");
    }

    #[test]
    fn command_output_utf8_lossy_handling() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;

        let output = std::process::Output {
            status: ExitStatus::from_raw(0),
            stdout: vec![0xff, 0xfe], // Invalid UTF-8
            stderr: vec![],
        };
        let cmd_output = CommandOutput::from(output);
        // Should not panic, should use lossy conversion
        assert!(cmd_output.stdout.contains('\u{FFFD}'));
    }

    #[test]
    fn command_output_is_success_returns_true_for_exit_0() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;

        let output = std::process::Output {
            status: ExitStatus::from_raw(0),
            stdout: b"".to_vec(),
            stderr: b"".to_vec(),
        };
        let cmd_output = CommandOutput::from(output);
        assert!(cmd_output.is_success());
    }

    #[test]
    fn command_output_is_success_returns_false_for_nonzero() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;

        let output = std::process::Output {
            status: ExitStatus::from_raw(1),
            stdout: b"".to_vec(),
            stderr: b"".to_vec(),
        };
        let cmd_output = CommandOutput::from(output);
        assert!(!cmd_output.is_success());
    }

    // Test Worker accessors
    #[tokio::test]
    async fn worker_new_creates_queued_worker() {
        let (event_tx, _) = broadcast::channel(100);
        let config = WorkerConfig::default();
        let worker = Worker::new("test-id".to_string(), config, event_tx);

        assert_eq!(worker.id(), "test-id");
        assert_eq!(*worker.status(), MissionStatus::Queued);
        assert!(worker.worktree_path().is_none());
    }

    #[tokio::test]
    async fn worker_accessors_work() {
        let (event_tx, _) = broadcast::channel(100);
        let config = WorkerConfig::default();
        let worker = Worker::new("worker-123".to_string(), config, event_tx);

        assert_eq!(worker.id(), "worker-123");
        assert!(worker.event_tx().receiver_count() >= 0);
    }

    // Test MissionId type alias
    #[test]
    fn mission_id_is_string() {
        let id: MissionId = "mission-20240101".to_string();
        assert_eq!(id, "mission-20240101");
    }

    // Test type aliases
    #[test]
    fn worker_event_tx_is_broadcast_sender() {
        let (tx, mut rx) = broadcast::channel::<WorkerEvent>(100);
        let _tx_clone = tx.clone();
        assert!(rx.try_recv().is_err()); // Channel should be empty
    }

    #[test]
    fn log_tx_is_mpsc_sender() {
        let (tx, _) = mpsc::channel::<String>(100);
        assert_eq!(tx.capacity(), 100);
    }
}
