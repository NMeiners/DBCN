README FOR CODEX (RAIL-BOUND MODE)

DBCN Host Daemon — Codex Code Generation Guide

Version 1.0 — REQUIRED FOR ALL CODE GENERATION TASKS

This repository contains the full specification for the Distributed Background Computation Network (DBCN) host daemon.
When generating code, Codex MUST follow this specification exactly. Improvisation or deviation will produce incorrect code.

This document tells Codex how to use the spec, how to structure the repo, and how to verify correctness before creating code.

1. CODEX OPERATION RULES

    These rules are mandatory. Codex must obey them for every file it generates.

    1. Always consult the full architecture spec before writing code.
        Specs are contained in `docs/DBCN_DOCS.md`

        Codex may not infer APIs or behavior not explicitly defined.
        If something is unclear, Codex must:

        - Search the spec for the relevant section

        - Infer based only on explicit instructions

        - Never invent missing behavior

    2. Never generate files in arbitrary order.

        File generation must follow an inside-out dependency order:

        1. core/interface.rs traits

        2. Data models

        3. Config structs

        4. security/

        5. local/

        6. foreign/

        7. core/ subsystem modules

        8. app/ wiring

        9. main.rs last

        Codex must check this ordering before generating each file.

    3. Code must reflect module boundaries exactly as described.

        - No circular dependencies

        - core depends only on core/interface.rs

        - local is OS-specific

        - foreign handles networking

        - security handles crypto

        - app wires everything

        - main is a thin entry point

    4. Always respect the directory layout defined in the spec.

        All paths must exactly match:

        dbcn_root/
            config/
            logs/
            temp/
            tasks/{payloads,checkpoints,results,metadata}
            containers/{templates,skeletons,runtime}
            state/

    5. All cross-module APIs must match the trait definitions.

        Codex must not alter:

        - Method names

        - Parameter names

        - Return types

        - Asynchrony (async required where specified)

        - Error types (must use defined enums)

    6. Work unit, checkpoint, and paging semantics must be honored exactly.

        Specifically:

        - No checkpointing in critical sections

        - Paging only occurs when allowed

        - Work units are monotonic

        - Checkpoints must round-trip serialize/deserialize

    7. All network envelopes must round-trip JSON/CBOR cleanly.

        Codex must implement serialization rules exactly as defined.

    8. Security logic must use the algorithms defined in SecurityConfig.

        No improvisation, no alternative schemes.

2. BEFORE CODE GENERATION: REQUIRED CHECKLIST

    Codex must complete this checklist before writing any code.

    1. Locate the following sections in the specs:

        - Core interfaces

        - Data models

        - Container architecture

        - Task lifecycle

        - Security architecture

        - Foreign protocol

        - Local storage/paging/platform

        - Config model

        - Workflows (startup, shutdown, steady-state)

    2. Verify the following invariants:

        - All modules have one-way dependencies

        - No module uses an API not defined in core/interfaces

        - Data models match the networking envelopes

        - ResourceBudget and ResourceSnapshot align with scheduler logic

        - ContainerSpec matches isolation/sandbox layers

        - File layout in StorageConfig matches core’s expectations

    3. Confirm expected code generation order
        (See Rule #2).

    Codex must check off each requirement mentally before generating any file.

3. HOW CODEX MUST GENERATE CODE
    1. Phase 1 — Foundation

        Codex generates:

        1. core/interface.rs

        2. All data models (core/models/*)

        3. All error enums (CryptoError, NetworkError, StorageError, etc.)

        4. Config structs and default values

        5. Module scaffolding with empty implementations

    2. Phase 2 — Security + Local + Foreign

        Codex generates:

        - Full security/* implementation

        - local/storage, local/paging, local/platform/*

        - foreign/* networking (session, protocol, transport, net)

    3. Phase 3 — Core Logic

        Codex generates:

        - ResourceManager

        - TaskManager + Queue + Lifecycle

        - Scheduler

        - ContainerManager + isolation/sandbox layers

        - CheckpointManager

        - Telemetry subsystem

        - Daemon

    4. Phase 4 — Application Layer

        Codex generates:

        - app/config loader/validator

        - app/bootstrap

        - AppHandle

        - Root directory creation logic

        - Signal handling

    5. Phase 5 — Entry Point

        Codex generates:

        - main.rs as a thin wrapper

4. TESTING REQUIREMENTS

    Codex must also generate:

    1. Unit tests

        For:

        - Task lifecycle

        - Scheduler

        - Checkpoint integrity

        - ResourceManager budgeting

        - Networking envelope round-trips

        - StorageBackend atomicity

    2. Integration tests

        Simulated:

        - Full task lifecycle

        - Paging + checkpoint restore

        - Degraded / Paused transitions

        - Network errors + retry logic

    3. Mocks / fakes

        Codex must provide mocked implementations for:

        - PlatformResourceProvider

        - NetworkBridge

        - StorageBackend

        - SecurityProvider

    These allow core to be tested without OS or network dependencies.

5. NEVER DO THIS

    Codex must never:

    - Invent new lifecycle states

    - Add fields to envelopes not defined in the spec

    - Generate containers that break sandbox/isolation boundaries

    - Modify the storage layout

    - Introduce blocking I/O in async functions

    - Hardcode algorithms instead of respecting SecurityConfig

    - Skip error handling or rely on unwrap/expect

    - Collapse modules into fewer files “for convenience”

6. SUMMARY

    This repository is driven by a strict architecture.
    Codex must:

    - Reference the spec before writing code

    - Generate modules in dependency order

    - Match interfaces exactly

    - Use the workflow and lifecycle defined

    - Respect all safety rules (paging, critical sections, shutdown)