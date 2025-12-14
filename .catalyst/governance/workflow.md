# CATALYST WORKFLOW TRACKS

**PROTOCOL:** Before executing any request, analyze the complexity using the **Objective Matrix** below, then follow the specific **Action Path**.

### 📊 OBJECTIVE COMPLEXITY MATRIX

| Metric | 🟢 TRACK 1 (Atomic) | 🔵 TRACK 2 (Standard) | 🟠 TRACK 3 (Robust) | 🟣 TRACK 4 (Epic) |
| :--- | :--- | :--- | :--- | :--- |
| **Scope** | Single File / Function | Single Module | Cross-Module | Full System |
| **New Files** | 0 | 1-2 | 3+ | Unknown |
| **Dependencies** | 0 | 0-1 (Standard Lib) | New External Lib | Multiple Libs |
| **Risk Words** | "Fix typo", "Rename" | "Add feature", "Create" | "Refactor", "Auth", "Security" | "Build system", "Rewrite" |
| **Verification** | Linter / Compiler | Unit Test | Integration Test | User Acceptance |

---

### ⚡ ACTION PATHS

### 🟢 TRACK 1: ATOMIC
* **Goal:** Speed.
* **Governance:** Source of Truth is **Code**.
* **Action:**
    1.  **Direct Edit:** Modify the code directly.
    2.  **Verify:** Run the build/linter.
    3.  **Skip:** Do NOT update the Feature Spec or Plan.

### 🔵 TRACK 2: STANDARD
* **Goal:** Reliability.
* **Governance:** Source of Truth is **Spec**.
* **Action:**
    1.  **Context Resolution:** Identify the relevant `spec.md` (e.g., look in `specs/feature-name/` before root).
    2.  **Spec Update:** Update that `spec.md` to reflect the new requirements.
    3.  **Batch TDD:** Generate the Test + Implementation code.
    4.  **Refactor:** Ensure "Rule of Three" is respected.

### 🟠 TRACK 3: ROBUST
* **Goal:** Safety.
* **Governance:** Plan & Spec must be approved before code.
* **Action:**
    1.  **Protocol Check:** Verify plan against `.catalyst/governance/protocol.md`.
    2.  **Deep Spec:** Fully update the relevant `spec.md`.
    3.  **Detailed Plan:** Create/Update `plan.md` in the **same directory** as the spec.
    4.  **TDD Cycle:** Execute TDD loop for each step.
    5.  **Validation:** Run integration tests.

### 🟣 TRACK 4: EPIC
* **Goal:** Manageability.
* **Governance:** Must break down into Track 2/3 tasks.
* **Action:**
    1.  **HALT:** Do not generate any code.
    2.  **Decompose:** Break the request down into a list of **Track 2** or **Track 3** tasks.
    3.  **Plan:** Update `plan.md` with this roadmap.
    4.  **Await:** Ask the user to confirm starting Task #1.
