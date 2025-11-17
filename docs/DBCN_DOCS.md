# Overview

# Distributed Background Computation Network

# Overview {#overview}

The Distributed Background Computation Network (DBCN) is a program that utilizes idle compute resources of the host device without interrupting user activity to contribute to large computation tasks as dictated by the server. The owner of the host device is provided monetary benefits in exchange for allowing the DBCN to consume compute resources and internet bandwidth.

# Table of Contents

The table of contents can be viewed any time by going to “view” in the top right and clicking “Expand tabs & outlines sidebar.”

* [Overview](#overview)  
* [Business Proposal]()  
* [Coding Standards]()  
* [Host Architecture]()  
  * [Host Dependency Model & Interfaces]()  
    * [Core Interface Definitions]()  
  * [Host Implementation Conventions]()  
  * [Core Architecture]()  
    * [Resource Governance & Adaptive Limits]()  
    * [Task Admission & Lifecycle]()  
    * [Checkpoint Manager]()  
    * [Runtime Priorities]()  
    * [Container Architecture]()  
    * [Module-Specific Contracts]()  
  * [Local Architecture]()  
    * [Platform Abstraction]()  
    * [Storage Layout]()  
  * [Foreign Architecture]()  
    * [Server Communication]()  
    * [Networking Protocol Objects]()  
  * [Security Architecture]()  
  * [Workflow]()  
  * [Core Data Models]()  
    * [Work Unit Semantics]()  
  * [Config]()  
  * [Tests & Validation]()  
* [Server Architecture]()  
* [Glossary]()

# Business Proposal

## **Business Proposal**

---

### **Executive Overview**

The **Distributed Background Computation Network (DBCN)** leverages unused processing capacity from personal and enterprise devices to create a globally distributed computational ecosystem.

In exchange for granting limited, controlled access to their device’s idle resources, users receive compensation or service benefits. Participating organizations gain access to a scalable, cost-effective pool of computing power without requiring traditional infrastructure investments.

This proposal outlines multiple **implementation pathways**, **real-world applications**, and **user return mechanisms** designed to establish DBCN as a sustainable and competitive distributed computing platform.

---

## **I. Implementations**

### **1\. Foundational Monetization Framework**

At the core of all DBCN business models lies a simple exchange principle:

**Users provide idle compute resources; DBCN provides compensation or value in return.**

The DBCN operates silently in the background of user devices, consuming minimal resources while contributing to distributed tasks. Usage metrics—such as power consumption, computation time, and bandwidth—are securely logged to calculate fair compensation.

**Key Principle:**  
 The compensation provided must consistently outweigh the perceived or actual cost of participation (e.g., electricity or bandwidth), ensuring user satisfaction and long-term retention.

This foundational framework enables integration with multiple industries and service models, acting as the economic and technical backbone for all subsequent implementations.

---

### **2\. Integrated Usage Compensation (Alternate Payment Model)**

This implementation embeds DBCN as an **alternative payment mechanism** for monetizable software or services.

Rather than paying directly, users allow the DBCN to run during software use or for a set duration, effectively substituting resource sharing for financial payment.

#### **Operational Structure**

* The DBCN activates alongside the partner software or service.

* Compute contributions are recorded and monetized by DBCN’s back-end systems.

* Partner organizations receive revenue from DBCN operations in lieu of traditional user fees.

  #### **Revenue Pathways**

* **Cryptocurrency Mining:** The network performs low-priority mining tasks during idle cycles.

* **Distributed AI/ML Workloads:** Devices contribute to model training or data inference processes.

* **Third-Party Computation Leasing:** Collected compute is sold to external clients requiring large-scale resources.

  #### **Strategic Advantages**

* **Frictionless Entry:** Users access premium features without financial payment.

* **Enhanced Adoption:** "Free access" marketing increases user acquisition for partner services.

* **Low Overhead:** Eliminates the need for direct payouts to end users.

  #### **Operational Constraints**

* Limited uptime—nodes only remain active during partnered software use.

* Requires integration agreements with software providers.

* Network capacity fluctuates with user activity cycles.

  #### **Partner Proposition**

“Integrate DBCN into your platform and offer premium access at no direct cost to users. You gain revenue from background compute without sacrificing user growth.”

---

### **3\. Distributed AI/ML Market Analytics Engine**

This implementation positions DBCN as a **decentralized analytics platform** supporting AI/ML-driven financial trading.

Each connected device performs small-scale analytical computations contributing to a centralized or hybrid trading algorithm.

#### **Implementation Variants**

1. **Trust Fund Model:**  
    Users invest directly in a managed fund that utilizes DBCN’s distributed analytics for trading operations. Profits are shared proportionally among contributors.

2. **Token-Based Model:**  
    Users earn exchangeable DBCN tokens for compute participation, while the organization retains and manages the resulting trading profits.

   #### **Revenue Model**

* The DBCN entity takes a percentage of profits generated by the AI/ML trading system.

* Token demand and circulation provide an additional internal economy layer.

  #### **Advantages**

* High scalability and potential profitability through parallel computation.

* Machine learning systems can diversify analysis across multiple markets.

* Encourages user engagement through tangible, performance-based returns.

  #### **Challenges**

* Competitive market; existing trading bots already occupy this space.

* Requires robust safeguards against loss and regulatory compliance oversight.

* Continuous AI/ML optimization is necessary to adapt to volatile markets.

  #### **Strategic Framing**

“By combining distributed AI computation with financial analytics, DBCN democratizes access to advanced trading intelligence while rewarding every contributor.”

---

### **4\. Third-Party Compute Leasing Platform**

The DBCN can function as a **brokered computation marketplace**, leasing collective processing power from users to external organizations that require scalable compute infrastructure.

#### **Operational Flow**

* Users contribute idle compute cycles to the network.

* Third-party clients (e.g., research institutions, startups, AI developers) purchase computation time.

* Users are compensated through a token or credit-based system redeemable for tangible or digital rewards.

  #### **Revenue Model**

* Direct payments from clients using leased compute resources.

* Transaction and exchange fees within the DBCN token economy.

* Licensing or white-label opportunities for enterprise partners.

  #### **Advantages**

* Expands usability across multiple industries.

* “Sandboxed” workloads maintain strict isolation and security boundaries.

* Pre-configured task templates reduce technical onboarding for third parties.

  #### **Challenges**

* Requires extensive user participation to maintain throughput.

* Security auditing and trust mechanisms must prevent data tampering or malicious code injection.

* Establishing early partnerships may require transparent source code review or equity-sharing arrangements.

  #### **Strategic Expansion Path**

Future scalability may be achieved through **operating system-level integration**, either via licensing agreements or acquisition partnerships. This would allow DBCN to run natively within host systems, significantly increasing performance and user reach.

---

## **II. Applications**

### **1\. Consumer Software Integration**

* Enables free or discounted premium software through background computation.

* Applicable to VPNs, media platforms, cloud storage, and gaming ecosystems.

### **2\. Research and Development Outsourcing**

* Provides a distributed computation platform for universities, laboratories, and startups.

* Ideal for AI/ML research, genomic simulations, or environmental modeling.

### **3\. Financial Services**

* Powers algorithmic trading and predictive analytics systems.

* Facilitates large-scale backtesting and data modeling without expensive dedicated infrastructure.

### **4\. Decentralized Cloud Compute**

* Offers a competitive alternative to major cloud providers by leveraging idle consumer devices.

* Targets temporary or high-throughput computational workloads.

### **5\. Web3 Integration**

* Incorporates token-based rewards for transparency and decentralization.

* Enables smart contract verification for compute contributions and payments.

---

## **III. User Return & Incentive Structures**

### **1\. Direct Compensation**

Users receive payouts proportionate to verified compute contributions, measured through automated telemetry. Payments may be issued in fiat currency, tokens, or redeemable credits.

### **2\. Service Access Substitution**

Users gain premium access to partnered applications or services in exchange for compute participation, effectively “paying” with device resources instead of money.

### **3\. Tokenized Rewards**

A native token or credit system may represent:

* Redeemable value for goods and services.

* Access tiers within the DBCN ecosystem.

* Governance rights or staking opportunities.

### **4\. Gamified Participation**

Engagement incentives can include ranking systems, contribution bonuses, or milestone rewards, creating an active and loyal user community.

### **5\. Transparency and User Control**

Users can view and manage:

* Resource usage (CPU, GPU, bandwidth).

* Earnings history and conversion options.

* Privacy settings and compute task categories.

This transparency builds long-term trust and mitigates concerns related to performance impact or privacy intrusion.

---

## **IV. Strategic Summary**

The Distributed Background Computation Network proposes a scalable, incentive-driven model for monetizing idle computational power across the global device landscape.

By aligning economic incentives between **users**, **partners**, and **clients**, DBCN creates a self-sustaining ecosystem where:

* **Users** gain tangible benefits for underutilized resources.

* **Partners** enhance their software monetization models.

* **Clients** access low-cost, high-availability computational capacity.

Each implementation—whether through integrated payment substitution, distributed analytics, or computation leasing—supports the same foundational principle:

**“Idle resources hold value; DBCN unlocks it.”**

# Host Architecture

## **Host Architecture (Codex-Oriented Specification)**

The host program is a long-running daemon that runs on user devices and contributes background computation to the Distributed Background Computation Network (DBCN). Its primary goals are:

* Stay **transparent** to the user (minimal impact on interactivity, latency, and foreground workloads).

* Maintain **strong isolation** between user processes and remote tasks.

* Provide a **modular, testable, cross-platform** structure (Windows, macOS, Linux).

* Be **codegen-friendly**: every module must have a clearly defined responsibility and interface so Codex can generate correct Rust code with minimal ambiguity.

  ### **Architectural Principles**

Codex must treat the host as a strict layered system with **one-way dependencies** and **trait-based** boundaries:

1. **Downward-only dependencies**

   * `main` → `app` → `core` → `{foreign, local}` → `security`

   * No module may depend on anything “above” it in this chain.

   * No circular dependencies are allowed.

2. **Traits at boundaries**

   * `core` only depends on *traits* defined in `core/interface.rs`.

   * Concrete implementations of those traits live in `local`, `foreign`, and `security`.

   * This allows core logic to be fully testable with mocks and to remain platform-agnostic.

3. **No hidden side channels**

   * `foreign` never touches local filesystem, OS metrics, or config directly.

   * `local` never performs network communication.

   * `security` does not depend on `core`, `app`, or `main`.

4. **Multi-loop async design**

   * The daemon **does not** use one giant monolithic loop.

   * Instead, `core/controller/daemon.rs` spawns multiple async loops:

     * Resource monitor loop

     * Scheduler loop

     * Network sync loop

     * Telemetry loop

   * Each loop:

     * Awaits on timers / channels / I/O

     * Checks a shared shutdown signal

     * Never busy-loops

5. **Explicit startup and shutdown semantics**

   * Startup and shutdown responsibilities are split cleanly:

     * `main.rs`: process entry, argument parsing, very early logging, invokes `app`.

     * `app`: configuration loading, validation, dependency wiring, high-level lifecycle policy.

     * `core`: daemon runtime, resource and task orchestration.

   * Shutdown is coordinated from `app` through `Daemon::request_shutdown()` and must be **bounded in time**.

   ---

   ### **Layer Overview**

The main layers of the host program are:

1. **`main.rs` — Entry Point**

    **Responsibilities**

   * Initialize a **minimal logger** with default level (`info`) before config is loaded.

   * Set up a **panic hook** for crash reporting (panic messages \+ backtraces to stderr / logs).

   * Parse CLI arguments:

     * Optional config path

     * Optional root path override

     * Optional “foreground vs service” mode flag (if desired later).

   * Resolve `dbcn_root` path (possibly from CLI) but **do not create directories** here.

   * Delegate all real startup to `app::bootstrap` and exit with the result code.

   **Non-responsibilities**

   * No business logic.

   * No OS-specific code (beyond standard CLI parsing and basic environment inspection).

   * No daemon state management.

   * No direct use of `core`, `local`, `foreign`, or `security` modules.

   **Codex Rule**

      Codex must generate a tiny `main.rs` that acts only as a thin wrapper: argument parsing, early logging, panic hook, and a call into `app::bootstrap::start()`.

2. **`app/` — Application Layer**

    **Responsibilities**

   * Own the **configuration lifecycle**:

     * Load and merge config files from `dbcn_root/config/` and CLI.

     * Apply defaults for missing fields.

     * Validate configuration (including path validity, template existence, ranges).

   * Own **dependency injection**:

     * Instantiate concrete implementations of `core` traits in `local`, `foreign`, and `security`.

     * Build `ResourceManager`, `TaskManager`, `ContainerManager`, `Daemon`, etc., by passing trait objects.

   * Manage **top-level runtime control**:

     * Register OS-specific signal handlers (SIGINT/SIGTERM / Windows console signals).

     * Construct an `AppHandle` with a `run()` method that:

       * Starts the daemon runtime.

       * Waits for shutdown signals.

       * Initiates graceful shutdown.

   * Enforce **single-instance semantics**:

     * Optionally create a lock file under `dbcn_root/state/` to prevent multiple daemons using the same root.

   **Non-responsibilities**

   * No direct task scheduling or container management logic.

   * No direct platform-specific resource sampling.

   * No raw network calls; networks are handled in `foreign`.

   **Codex Rule**

      Codex must generate `app::bootstrap` and `app::config` such that all non-trivial startup logic lives here, not in `main.rs` or `core`.

3. **`core/` — Core Daemon Logic**

    **Responsibilities**

   * Implement **daemon runtime** and global state machine (`DaemonState`).

   * Manage **resource usage** via `ResourceManager` (CPU, memory, IO, thermal, battery).

   * Manage the **task lifecycle**:

     * Task admission

     * Task queue ordering & retries

     * Task execution through containers

     * Checkpointing and paging rules

     * Progress and result reporting

   * Orchestrate **containers** via `ContainerManager`:

     * Build `ContainerSpec`

     * Start / stop / wait on containers

     * Enforce resource limits through OS-specific hooks (via `local`).

   * Spawn and supervise the **multi-loop async runtime**:

     * Resource monitor loop

     * Scheduler loop

     * Network sync loop

     * Telemetry loop

   **Non-responsibilities**

   * No direct file I/O, networking, or cryptography.

   * No OS-specific APIs (e.g., `/proc`, Windows performance counters).

   * No configuration parsing.

   **Codex Rule**

      All external interactions in `core` must go through trait objects defined in `core/interface.rs` and provided by `app::bootstrap`.

4. **`foreign/` — Network and Communication**

    **Responsibilities**

   * Implement `NetworkBridge` for:

     * `fetch_tasks()`

     * `submit_result()`

     * `send_progress()`

     * `heartbeat()`

   * Maintain a persistent network session with server:

     * Connection management

     * Retry / exponential backoff

     * TLS or equivalent transport security

   * Serialize and deserialize **protocol envelopes**:

     * `TaskEnvelope`

     * `TaskResultEnvelope`

     * `TaskProgressEnvelope`

   * Use `SecurityProvider` for:

     * Signing requests

     * Verifying server signatures

   **Non-responsibilities**

   * No direct access to filesystem, OS resources, or logging configuration.

   * No direct use of `PlatformResourceProvider`.

   * No dependency on `local` except via traits and objects passed in (when strictly needed, e.g., to upload local results).

   **Codex Rule**

      `foreign` is purely concerned with “host ↔ server” communication and must not perform local system operations directly.

5. **`local/` — Host System and Local Resource Management**

    **Responsibilities**

   * Implement host filesystem and paging:

     * `StorageBackend`

     * `Pager`

   * Implement platform abstraction for system metrics:

     * `PlatformResourceProvider` (CPU, memory, IO, thermal, battery).

   * Provide host-specific implementations for:

     * Logging sinks (files under `dbcn_root/logs/`)

     * Directory preparation (creating the standard layout)

   **Non-responsibilities**

   * No network communication.

   * No task scheduling.

   * No container orchestration logic beyond primitive OS capabilities (e.g., process spawn, low-level isolation primitives).

   **Codex Rule**

      All code that touches OS APIs (filesystem, processes, OS metrics, etc.) must live inside `local` or its platform submodules.

6. **`security/` — Security and Integrity**

    **Responsibilities**

   * Provide cryptographic primitives:

     * Encryption / decryption

     * Signing / verification

     * Hashing / checksumming

   * Manage keys and secure storage.

   * Verify integrity of:

     * Binaries

     * Configuration files

     * Container templates

     * Task payloads

     * Checkpoints

   * Expose safe abstractions through:

     * `SecurityProvider`

     * `IntegrityChecker`

   **Non-responsibilities**

   * No scheduling logic, no IO scheduling, no direct OS calls (except secure key storage where needed).

   * No decisions about resource usage or task ordering.

   **Codex Rule**

      `security` is a pure service provider: Codex must keep all cryptographic logic here and inject it into `foreign`, `local`, and `core` via traits.

7. **`tests/` — Testing and Verification**

    **Responsibilities**

   * Integration tests that mimic full daemon behavior using mocks and/or test harnesses.

   * Cross-module tests (e.g., scheduler \+ checkpoint \+ paging interactions).

   * Regression tests for critical bugs.

   **Codex Rule**

      Codex must generate tests that consume public interfaces from `core`, `local`, `foreign`, and `security` rather than reaching into private internals.

---

### **Host Dependency Flow (Hard Invariant)**

The dependency graph must look like this:

`main`

  `└─ app`

      `└─ core`

          `├─ foreign`

          `├─ local`

          `└─ security`

**Hard rules for Codex:**

* `core` depends only on:

  * `core/interface.rs` traits

  * Internal core modules

* `foreign` may depend on:

  * `core/interface.rs` (for `NetworkBridge` type definitions)

  * `security` (for crypto)

* `local` may depend on:

  * `core/interface.rs` (for `StorageBackend`, `Pager`, `PlatformResourceProvider`)

  * `security` (for integrity checks)

* `security` must not depend on `core`, `app`, or `main`.


# Coding Standards

# **Coding Standards**

This section defines the coding and style requirements for all host-side DBCN components.  
 Codex must follow these rules when generating code to ensure consistency, readability, maintainability, and correctness across the entire codebase.

---

## **General Structure & Readability**

1. **All modules, structs, enums, and functions must include descriptive Rustdoc comments (`///`).**

2. **Use inline comments** for:

   * non-obvious logic

   * important assumptions

   * safety conditions

   * loop or conditional behavior

3. **Functions should perform exactly one well-defined task.**

   * If a function grows beyond a single responsibility, split it.

4. **Keep modules small and cohesive.**

   * Group related logic together.

   * Avoid “God Modules.”

5. **Use descriptive, unambiguous names** for variables, functions, and modules.

   * Avoid single-letter names except for trivial iterators.

6. **Prefer pure functions when possible** and mark them explicitly as such in comments.

---

## **Async & Concurrency**

7. **All long-running or blocking operations must be async.**

8. **Every async loop must `await` on:**

   * timers

   * I/O operations

   * channels

   * or notifications  
      *Never write busy loops.*

9. **Use `tokio::spawn` for background tasks**, but:

   * always store JoinHandles where cancellation is needed

   * ensure proper shutdown via Notify or cancellation signals

10. **Shared mutable state must be behind `Arc<RwLock<...>>` or similar**.

    * Never use `static mut`.

    * Never rely on interior mutability without justification.

11. **Avoid holding locks across `.await` points** unless absolutely necessary.

---

## **Error Handling**

12. **Functions must return `Result<T, E>` for all fallible operations.**

13. **Do not panic** except for:

    * impossible states

    * invariant violations

    * programmer errors

14. **Use `anyhow::Error` only for high-level glue code.**  
     Lower layers should use specific error types.

15. **Never silently ignore errors.**

    * If ignoring is intentional, document why.

---

## **Logging**

16. **Use `log` macros (`log::info!`, `log::warn!`, etc.)** throughout the code.

17. **Log at appropriate levels:**

    * `trace!` → extremely verbose (internal state dumps)

    * `debug!` → scheduler decisions, task movement

    * `info!` → lifecycle events, container start/stop

    * `warn!` → retry loops, degraded state entry

    * `error!` → task failure, corrupted state

18. **Never log secrets, raw keys, or passwords.**

---

## **Data Structures & Types**

19. **Define explicit structs for all protocol and internal data.**  
     Avoid anonymous maps where typed structures make sense.

20. **Use enums with exhaustive pattern matching** for states or modes.

21. **Default values must be implemented via `impl Default`** when meaningful.

22. **Prefer `Cow`, `Arc`, and borrowing to unnecessary copies.**

---

## **Configuration & Validation**

23. **All configuration structs must implement:**

    * `Deserialize`

    * `Clone`

    * `Debug`

    * `Default` (if possible)

24. **Validate configuration fields during load**, not at runtime.

25. **Document each config field with purpose, units, and default behavior.**

---

## **Modularity & Separation of Concerns**

26. **`core` must depend only on traits and not on concrete implementations.**

27. **`local` must never perform networking.**

28. **`foreign` must never directly access filesystem or OS APIs.**

29. **`security` must contain all cryptographic and integrity logic.**

30. **Cross-module imports should only use public traits/interfaces.**

31. **Never create circular or bidirectional dependencies.**

---

## **Resource Safety & Robustness**

32. **Always propagate shutdown signals to async loops.**

33. **Checkpoint creation and restoration must handle partial failures gracefully.**

34. **Paging operations must be atomic**, consistent, and checksum-validated.

35. **Use `tokio::fs` for file operations** inside async contexts.

36. **Avoid blocking sync calls inside async functions.**

---

## **Testing Standards**

37. **Each module must include unit tests** for:

    * basic functionality

    * edge cases

    * error handling

38. **Use mocks for trait implementations** during testing.

39. **Integration tests** must verify:

    * scheduler

    * container manager

    * resource manager

    * networking

    * checkpointing

40. **Use deterministic seeds** for random-based tests.

---

## **Safety & Security**

41. **All sensitive fields must be zeroized after use** (where applicable).

42. **Integrity checks must be verified at every boundary**:

    * tasks

    * payloads

    * checkpoints

    * container images

43. **Avoid unsafe Rust except where absolutely necessary.**

    * Any `unsafe` block MUST contain a justification comment.

44. **Containers must always run non-root and isolated.**

---

## **Style & Formatting**

45. **Follow Rustfmt and Clippy conventions** without overrides.

46. **Maximum function length: \~50 lines** unless absolutely justified.

47. **Prefer early returns** to complex nested branches.

48. **Document invariants and contracts** using `/// # Notes` or `/// # Safety`.

---

## **API & Interface Requirements**

49. **All public APIs must define clear contracts**:

    * what is expected

    * what is guaranteed

    * what errors may occur

    * what side effects happen

50. **All traits must be object-safe** unless documented otherwise.

---

## **Documentation Standards**

51. **Every module must start with a module-level comment** explaining:

    * purpose

    * dependencies

    * internal structure

52. **Every public function must have a docstring** describing:

    * parameters

    * return values

    * side effects

    * possible errors

53. **State transitions must be documented with clear rules.**

# Host Dependency Model & Interfaces

## **Host Dependency Model & Interfaces (Codex-Oriented)**

This section describes **exactly** how Codex should structure traits and dependency injection so that `core` remains fully testable and platform-agnostic.

### **Layered Dependency Flow (Restated for Codegen)**

Logical ordering:

* `main → app → core → {foreign, local} → security`


**Codex obligations:**

1. When generating code, always declare traits in `core/interface.rs`.

2. Implement these traits in the appropriate module (`local`, `foreign`, `security`).

3. Have `app::bootstrap` construct concrete instances and pass them into `core` constructors as `Arc<dyn Trait + Send + Sync>` where shared access is needed.

   ### **Invariants**

* **No direct use of platform types in `core`.**

  * `core` never imports OS APIs, file descriptors, or raw socket types.

* **`foreign` cannot call OS/filesystem directly.**

  * If networking needs to read or write local files, it must ask `core`/`app` which then uses `StorageBackend`.

* **`local` cannot perform network I/O.**

  * No HTTP/TCP client in `local` (even for logs or diagnostics).

* **`security` must be a pure provider.**

  * It offers services but doesn’t orchestrate flows.

  ---

  ### **Core Interface Traits (Overview Table)**

These traits live in `core/interface.rs`.

Codex must generate them once and reference them everywhere else.

| Trait | Defined In | Implemented By | Used By |
| ----- | ----- | ----- | ----- |
| `StorageBackend` | `core/interface.rs` | `local/storage` | `core/task`, `core/container`, `core/state` |
| `Pager` | `core/interface.rs` | `local/paging` | `core/task` (checkpoints, paging) |
| `PlatformResourceProvider` | `core/interface.rs` | `local/platform/*` | `core/resource` |
| `NetworkBridge` | `core/interface.rs` | `foreign/session` | `core/controller/daemon`, `core/task` |
| `SecurityProvider` | `core/interface.rs` | `security/key_mgmt` | `core`, `foreign`, `local` (for encryption) |
| `IntegrityChecker` | `core/interface.rs` | `security/integrity` | `local/storage`, `app/config`, `core/task` |

**Codex Rule**

When generating an implementation, Codex must *always* explicitly state in comments which trait is being implemented and which module is responsible, to keep separation clear.

---

### **Construction / Dependency Injection (Required Pattern)**

All DI flows through `app::bootstrap`.

**Construction sequence (conceptual, not code):**

1. **Load config**

   * `Config` loaded and validated in `app::config`.

2. **Create security services**

   * `let security_provider: Arc<dyn SecurityProvider> = ...;`

   * `let integrity_checker: Arc<dyn IntegrityChecker> = ...;`

3. **Create local services**

   * `StorageBackend` implementation pointing to `dbcn_root` layout.

   * `Pager` implementation using `StorageBackend`.

   * `PlatformResourceProvider` based on OS-specific module.

4. **Create networking session**

   * `NetworkBridge` implementation (e.g., HTTP-based, with retry policies).

   * Uses `SecurityProvider` for signatures.

5. **Create core managers**

   * `ResourceManager::new(platform_resource_provider, resource_config)`

   * `TaskManager::new(task_queue, lifecycle_manager, checkpoint_manager)`

   * `ContainerManager::new(storage_backend, integrity_checker, container_config, pager)`

   * `Daemon::new(...)` with all trait objects.

6. **Create AppHandle**

   * `AppHandle::new(daemon, config, shutdown_signal, single_instance_guard, ...)`

7. **Return AppHandle to main**

   * `main` simply calls `app_handle.run()` and uses its `Result` to determine exit code.

**Codex Rule**

Codex must not allow `core` types (e.g., `Daemon`) to construct their own I/O or network dependencies internally. All such dependencies are passed in via constructors.

# Core Interface Definitions

## **Core Interface Definitions (Codex-Oriented)**

This section defines the **canonical trait signatures** in `core/interface.rs`.  
 They are documentation, but Codex should treat them as the **source of truth** when generating actual Rust traits and implementations.

Types referenced here (`TaskEnvelope`, `TaskResultEnvelope`, etc.) are defined in the Core Data Models section, but Codex should keep their structure consistent.

---

### **Storage and Paging**

#### **`StorageBackend`**

**Purpose:** abstract file storage for task data, container images, and daemon metadata.

* **Defined in:** `core/interface.rs`

* **Implemented by:** `local/storage`

* **Used by:** task handling, container image management, checkpoints, daemon state

**Required methods (conceptual):**

`#[async_trait]`  
`pub trait StorageBackend: Send + Sync {`  
    `async fn read(&self, path: &Path) -> Result<Vec<u8>, StorageError>;`

    `async fn write(&self, path: &Path, data: &[u8]) -> Result<(), StorageError>;`

    `async fn exists(&self, path: &Path) -> Result<bool, StorageError>;`

    `async fn delete(&self, path: &Path) -> Result<(), StorageError>;`

    `/// Optional, but recommended for large files:`  
    `async fn create_dir_all(&self, path: &Path) -> Result<(), StorageError>;`  
`}`

**Invariants:**

* `write` must be **atomic** with respect to crashes (e.g., via temp file \+ rename).

* All methods must be **non-blocking** at the async level (use `tokio::fs` or equivalent).

* No method may panic on normal error conditions (permissions, missing files, etc.).

---

#### **`Pager`**

**Purpose:** move inactive or large task/container data between memory and disk.

* **Defined in:** `core/interface.rs`

* **Implemented by:** `local/paging`

* **Used by:** checkpoint manager, task manager, container paging

**Required methods (conceptual):**

`#[async_trait]`  
`pub trait Pager: Send + Sync {`  
    `async fn page_out(&self, key: &str, data: &[u8]) -> Result<(), PagerError>;`  
    `async fn page_in(&self, key: &str) -> Result<Vec<u8>, PagerError>;`  
    `async fn evict(&self, key: &str) -> Result<(), PagerError>;`  
`}`

**Invariants:**

* `key` is a logical identifier (e.g., `"task_<id>_chk_<seq>"`) mapped to a path under `tasks/checkpoints/`.

* `page_out` must either:

  * Succeed fully and be visible to `page_in`, or

  * Fail without leaving a partial, unverified file.

* `evict` is idempotent: calling it multiple times is safe.

---

### **Platform Resources**

#### **`PlatformResourceProvider`**

**Purpose:** provide OS-specific resource metrics in a normalized form.

* **Defined in:** `core/interface.rs`

* **Implemented by:** `local/platform/*` (e.g., `platform/unix.rs`, `platform/windows.rs`)

* **Used by:** `ResourceManager` in `core/resource`

**Required methods (conceptual):**

`#[async_trait]`  
`pub trait PlatformResourceProvider: Send + Sync {`  
    `async fn cpu_usage_percent(&self) -> Result<f32, ResourceError>;`  
    `async fn memory_used_bytes(&self) -> Result<u64, ResourceError>;`  
    `async fn memory_total_bytes(&self) -> Result<u64, ResourceError>;`  
    `async fn io_activity_score(&self) -> Result<f32, ResourceError>; // 0.0–100.0`  
    `async fn temperature_celsius(&self) -> Result<Option<f32>, ResourceError>;`  
    `async fn battery_level_percent(&self) -> Result<Option<u8>, ResourceError>;`  
    `async fn user_active(&self) -> Result<bool, ResourceError>; // optional heuristic`  
`}`

**Invariants:**

1. **Latency bound:** each call must complete in `< 30ms` in typical conditions. Heavy OS calls must be cached or run in background tasks.

2. **Normalization:**

   * `cpu_usage_percent`: overall machine usage (0.0–100.0), not per-core or per-process.

   * `io_activity_score`: 0–100, 0 \= idle, 100 \= max observed load.

   * `temperature_celsius`: CPU package temp if multiple sensors exist.

3. **Graceful failure:**

   * If a metric is unsupported (no battery, no thermal sensor), return `Ok(None)` or `Err(ResourceError::Unsupported)` (as agreed by the exact type).

   * Never panic on unsupported metrics.

---

### **Networking**

#### **`NetworkBridge`**

**Purpose:** move tasks, progress, and results between host and server.

* **Defined in:** `core/interface.rs`

* **Implemented by:** `foreign/session`

* **Used by:** `Daemon` and the task subsystem

**Required methods (conceptual):**

`#[async_trait]`  
`pub trait NetworkBridge: Send + Sync {`  
    `async fn fetch_tasks(&self, max: usize) -> Result<Vec<TaskEnvelope>, NetworkError>;`

    `async fn submit_result(&self, result: TaskResultEnvelope) -> Result<(), NetworkError>;`

    `async fn send_progress(&self, progress: TaskProgressEnvelope) -> Result<(), NetworkError>;`

    `async fn heartbeat(&self) -> Result<(), NetworkError>;`  
`}`

**Invariants:**

* All methods must be **non-blocking** (async) and respect cancellation/shutdown tokens.

* Implementations must use **exponential backoff** for retries.

* Failures must be logged at `warn!` or `error!` and not silently ignored.

* `fetch_tasks` must **not** block indefinitely; it should time out and return an error so the daemon loop can continue.

---

### **Security**

#### **`SecurityProvider`**

**Purpose:** provide encryption, decryption, signing, and verification.

* **Defined in:** `core/interface.rs`

* **Implemented by:** `security/key_mgmt` with `security/crypto`

**Required methods (conceptual):**

`pub trait SecurityProvider: Send + Sync {`  
    `fn sign(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError>;`

    `fn verify(&self, data: &[u8], signature: &[u8]) -> Result<(), CryptoError>;`

    `fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError>;`

    `fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, CryptoError>;`  
`}`

**Invariants:**

* Implementations must never log key material or plaintext secrets.

* `verify` must return an explicit error when signatures fail, not a boolean.

* Algorithms (Ed25519, AES-GCM, etc.) are chosen in `security/crypto` and not hard-coded in `core`.

---

#### **`IntegrityChecker`**

**Purpose:** provide hashing and integrity verification for files, payloads, and checkpoints.

* **Defined in:** `core/interface.rs`

* **Implemented by:** `security/integrity`

* **Used by:** `local/storage`, `app/config`, `core/task`, `container/image`

**Required methods (conceptual):**

`pub trait IntegrityChecker: Send + Sync {`  
    `fn hash(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError>;`

    `fn verify_hash(&self, data: &[u8], expected: &[u8]) -> Result<(), CryptoError>;`  
`}`

**Invariants:**

* Hashing algorithm (e.g., SHA-256) is configured via `SecurityConfig`.

* `verify_hash` must recompute the hash and compare in **constant time** (where feasible).

* Used for:

  * Template container verification

  * Task payload validation

  * Checkpoint digest validation

# Host Implementation Conventions

### **Host Implementation Conventions**

This section defines coding conventions and runtime behavior required for the host daemon implementation. It exists to eliminate ambiguity when generating code.

#### **Language and Runtime**

* The host program is implemented in **Rust**.

* The async runtime is **Tokio**.

* All long-running or blocking operations (network I/O, disk I/O, waits, loops) use **async** functions and `tokio` primitives.

* Synchronous functions are only used for:

  * simple, non-blocking calculations, or

  * short configuration parsing tasks that run before the async runtime starts.

#### **Error Handling**

* All fallible functions return `Result<T, E>` where:

  * `E` is a specific error enum where practical (e.g. `ConfigError`, `DaemonError`),

  * or `anyhow::Error` when a generic error wrapper is acceptable.

* Errors are never silently ignored. If an error is intentionally ignored, the code must:

  * log the error, or

  * explicitly comment why it is safe to ignore.

* `panic!` is reserved for unrecoverable programmer errors or invariant violations, not normal runtime failures.

#### **Logging**

* Logging is done through the standard `log` macros (`log::info!`, `log::warn!`, etc.).

* Early in `main`, a logger is initialized (e.g. `env_logger` or `tracing_subscriber`).

* Log messages should:

  * be concise,

  * include identifiers when possible (task id, container id, session id),

  * never log secrets or key material.

#### **Async and Concurrency**

* All long-running loops (resource sampling, scheduler, telemetry, network sync) run as async tasks spawned via `tokio::spawn`.

* Cancellation is coordinated via:

  * `tokio::sync::Notify`,

  * or a shared `AtomicBool` plus a notify mechanism.

* Shared mutable state across tasks is wrapped with `Arc<Mutex<...>>`, `Arc<RwLock<...>>`, or channel-based message passing.

* No busy loops: all loops must await on timers, channels, or notifications.

#### **Configuration**

* Configuration is loaded from a file under `/config` (TOML, YAML, or JSON).

* Every configurable value must have a sensible default defined in `app::config`.

* The host must be able to start with **no config overrides**, using defaults only.

# Core Architecture

## **Core Architecture (Daemon & Scheduler)**

The `core/` module contains all logic responsible for running the host daemon, scheduling computation tasks, managing system resources, and orchestrating containerized workloads. It is the **only** place where high-level decisions about “what the host does” are made.

Core is **entirely platform-agnostic** and interacts with the outside world exclusively through trait objects defined in `core/interface.rs`. All OS-specific behavior (filesystem, metrics, processes) is delegated to implementations in `local`, `foreign`, and `security`, injected at startup by `app::bootstrap`.

### **Design Goals (for Codex)**

When generating code for `core`, Codex must:

* Treat `core` as a **pure logic layer**, with no direct OS calls.

* Use **constructor injection** for all dependencies (`ResourceManager`, `TaskManager`, `ContainerManager`, `NetworkBridge`, `SecurityProvider`, etc.).

* Implement the daemon as a set of **coordinated async loops**, not a single monolithic “tick” loop.

* Make all state transitions **explicit** and **testable** through well-defined enums and helper functions.

### **Core Submodules**

`core/`

`├── controller/   # Daemon runtime, scheduler, state tracking, telemetry`

`├── resource/     # CPU/memory/IO/power monitoring and budgets`

`├── task/         # Task queue, lifecycle, execution, checkpoints`

`├── container/    # Task isolation and sandboxed runtime abstractions`

`└── interface.rs  # Trait definitions used for dependency injection`

Codex must reflect this structure when generating modules.

---

### **Core Runtime Model**

The daemon runtime in `core/controller/daemon.rs` is built around **four long-lived async loops**, all supervised by a single `Daemon` controller:

1. **Resource Monitor Loop**

2. **Scheduler Loop**

3. **Network Sync Loop**

4. **Telemetry Loop**

Each loop:

* Runs as a `tokio::spawn`ed task.

* Awaits on timers, channels, or I/O.

* Observes a shared **shutdown signal**.

* Terminates within a bounded timeout when shutdown is requested.

All cross-loop coordination occurs via:

* Shared state guarded by `Arc<RwLock<...>>` or channels.

* Explicit data structures (`ResourceSnapshot`, `ResourceBudget`, task queues, etc.).

No loop busy-waits or performs blocking sync I/O.

---

## **1\. Daemon Controller**

The daemon is implemented in `core/controller/daemon.rs`.

### **Responsibilities**

The `Daemon` is the **orchestrator** of the host runtime. It is responsible for:

* Managing daemon **lifecycle state** (`DaemonState`).

* Spawning and supervising all core loops.

* Owning and wiring together:

  * `ResourceManager`

  * `TaskManager`

  * `Scheduler`

  * `ContainerManager`

  * `NetworkBridge`

  * `SecurityProvider` (for operations that need it)

* Handling **shutdown** (transition to `Draining`, loop cancellation, resource cleanup).

* Providing a single `run()` entry point for `AppHandle`.

### **Daemon Data Model**

`Daemon` holds:

* A `DaemonState` enum, representing the current high-level state:

  * `Starting`

  * `Running`

  * `Degraded`

  * `Paused`

  * `Draining`

  * `Stopped`

* Shared handles to:

  * `ResourceManager`

  * `TaskManager`

  * `Scheduler`

  * `ContainerManager`

  * `NetworkBridge`

* Shutdown primitives:

  * An atomic flag (e.g., `Arc<AtomicBool>`) or equivalent.

  * A `Notify` / channel for loops to subscribe to shutdown events.

* JoinHandles for spawned loops, so that `run()` can await them during shutdown.

Codex must generate `Daemon` such that **no async task outlives** `Daemon::run()`.

### **Daemon Lifecycle & State Machine**

The `Daemon` moves through states based on resource conditions, user activity, networking, and shutdown signals.

#### **Normal Operation:**

1. `Starting`

   * Constructed with all dependencies.

   * Internal state initialized.

   * Loops not started yet.

2. `Running`

   * All loops are spawned.

   * Resource usage is within configured limits.

   * Scheduler may dispatch tasks.

3. `Degraded`

   * System under resource pressure (e.g., high CPU/memory, thermal elevated).

   * Scheduler restricts or stops new dispatches.

   * Running containers may be throttled or checkpointed.

4. `Paused`

   * User activity spike or severe burst detected.

   * No new tasks are scheduled.

   * Running tasks may be paused / checkpointed / paged out.

5. `Draining`

   * Shutdown requested.

   * No new tasks scheduled.

   * Active tasks are given a bounded time to:

     * Reach a safe checkpoint (if possible)

     * Or terminate gracefully

   * Loops begin tear-down in an orderly fashion.

6. `Stopped`

   * All loops terminated.

   * State persisted.

   * `Daemon::run()` returns.

Transitions must be explicit and driven by:

* `ResourceManager` outputs (`ResourceSnapshot`, `ResourceBudget`).

* Shutdown signal from `AppHandle`.

* Internal error conditions (e.g., persistent network failure might influence state, but must not crash core).

### **Daemon::run() Behavior**

Conceptually, `run()` performs:

1. **Set initial state** → `Starting`.

2. **Spawn loops**:

   * `spawn_resource_monitor_loop(...)`

   * `spawn_scheduler_loop(...)`

   * `spawn_network_sync_loop(...)`

   * `spawn_telemetry_loop(...)`

3. **Transition to `Running`**, and record time of startup.

4. **Wait for shutdown condition**:

   * Await on a shutdown `Notify` or channel signaled by `request_shutdown()`.

   * Possibly also react to fatal internal errors by transitioning to `Draining`.

5. **On shutdown**:

   * Transition to `Draining`.

   * Instruct scheduler to stop dispatching new tasks.

   * Instruct container manager to gracefully stop or checkpoint running containers.

   * Notify all loops to exit.

   * Await JoinHandles with a timeout.

   * Transition to `Stopped`.

   * Persist daemon state (via `StorageBackend`) if configured.

Codex must ensure `run()` **never returns** while loops are still running.

### **Shutdown Signaling**

`AppHandle::run()` is responsible for handling OS signals and calling `daemon.request_shutdown()` exactly once per shutdown event.

`request_shutdown()` must:

* Set a shutdown flag visible to all loops.

* Notify all waiting loops (via `Notify` or broadcast channel).

* Be idempotent: multiple calls have no effect beyond the first.

Loops must:

* Periodically check the shutdown signal (at least once per iteration).

* Respect the shutdown signal and exit within a bounded time window (5–10 seconds by default).

---

## **2\. Scheduler**

The scheduler is implemented in `core/controller/scheduler.rs`.

### **Responsibilities**

The `Scheduler` is responsible for:

* Selecting tasks from the task queue (`TaskQueue`).

* Ensuring tasks respect the **ResourceBudget** computed from current system conditions.

* Implementing fairness and anti-starvation policies.

* Respecting **critical sections**, **checkpointing constraints**, and **runtime priorities**.

* Emitting ordered lists of tasks to run, which are then passed to `ContainerManager` for execution.

The scheduler **does not** execute tasks itself; it merely decides **what** should run and **when**.

### **Scheduler Loop**

The scheduler logic runs in its own async loop, spawned by `Daemon`.

Loop behavior (conceptual):

1. Wait for either:

   * A timer (e.g., scheduler tick interval).

   * A notification that:

     * New tasks were admitted.

     * Resources changed significantly.

     * A task completed or failed.

2. On wake-up:

   * Check shutdown signal; if set, exit loop.

   * Read the latest `ResourceSnapshot` and `ResourceBudget` from `ResourceManager`.

   * Ask `TaskManager` for a batch of **ready** tasks.

   * Apply filtering and scoring to select which tasks to dispatch.

   * For each selected task:

     * Construct or request a `ContainerSpec`.

     * Ask `ContainerManager` to create and start a container.

     * Update task lifecycle state to `Running`.

3. Sleep until next event.

The scheduler loop must never block on long I/O or network calls; it must be purely in terms of:

* In-memory operations

* Trait calls into `ContainerManager` and `TaskManager`

* Short, bounded interactions with `ResourceManager`

### **Scheduling Algorithm (Detailed)**

Given:

* A set of **candidate tasks** from `TaskQueue`.

* The current `ResourceSnapshot`.

* A derived `ResourceBudget`.

The scheduler performs:

1. **Pre-filtering**

   * Exclude tasks whose `ResourceRequest` cannot fit into current `ResourceBudget` even alone.

   * Exclude tasks that are in a state that prevents scheduling (e.g., already running, paused within a critical section where resumption is blocked).

2. **Constraint application**

   * Respect **Paused** state:

     * If daemon is `Paused`, do not schedule new tasks at all.

   * Respect **Degraded** state:

     * When `Degraded`, restrict scheduling to minimal or high-priority tasks only (implementation-specific, but must be deterministic).

   * Respect **critical sections**:

     * If a task is about to enter a critical section, ensure resource headroom exists so that it is unlikely to be preempted within that section.

3. **Scoring**  
    For each remaining candidate, compute a score based on:

   * Task priority (`TaskMetadata.priority`).

   * Estimated remaining work (`estimated_work_units` minus completed work).

   * Age in queue (to prevent starvation).

   * Resource “fit” (tasks that pack well within remaining budget may get a bonus).

   * Recent failures or retries (may adjust priority).

4. **Sorting and selection**

   * Sort candidates by descending score.

   * Walk the sorted list and, for each task, check if **remaining** budget can accommodate it.

   * Add it to the dispatch set if so, and subtract its resource cost from remaining budget.

5. **Dispatch**  
    For each selected task:

   * Build `ContainerSpec` (or ask `TaskExecutor` to do so).

   * Invoke `ContainerManager` to create and start the container.

   * Update task lifecycle to `Running`.

   * Optionally emit a progress event (task started).

If no tasks can be scheduled, the scheduler loop simply waits for the next wake-up without error.

### **Interaction with Critical Sections & Paging**

The scheduler must respect rules defined in **Task Ordering, Critical Sections, and Paging Constraints**:

* A task in a **critical section**:

  * Must not be reordered relative to its own dependent tasks.

  * Must not be paged out or checkpointed mid-section.

  * Must not be subject to arbitrary preemption by scheduler-induced context switches.

* When **paging** is required:

  * The `CheckpointManager` and `Pager` take precedence over scheduler decisions.

  * Scheduler may not dispatch new tasks that would violate memory constraints while paging is in progress.

Codex must ensure the scheduler exposes hooks to consult lifecycle state and critical-section flags before making dispatch decisions.

---

## **3\. State Tracking**

State tracking lives in `core/controller/state.rs`.

### **Responsibilities**

This module provides the **in-memory representation** of:

* Current `DaemonState`.

* Counts and sets of:

  * Running tasks

  * Pending tasks

  * Completed / failed tasks (possibly with limited history).

* Recent failures and error patterns for diagnostics.

* High-level health indicators used by telemetry and, optionally, by app-level supervision.

### **Design Requirements**

* All state must be accessible via well-defined methods:

  * `get_daemon_state()`, `set_daemon_state(...)`

  * `task_started(task_id)`, `task_completed(task_id)`, etc.

* State modifications must be thread-safe for access across multiple loops:

  * Use `Arc<RwLock<ControllerState>>` or similar.

* State reads should be **fast** and lock scopes **small** (no long-held locks across await points).

### **Persistence Boundary**

`state.rs` manages **in-memory** view.  
 Any persistence of daemon state to disk under `dbcn_root/state/` is orchestrated by:

* `Daemon` at startup/shutdown, which calls into:

  * `StorageBackend` via an adapter module (e.g., `core/state_persistence.rs`, if added).

Codex should **not** serialize arbitrary Rust structs directly as the on-disk format unless explicitly specified; on-disk format should be a well-defined schema (JSON/TOML/etc.) to allow evolution.

---

## **4\. Telemetry**

Telemetry logic lives in `core/controller/telemetry.rs`.

### **Responsibilities**

The telemetry component is responsible for:

* Collecting periodic metrics from:

  * `ResourceManager` (resource snapshots, budgets).

  * `TaskManager` (queue length, throughput, failure counts).

  * `ContainerManager` (container counts, average runtimes).

* Aggregating this data into a `ControllerTelemetry` struct.

* Sending this telemetry:

  * To `app::telemetry` for local logging or diagnostics, **and/or**

  * To the server via `NetworkBridge` (if configured), consistent with privacy policies.

### **Telemetry Loop**

The telemetry loop is its own async task, spawned by `Daemon`.

Conceptual behavior:

1. Wait for a telemetry interval (configured via `TelemetryConfig.interval_sec`).

2. On wake-up:

   * Check shutdown; if set, exit.

   * Collect a fresh `ResourceSnapshot` from `ResourceManager`.

   * Query `TaskManager` for:

     * Number of pending tasks

     * Running tasks

     * Completed/failed counters (since last report).

   * Query `ContainerManager` for:

     * Active container count

     * Recent exit statuses / failure reasons.

   * Build a `ControllerTelemetry` snapshot.

   * Send to:

     * Local logging (if `log_resource_snapshots` is enabled), and/or

     * Foreign layer (if telemetry-to-server is enabled in config).

3. Repeat until shutdown.

### **Telemetry and State**

Telemetry must:

* **Never block** the daemon’s critical decisions.

* Tolerate failures (e.g., failure to send telemetry must not crash the daemon).

* Use bounded logs to avoid flooding.

Codex must keep telemetry logic **isolated**:

* No scheduling or resource-governance decisions are made in telemetry.

* Telemetry only **observes** and reports existing state.

# Resource Governance & Adaptive Limits

# **Resource Governance & Adaptive Limits**

*(Codex-Oriented Specification)*

The host must remain *invisible* to the user, especially under foreground activity, thermal stress, limited memory, or degraded system conditions. This is enforced via a globally consistent, multi-source governance model called **DAR-B** (Dynamic Adaptive Resource Budgeting).

DAR-B dynamically computes how much CPU, memory, IO, and thermals the daemon is allowed to use **at each sampling interval**, producing a **ResourceBudget** that constrains all scheduling and container execution decisions.

All logic lives under:

* `core/resource/`


Platform-specific sampling is provided by:

* `local/platform/*`  
    
  ---

  ## **1\. Inputs (Resource Sampling)**

Every sampling interval, the daemon obtains a `ResourceSnapshot` via:

* `PlatformResourceProvider::cpu_usage_percent()`  
* `PlatformResourceProvider::memory_used_bytes()`  
* `PlatformResourceProvider::memory_total_bytes()`  
* `PlatformResourceProvider::io_activity_score()`  
* `PlatformResourceProvider::temperature_celsius()`  
* `PlatformResourceProvider::battery_level_percent()`  
* `PlatformResourceProvider::user_active()`


Codex must ensure:

* Each provider call completes in \< 30ms.

* Missing metrics return `None` or `ResourceError::Unsupported`.

* No metric failures crash the daemon; all fallible operations return `Result`.

  ---

  ## **2\. Adaptive Resource Budgeting (DAR-B)**

DAR-B converts real-time metrics \+ config into a derived **ResourceBudget**:

* `struct ResourceBudget {`  
*     `max_cpu_for_daemon: f32,`  
*     `max_memory_for_daemon: u64,`  
*     `max_io_for_daemon: u64,`  
*     `throttled: bool,`  
* `}`


  ### **Step 1 — Establish Baseline Limits**

Draw from `ResourceConfig`:

* `cpu_cap_percent`

* `memory_cap_mb`

* `io_cap_mb_per_sec`

* `thermal_limit_celsius`

* `burst_threshold_percent`

* `pause_on_user_activity`

Codex must implement defaults exactly as documented.

### **Step 2 — Adjust Based on Real Conditions**

Rules for adjustment:

1. **High CPU load**

   * If `cpu_usage_percent > cpu_cap_percent`, reduce CPU budget.

2. **Memory pressure**

   * If `memory_used_bytes` approaches `memory_total_bytes - memory_cap_mb`, reduce memory budget.

3. **IO contention**

   * If `io_activity_score > burst_threshold_percent`, throttle IO budget.

4. **Thermal ceiling**

   * If `temperature_celsius >= thermal_limit_celsius`:

     * Set `max_cpu_for_daemon = 0`.

     * Set `throttled = true`.

     * Enter `Degraded` state.

5. **User activity**

   * If `pause_on_user_activity = true` and `user_active = true`, daemon enters `Paused`.

   ### **Step 3 — Container Throttling Rules**

When `Degraded` or `Paused`:

* No new tasks scheduled.

* `ContainerManager` must:

  * Apply OS-level throttling (cgroups, job objects, etc.).

  * Checkpoint tasks if memory is needed back.

  * Gracefully suspend or pause running containers (where supported).

  ### **Step 4 — Pausing the Daemon**

Conditions for entering **Paused**:

* User active (optional heuristic).

* CPU usage spike \> `burst_threshold_percent` within \< 100 ms.

* IO latency spike (platform-specific).

* Memory free \< threshold.

Paused state effects:

* Scheduling loop stops dispatching tasks.

* Running tasks may be checkpointed \+ paged out.

* All loops continue running, but at reduced cadence.

  ---

  ## **3\. Thermal Protection Logic**

If `temperature_celsius` exceeds config limit:

* Enter `Degraded`.

* Stop scheduling immediately.

* Throttle or halt containers.

* Prefer checkpointing so tasks can resume after cooldown.

* Exit `Degraded` only when temperature returns to safe range \+ hysteresis threshold (e.g., 5°C below limit).

Codex must implement hysteresis to avoid state thrashing.

---

## **4\. Burst Detection Heuristics**

Triggers for `Paused`:

* CPU spike:  
   `cpu_usage_percent(t0 + Δt) - cpu_usage_percent(t0) >= burst_threshold_percent`

* IO spike: sudden jump in `io_activity_score`.

* Memory spike:  
   `memory_used_bytes` increases sharply in short interval.

Codex must treat burst detection as an **OR-condition** with user activity.

# Task Admission & Lifecycle

# **Task Admission & Lifecycle**

*(Codex-Oriented Specification)*

All task lifecycle logic lives under:

1. `core/task/`  
   

This includes:

* Task metadata

* Task queue

* Lifecycle management

* Execution pipeline

* Serialization

* Checkpoint integration

Codex must generate these modules exactly as structured.

---

## **Overview of Task Pipeline**

1. Tasks fetched from server arrive as `TaskEnvelope`.

2. `TaskAdmission` verifies:

   * Signature / integrity

   * Metadata validity

   * Resource request sanity

   * Template compatibility

3. Accepted tasks enter `TaskQueue` with state `Pending`.

4. Scheduler transitions tasks `Pending → Ready → Running`.

5. Execution pipeline handles container launch.

6. Tasks transition into:

   * `Checkpointed`

   * `Succeeded`

   * `Failed`

   * `Aborted`

7. Lifecycle manager ensures correctness of transitions.

Codex must enforce **no spontaneous transitions**; only lifecycle code may modify task state.

---

# **Task Ordering, Critical Sections & Paging**

*(Rewritten for precision)*

Critical sections ensure correctness when tasks must perform atomic sequences.

### **Critical Section Rules**

* While in a critical section:

  * **No paging** allowed.

  * **No interruption** allowed except shutdown.

  * **No scheduler reordering** allowed relative to the task’s execution segment.

  * Scheduler must **freeze** the task’s ordering until exit.

Critical section operations are managed by lifecycle:

2. `fn enter_critical_section(task_id);`  
3. `fn exit_critical_section(task_id);`  
   

   ### **Preemption Rules**

* Outside critical sections, tasks may be preempted via:

  * Checkpoint

  * Paging

  * Suspension

  * Thermal throttling

  * Paused state

* Inside critical sections, preemption is **forbidden** except:

  * Forceful shutdown (hard limit, e.g., OS is shutting down).

  * Fatal container error.

Codex must implement checks that prevent accidental checkpoint creation or paging during critical sections.

---

# **Paging Constraints**

Paging moves large task state to disk when memory is constrained.

Paging may occur **only if all conditions below are true**:

* Task is **not** in a critical section.

* Task is **not** entering or exiting a critical section.

* Container is in a safe suspendable state.

* A recent checkpoint exists or can be created.

Paging must **not** occur during:

* Critical sections

* Sandbox initialization

* Container teardown

* Result serialization

* Task finalization

* Periods where partial outputs are being committed

Codex must enforce these via function-level guards.

---

# **Resuming After Paging**

Paging logic must:

1. Restore checkpoint from `Pager`.

2. Rehydrate the task’s **skeleton container**.

3. Reconstruct runtime state inside container.

4. Resume execution immediately after the last safe checkpoint.

5. Re-enter the correct scheduler slot:

   * Ahead of tasks waiting on its output.

   * Ahead of lower-priority tasks.

   * With reactivated critical section guard if applicable.

This ensures tasks behave deterministically across paging events.

---

# **1\. Task Admission**

`TaskAdmission` lives inside:

4. `core/task/metadata.rs`  
5. `core/task/queue.rs`  
6. `core/task/lifecycle.rs`  
   

A task is admitted ONLY if:

* Envelope signature validates (`SecurityProvider::verify`).

* `payload_hash` matches computed hash.

* Template requirement matches available templates.

* Resource request is within sane bounds:

  * CPU \<= 8 cores

  * Memory \<= configured cap

  * IO \<= configured cap

* Metadata version is supported.

Tasks failing admission → dropped with explicit log.

Admission must not panic.

---

# **2\. Task Queue**

`TaskQueue` is an in-memory queue with:

* `enqueue(task)`

* `dequeue_ready(max)`

* `requeue(task)`

* `len()`

Queue ordering inputs:

* Priority

* Age

* Previous failures

* GPU/IO demands

* Template match cost

* Scheduler scoring

Codex must ensure queue supports:

* Fairness

* Stable ordering

* Predictable pop semantics

* O(1) enqueue and O(log N) dequeue where possible

  ---

  # **3\. Task Lifecycle States**

The following states exist:

* `Pending`

* `Ready`

* `Running`

* `Checkpointed`

* `Succeeded`

* `Failed`

* `Aborted`

Valid transitions (Codex must enforce):

7. `Pending → Ready`  
8. `Ready → Running`  
9. `Running → Checkpointed`  
10. `Running → Succeeded`  
11. `Running → Failed`  
12. `Checkpointed → Ready`  
13. `Any → Aborted (only during shutdown or fatal error)`  
    

Invalid transitions must return errors.

---

# **4\. Execution Pipeline**

Execution logic resides in:

14. `core/task/executor.rs`  
    

Responsibilities:

1. Build `ContainerSpec`.

2. Request container creation via `ContainerManager`.

3. Start container and await completion.

4. Monitor progress \+ collect stdout/stderr.

5. Serialize and store results via `StorageBackend`.

6. Submit results to server via `NetworkBridge`.

7. Update lifecycle state.

Codex must ensure:

* Executor never accesses OS directly.

* All blocking operations are async.

* Errors propagate through `TaskExecutionError`.

# Checkpoint Manager

# **Checkpoint Manager**

*(Codex-Oriented Specification)*

Located at:

* `core/task/checkpoint.rs`


Used by scheduler, lifecycle, container manager, and pager.

---

## **Responsibilities**

### **1\. Create Checkpoints**

Serialize:

* VM or bytecode stack

* Execution registers

* Skeleton container metadata

* Local heaps

* Partial outputs

* Task-local persistent state

* Incremental hash (for progress verification)

  ### **2\. Store Checkpoints**

Use:

* `Pager::page_out(key, data)`  
    
* Chunk & compress if needed

* Compute digest using:

  * `IntegrityChecker::hash`  
    

    ### **3\. Restore Checkpoints**

Use:

* `Pager::page_in(key)`


Then:

* Rehydrate skeleton container

* Restore memory image

* Restore execution state

* Restore metadata, counters, critical section flags

  ### **4\. Validate Checkpoints**

* Recompute digest

* Ensure metadata consistency

* Verify signatures (optional)

* Reject partial or corrupted checkpoints

  ### **5\. Provide Checkpoint Metadata**

Expose information to lifecycle:

* Last checkpoint number

* Complete vs partial

* Digest

* Resume point offset

* Whether task is safe to resume

Codex must treat checkpoint manager as the *only* allowed mechanism for task state persistence.

---

## **Checkpoint File Format**

Codex must generate a file format consistent with:

* `struct CheckpointBundle {`  
  *     `version: u32,`  
  *     `task_id: String,`  
  *   
  *     `created_at: u64,`  
  *   
  *     `memory_image: Vec<u8>,`  
  *     `execution_state: Vec<u8>,`  
  *     `local_heap: Vec<u8>,`  
  *     `metadata: Vec<u8>,`  
  *   
  *     `incremental_hash: Vec<u8>,`  
  *     `digest: Vec<u8>,`  
  * `}`  
    

This must be serializable and round-trippable.

---

## **Scheduling Constraints (Unified)**

Codex must hard-enforce the following:

* Checkpoints cannot be written inside critical sections.

* Checkpoints must be written:

  * Before paging

  * Before shutdown

  * When entering `Degraded`

  * Immediately after leaving `Paused`

  * Periodically during long tasks

These constraints influence the scheduler and lifecycle through explicit public APIs.

# Runtime Priorities

# **Runtime Priorities & Precedence Rules**

To avoid nondeterministic race conditions, Codex must enforce the following **global precedence rules**:

### **1\. Lifecycle Manager \> Scheduler (during critical sections)**

Lifecycle guards prevent scheduler from:

* Reordering

* Preempting

* Paging

* Checkpointing  
   inside critical sections.

### **2\. Scheduler \> TaskQueue ordering (in Degraded mode)**

If DaemonState \= `Degraded`:

* Scheduler may bypass default queue order.

* It may favor smallest or most urgent tasks.

* It may avoid memory-intensive tasks entirely.

### **3\. ResourceManager \> Scheduler (Paused/Degraded states)**

If system constraints demand halting execution:

* Scheduler must not dispatch new tasks.

* Running tasks may be checkpointed or throttled.

### **4\. CheckpointManager \> ContainerManager (when paging is needed)**

Paging requires:

* Create checkpoint

* Page out state

* Rehydrate later

Container manager must yield to checkpoint manager requests.

### **5\. Shutdown \> All**

Shutdown overrides all subsystems:

* Loops exit early.

* Scheduler halts dispatches.

* Containers terminate or checkpoint.

* No subsystem may ignore the shutdown flag.

### **Bounded Termination Requirement**

Codex must ensure:

* All loops exit within 5–10 seconds.

* All containers stop gracefully then forcefully after timeout.

* No async task remains alive after `Daemon::run()` returns.

# Container Architecture

# **Container Architecture**

*(Codex-Oriented Specification)*

The container subsystem isolates remote tasks from the user's environment.  
 It guarantees:

* Security & sandboxing

* Deterministic execution

* Safe paging & checkpointing

* Cross-platform adaptability

* Low memory footprint

* Minimal system disturbance

The subsystem lives under:

* `core/container/`  
*     `container.rs`  
*     `image.rs`  
*     `hooks.rs`  
*     `sandbox.rs`  
*     `isolation.rs`


Codex must generate container code that is:

* **Abstraction-first** — core defines container logic conceptually; local modules provide OS-specific implementations.

* **Portable** — works on Windows, macOS, Linux.

* **Resource-bounded** — respects `ContainerSpec` limits.

* **Pageable** — integrates with pager & checkpoint manager.

* **Deterministic** — stable state transitions.

Container logic **never** calls OS APIs directly.  
 OS-level operations always go through `local/*` modules.

---

# **1\. Container System Overview**

The DBCN host uses a **three-layer container model**:

* `Template Container  (read-only image)`  
*         `↓`  
* `Skeleton Container  (serialized lightweight state)`  
*         `↓`  
* `Runtime Container Instance  (live execution environment)`


Each layer has distinct responsibilities.

---

# **2\. Template Container**

*(Static, read-only base image)*

### **Purpose**

The template container supplies:

* Runtime (WASM VM, embedded interpreter, or minimal root filesystem)

* Standard libraries

* Common utilities

* Framework-level scaffolding

* Initial environment setup code

Template containers are:

* Stored under: `dbcn_root/containers/templates/`

* Validated via integrity hash \+ signature

* Cached across tasks

* Never modified at runtime

* OS-independent (host loads appropriate variant)

  ### **Codex Requirements**

Codex must generate:

* A template loader in `core/container/image.rs` that:

  * Uses `StorageBackend` to read template files

  * Uses `IntegrityChecker` to validate them

* Returns a `TemplateImage` struct containing:

   `struct TemplateImage {`  
*     `id: String,`  
*     `hash: Vec<u8>,`  
*     `raw_bytes: Vec<u8>,`  
*     `metadata: TemplateMetadata,`  
* `}`  
  *   
* Logic for selecting the correct template based on:

  * `task.metadata.required_template`

  * `ContainerConfig.template_requirement`

If no matching template exists → task fails immediately with a clear error.

---

# **3\. Skeleton Container**

*(Lightweight, pageable execution context)*

### **Purpose**

A Skeleton Container represents the **minimal execution state** needed to resume a task:

* Execution metadata

* Environment variables

* Task-specific bytecode segments

* VM or interpreter pre-initialization state

* Minimal control-flow state

It is designed to be:

* **Small** — ideally under a few KB to low MB

* **Serializable**

* **Quick to rehydrate**

* **Fully pageable** with zero OS-specific logic in the core

  ### **Skeleton Container Lifecycle**

1. **Created** when task is admitted or prepared

2. **Populated** with task bytecode / metadata

3. **Serialized** via `task/serialization.rs`

4. **Paged out** through `Pager`

5. **Restored** when task resumes

6. **Merged** with template container to create runtime instance

Skeletons are stored under:

* `dbcn_root/containers/skeletons/`  
*     `skel_<task_id>.bin`


  ### **Codex Requirements**

Codex must generate:

* `SkeletonContainer` struct with fields:

   `struct SkeletonContainer {`  
*     `task_id: String,`  
*     `env: HashMap<String, String>,`  
*     `bytecode: Vec<u8>,`  
*     `metadata: Vec<u8>,`  
*     `initial_state: Vec<u8>,`  
* `}`  
*   
* Serialization & deserialization functions

* Integration with CheckpointManager

* A function:

* `fn merge_with_template(`  
*     `&self,`  
*     `template: &TemplateImage`  
* `) -> Result<RuntimeContainerSpec, ContainerError>;`


Skeleton containers must be **OS-agnostic**.

---

# **4\. Runtime Container Instance**

*(Live execution layer)*

The Runtime Container Instance is the **actual running container** created when the scheduler dispatches a task.

It combines:

* `TemplateImage` (read-only)

* `SkeletonContainer` (rehydrated)

* Live execution state

* Memory allocations

* File descriptors or pipes

* Execution sandbox

* Resource control (CPU, memory, IO)

It is analogous to:

* A WASM runtime instance

* A microVM

* A restricted process with isolated filesystem

* A sandboxed script interpreter

  ### **Key Responsibilities**

* Create a **working directory** under:

   `dbcn_root/containers/runtime/<task_id>/`  
*   
* Apply sandbox & isolation settings

* Apply OS-level resource limits

* Execute guest code or VM runtime

* Stream stdout/stderr to executor

* Expose lifecycle events:

  * Starting

  * Running

  * Pausing

  * Checkpointing

  * Resuming

  * Stopping

  * Destroying

  ### **Resource Limiting**

The Runtime Container Instance must enforce:

* CPU quotas

* Memory limits

* IO read/write bandwidth

* Optional GPU toggle

Codex should generate trait-based implementations so local/platform handles OS details (cgroups, Job Objects, etc.)

---

# **5\. Paging Integration**

*(The container must be pageable via skeleton \+ checkpoint)*

Paging allows the daemon to temporarily unload a task’s working set under:

* Memory pressure

* Paused state

* Degraded state

* Resource oversubscription

  ### **Paging Mechanism**

The container must support:

1. **Suspend**

   * Stop executing

   * Reach a checkpoint boundary (unless impossible)

2. **Checkpoint**

   * Use CheckpointManager to save:

     * VM state

     * Registers

     * Heap

     * Local variables

     * Partial outputs

3. **Page Out Skeleton**

   * Serialize skeleton and checkpoint

   * Store via `Pager::page_out`

4. **Destroy Runtime Instance**

   * Release all OS resources

5. **Page In Skeleton**

   * Load via `Pager::page_in`

6. **Rehydrate**

   * Merge template \+ skeleton

   * Restore checkpoint

   * Resume execution

   ### **Paging Safety Rules**

Paging may **only** occur when:

* Task is NOT in a critical section

* Container is in a suspendable phase

* Checkpoint creation is allowed

* OS-level suspension is possible

Codex must enforce these guards explicitly.

---

# **6\. Container Manager**

*(Master controller for container lifecycle)*

Located in:

* `core/container/container.rs`


  ### **Responsibilities**

* Create runtime containers

* Start and monitor container processes

* Stop \+ destroy containers

* Enforce `ContainerSpec` limits

* Interface with:

  * Template loader

  * Skeleton loader

  * CheckpointManager

  * Pager

  * Sandbox layer

  * Isolation layer

* Provide container statistics:

  * CPU usage

  * Memory usage

  * Exit codes

  * IO usage

  ### **Required API**

Codex must generate:

* `#[async_trait]`  
* `pub trait ContainerManager: Send + Sync {`  
*     `async fn create(&self, spec: &ContainerSpec)`  
*         `-> Result<ContainerHandle, ContainerError>;`  
*   
*     `async fn start(&self, handle: &ContainerHandle)`  
*         `-> Result<(), ContainerError>;`  
*   
*     `async fn wait(&self, handle: &ContainerHandle)`  
*         `-> Result<ContainerExitStatus, ContainerError>;`  
*   
*     `async fn stop(&self, handle: &ContainerHandle)`  
*         `-> Result<(), ContainerError>;`  
*   
*     `async fn destroy(&self, handle: ContainerHandle)`  
*         `-> Result<(), ContainerError>;`  
* `}`


  ### **ContainerSpec (redefined for clarity)**

* `struct ContainerSpec {`  
*     `task_id: String,`  
*     `image_ref: String,`  
*     `cpu_limit_cores: f32,`  
*     `memory_limit_bytes: u64,`  
*     `io_limit_bytes_per_sec: Option<u64>,`  
*     `env: HashMap<String, String>,`  
*     `working_dir: String,`  
*     `mounts: Vec<VolumeMount>,`  
*     `enable_networking: bool,`  
*     `enable_gpu: bool,`  
*     `sandbox_enforce: bool,`  
* `}`  
    
  ---

  # **7\. Image Management**

*(Template loading & verification)*

Located in:

* `core/container/image.rs`


Codex must generate:

* Loading functions that retrieve template bytes from `StorageBackend`.

* Verification logic using:

   `IntegrityChecker::verify_hash`  
* `SecurityProvider::verify (optional signature)`  
*   
* Metadata extraction

* A registry mapping template requirement → template image

* Clear errors when template is missing or corrupted

  ---

  # **8\. Sandbox Layer**

*(User-invisible security boundary)*

Located in:

* `core/container/sandbox.rs`


Sandboxing provides:

* Syscall filtering

* Capability control

* Filesystem namespace separation

* Restricted networking

* Optional whitelists for safe operations

  ### **Sandbox Policy (Codex must enforce)**

* All containers run **non-root**.

* Networking is **disabled** unless `enable_networking = true`.

* File access limited to the working directory \+ specified mounts.

* Syscalls restricted to a whitelisted set (platform-dependent).

* No host inter-process communication.

* No access to system-level resources (GPU only when explicitly requested).

* Logging from inside container must not escape sandbox.

The sandbox layer does not enforce resource budgets — that is handled by the isolation layer.

---

# **9\. Isolation Layer**

*(OS-level controls: cgroups, Job Objects, namespaces)*

Located in:

* `core/container/isolation.rs`


Isolation ensures:

* CPU quotas

* Memory caps

* IO throttling

* Process-level containment

* Safe cleanup on exit

  ### **Codex must generate an isolation trait:**

* `#[async_trait]`  
* `pub trait ContainerIsolation: Send + Sync {`  
*     `async fn apply(&self, handle: &ContainerHandle, spec: &ContainerSpec)`  
*         `-> Result<(), IsolationError>;`  
*   
*     `async fn remove(&self, handle: &ContainerHandle)`  
*         `-> Result<(), IsolationError>;`  
* `}`


Then:

* `local/platform/linux` implements it using cgroups

* `local/platform/windows` implements it with Job Objects

* `local/platform/macos` uses sandbox-exec or equivalent

Codex must keep these implementations in `local`, not `core`.

---

# **Container Execution Lifecycle**

*(Unified End-to-End Sequence)*

1. **Scheduler selects task**

2. `ContainerManager::create()`

   * Load template

   * Load skeleton

   * Merge into runtime instance

3. **Apply sandbox**

4. **Apply isolation limits**

5. **Start container**

6. **Monitor execution \+ progress**

7. **On memory or thermal pressure → checkpoint \+ page out**

8. **On completion → collect results**

9. **Submit results to server**

10. **Destroy container**

Codex must generate container logic with these exact phases.

---

# **Failure Modes & Recovery**

Codex must include explicit handling for:

### **1\. Template missing**

→ Task fails with `TemplateUnavailable`.

### **2\. Integrity failure**

→ Task rejected immediately; log and abort.

### **3\. Container creation failure**

→ Requeue task once (or configurable), otherwise fail.

### **4\. Isolation failure**

→ Stop container, fail task.

### **5\. Sandbox setup failure**

→ Fail task; never run unsafe container.

### **6\. Checkpoint or paging failure**

→ Fail task unless failure happens outside critical section, where retry is allowed.

### **7\. Unexpected exit code**

→ Mark task `Failed` with container logs saved under `tasks/results/`.

### **8\. Timeout**

→ ContainerManager forcibly kills container, possibly after checkpoint if safe.

# Module-Specific Contracts

### **Module Contracts: core/controller**

**Files:**

* `core/controller/daemon.rs`

* `core/controller/scheduler.rs`

* `core/controller/state.rs`

* `core/controller/telemetry.rs`

#### **daemon.rs**

Required elements:

* `struct Daemon`

  * Holds references to:

    * `ResourceManager`

    * `TaskManager`

    * `ContainerManager`

    * `NetworkBridge`

    * `SecurityProvider`

  * Tracks:

    * `DaemonState`

    * shutdown notifications

* Methods:

  * `fn new(deps...) -> Result<Daemon, DaemonError>`

  * `async fn run(&mut self) -> Result<(), DaemonError>`

  * `fn request_shutdown(&self)`  
     Sets a shutdown flag and notifies loops.

Implementation behavior:

* `run`:

  * spawns:

    * resource monitor loop

    * scheduler loop

    * telemetry loop

    * network sync loop (if enabled)

  * awaits shutdown condition

  * coordinates graceful shutdown

#### **scheduler.rs**

Required elements:

* `struct Scheduler`

* `impl Scheduler` with:

  * `fn new() -> Scheduler`

  * `fn select_tasks(&self, candidates: &[Task], snapshot: &ResourceSnapshot, budget: &ResourceBudget) -> Vec<Task>`

`ResourceBudget` is a struct derived from `ResourceSnapshot` and configured limits.

Behavior:

* Filters tasks that cannot fit into current budget.

* Scores tasks based on priority, estimated work, and safety.

* Returns an ordered list of tasks to run.

#### **state.rs**

* Holds in-memory state for:

  * current DaemonState

  * counts of running/queued tasks

  * recent failures

#### **telemetry.rs**

* Exposes:

  * `struct ControllerTelemetry`

  * `async fn run_loop(&self)`  
     Periodically collects metrics from `ResourceManager`, `TaskManager`, and `ContainerManager` and reports them to `app::telemetry`.

---

### **Module Contracts: core/resource**

**Files:**

* `core/resource/mod.rs`

* `core/resource/cpu_tracker.rs`

* `core/resource/memory_manager.rs`

* `core/resource/io_monitor.rs`

* `core/resource/power_estimator.rs`

#### **ResourceManager**

Methods:

* `fn new(provider: Arc<dyn PlatformResourceProvider>) -> ResourceManager`

* `async fn sample(&self) -> Result<ResourceSnapshot, ResourceError>`

* `fn derive_budget(&self, snapshot: &ResourceSnapshot, config: &ResourceConfig) -> ResourceBudget`

`ResourceBudget` fields:

* `max_cpu_for_daemon: f32`

* `max_memory_for_daemon: u64`

* `max_io_for_daemon: u64`

* `throttled: bool` (true if system is in Degraded or Paused state)

Each submodule (`cpu_tracker.rs`, `io_monitor.rs`, etc.) provides functions that call into `PlatformResourceProvider` and compute derived values.

---

### **Module Contracts: core/task**

**Files:**

* `core/task/metadata.rs`

* `core/task/queue.rs`

* `core/task/lifecycle.rs`

* `core/task/executor.rs`

* `core/task/serialization.rs`

#### **metadata.rs**

* Defines `TaskMetadata`, `TaskKind`.

#### **queue.rs**

* Provides `TaskQueue` with methods:

  * `fn new() -> TaskQueue`

  * `fn enqueue(&mut self, task: Task)`

  * `fn dequeue_ready(&mut self, max: usize) -> Vec<Task>`

  * `fn requeue(&mut self, task: Task)`

  * `fn len(&self) -> usize`

#### **lifecycle.rs**

* Defines transitions between TaskStates.

* Provides:

  * `fn on_started(&mut self, task_id: TaskId)`

  * `fn on_completed(&mut self, task_id: TaskId, result: TaskResult)`

  * `fn on_failed(&mut self, task_id: TaskId, error: &str)`

#### **executor.rs**

* Provides:

  * `async fn execute_task(&self, task: Task) -> Result<TaskResult, TaskExecutionError>`

* Behavior:

  * constructs `ContainerSpec`

  * asks `ContainerManager` to create and start container

  * waits for completion

  * collects outputs

---

### **Module Contracts: core/container**

**Files:**

* `core/container/container.rs`

* `core/container/hooks.rs`

* `core/container/image.rs`

* `core/container/isolation.rs`

* `core/container/sandbox.rs`

#### **container.rs**

Defines `ContainerManager` trait and its default implementation.

Methods:

* `async fn create(&self, spec: &ContainerSpec) -> Result<ContainerHandle, ContainerError>`

* `async fn start(&self, handle: &ContainerHandle) -> Result<(), ContainerError>`

* `async fn wait(&self, handle: &ContainerHandle) -> Result<ContainerExitStatus, ContainerError>`

* `async fn stop(&self, handle: &ContainerHandle) -> Result<(), ContainerError>`

* `async fn destroy(&self, handle: ContainerHandle) -> Result<(), ContainerError>`

A minimal implementation may back containers with OS processes.

#### **image.rs**

* Handles retrieving, storing, and verifying images using `StorageBackend` and `IntegrityChecker`.

#### **sandbox.rs / isolation.rs**

* Configure namespaces, privileges, and restrictions.

# Local Architecture

# **Local Architecture (Host System Layer)**

*(Codex-Oriented Specification)*

The `local/` layer is the host-side interface to the operating system. It performs **all** OS-specific operations on behalf of the daemon and exposes them through traits defined in `core/interface.rs`.

Local is responsible for:

* Filesystem and storage

* Paging

* Logging sinks

* Platform resource metrics

* Process-level isolation primitives (supporting containers)

Local **never**:

* Talks to the network

* Implements task scheduling

* Holds high-level daemon state

All cross-layer communication from `core` to OS goes through `local`.

### **Directory Structure**

Conceptual structure:

`local/`

`├── storage/      # StorageBackend implementation`

`├── paging/       # Pager implementation`

`├── logging/      # Log writer and rotation`

`└── platform/     # OS-specific metrics and isolation primitives`

    `├── unix.rs`

    `├── windows.rs`

    `└── macos.rs (optional/feature-gated)`

Codex must mirror this layout.

---

## **1\. Storage (local/storage)**

Implements `StorageBackend` using the host filesystem under `dbcn_root`.

### **Responsibilities**

* Provide file I/O abstraction for:

  * Task payloads

  * Task results

  * Checkpoints

  * Container templates

  * Skeleton containers

  * Daemon state

* Enforce directory layout invariants.

* Ensure **atomic writes** and safe concurrent access.

* Optionally integrate with `IntegrityChecker` for on-write verification.

### **Requirements for Codex**

Codex must generate a struct, e.g.:

`pub struct FileStorageBackend {`

    `root: PathBuf,`

    `integrity: Option<Arc<dyn IntegrityChecker>>,`

`}`

And implement `StorageBackend`:

* `read` → use `tokio::fs::read`

* `write` → use temp file \+ `rename` for atomicity

* `exists` → `tokio::fs::metadata`

* `delete` → `tokio::fs::remove_file`

* `create_dir_all` → ensure parent directories exist

**Invariants:**

* All filesystem paths are **derived** from `root_path` in `StorageConfig`; no absolute path injection from untrusted sources.

* No blocking `std::fs` calls inside async functions.

* Errors (permissions, missing files) are reported as `StorageError`, never via panic.

---

## **2\. Paging (local/paging)**

Implements the `Pager` trait using the filesystem for backing storage.

### **Responsibilities**

* Store large blobs (checkpoints, skeletons) under the configured paging directory.

* Provide `page_out`, `page_in`, and `evict` for arbitrary `key` identifiers.

* Optionally compress data before writing to disk.

* Enforce eviction policy when storage exceeds `max_temp_usage_mb`.

### **Codex Implementation Sketch**

Codex must generate something like:

`pub struct FilePager {`

    `base_dir: PathBuf,`

    `max_usage_bytes: u64,`

    `// internal tracking structures as needed`

`}`

`key` is mapped to a file path under:

`dbcn_root/tasks/checkpoints/chk_<key>.bin`

**Behavior:**

* `page_out(key, data)`

  * Ensure base directory exists.

  * Optionally compress `data`.

  * Write to a temp file, then rename to final path.

  * Update internal usage accounting.

* `page_in(key)`

  * Read checkpoint file into memory.

  * Optionally decompress.

  * Return bytes.

* `evict(key)`

  * Delete the corresponding file if it exists.

  * Update usage accounting.

**Invariants:**

* Paging must be **crash-safe**: partially written page-out must not be treated as valid.

* `evict` is idempotent.

* Failure to page out → scheduler/lifecycle receives a clear error and may fail or retry the task according to policy.

---

## **3\. Logging (local/logging)**

Local logging writes host daemon logs to the filesystem. It complements any stdout/console logs configured in `main`.

### **Responsibilities**

* Write logs to `dbcn_root/logs/`.

* Rotate logs based on size or date (implementation detail).

* Optionally provide structured log output (JSON/NDJSON).

* Integrate with `log` or `tracing` crate backends.

### **Codex Requirements**

Codex must generate:

* A logger initialization helper that:

  * Creates log directory if needed.

  * Configures logging framework with file sink (and optionally console).

  * Honors `GeneralConfig.log_level`.

**Constraints:**

* Logging must not panic on IO errors; instead, drop log entry or fallback to console with a `warn!`.

* Sensitive data (keys, raw payloads) must never be logged.

# Platform Abstraction

# **Platform Abstraction Layer**

*(local/platform)*

The platform abstraction layer implements OS-specific primitives behind a common API.

### **Structure**

`local/platform/`

`├── unix.rs`

`├── windows.rs`

`└── macos.rs   # optional, feature-gated`

Each module provides:

* Implementation of `PlatformResourceProvider`.

* Isolation primitives for containers (CPU/memory/IO limits, process control).

* OS-specific utilities (e.g., path normalization, battery/thermal sources).

---

## **Responsibilities**

### **1\. Implement PlatformResourceProvider**

Each platform module must implement:

`pub struct PlatformResourcesUnix { /* ... */ }`

`pub struct PlatformResourcesWindows { /* ... */ }`

`// macOS variant as needed`

as an implementation of `PlatformResourceProvider`:

`#[async_trait]`

`impl PlatformResourceProvider for PlatformResourcesUnix { /* ... */ }`

**Metrics:**

* CPU load

* Memory used / total

* IO activity

* Temperature

* Battery level

* User activity heuristic (if supported)

**Invariants:**

1. Sampling must be fast (\< 30ms).

2. Values must be **normalized**:

   * CPU: 0–100 total machine usage

   * IO: 0–100 activity score

   * Temperature: degrees Celsius

3. When metrics are not available:

   * Return `Ok(None)` or `Err(ResourceError::Unsupported)` as appropriate.

   * Never block or panic.

### **2\. Isolation and Resource Control Hooks**

Platform modules also provide helpers (for container isolation layer in `core/container/isolation.rs`), for example:

* Linux:

  * `create_cgroup_for_task`

  * `set_cpu_quota`

  * `set_memory_limit`

  * `set_io_limits`

* Windows:

  * Create Job Object and assign process to it

  * Set CPU and memory limits via Job APIs

  * IO limits as supported

Codex must ensure these functions live in `local/platform`, not in `core`.

# Storage Layout

# **Storage Layout**

*(Codex-Oriented, Must Match Exactly)*

The host daemon uses a strict directory layout under a single configurable root: **`dbcn_root`**. Codex must treat this layout as canonical and never deviate.

All paths are **relative** to `StorageConfig.root_path`.

### **Directory Tree**

`dbcn_root/`  
`├── config/              # Host configuration files`  
`├── logs/                # Rolling log files`  
`├── temp/                # Scratch storage for container operations`  
`├── tasks/`  
`│   ├── payloads/        # Raw task payloads`  
`│   ├── checkpoints/     # Serialized checkpoints`  
`│   ├── results/         # Completed task outputs`  
`│   └── metadata/        # Task metadata & transient tracking data`  
`├── containers/`  
`│   ├── templates/       # Template container images`  
`│   ├── skeletons/       # Serialized skeleton container states`  
`│   └── runtime/         # Working directories for active containers`  
`└── state/               # Persistent daemon state (e.g., node_id, last run info)`

Codex must generate `StorageConfig` such that:

* `root_path` is fully resolved (absolute path).

* All subpaths are derived from `root_path`.

* `app::bootstrap` ensures this entire directory structure exists at startup.

---

## **File Naming Conventions**

Codex must use these naming patterns:

* **Task payloads:**  
   `tasks/payloads/task_<task_id>.bin`

* **Checkpoints:**  
   `tasks/checkpoints/chk_<task_id>_<seq>.bin`

* **Results:**  
   `tasks/results/result_<task_id>.bin`

* **Task metadata:**  
   `tasks/metadata/meta_<task_id>.json` (or chosen format)

* **Container skeletons:**  
   `containers/skeletons/skel_<task_id>.bin`

* **Template containers:**  
   `containers/templates/tmpl_<hash>.img`

* **Daemon state:**  
   `state/daemon_state.json` (or similar)  
   `state/node_id` (plain text or small JSON)

* **Logs:**  
   `logs/dbcn_<YYYYMMDD>.log`

These exact patterns should be reflected in helper functions, e.g.:

`fn checkpoint_path(cfg: &StorageConfig, task_id: &str, seq: u64) -> PathBuf;`  
`fn skeleton_path(cfg: &StorageConfig, task_id: &str) -> PathBuf;`  
`fn payload_path(cfg: &StorageConfig, task_id: &str) -> PathBuf;`

---

## **Storage Backend Requirements (Reinforced)**

The `StorageBackend` implementation must:

1. Guarantee **atomic writes**:

   * Write to `*.tmp` → `fsync` (if available) → `rename` to final name.

2. Support safe concurrent access:

   * Handle concurrent reads and writes without data races at the filesystem level.

   * Use OS semantics \+ internal coordination if needed.

3. Support streaming for large payloads (optional extension):

   * Codex may add higher-level APIs that support incremental write/read.

4. Provide a `delete` primitive:

   * Used by Pager for eviction.

   * Used by maintenance tasks to clean old logs / results.

5. Respect `max_temp_usage_mb` from `StorageConfig`:

   * Pager and temp storage routines must enforce this cap by evicting old entries or failing with a clear error.

---

## **Directory Creation Semantics**

Codex must generate:

* A bootstrapping function (in `app::bootstrap` or `local/storage`) that:

Ensures all expected top-level directories exist on startup:

 `config/, logs/, temp/, tasks/{payloads,checkpoints,results,metadata}, containers/{templates,skeletons,runtime}, state/`

*   
  * Validates:

    * `root_path` exists or can be created

    * `root_path` is writable

    * `containers/templates/` exists and contains at least the required templates (as per `Config.template_requirement` validation)

If directory creation fails → config validation should return an error and the daemon must not start.

---

## **Interaction with Config**

The `StorageConfig` struct (defined in the Config section) must map directly onto the layout above:

`struct StorageConfig {`  
    `root_path: String,      // canonical absolute path`  
    `temp_path: String,`  
    `payload_path: String,`  
    `checkpoint_path: String,`  
    `results_path: String,`  
    `metadata_path: String,`  
    `template_path: String,`  
    `skeleton_path: String,`  
    `runtime_path: String,`  
    `max_temp_usage_mb: u64,`  
`}`

Codex must:

* Derive these paths from `root_path` if not explicitly set.

* Validate them in `app::config`:

  * Paths must be within or under `root_path` (no directory traversal).

  * They must be creatable and writable.

# Foreign Architecture

# **Foreign Architecture (Networking Layer)**

*(Codex-Oriented Specification)*

The `foreign/` layer is the **networking and protocol** layer of the host. It is responsible for all communication with DBCN servers (and, in the future, other peers if needed).

`foreign`:

* Maintains sessions and connections.

* Fetches new tasks.

* Sends results and progress.

* Performs retries and backoff.

* Serializes and deserializes protocol messages.

* Uses `security` for crypto operations.

`foreign` **never**:

* Directly accesses the host filesystem or OS-specific APIs.

* Reads system metrics.

* Manages resource limits or scheduling.

Those concerns belong to `local` and `core`.

### **Module Layout**

`foreign/`  
`├── net.rs        # Low-level HTTP/TCP client & backoff`  
`├── protocol.rs   # Serialize/deserialize protocol envelopes`  
`├── transport.rs  # High-level request/response helpers`  
`├── api.rs        # RPC-style API methods`  
`└── session.rs    # NetworkBridge implementation and session state`

Codex must mirror this or a very similar structure and keep responsibilities separated.

---

## **1\. Responsibilities**

The networking layer must:

1. Maintain a **persistent session** with the DBCN server, including:

   * Server base URL

   * Authentication tokens / node identity

   * Retry policies

   * Connectivity status

2. Provide implementations for `NetworkBridge` trait methods:

   * `fetch_tasks`

   * `submit_result`

   * `send_progress`

   * `heartbeat`

3. Implement **exponential backoff** and error classification:

   * Transient network errors → retry with backoff

   * Permanent protocol errors → log and return failure without infinite loops

4. Serialize / deserialize **Networking Protocol Objects** consistently with the spec in this document.

5. Use `SecurityProvider` to:

   * Sign outbound messages where required

   * Verify server signatures when present

---

## **2\. NetworkBridge Implementation (foreign/session.rs)**

`foreign/session.rs` must contain a concrete struct (e.g., `NetworkSession`) that implements `NetworkBridge`:

`pub struct NetworkSession {`  
    `config: NetworkConfig,`  
    `security: Arc<dyn SecurityProvider>,`  
    `client: HttpClient, // conceptual, may be reqwest or similar`  
    `// possibly: session tokens, node id, etc.`  
`}`

And an implementation:

`#[async_trait]`  
`impl NetworkBridge for NetworkSession {`  
    `async fn fetch_tasks(&self, max: usize) -> Result<Vec<TaskEnvelope>, NetworkError> { /* ... */ }`

    `async fn submit_result(&self, result: TaskResultEnvelope) -> Result<(), NetworkError> { /* ... */ }`

    `async fn send_progress(&self, progress: TaskProgressEnvelope) -> Result<(), NetworkError> { /* ... */ }`

    `async fn heartbeat(&self) -> Result<(), NetworkError> { /* ... */ }`  
`}`

### **Behavior Requirements**

* All methods must be **async** and non-blocking.

* All methods must respect **shutdown/cancellation** (e.g., by using `tokio::select!` with a shutdown signal where necessary).

* Errors must be logged and passed back as `NetworkError`, never via `panic!`.

---

## **3\. net.rs (Low-Level Networking)**

`foreign/net.rs` encapsulates the low-level HTTP/TCP client and retry/backoff logic.

### **Responsibilities**

* Construct the HTTP/TCP client instance with:

  * Base URL from `NetworkConfig.server_url`.

  * TLS settings (certs, verification, etc.).

  * Timeouts per request.

* Provide generic functions like:

`async fn send_request(`  
    `&self,`  
    `method: HttpMethod,`  
    `path: &str,`  
    `body: Option<Vec<u8>>`  
`) -> Result<Vec<u8>, NetworkError>;`

* Implement **exponential backoff** for transient failures based on `NetworkConfig.retry_backoff_ms` and `max_backoff_ms`.

### **Error Classification**

Codex must classify:

* Network timeouts → transient

* Connection refused → transient (with cap)

* HTTP 5xx → transient (retry)

* HTTP 4xx (other than 429\) → permanent (no retry)

* HTTP 429 → transient with backoff (respect server hints if present)

---

## **4\. protocol.rs (Serialization Layer)**

`foreign/protocol.rs` defines how protocol objects map to on-the-wire representation.

### **Responsibilities**

* Encode / decode:

  * `TaskEnvelope`

  * `TaskResultEnvelope`

  * `TaskProgressEnvelope`

* Choose and configure serialization format:

  * JSON or CBOR, as selected by config.

* Handle base64 encoding for binary fields when using JSON.

### **Codex Requirements**

Codex must generate functions like:

`fn serialize_task_envelope(env: &TaskEnvelope) -> Result<Vec<u8>, ProtocolError>;`  
`fn deserialize_task_envelope(data: &[u8]) -> Result<TaskEnvelope, ProtocolError>;`

`// similarly for TaskResultEnvelope and TaskProgressEnvelope`

Serialization rules must exactly match the definitions in **Networking Protocol Objects** below.

---

## **5\. transport.rs (High-Level Requests)**

`foreign/transport.rs` sits between `net.rs` and `session.rs`.

### **Responsibilities**

* Provide specific RPC-like functions:

`async fn rpc_fetch_tasks(&self, max: usize) -> Result<Vec<TaskEnvelope>, NetworkError>;`  
`async fn rpc_submit_result(&self, result: TaskResultEnvelope) -> Result<(), NetworkError>;`  
`async fn rpc_send_progress(&self, progress: TaskProgressEnvelope) -> Result<(), NetworkError>;`  
`async fn rpc_heartbeat(&self) -> Result<(), NetworkError>;`

* Build necessary HTTP paths:

  * e.g., `/v1/tasks/fetch`, `/v1/tasks/result`, `/v1/tasks/progress`, `/v1/heartbeat`

* Handle serialization/deserialization and response status codes.

* Add authentication headers / signatures as required.

Codex must keep business logic (e.g., “how many tasks to ask for”) **outside** this layer; it simply performs RPC calls according to `NetworkConfig`.

---

## **6\. api.rs (Future Extension)**

`foreign/api.rs` can contain higher-level API helpers:

* Bulk result submission

* Prefetching policies

* Health checks

Codex can initially keep this minimal and let `session.rs` call `transport.rs` directly, but structure must allow extension.

# Server Communication

# **Server Communication**

*(Progress Reporting & Task Validation)*

The host must provide **continuous, verifiable** updates to the server about task execution, to support fairness, fraud detection, and fault tolerance.

This section defines:

* Progress reports

* When they are sent

* What they contain

* How they relate to checkpoints and final results

---

## **1\. Progress Reporting Semantics**

Progress reports are separate from final results and must:

* Represent **forward progress** using `work_units_*` fields.

* Include cryptographically verifiable data:

  * Incremental hashes

  * Optional checkpoint digests

  * Signatures

They are sent periodically by the **execution pipeline and daemon controller**, via `NetworkBridge::send_progress`.

### **Progress Report Contents**

Each progress report includes:

* Task identity:

  * `task_id`

* Execution state:

  * `state: TaskState` (`Running`, `Checkpointed`, etc.)

* Progress:

  * `work_units_completed: u64`

  * `estimated_work_units_total: u64`

* Integrity:

  * `incremental_hash: Vec<u8>` — a running hash over execution or output state.

  * `checkpoint_digest: Option<Vec<u8>>` — digest of last checkpoint, if present.

* Resource snapshot:

  * `resource_snapshot: ResourceSnapshot` — current system conditions from `ResourceManager`.

* Timing:

  * `timestamp_utc: i64` — UNIX timestamp in UTC.

* Authenticity:

  * `signature: Vec<u8>` — host-side cryptographic signature.

---

## **2\. Frequency and Triggers**

Progress reports are sent:

1. **Periodically**

   * Interval configured by telemetry/host config (typical: every 10–30 seconds during execution).

2. **On State Changes**

   * Task starts (`Pending → Running`).

   * Checkpoint written (`Running → Checkpointed` or `Checkpointed → Ready`).

   * Task resumes from checkpoint.

   * Task fails or is aborted.

3. **On Significant Events**

   * Entering or exiting a critical section (optional but recommended).

   * Entering `Degraded` or `Paused` states for long-running tasks.

Codex must ensure these triggers result in calls to `NetworkBridge::send_progress` from appropriate points in the executor/lifecycle.

---

## **3\. Validation Fields**

The server uses progress reports to:

* Detect cheating or stalling.

* Cross-check work with other nodes.

* Attribute compensation.

Therefore, the host must include:

* `incremental_hash`

  * A rolling hash or Merkle root over the task’s execution trace or partial outputs.

  * Must be deterministic given the same task and execution path.

* `checkpoint_digest` (if a checkpoint exists)

  * Hash computed by `CheckpointManager`.

  * Serves as a stable reference for resumed execution.

* `signature`

  * Generated via `SecurityProvider::sign` over a well-defined canonical encoding of the progress payload (e.g., serialized bytes before transport-level encoding).

Codex must ensure that:

* Progress is signed *after* hash fields are set.

* Hash fields are computed by deterministic, documented functions.

* Verification logic on the server can replay or cross-check these values.

---

## **4\. Host → Server Calls (NetworkBridge)**

The `NetworkBridge` trait is extended with:

`async fn send_progress(`  
    `&self,`  
    `progress: TaskProgressEnvelope`  
`) -> Result<(), NetworkError>;`

Codex must implement this in `foreign/session.rs` using `transport.rs` serialization.

**Retry behavior:**

* On transient errors, retry with exponential backoff.

* On permanent errors (e.g., invalid request), log and drop progress, but do not crash the daemon.

* Do not block the executor loop indefinitely on progress send; use fire-and-forget style with bounded retries if necessary.

# Networking Protocol Objects

# **Networking Protocol Objects**

*(Canonical Definitions)*

This section defines the wire-level objects exchanged between host and server. Codex must treat these as **canonical** and use them consistently across host code.

**Serialization format**: JSON or CBOR (configurable).  
 **Binary fields**: raw bytes in struct; base64-encoded if JSON.

---

## **1\. TaskEnvelope**

*(Server → Host)*

Represents a unit of work sent from server to host.

Conceptual Rust struct:

`pub struct TaskEnvelope {`  
    `pub id: String,`  
    `pub metadata: TaskMetadata,`  
    `pub resource_request: ResourceRequest,`  
    `pub payload_bytes: Vec<u8>,`

    `pub payload_hash: Vec<u8>,  // Hash of payload_bytes`  
    `pub signature: Vec<u8>,     // Server-signed envelope`  
`}`

### **Semantics**

* `id` — unique ID (string, e.g. UUID).

* `metadata` — task properties (kind, priority, labels, estimated work units).

* `resource_request` — requested CPU, memory, IO, GPU.

* `payload_bytes` — serialized task code, input data, or both.

* `payload_hash` — hash of `payload_bytes` using `SecurityConfig.hash_algorithm`.

* `signature` — server signature over the canonical serialized form of the envelope (excluding signature field).

### **Host Responsibilities**

On receipt, host must:

1. Verify `signature` via `SecurityProvider::verify`.

2. Verify `payload_hash` via `IntegrityChecker::verify_hash`.

3. Pass `TaskEnvelope` to Task Admission.

If validation fails → reject task, log error, and do not admit into queue.

---

## **2\. TaskResultEnvelope**

*(Host → Server)*

Represents final task outcome.

Conceptual Rust struct:

`pub struct TaskResultEnvelope {`  
    `pub task_id: String,`

    `pub result_payload: Option<Vec<u8>>,`  
    `pub exit_code: Option<i32>,`  
    `pub error_message: Option<String>,`

    `pub stdout: Option<Vec<u8>>,`  
    `pub stderr: Option<Vec<u8>>,`

    `pub final_hash: Vec<u8>,  // Integrity of returned data`  
    `pub signature: Vec<u8>,   // Host-side signature`  
`}`

### **Semantics**

* `task_id` — matches `TaskEnvelope.id`.

* `result_payload` — final data result (if applicable).

* `exit_code` — container exit code (if applicable).

* `error_message` — textual error explanation on failure.

* `stdout` / `stderr` — captured container output (optional).

* `final_hash` — hash over a deterministic combination of:

  * `result_payload`

  * `stdout` / `stderr`

  * Possibly metadata

* `signature` — host signature via `SecurityProvider`.

Codex must ensure:

* `final_hash` matches the same algorithm as configured in `SecurityConfig.hash_algorithm`.

* `signature` is computed over canonical serialized form of the envelope, excluding signature field.

* Large result\_payload should be handled carefully (optional streaming extension, but base spec can use full in-memory Vec).

---

## **3\. TaskProgressEnvelope**

*(Host → Server)*

Represents periodic progress updates.

Conceptual Rust struct:

`pub struct TaskProgressEnvelope {`  
    `pub task_id: String,`  
    `pub state: TaskState,`

    `pub work_units_completed: u64,`  
    `pub estimated_work_units_total: u64,`

    `pub incremental_hash: Vec<u8>,`  
    `pub checkpoint_digest: Option<Vec<u8>>,`

    `pub resource_snapshot: ResourceSnapshot,`  
    `pub timestamp_utc: i64,`

    `pub signature: Vec<u8>,`  
`}`

### **Semantics**

* `task_id` — identifies task.

* `state` — must reflect actual lifecycle state at report time.

* `work_units_completed` — monotonic counter of logical work; must never decrease.

* `estimated_work_units_total` — used for ETA/compensation.

* `incremental_hash` — running hash over progress; must be deterministic.

* `checkpoint_digest` — last checkpoint digest, if any.

* `resource_snapshot` — host resource snapshot at time of report.

* `timestamp_utc` — host time in UTC.

* `signature` — host signature for authenticity.

Codex must ensure:

* `work_units_completed` increments in the executor/VM runtime as work is done.

* Work units **never reset** except at a well-defined checkpoint restore event (and even then, the mapping must make sense to the server).

* `incremental_hash` is updated consistently with `work_units_completed`.

---

## **4\. Serialization Rules**

Codex must adhere to:

* If **JSON**:

  * Structs are serialized as standard JSON objects.

  * Binary fields (`Vec<u8>`) are base64-encoded strings.

  * Timestamps are signed 64-bit integers representing seconds since UNIX epoch.

* If **CBOR**:

  * Binary fields are native CBOR byte arrays.

  * Timestamps may be integers or CBOR timestamp type, as configured.

* Hash and signature fields are always computed over the **pre-transport** serialized bytes (e.g., raw JSON/CBOR representation without any additional framing).

---

## **5\. Networking Contract for Codex**

Codex must generate:

* `NetworkBridge` implementation that:

  * Calls `fetch_tasks()` at configured intervals or when the task queue is low.

  * Calls `submit_result()` as soon as tasks complete.

  * Calls `send_progress()` triggered by executor & telemetry.

  * Calls `heartbeat()` periodically, even when idle.

* Backoff and retry logic in `foreign/net.rs` that values:

  * Resilience (no crash on network issues).

  * Bounded resource usage (no infinite loops or unbounded task creation).

* Protocol tests that:

  * Round-trip `TaskEnvelope`, `TaskResultEnvelope`, `TaskProgressEnvelope`.

  * Ensure compatibility with expected server encodings.

  * Fuzz the envelopes for robustness.

# Security Architecture

# **Security Architecture**

*(Codex-Oriented Specification)*

The `security/` module provides all cryptographic and integrity services used by the host. It is a **pure provider layer** that exposes safe, high-level primitives via the `SecurityProvider` and `IntegrityChecker` traits defined in `core/interface.rs`.

Security is responsible for:

* Key management (creation, storage, rotation)

* Digital signatures (host and server messages)

* Encryption / decryption of sensitive data

* Hashing and integrity verification

* Validating container templates, config, and task payloads

Security **never**:

* Accesses `core` internals directly

* Manages daemon state or scheduling

* Talks to the network (except via crypto operations on bytes)

All crypto operations in the host must go through this module.

---

## **1\. Module Layout**

Conceptual layout:

`security/`  
`├── crypto.rs      # Cryptographic primitives (signing, encryption, hashing)`  
`├── key_mgmt.rs    # Key generation, storage, rotation`  
`└── integrity.rs   # High-level integrity checks (files, templates, payloads)`

Codex must mirror or closely approximate this structure.

---

## **2\. Goals & Invariants**

Security layer must guarantee:

1. **Confidentiality**

   * Sensitive data (e.g., host private keys) never leaves secure storage unencrypted.

   * Optional encryption of task payloads/checkpoints at rest or in transit, depending on config.

2. **Integrity**

   * All critical artifacts (templates, payloads, checkpoints, config) have integrity hashes.

   * `IntegrityChecker` is used consistently for verification.

3. **Authenticity**

   * Host can prove identity to server via signatures.

   * Server-task envelopes are verified before execution.

4. **Non-leakage**

   * No crypto material is logged.

   * Errors do not leak secrets.

5. **Determinism for Verification**

   * Hash and signature inputs must follow deterministic, documented ordering and serialization.

---

## **3\. SecurityProvider Implementation (security/crypto.rs \+ key\_mgmt.rs)**

`SecurityProvider` is the main crypto interface consumed by other modules.

A typical concrete struct might look like:

`pub struct HostSecurityProvider {`  
    `keys: KeyStore,`  
    `algorithms: CryptoAlgorithms, // e.g., which hash, signature scheme, cipher`  
`}`

### **Responsibilities**

* **Signing & verification**

  * Sign host-origin messages:

    * `TaskResultEnvelope`

    * `TaskProgressEnvelope`

    * Optional heartbeats

  * Verify server-origin signatures on:

    * `TaskEnvelope`

    * Control messages (if introduced later)

* **Encryption & decryption**

  * Optional encryption of:

    * Task payloads at rest

    * Checkpoints at rest

    * Sensitive config/state entries

* **Hashing**

  * Provide underlying hash function to `IntegrityChecker`.

### **Codex Requirements**

Codex must:

* Choose algorithms based on `SecurityConfig` (e.g., Ed25519 for signatures, AES-GCM for encryption, SHA-256 for hashing).

Implement `SecurityProvider` methods:

 `impl SecurityProvider for HostSecurityProvider {`  
    `fn sign(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> { /* ... */ }`  
    `fn verify(&self, data: &[u8], signature: &[u8]) -> Result<(), CryptoError> { /* ... */ }`  
    `fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> { /* ... */ }`  
    `fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, CryptoError> { /* ... */ }`  
`}`

*   
* Ensure `verify` returns explicit errors, not booleans.

* Ensure no function panics on malformed input; all failures must return `CryptoError`.

---

## **4\. IntegrityChecker Implementation (security/integrity.rs)**

`IntegrityChecker` provides a high-level API for hashing and verifying integrity of data. It wraps the hash function selected by `SecurityProvider` or `SecurityConfig`.

A concrete struct might look like:

`pub struct DefaultIntegrityChecker {`  
    `algorithm: HashAlgorithm,`  
`}`

### **Responsibilities**

* Compute hashes for:

  * Task payloads (`TaskEnvelope.payload_hash`)

  * Template images

  * Checkpoint bundles

  * Incremental progress snapshots

  * Config and state files (optional)

* Verify hashes against expected values.

### **Codex Requirements**

Codex must implement:

`impl IntegrityChecker for DefaultIntegrityChecker {`  
    `fn hash(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> { /* ... */ }`

    `fn verify_hash(&self, data: &[u8], expected: &[u8]) -> Result<(), CryptoError> {`  
        `let computed = self.hash(data)?;`  
        `if constant_time_eq(&computed, expected) {`  
            `Ok(())`  
        `} else {`  
            `Err(CryptoError::HashMismatch)`  
        `}`  
    `}`  
`}`

* `constant_time_eq` should avoid early-return comparisons where feasible.

* Hash function must be deterministic and stable across host versions that share `SecurityConfig`.

---

## **5\. Key Management (security/key\_mgmt.rs)**

Key management handles:

* Generating host identity keys.

* Loading and saving them to secure storage.

* Rotating keys safely when requested.

* Exposing them to `SecurityProvider`.

### **Storage Location**

Keys are stored under:

`dbcn_root/state/keys/`  
    `host_private.key`  
    `host_public.key`  
    `(other keys as needed)`

They may be:

* Encrypted using a local key or OS keychain.

* Protected via file permissions on disk.

### **Codex Requirements**

Codex must implement:

* Key generation on first run if no keys exist.

* Safe persistence:

  * Write to temp

  * `fsync`

  * Rename to final file

* Validation on load:

  * Correct length and algorithm

  * Consistency between public and private keys

If keys are invalid or corrupted:

* Return a clear error.

* Allow `app::bootstrap` to decide whether to regenerate or fail startup.

---

## **6\. Config & Template Protection**

Security must support:

1. **Config integrity (optional but recommended)**

   * Hash or signature for `config/host.toml` (or equivalent).

   * Verify on startup; log and optionally refuse to start if integrity fails.

2. **Template integrity (mandatory)**

   * Every `containers/templates/tmpl_<hash>.img` must have a recorded hash.

   * On startup and before use:

     * Read bytes via `StorageBackend`.

     * Validate with `IntegrityChecker::verify_hash`.

   * If failed → template not usable; tasks requiring it must fail admission or execution.

3. **Checkpoint integrity**

   * Before resuming from checkpoint:

     * Compute hash over checkpoint bundle.

     * Compare to `CheckpointBundle.digest`.

   * On mismatch → discard checkpoint and mark task as failed or require full restart (policy decision in `core`).

---

## **7\. Threat Model (High-Level)**

The host must assume:

* The user may attempt to:

  * Inspect or tamper with on-disk data under `dbcn_root`.

  * Kill or restart the daemon.

  * Reverse engineer host binaries.

* The network may be:

  * Intermittent or lossy.

  * Attacked (MITM, replay) if TLS or message signatures are not correctly enforced.

Therefore:

* All server messages must be signed and verified.

* Host keys must not be exposed or stored in plaintext where trivial to exfiltrate.

* Payloads/checkpoints at rest may be encrypted if required by deployment policy.

* `foreign` must use TLS and signature verification; non-TLS or unsigned content must be treated as untrusted.

---

## **8\. Cross-Layer Responsibilities**

**Security layer**:

* Implements crypto primitives and integrity checks.

* Does *not* know about scheduling, resources, or containers.

**Core**:

* Decides *when* to call `SecurityProvider` / `IntegrityChecker`.

* Enforces rules like “verify before execution.”

**Foreign**:

* Uses security primitives to:

  * Sign requests

  * Verify responses

**Local**:

* May use `IntegrityChecker` to validate data on disk or enforce tamper-detection for key and state files.

Codex must maintain this separation when generating code.

# Workflow

# **Host Runtime Workflow (End-to-End)**

*(Codex-Oriented Workflow Spec)*

This section defines the **full, ordered workflow** of the host program, from process start to shutdown, consistent with all previous architecture sections.

Codex must treat this as a **step-by-step blueprint** for how control flows through modules and how loops are wired.

---

## **1\. Process Start (`main.rs`)**

1. **Initialize panic hook**

   * Set a panic hook to log panic messages and backtraces to stderr and/or a simple log sink.

   * The hook must not itself panic.

2. **Initialize minimal logging**

   * Configure a simple logger at `info` level to stdout/stderr.

   * Do **not** rely on `dbcn_root` yet (config is not loaded).

3. **Parse CLI arguments**

   * Supported arguments (minimum set):

     * `--config <path>`: optional config file path override.

     * `--root <path>`: optional root directory override for `dbcn_root`.

   * Validate basic syntactic correctness (paths must be non-empty strings).

4. **Construct bootstrap context**

   * Build a small `BootstrapArgs` struct with:

     * `config_path` (optional)

     * `root_override` (optional)

     * Process environment if needed.

5. **Call `app::bootstrap::start(bootstrap_args)`**

   * `main` does not perform any further logic.

   * It uses the returned `Result<i32, AppError>` (or similar) to set process exit code.

---

## **2\. Application Bootstrap (`app::bootstrap`)**

`app::bootstrap::start()` is responsible for preparing the environment and starting the daemon.

### **Steps**

1. **Resolve root path (`dbcn_root`)**

   * If CLI override provided → use it.

   * Else:

     * Use default location (e.g., user home directory \+ `.dbcn`).

   * Normalize to absolute path.

2. **Load raw config**

   * Determine config file path:

     * CLI override, or

     * Default: `dbcn_root/config/host.toml` (or other chosen format).

   * If file missing:

     * Start with an empty config and apply defaults.

   * If file present:

     * Parse and handle syntax errors via `AppError::ConfigParse`.

3. **Apply defaults & merge config**

   * Hydrate all config structs (`GeneralConfig`, `NetworkConfig`, `StorageConfig`, `ResourceConfig`, `SecurityConfig`, etc.).

   * Apply default values for missing fields.

   * Resolve all relative paths to absolute, under `dbcn_root` where applicable.

4. **Prepare storage layout**

   * Create required directories under `dbcn_root`:

     * `config/`, `logs/`, `temp/`, `tasks/{payloads,checkpoints,results,metadata}`, `containers/{templates,skeletons,runtime}`, `state/`.

   * If any directory cannot be created or is unwritable → return `AppError::StorageUnavailable`.

5. **Initialize logging to file**

   * Using `local/logging`, set up logging to:

     * `logs/` directory with rotation.

   * Update log level based on `GeneralConfig.log_level`.

   * From this point, all logs should use the configured logger.

6. **Initialize security**

   * Use `security/key_mgmt` to load or generate host keys.

   * Instantiate `SecurityProvider`.

   * Instantiate `IntegrityChecker`.

   * If keys cannot be loaded or generated → return `AppError::SecurityInit`.

7. **Validate templates (optional early check)**

   * Optionally scan `containers/templates/` to ensure required templates (from config) exist and verify their integrity.

   * If critical templates are missing or corrupted:

     * Either:

       * Fail startup, or

       * Start in limited mode where tasks requiring missing templates are rejected (policy decision; must be documented).

8. **Construct local services**

   * Instantiate `StorageBackend` with `StorageConfig` and `IntegrityChecker`.

   * Instantiate `Pager` with `StorageConfig.checkpoint_path` and `max_temp_usage_mb`.

   * Instantiate `PlatformResourceProvider` with platform-specific module.

   * Initialize isolation primitives if needed (for container support).

9. **Construct networking session**

   * Instantiate `NetworkSession` (NetworkBridge implementation) with:

     * `NetworkConfig`

     * `SecurityProvider`

     * HTTP/TCP client

   * Perform optional initial connectivity check (e.g., `heartbeat()`), respecting `NetworkConfig.enable_sync`.

10. **Construct core components**

    * Instantiate:

      * `ResourceManager` with `PlatformResourceProvider` and `ResourceConfig`.

      * `TaskManager` with `StorageBackend`, `Pager`, `CheckpointManager`, and queue config.

      * `ContainerManager` with `StorageBackend`, `Pager`, `IntegrityChecker`, and container config.

      * `Scheduler` wired to `TaskManager`, `ResourceManager`, and `ContainerManager`.

      * `Daemon` with all above plus `NetworkBridge` and configuration objects.

11. **Create AppHandle**

    * Build `AppHandle` struct containing:

      * `Daemon` instance

      * Shared shutdown signal

      * Single-instance lock handle (if used)

      * References to config and root path for telemetry or UI.

12. **Call `AppHandle::run()`**

    * Control passes to host runtime, blocks until daemon exits.

    * `start()` returns exit code or error derived from `AppHandle::run()`.

---

## **3\. AppHandle::run and Signal Handling**

`AppHandle::run()` is the main entry for running the daemon with proper signal handling.

### **Steps**

1. **Register OS signal handlers**

   * On Unix: SIGINT, SIGTERM.

   * On Windows: appropriate console control events.

   * Use platform-appropriate async signal APIs (e.g., `tokio::signal`).

2. **Acquire single-instance lock** (optional but recommended)

   * Create a lock file under `state/` or equivalent OS mechanism.

   * If another daemon is already running with the same root:

     * Either:

       * Exit with a clear error, or

       * Attempt to attach to running instance (advanced, not required for MVP).

3. **Start the daemon**

   * Call `daemon.run()` in the current async context or in a dedicated task.

   * In parallel, wait for signal events.

4. **React to signals**

   * On first shutdown signal:

     * Call `daemon.request_shutdown()`.

   * Optionally, on second or third signal:

     * Force exit (hard stop) if daemon does not shut down within a grace period.

5. **Await daemon completion**

   * After calling `request_shutdown()`, wait for `daemon.run()` to return.

   * Return appropriate exit code:

     * 0 on clean shutdown

     * Non-zero on fatal internal error

Codex must ensure that `AppHandle::run()` is the only place where OS signals directly influence the daemon.

---

## **4\. Daemon Startup (Inside `core/controller/daemon.rs`)**

When `AppHandle::run()` calls `daemon.run()`:

1. **Initialize DaemonState**

   * Set state to `Starting`.

   * Clear internal counters and tracking structures.

2. **Spawn internal loops**

   * Spawn the following async tasks:

     * `resource_monitor_loop`

     * `scheduler_loop`

     * `network_sync_loop`

     * `telemetry_loop`

   * Store their JoinHandles inside `Daemon`.

3. **Transition to Running**

   * After all loops are spawned successfully, set `DaemonState` to `Running`.

   * Record `start_time`.

4. **Block until shutdown requested**

   * Wait on internal shutdown signal (`Notify`/channel).

   * If a fatal internal error occurs in a loop:

     * Optionally propagate error to `Daemon` to initiate shutdown.

---

## **5\. Steady-State Operation (Loop Behaviors)**

### **5.1 Resource Monitor Loop**

1. Wait for `ResourceConfig.sample_interval_ms`.

2. Query `PlatformResourceProvider` for metrics.

3. Build a `ResourceSnapshot`.

4. Compute `ResourceBudget` via DAR-B logic.

5. Update `ResourceManager` state.

6. Possibly trigger state transitions:

   * `Running ↔ Degraded ↔ Paused`.

7. Notify scheduler/telemetry of updated resources.

8. Repeat until shutdown signal set.

### **5.2 Scheduler Loop**

1. Wait on:

   * Scheduler tick interval, or

   * Notification from `TaskManager` (new tasks), or

   * Resource update from `ResourceManager`.

2. Check shutdown; exit if requested.

3. If `DaemonState` is `Paused`:

   * Skip scheduling; go back to wait.

4. If `DaemonState` is `Degraded`:

   * Apply Degraded-mode scheduling rules (restricted set).

5. Request a batch of ready tasks from `TaskQueue`.

6. Score and select tasks based on `ResourceBudget`.

7. For each selected task:

   * Build `ContainerSpec`.

   * Call `ContainerManager::create()` and `start()`.

   * Update lifecycle to `Running`.

   * Optionally emit a progress event (task started).

8. Repeat.

### **5.3 Network Sync Loop**

1. Wait for network sync interval or explicit trigger (e.g., queue below threshold).

2. Check shutdown; exit if requested.

3. If `NetworkConfig.enable_sync = false`:

   * Skip operations; sleep again.

4. Call `NetworkBridge::heartbeat()` to keep session alive (optional).

5. Call `NetworkBridge::fetch_tasks(max_batch)`:

   * On success:

     * For each `TaskEnvelope`, perform Task Admission:

       * Verify signature and hash.

       * Validate metadata and resource request.

       * Enqueue accepted tasks.

   * On error:

     * Log and apply backoff (but do not crash).

6. Repeat.

### **5.4 Telemetry Loop**

1. Wait for telemetry interval.

2. Check shutdown; exit if requested.

3. Collect:

   * Latest `ResourceSnapshot`

   * Task counts and status

   * Container stats

4. Build `ControllerTelemetry`.

5. Log telemetry locally if enabled.

6. Optionally send telemetry data to server using `NetworkBridge` (or a dedicated endpoint).

7. Repeat.

---

## **6\. Shutdown Workflow**

Shutdown is always initiated by a call to `daemon.request_shutdown()` (typically because `AppHandle` observed a signal or internal fatal condition).

### **Steps**

1. **Set shutdown flag**

   * Mark internal `is_shutdown` flag as true.

   * Transition `DaemonState` to `Draining`.

2. **Notify all loops**

   * Notify via `Notify` or broadcast channel.

   * Each loop:

     * Checks flag

     * Exits gracefully after finishing current iteration.

3. **Stop scheduling**

   * Scheduler loop:

     * Stops dispatching new tasks immediately.

     * Exits once in-flight scheduling work is done.

4. **Gracefully stop containers**

   * `ContainerManager` is instructed to:

     * Request checkpoints for long-running tasks where possible.

     * Stop containers gracefully (send signal/command).

     * If tasks are in critical sections:

       * Wait up to a configured timeout for critical sections to complete.

       * After timeout, either:

         * Force terminate containers, or

         * Allow limited extra time depending on policy.

5. **Write final checkpoints (if applicable)**

   * Checkpoint manager writes final checkpoints for tasks that wish to resume after restart.

   * Pager persists any still-in-memory skeleton state.

6. **Flush telemetry & state**

   * Telemetry loop sends a final telemetry snapshot if network permits.

   * Daemon serializes and persists state (if configured) using `StorageBackend` under `state/`.

7. **Join loops with timeout**

   * `Daemon::run()` awaits all loop JoinHandles with a bounded timeout (e.g., 5–10 seconds).

   * If any loop fails to exit:

     * Log a warning.

     * Proceed with process exit (no infinite block).

8. **Transition to Stopped**

   * Set `DaemonState` to `Stopped`.

   * Return from `Daemon::run()`.

9. **AppHandle returns**

   * `AppHandle::run()`:

     * Releases single-instance lock.

     * Returns exit code to `app::bootstrap::start()`.

10. **main.rs exits**

    * Use exit code to terminate process.

Codex must ensure all these steps are explicitly reflected in the actual implementation workflows.

---

## **7\. Error Handling Policy (Cross-Cutting)**

Across the workflow:

* **Config errors**

  * Detected in `app::config` → prevent startup with descriptive `AppError`.

* **Network errors**

  * Never crash the daemon.

  * Cause retries with backoff and warnings in logs.

* **Resource sampling errors**

  * Do not crash; set metrics to “unknown” and degrade gracefully.

  * If critical metrics (e.g., thermal) are unavailable, use conservative defaults.

* **Container errors**

  * Fail the related task.

  * Do not crash the daemon; scheduler continues with other tasks.

* **Security/crypto errors**

  * For incoming data: reject envelope, log error, continue.

  * For outgoing data: log error, possibly mark task failed, but do not panic.

* **Panics**

  * Should be treated as programmer errors and not a normal mechanism.

  * If a panic occurs in a loop, the panic hook logs it; the process may terminate depending on runtime, but code should not intentionally `panic!` on expected conditions.

Codex must embed this policy into returned `Result` types and error enums, not via blanket `unwrap`/`expect`.

# Core Data Models

# **Core Data Models**

*(Codex-Oriented Specification)*

All core data structures must be defined in a centralized, clearly documented module (or small set of modules), e.g.:

`core/models/`  
    `task.rs`  
    `resource.rs`  
    `controller.rs`  
    `telemetry.rs`

Codex must treat these as the **canonical types** referenced throughout `core`, `local`, `foreign`, and `security`.

---

## **1\. Task Models**

### **1.1 TaskState**

Represents the lifecycle state of a task:

`#[derive(Clone, Copy, Debug, Eq, PartialEq)]`  
`pub enum TaskState {`  
    `Pending,`  
    `Ready,`  
    `Running,`  
    `Checkpointed,`  
    `Succeeded,`  
    `Failed,`  
    `Aborted,`  
`}`

Codex must enforce valid transitions as specified earlier:

* `Pending → Ready`

* `Ready → Running`

* `Running → {Checkpointed, Succeeded, Failed}`

* `Checkpointed → Ready`

* `Any → Aborted` (on shutdown/fatal error)

Invalid transitions must return explicit errors.

---

### **1.2 TaskPriority**

Simple priority banding:

`#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]`  
`pub enum TaskPriority {`  
    `Low,`  
    `Normal,`  
    `High,`  
`}`

Used by scheduler and task queue.

---

### **1.3 TaskMetadata**

High-level metadata attached to each task:

`pub struct TaskMetadata {`  
    `pub task_id: String,`  
    `pub kind: String,                 // logical type (e.g. "ml_inference", "batch_compute")`  
    `pub priority: TaskPriority,`  
    `pub required_template: String,    // template image id or tag`  
    `pub labels: Vec<String>,          // arbitrary metadata tags`

    `pub estimated_work_units: u64,    // coarse estimate of total work`  
    `pub max_run_time_sec: Option<u64>,`  
`}`

Semantics:

* `task_id` must match `TaskEnvelope.id`.

* `required_template` is used by container/template selection.

* `estimated_work_units` guides progress bar & scheduling fairness.

* `max_run_time_sec` is a soft hint; enforcement is via container isolation / watchdogs.

---

### **1.4 ResourceRequest**

The task’s **requested** resources:

`pub struct ResourceRequest {`  
    `pub cpu_cores: f32,`  
    `pub memory_bytes: u64,`  
    `pub io_bytes_per_sec: Option<u64>,`  
    `pub wants_gpu: bool,`  
`}`

Used by:

* Task admission (sanity check against local caps).

* Scheduler (fitting tasks into `ResourceBudget`).

* ContainerSpec (translating into OS-level limits).

Constraints to be enforced:

* `cpu_cores` must be \> 0.0 and \<= configured cap.

* `memory_bytes` must be \> 0 and \<= configured cap.

* `io_bytes_per_sec` must not exceed host’s configured IO limit.

---

### **1.5 TaskHandle / TaskRecord**

Internally, the task subsystem may track tasks via a `TaskRecord`:

`pub struct TaskRecord {`  
    `pub metadata: TaskMetadata,`  
    `pub resource_request: ResourceRequest,`  
    `pub state: TaskState,`

    `pub work_units_completed: u64,`  
    `pub retries: u32,`

    `pub last_checkpoint_seq: Option<u64>,`  
    `pub in_critical_section: bool,`  
`}`

Codex must ensure:

* `work_units_completed` is monotonically non-decreasing.

* `in_critical_section` is maintained by lifecycle manager only.

* `last_checkpoint_seq` ties into checkpoint keys (`chk_<task_id>_<seq>`).

---

## **2\. Resource Models**

### **2.1 ResourceSnapshot**

Represents the current system condition at a single sample point:

`pub struct ResourceSnapshot {`  
    `pub cpu_usage_percent: f32,          // 0.0–100.0`  
    `pub memory_used_bytes: u64,`  
    `pub memory_total_bytes: u64,`

    `pub io_activity_score: f32,          // 0.0–100.0`  
    `pub temperature_celsius: Option<f32>,`  
    `pub battery_level_percent: Option<u8>,`

    `pub user_active: bool,`  
    `pub timestamp_utc: i64,`  
`}`

Generated by `ResourceManager` using `PlatformResourceProvider`.

---

### **2.2 ResourceBudget**

Derived from `ResourceSnapshot` \+ `ResourceConfig`:

`pub struct ResourceBudget {`  
    `pub max_cpu_for_daemon: f32,         // 0.0–100.0 of total system capacity`  
    `pub max_memory_for_daemon: u64,`  
    `pub max_io_for_daemon: u64,`

    `pub throttled: bool,                 // true when in Degraded mode`  
`}`

Used by the scheduler to determine how many and which tasks to run concurrently.

---

## **3\. Controller Models**

### **3.1 DaemonState**

Global state of the daemon:

`#[derive(Clone, Copy, Debug, Eq, PartialEq)]`  
`pub enum DaemonState {`  
    `Starting,`  
    `Running,`  
    `Degraded,`  
    `Paused,`  
    `Draining,`  
    `Stopped,`  
`}`

Maintained by `Daemon` and consulted by scheduler, telemetry, and shutdown logic.

---

### **3.2 ControllerState**

Aggregated in-memory state for the controller:

`pub struct ControllerState {`  
    `pub daemon_state: DaemonState,`

    `pub tasks_pending: usize,`  
    `pub tasks_running: usize,`  
    `pub tasks_succeeded: u64,`  
    `pub tasks_failed: u64,`  
    `pub tasks_aborted: u64,`

    `pub last_error: Option<String>,`  
    `pub last_update_timestamp_utc: i64,`  
`}`

Accessed through thread-safe wrappers (e.g., `Arc<RwLock<ControllerState>>`).

---

## **4\. Telemetry Models**

### **4.1 ControllerTelemetry**

Telemetry snapshot, produced by telemetry loop:

`pub struct ControllerTelemetry {`  
    `pub timestamp_utc: i64,`  
    `pub daemon_state: DaemonState,`

    `pub resource_snapshot: ResourceSnapshot,`

    `pub tasks_pending: usize,`  
    `pub tasks_running: usize,`  
    `pub tasks_succeeded: u64,`  
    `pub tasks_failed: u64,`

    `pub active_containers: usize,`  
    `pub recent_container_failures: u64,`  
`}`

Used for:

* Logs

* Optional reporting to server or monitoring tools

# Work Unit Semantics

# **Work Unit Semantics**

*(Codex-Oriented)*

Work units are the host’s abstract measure of “how much” work a task has done and has left. They are used for:

* Progress reporting

* Fair scheduling

* Compensation calculations on the server side

Codex must treat them as **monotonic logical counters**, not tied directly to CPU cycles.

---

## **1\. Definition**

* `estimated_work_units_total` (from `TaskMetadata.estimated_work_units`) — coarse estimate given by server.

* `work_units_completed` — live count maintained by executor.

**Units** are intentionally abstract: they might represent “items processed”, “iterations completed”, etc., and are defined by the task’s runtime/contract.

---

## **2\. Invariants**

Codex must enforce:

* `work_units_completed >= 0`.

* `work_units_completed` never decreases over time for a given task execution path.

* On checkpoint restore:

  * `work_units_completed` must be rehydrated exactly from checkpoint metadata.

* When sending `TaskProgressEnvelope`:

  * `work_units_completed` must match the internal value in the task record.

If `estimated_work_units_total` is zero or missing:

* Treat progress as “unknown total”; still increment `work_units_completed` but server interprets relative progress.

---

## **3\. Executor Responsibilities**

The executor (in `core/task/executor.rs`) must:

* Increment `work_units_completed` at semantically appropriate points (e.g., each batch processed).

* Ensure increments are small enough to avoid overflow (use u64 with reasonable upper bound).

* Flush work units to the task record before each progress report and checkpoint.

# Config

# **Configuration Model**

*(Codex-Oriented Specification)*

The host config file defines how the daemon behaves. Codex must generate a configuration model that:

* Has a single top-level struct (e.g., `HostConfig`).

* Groups related options into sub-structs.

* Provides default values and validation rules.

Config is typically loaded from `dbcn_root/config/host.toml` (or JSON/YAML as chosen), but the struct layout is independent of the format.

---

## **1\. Top-Level HostConfig**

`pub struct HostConfig {`  
    `pub general: GeneralConfig,`  
    `pub network: NetworkConfig,`  
    `pub storage: StorageConfig,`  
    `pub resource: ResourceConfig,`  
    `pub security: SecurityConfig,`  
    `pub container: ContainerConfig,`  
    `pub telemetry: TelemetryConfig,`  
    `pub task_queue: TaskQueueConfig,`  
    `pub checkpoint: CheckpointConfig,`  
`}`

Codex must implement:

* A loader that maps config files into this struct.

* Default implementations (`impl Default`) for all sub-configs.

* A validation function that rejects invalid configs with descriptive errors.

---

## **2\. GeneralConfig**

`pub struct GeneralConfig {`  
    `pub log_level: LogLevel,         // e.g., Trace/Debug/Info/Warn/Error`  
    `pub enable_daemon: bool,         // reserved for future use`  
`}`

Validation:

* `log_level` must be one of supported variants.

* No additional constraints.

---

## **3\. NetworkConfig**

`pub struct NetworkConfig {`  
    `pub enable_sync: bool,`  
    `pub server_url: String,`

    `pub fetch_batch_size: usize,`  
    `pub heartbeat_interval_sec: u64,`  
    `pub request_timeout_sec: u64,`

    `pub retry_backoff_ms: u64,`  
    `pub max_backoff_ms: u64,`  
`}`

Validation rules:

* If `enable_sync` is true:

  * `server_url` must be non-empty and syntactically valid.

* `fetch_batch_size > 0`.

* Intervals and timeouts must be \> 0\.

* `retry_backoff_ms <= max_backoff_ms`.

---

## **4\. StorageConfig**

`pub struct StorageConfig {`  
    `pub root_path: String,       // canonical absolute path`  
    `pub temp_path: String,`  
    `pub payload_path: String,`  
    `pub checkpoint_path: String,`  
    `pub results_path: String,`  
    `pub metadata_path: String,`  
    `pub template_path: String,`  
    `pub skeleton_path: String,`  
    `pub runtime_path: String,`

    `pub max_temp_usage_mb: u64,`  
`}`

Validation rules:

* `root_path` must exist or be creatable and writable.

* All other paths must be inside `root_path` or resolved from it.

* `max_temp_usage_mb > 0`.

* Paths must not contain directory traversal constructs that escape `root_path` (e.g., `..` sequences resulting in parent directories).

---

## **5\. ResourceConfig**

`pub struct ResourceConfig {`  
    `pub sample_interval_ms: u64,`  
    `pub cpu_cap_percent: f32,          // soft cap for daemon use`  
    `pub memory_cap_mb: u64,`  
    `pub io_cap_mb_per_sec: u64,`

    `pub thermal_limit_celsius: f32,`  
    `pub burst_threshold_percent: f32,`  
    `pub pause_on_user_activity: bool,`  
`}`

Validation:

* `sample_interval_ms > 0`.

* `0.0 < cpu_cap_percent <= 100.0`.

* `memory_cap_mb > 0`.

* `io_cap_mb_per_sec > 0`.

* `thermal_limit_celsius` within a plausible range (e.g., 40–110).

* `0.0 <= burst_threshold_percent <= 100.0`.

---

## **6\. SecurityConfig**

`pub struct SecurityConfig {`  
    `pub hash_algorithm: String,        // e.g., "sha256"`  
    `pub signature_algorithm: String,   // e.g., "ed25519"`  
    `pub encryption_algorithm: String,  // e.g., "aes-gcm"`

    `pub key_store_path: String,`  
    `pub encrypt_checkpoints: bool,`  
    `pub encrypt_payloads: bool,`  
`}`

Validation:

* Algorithms must be in a supported set.

* `key_store_path` must be under `state/keys/` or another allowed directory.

* If encryption is enabled:

  * Key material required must be present or creatable.

---

## **7\. ContainerConfig**

`pub struct ContainerConfig {`  
    `pub max_concurrent_containers: usize,`

    `pub default_cpu_limit_cores: f32,`  
    `pub default_memory_limit_mb: u64,`

    `pub enable_networking_by_default: bool,`  
    `pub enable_gpu_by_default: bool,`

    `pub sandbox_enforce: bool,`  
`}`

Validation:

* `max_concurrent_containers > 0`.

* `default_cpu_limit_cores > 0.0`.

* `default_memory_limit_mb > 0`.

* GPU/network flags are booleans; no numeric validation.

---

## **8\. TelemetryConfig**

`pub struct TelemetryConfig {`  
    `pub enabled: bool,`  
    `pub interval_sec: u64,`  
    `pub log_resource_snapshots: bool,`  
`}`

Validation:

* If `enabled` is true:

  * `interval_sec > 0`.

---

## **9\. TaskQueueConfig**

`pub struct TaskQueueConfig {`  
    `pub max_pending_tasks: usize,`  
    `pub max_retries_per_task: u32,`  
`}`

Validation:

* `max_pending_tasks > 0`.

* `max_retries_per_task` may be zero (no retries) or more.

---

## **10\. CheckpointConfig**

`pub struct CheckpointConfig {`  
    `pub enabled: bool,`  
    `pub max_checkpoints_per_task: u32,`  
    `pub checkpoint_interval_sec: u64,`  
`}`

Validation:

* If `enabled`:

  * `max_checkpoints_per_task > 0`.

  * `checkpoint_interval_sec > 0`.

---

## **11\. Defaults and Validation Flow**

Codex must:

1. Load raw config from file (or start from empty).

2. Populate `HostConfig` and its sub-structs with:

   * Values from file

   * Defaults for missing values

3. Run `validate()` on the assembled `HostConfig`.

4. Return `Result<HostConfig, ConfigError>` to `app::bootstrap`.

On validation failure:

* Provide a human-readable error message (path \+ reason).

* Do not attempt to start the daemon.

# Tests & Validation

# **Tests & Validation Strategy**

*(Codex-Oriented)*

Tests are critical for ensuring Codex-generated code is actually correct and robust. This section defines what test types must exist and what they must cover.

All tests live under:

`tests/`  
    `core_*.rs`  
    `local_*.rs`  
    `foreign_*.rs`  
    `security_*.rs`

and/or module-specific `mod tests` inside each crate, depending on project layout.

Codex must generate at least:

* Unit tests

* Integration tests

* Property-based tests (where reasonable)

* Fuzzing entry points (even if fuzz harnesses are not fully implemented yet)

---

## **1\. Core Unit Tests**

For each core module (`controller`, `resource`, `task`, `container`), Codex must generate unit tests covering:

### **Controller / Daemon**

* Daemon state transitions: `Starting → Running → Degraded → Paused → Draining → Stopped`.

* Shutdown behavior:

  * `request_shutdown()` transitions to `Draining`.

  * Loops terminate when shutdown flag set.

### **Scheduler**

* Scheduling respects `ResourceBudget`.

* No tasks scheduled when state is `Paused`.

* Degraded mode scheduling:

  * Filters out heavy tasks when resource budget is low.

### **Task Lifecycle**

* Valid transitions only.

* Invalid transitions return errors.

* Retry counts behave as expected.

### **Checkpoint Manager**

* Checkpoint create → store → restore is round-trippable.

* Attempted checkpoint in critical section fails or is prevented.

* Corrupted checkpoint fails validation.

---

## **2\. Local Unit Tests**

### **StorageBackend**

* Write → read → verify data equality.

* Delete removes files.

* Atomic writes:

  * Simulate failure before rename; ensure old data remains uncorrupted.

### **Pager**

* `page_out` \+ `page_in` round-trip.

* `evict` removes data; repeated calls no-op.

* Usage accounting respects `max_temp_usage_mb`.

### **PlatformResourceProvider**

* When mocked system metrics are provided, snapshot and budget are computed correctly.

* Graceful handling of unsupported metrics.

---

## **3\. Foreign Unit Tests**

### **Protocol Serialization**

* `TaskEnvelope` → serialize → deserialize yields identical struct.

* Same for `TaskResultEnvelope` and `TaskProgressEnvelope`.

* Proper handling of binary fields and timestamps.

### **NetworkBridge**

* Simulated transient errors trigger retry with backoff.

* Permanent errors are returned without infinite retry loops.

* Cancellation/shutdown is respected.

---

## **4\. Security Unit Tests**

### **SecurityProvider**

* Signing \+ verification succeed with matching key pairs.

* Verification fails for tampered data or signatures.

* Encrypt \+ decrypt round-trip.

### **IntegrityChecker**

* Hash/verify matches.

* Hash mismatch triggers explicit error.

### **Key Management**

* Key generation produces valid key pairs.

* Keys persist to disk and reload correctly.

* Corrupted keys cause clean errors.

---

## **5\. Integration Tests**

Codex must generate integration tests that simulate key end-to-end flows:

### **5.1 Minimal Successful Task**

1. Start daemon with:

   * Mock `PlatformResourceProvider`

   * Mock `NetworkBridge` that returns a single `TaskEnvelope`

   * In-memory `StorageBackend` (or temp dir)

2. Admit task.

3. Execute container using a simple “echo” or “add numbers” workload.

4. Produce `TaskResultEnvelope`.

5. Verify:

   * Task transitions `Pending → Ready → Running → Succeeded`.

   * Result is submitted to server.

### **5.2 Checkpoint and Resume**

1. Start daemon.

2. Run a long-running mock task that:

   * Reaches a checkpoint.

   * Saves progress, then is forced to stop.

3. Restart daemon.

4. Restore from checkpoint and finish task.

5. Verify:

   * Work units and incremental hash are consistent.

   * Progress reports show monotonic work.

### **5.3 Degraded / Paused States**

1. Provide mock ResourceProvider that:

   * Triggers Degraded state (high CPU/memory).

   * Then Paused state (user active \+ burst).

2. Check:

   * Scheduler stops scheduling in Paused.

   * Degraded scheduling uses restricted policies.

   * Transition back to Running when conditions normalize.

---

## **6\. Property-Based Tests (Optional but Recommended)**

Codex should provide fuzz-entry property tests for critical components:

* Task lifecycle: random sequences of valid transitions must never panic and must reflect correct state.

* Serialization: random valid structures must survive serialize/deserialize round-trips.

* Checkpoint: random data bundles must hash/verify correctly.

These can be stubs if property frameworks aren’t configured, but structure should allow future use (e.g., feature-gated with `proptest` or similar).

---

## **7\. Test Harness for Codex**

To “put Codex on rails,” tests should:

* Use trait objects and mocks for:

  * `NetworkBridge`

  * `PlatformResourceProvider`

  * `StorageBackend`

  * `SecurityProvider`

* Avoid requiring real network or real OS resources for unit tests.

* Clearly assert invariants described in this document (e.g., no scheduling while Paused, no checkpoints in critical sections, etc.).

Codex must generate:

* At least one mock implementation per trait in `core/interface.rs` for testing purposes.

* Builders/factories for test configurations (default `HostConfig` with safe values).

* A small set of helper functions for setting up a “test daemon” with mocked dependencies.

# Server Architecture

# Glossary

# **Glossary**

**Daemon Loop:**  
 The continuous async orchestration loop managing resource sampling, scheduling, and network sync.

**Template Container:**  
 Read-only base image providing runtime environment.

**Skeleton Container:**  
 Lightweight serialized execution environment used for paging and restoration.

**Runtime Container Instance:**  
 Actual executing container created by merging template \+ skeleton \+ live state.

**Critical Section:**  
 Task-defined region where:

* paging is forbidden

* scheduler ordering is frozen

* container cannot be preempted

**Work Unit:**  
 Monotonically increasing metric representing logical task progress.

**Checkpoint:**  
 Serialized snapshot of task execution state used for pausing and restoring.

**Resource Budget:**  
 Derived limits (CPU, memory, IO) available to daemon based on real-time system load.

**Envelope:**  
 Serialized network object wrapping metadata, payloads, results, or progress.

This section greatly improves readability and prevents confusion.

