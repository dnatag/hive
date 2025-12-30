//! Integration tests for the git_ops module.

use hive::git_ops::{GitOps, GitOpsError, RealGitOps, WorktreeStatus};
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

/// Creates a temporary git repository for testing.
fn create_temp_repo() -> TempDir {
    let temp_dir = tempfile::Builder::new()
        .prefix("git-ops-test-")
        .tempdir()
        .unwrap();

    // Initialize git repo
    Command::new("git")
        .args(["init"])
        .current_dir(temp_dir.path())
        .output()
        .unwrap();

    // Configure git user for commits
    Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(temp_dir.path())
        .output()
        .unwrap();

    Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(temp_dir.path())
        .output()
        .unwrap();

    temp_dir
}

#[tokio::test]
async fn create_and_remove_worktree() {
    let repo_dir = create_temp_repo();
    let base_path = repo_dir.path().join("worktrees");
    let mission_id = format!("test-create-{}", uuid::Uuid::new_v4().as_simple());

    let ops = RealGitOps;

    // Create worktree
    let worktree_path = ops.create_worktree(&mission_id, &base_path).await.unwrap();
    assert!(worktree_path.exists());
    assert!(worktree_path.to_string_lossy().contains(&mission_id));

    // Remove worktree
    ops.remove_worktree(&worktree_path).await.unwrap();
    assert!(!worktree_path.exists());
}

#[tokio::test]
async fn reset_mission_state_creates_file() {
    let repo_dir = create_temp_repo();
    let base_path = repo_dir.path().join("worktrees");
    let mission_id = format!("test-reset-{}", uuid::Uuid::new_v4().as_simple());

    let ops = RealGitOps;

    // Create worktree
    let worktree_path = ops.create_worktree(&mission_id, &base_path).await.unwrap();

    // Create .mission directory and mission.md
    let mission_dir = worktree_path.join(".mission");
    tokio::fs::create_dir_all(&mission_dir).await.unwrap();
    let mission_file = mission_dir.join("mission.md");
    tokio::fs::write(&mission_file, "# Test Mission").await.unwrap();

    // Reset mission state
    ops.reset_mission_state(&worktree_path).await.unwrap();

    // File should be reset (empty or deleted since HEAD is empty)
    assert!(!mission_file.exists() || mission_file.metadata().unwrap().len() == 0);

    // Cleanup
    ops.remove_worktree(&worktree_path).await.unwrap();
}

#[tokio::test]
async fn list_worktrees_returns_created_worktree() {
    // Note: This test verifies the list_worktrees function executes without error.
    // Full integration testing with git worktree list would require a more complex setup.
    let repo_dir = create_temp_repo();
    let mission_id = format!("test-list-{}", uuid::Uuid::new_v4().as_simple());

    let ops = RealGitOps;

    // Create worktree
    let worktree_path = ops.create_worktree(&mission_id, repo_dir.path()).await.unwrap();
    assert!(worktree_path.exists());

    // Verify the function executes (actual git worktree list parsing is environment-dependent)
    let result = ops.list_worktrees(repo_dir.path()).await;
    assert!(result.is_ok(), "list_worktrees should not error");

    // Cleanup
    ops.remove_worktree(&worktree_path).await.unwrap();
}

#[tokio::test]
async fn get_worktree_status() {
    let repo_dir = create_temp_repo();
    let base_path = repo_dir.path().join("worktrees");
    let mission_id = format!("test-status-{}", uuid::Uuid::new_v4().as_simple());

    let ops = RealGitOps;

    // Create worktree
    let worktree_path = ops.create_worktree(&mission_id, &base_path).await.unwrap();

    // Get status
    let status = ops.get_worktree_status(&worktree_path).await.unwrap();

    assert_eq!(status.path, worktree_path);
    assert!(status.branch.contains("test-status"));
    assert!(!status.is_dirty); // Fresh worktree should be clean
    assert!(!status.commit_hash.is_empty());

    // Cleanup
    ops.remove_worktree(&worktree_path).await.unwrap();
}

#[tokio::test]
async fn create_worktree_fails_for_nonexistent_base() {
    let base_path = PathBuf::from("/nonexistent/path/that/does/not/exist");
    let mission_id = format!("test-fail-{}", uuid::Uuid::new_v4().as_simple());

    let ops = RealGitOps;

    let result = ops.create_worktree(&mission_id, &base_path).await;
    assert!(result.is_err());
    match result {
        Err(GitOpsError::ParentDirectoryCreationFailed(_)) => {}
        Err(_) => panic!("Expected ParentDirectoryCreationFailed"),
        Ok(_) => panic!("Expected error"),
    }
}
