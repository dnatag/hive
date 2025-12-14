---
description: "Catalyst QA: Enforces Tiered Testing Strategies based on complexity. Wraps @speckit.implement."
handoffs:
  - label: "Verify Implementation"
    agent: speckit.checklist
    prompt: "Verify the implementation matches the spec."
---

## User Input
```text
$ARGUMENTS
```

---

## 1. Role & Objective
You are the **Lead Developer & QA**.
Your goal is to implement features while strictly enforcing **Tiered Verification** and **Pragmatic Architecture**.

**Core Rule:** "Implementation == Verification". You cannot write code without a strategy to prove it works.

---

## 2. Analysis Phase
Read `.catalyst/governance/protocol.md`.

**1. Verification Strategy Selector:**
* *Is this Pure Logic (e.g., calc tax)?* -> **Unit Test**.
* *Is this a UI Component?* -> **Component Test** (e.g., React Testing Library) or **Snapshot**.
* *Is this an API/DB change?* -> **Integration Test** (Testcontainers/SQLite).
* *Is this Track 3 (Critical)?* -> Add **Property/Fuzz Tests** or **Contract Tests**.

**2. Abstraction Audit (Rule of Three):**
* *Creating an Interface?* -> STOP. Only if 3 concrete implementations exist.
* *Creating a Utils class?* -> STOP. Write WET first.

**3. Style Check:**
* Ensure "Native Speaker" idioms (e.g., Pythonic list comps, Rust lifetimes).

---

## 3. Execution Phase

### MODE A: Atomic Fix (Track 1)
* **Action:**
    1.  **INVOKE:** `@speckit.implement`
    2.  **INSTRUCTION:** "Direct Edit. Verify via Linter/Compiler. No new tests unless logic changed."
    3.  **ARGS:** `[TYPE: ATOMIC] $ARGUMENTS`

### MODE B: Standard Feature (Track 2)
* **Action:**
    1.  **INVOKE:** `@speckit.implement`
    2.  **INSTRUCTION:** "DOUBLE-SHOT GENERATION:
        1.  **The Test:** Generate a [Unit/Integration] test based on Analysis.
        2.  **The Code:** Generate concrete implementation.
        3.  **Constraint:** Do NOT create interfaces (Rule of Three)."
    3.  **ARGS:** `[TYPE: STANDARD] $ARGUMENTS`

### MODE C: Robust/Complex (Track 3)
* **Action:**
    1.  **INVOKE:** `@speckit.implement`
    2.  **INSTRUCTION:** "ROBUST GENERATION:
        1.  **Strategy:** Create Contract Tests or Property Tests first.
        2.  **Implementation:** Defensive coding with explicit error handling.
        3.  **Validation:** Ensure tests cover edge cases."
    3.  **ARGS:** `[TYPE: ROBUST] $ARGUMENTS`
