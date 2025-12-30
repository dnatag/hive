//! GitOps module for managing Git worktrees.
//!
//! Provides worktree lifecycle management including creation, removal, reset,
//! and listing operations for mission isolation.

use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors that can occur during Git worktree operations.
#[derive(Debug, Error)]
pub enum GitOpsError {
    #[error("Worktree creation failed: {0}")]
    WorktreeCreationFailed(String),

    #[error("Git operation failed: {0}")]
    GitOperationFailed(String),

    #[error("Worktree not found: {0}")]
    WorktreeNotFound(PathBuf),

    #[error("Worktree path is not a valid directory: {0}")]
    InvalidWorktreePath(PathBuf),

    #[error("Branch creation failed: {0}")]
    BranchCreationFailed(String),

    #[error("Git command execution failed: {0}")]
    CommandExecutionFailed(String),

    #[error("Worktree removal failed: {0}")]
    WorktreeRemovalFailed(String),

    #[error("Failed to list worktrees: {0}")]
    ListWorktreesFailed(String),

    #[error("Parent directory creation failed: {0}")]
    ParentDirectoryCreationFailed(String),

    #[error("Mission state reset failed: {0}")]
    MissionStateResetFailed(String),
}

/// Result type for GitOps operations.
pub type GitOpsResult<T> = Result<T, GitOpsError>;

/// Trait defining the interface for Git worktree operations.
///
/// This trait enables dependency injection for testing and allows
/// different implementations (real Git operations, mock operations, etc.).
#[async_trait::async_trait]
pub trait GitOps: Send + Sync {
    /// Creates a new git worktree for a mission.
    async fn create_worktree(
        &self,
        mission_id: &str,
        base_path: &Path,
    ) -> GitOpsResult<PathBuf>;

    /// Removes an existing worktree.
    async fn remove_worktree(&self, path: &Path) -> GitOpsResult<()>;

    /// Resets mission state by clearing the .mission/mission.md file.
    async fn reset_mission_state(&self, worktree_path: &Path) -> GitOpsResult<()>;

    /// Lists all worktrees under the base path.
    async fn list_worktrees(&self, base_path: &Path) -> GitOpsResult<Vec<PathBuf>>;

    /// Gets the git status of a worktree.
    async fn get_worktree_status(&self, worktree_path: &Path) -> GitOpsResult<WorktreeStatus>;
}

/// Represents the status of a git worktree.
#[derive(Debug, Clone, PartialEq)]
pub struct WorktreeStatus {
    /// The path to the worktree.
    pub path: PathBuf,

    /// The branch name.
    pub branch: String,

    /// Whether there are uncommitted changes.
    pub is_dirty: bool,

    /// The current commit hash.
    pub commit_hash: String,
}

/// Real Git operations implementation.
#[derive(Debug, Default)]
pub struct RealGitOps;

/// Helper function to list worktrees from a known repository root
async fn list_worktrees_from(repo_root: &Path, base_path: &Path) -> GitOpsResult<Vec<PathBuf>> {
    let output = tokio::process::Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(repo_root)
        .output()
        .await
        .map_err(|e| GitOpsError::CommandExecutionFailed(e.to_string()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(GitOpsError::ListWorktreesFailed(stderr));
    }

    let mut worktrees = Vec::new();
    let stdout = String::from_utf8_lossy(&output.stdout);

    for line in stdout.lines() {
        // Parse porcelain format: "worktree <path>"
        if let Some(path_str) = line.strip_prefix("worktree ") {
            let path = PathBuf::from(path_str);
            // Filter to only worktrees under our base path
            if path.starts_with(base_path) {
                worktrees.push(path);
            }
        }
    }

    Ok(worktrees)
}

#[async_trait::async_trait]
impl GitOps for RealGitOps {
    async fn create_worktree(
        &self,
        mission_id: &str,
        base_path: &Path,
    ) -> GitOpsResult<PathBuf> {
        // Use mission-id directly to avoid conflicts with existing branches
        let branch = mission_id.to_string();
        let path = base_path.join(mission_id);

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                tokio::fs::create_dir_all(parent)
                    .await
                    .map_err(|e| GitOpsError::ParentDirectoryCreationFailed(e.to_string()))?;
            }
        }

        // Create the worktree with a new branch
        let output = tokio::process::Command::new("git")
            .args([
                "worktree",
                "add",
                path.to_str().unwrap_or_default(),
                "-b",
                &branch,
            ])
            .output()
            .await
            .map_err(|e| GitOpsError::CommandExecutionFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(GitOpsError::WorktreeCreationFailed(stderr));
        }

        Ok(path)
    }

    async fn remove_worktree(&self, path: &Path) -> GitOpsResult<()> {
        // First try to remove without force (fails if uncommitted changes exist)
        let output = tokio::process::Command::new("git")
            .args(["worktree", "remove", path.to_str().unwrap_or_default()])
            .output()
            .await
            .map_err(|e| GitOpsError::CommandExecutionFailed(e.to_string()))?;

        // If that fails, try with force
        if !output.status.success() {
            let force_output = tokio::process::Command::new("git")
                .args(["worktree", "remove", "--force", path.to_str().unwrap_or_default()])
                .output()
                .await
                .map_err(|e| GitOpsError::CommandExecutionFailed(e.to_string()))?;

            if !force_output.status.success() {
                let stderr = String::from_utf8_lossy(&force_output.stderr).to_string();
                return Err(GitOpsError::WorktreeRemovalFailed(stderr));
            }
        }

        Ok(())
    }

    async fn reset_mission_state(&self, worktree_path: &Path) -> GitOpsResult<()> {
        let mission_file = worktree_path.join(".mission/mission.md");

        if mission_file.exists() {
            // Reset to HEAD instead of clearing (preserves file tracking)
            let output = tokio::process::Command::new("git")
                .args(["checkout", ".", "--", ".mission/mission.md"])
                .current_dir(worktree_path)
                .output()
                .await
                .map_err(|e| GitOpsError::CommandExecutionFailed(e.to_string()))?;

            // If file doesn't exist in HEAD, delete it
            if !output.status.success() {
                tokio::fs::remove_file(&mission_file)
                    .await
                    .map_err(|e| GitOpsError::MissionStateResetFailed(e.to_string()))?;
            }
        }

        Ok(())
    }

    async fn list_worktrees(&self, base_path: &Path) -> GitOpsResult<Vec<PathBuf>> {
        // Find the git repository root by walking up from base_path
        // base_path might not exist yet, so start from its parent
        let search_path = if base_path.exists() {
            base_path
        } else {
            // If base_path doesn't exist, try its parent
            base_path.parent().unwrap_or(Path::new("."))
        };

        // Walk up to find .git directory
        let mut current: Option<&Path> = Some(search_path);
        while let Some(path) = current {
            if path.join(".git").exists() {
                return list_worktrees_from(path, base_path).await;
            }
            current = path.parent();
        }

        // No .git found, try current directory
        list_worktrees_from(Path::new("."), base_path).await
    }

    async fn get_worktree_status(&self, worktree_path: &Path) -> GitOpsResult<WorktreeStatus> {
        // Get branch name
        let branch_output = tokio::process::Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(worktree_path)
            .output()
            .await
            .map_err(|e| GitOpsError::CommandExecutionFailed(e.to_string()))?;

        if !branch_output.status.success() {
            return Err(GitOpsError::GitOperationFailed(
                "Failed to get branch name".to_string(),
            ));
        }

        let branch = String::from_utf8_lossy(&branch_output.stdout)
            .trim()
            .to_string();

        // Check for uncommitted changes
        let status_output = tokio::process::Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(worktree_path)
            .output()
            .await
            .map_err(|e| GitOpsError::CommandExecutionFailed(e.to_string()))?;

        let is_dirty = !String::from_utf8_lossy(&status_output.stdout).trim().is_empty();

        // Get current commit hash
        let commit_output = tokio::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(worktree_path)
            .output()
            .await
            .map_err(|e| GitOpsError::CommandExecutionFailed(e.to_string()))?;

        if !commit_output.status.success() {
            return Err(GitOpsError::GitOperationFailed(
                "Failed to get commit hash".to_string(),
            ));
        }

        let commit_hash = String::from_utf8_lossy(&commit_output.stdout)
            .trim()
            .to_string();

        Ok(WorktreeStatus {
            path: worktree_path.to_path_buf(),
            branch,
            is_dirty,
            commit_hash,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test GitOpsError variants
    #[test]
    fn git_ops_error_messages() {
        let err = GitOpsError::WorktreeCreationFailed("path exists".to_string());
        assert!(err.to_string().contains("Worktree creation failed"));

        let err = GitOpsError::GitOperationFailed("git not found".to_string());
        assert!(err.to_string().contains("Git operation failed"));

        let err = GitOpsError::WorktreeNotFound(PathBuf::from("/nonexistent"));
        assert!(err.to_string().contains("Worktree not found"));

        let err = GitOpsError::InvalidWorktreePath(PathBuf::from("/invalid"));
        assert!(err.to_string().contains("invalid"));

        let err = GitOpsError::CommandExecutionFailed("timeout".to_string());
        assert!(err.to_string().contains("command"));
    }

    #[test]
    fn git_ops_error_debug_format() {
        let err = GitOpsError::WorktreeRemovalFailed("error".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("WorktreeRemovalFailed"));
    }

    // Test WorktreeStatus
    #[test]
    fn worktree_status_creation() {
        let status = WorktreeStatus {
            path: PathBuf::from("/test/path"),
            branch: "main".to_string(),
            is_dirty: false,
            commit_hash: "abc123".to_string(),
        };

        assert_eq!(status.path, PathBuf::from("/test/path"));
        assert_eq!(status.branch, "main");
        assert!(!status.is_dirty);
        assert_eq!(status.commit_hash, "abc123");
    }

    #[test]
    fn worktree_status_clone() {
        let original = WorktreeStatus {
            path: PathBuf::from("/test"),
            branch: "feature".to_string(),
            is_dirty: true,
            commit_hash: "def456".to_string(),
        };
        let cloned = original.clone();
        assert_eq!(original, cloned);
    }

    #[test]
    fn worktree_status_partial_eq() {
        let status1 = WorktreeStatus {
            path: PathBuf::from("/path1"),
            branch: "main".to_string(),
            is_dirty: false,
            commit_hash: "abc".to_string(),
        };

        let status2 = WorktreeStatus {
            path: PathBuf::from("/path2"),
            branch: "main".to_string(),
            is_dirty: false,
            commit_hash: "abc".to_string(),
        };

        // Paths differ, so not equal
        assert_ne!(status1, status2);

        let status3 = WorktreeStatus {
            path: PathBuf::from("/path1"),
            branch: "main".to_string(),
            is_dirty: false,
            commit_hash: "abc".to_string(),
        };
        assert_eq!(status1, status3);
    }

    // Test RealGitOps default
    #[test]
    fn real_git_ops_default() {
        let ops = RealGitOps;
        let debug_str = format!("{:?}", ops);
        assert!(debug_str.contains("RealGitOps"));
    }

    // Test GitOpsResult type alias
    #[test]
    fn git_ops_result_is_result_alias() {
        let success: GitOpsResult<PathBuf> = Ok(PathBuf::from("/test"));
        assert!(success.is_ok());

        let failure: GitOpsResult<PathBuf> = Err(GitOpsError::GitOperationFailed("test".to_string()));
        assert!(failure.is_err());
    }

    // Test error conversion
    #[test]
    fn git_ops_error_from_string() {
        let err = GitOpsError::WorktreeCreationFailed("test error".to_string());
        assert_eq!(err.to_string(), "Worktree creation failed: test error");
    }

    // Test async trait bounds
    #[test]
    fn git_ops_trait_is_send_sync() {
        fn assert_send_sync<T: Send + Sync + ?Sized>() {}
        assert_send_sync::<dyn GitOps>();
        assert_send_sync::<RealGitOps>();
    }
}
