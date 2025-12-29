Here is the comprehensive Product Requirements Document (PRD)

This document serves as the "Source of Truth" for building the application.

---

# 🐝 Project Name: The Hive

**Tagline:** A parallel orchestration engine for `mission-toolkit`.

## 1. Executive Summary

**The Hive** is a terminal-based (TUI) command center built in **Rust**. It allows a single developer to supervise multiple AI agents executing atomic coding missions simultaneously. It solves the concurrency problem by creating ephemeral **Git Worktrees** for each mission, ensuring file isolation while enabling a "Review Gate" workflow where the human can inspect and intervene before code is merged.

---

## 2. High-Level Architecture

The system uses an **Actor Model** design to decouple the UI from the heavy process management.

* **Main Thread (TUI):** Purely for rendering. Listens to state updates.
* **Supervisor (The Brain):** An async Tokio task that manages the `State`. It owns the "Queue" and "Active Runners".
* **Workers (The Hands):** Independent async tasks. One worker per active mission. They execute shell commands and stream logs back to the Supervisor.

---

## 3. Detailed Product Requirements (PRD)

### Feature 1: The Dashboard (TUI)

* **Objective:** Provide an "at-a-glance" status of all parallel missions.
* **Requirements:**
* **Mission List:** A table showing `ID`, `Task Name`, `Status` (Queued, Running, Review, Done, Fail), and `Duration`.
* **Detail View:** A split pane showing the live log stream (`stdout`/`stderr`) of the *selected* mission.
* **Resource Monitor:** A footer showing CPU usage or total active Git Worktrees.


* **Key Inputs:**
* `Arrow Keys`: Navigate list.
* `Enter`: Zoom/Details.
* `i`: Inspect (Context Switch).
* `q`: Quit (Triggers cleanup).



### Feature 2: The Sandbox Engine (Isolation)

* **Objective:** Prevent file locking and cross-contamination between agents.
* **Requirements:**
* **Worktree Factory:** Programmatically execute `git worktree add -b hive/mission-{id} .hive/runners/{id}`.
* **Context Inheritance:** Each worktree inherits the existing project setup (including `.mission/` if present).
* **Mission Reset:** Clear or reset `.mission/mission.md` to avoid inheriting previous mission state.
* **Mission Execution:** Run mission-toolkit commands directly in the worktree context.
* **Cleanup:** On success/failure, execute `git worktree remove` and delete the directory.



### Feature 3: The Mission Lifecycle

* **Objective:** Standardize the agent workflow.
* **States:**
1. `QUEUED`: Waiting for a free slot (Max concurrency limit, e.g., 4).
2. `PROVISIONING`: Creating the git worktree and resetting mission state.
3. `PLANNING`: Running `/m.plan` to create mission.md.
4. `APPLYING`: Running `/m.apply` to execute the mission.
5. `REVIEW_NEEDED`: AI finished. Waiting for human.
6. `UNDER_REVIEW`: Human is currently in the shell.
7. `COMPLETING`: Human approved. Running `/m.complete` (archival/metrics).
8. `DONE`: Mission completed and cleaned up.



### Feature 4: The "Inspect" Gate (Killer Feature)

* **Objective:** Allow human intervention without stopping the world.
* **Requirements:**
* Suspend the TUI rendering loop.
* Spawn a configured `$SHELL` inside the specific worktree path (`.hive/runners/{id}`).
* Restore the TUI exactly where it left off upon shell exit.



---