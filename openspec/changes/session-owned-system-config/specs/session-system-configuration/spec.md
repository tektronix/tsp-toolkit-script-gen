# Session System Configuration

## Purpose

Define how Script Generation sessions hand off system-configuration ownership from the host to the session, edit it locally, and save and restore it, while reusing the existing device reconciliation behavior.

## ADDED Requirements

### Requirement: Existing waiting behavior is preserved

Session creation and the pre-initialization experience SHALL remain as today. Without an active host system configuration a session cannot be created. With a system configured but no valid slots, a session can be created and SHALL show only the existing empty-config message until a valid host configuration arrives.

#### Scenario: No active system
- **WHEN** the host has no active system configuration
- **THEN** a new session cannot be created, as today

#### Scenario: System without valid slots
- **WHEN** a new session is created and the active system has no valid slots
- **THEN** only the existing empty-config message is shown
- **AND** later host snapshots remain eligible for initialization

### Requirement: First successful host import transfers ownership

The first host configuration accepted under the existing initialization rules SHALL initialize the sweep as today and transfer system-configuration ownership to the session. Subsequent host system snapshots SHALL NOT change the session's topology, devices, sweep, or saved session, and SHALL NOT trigger generation.

#### Scenario: Host changes after initialization
- **WHEN** an initialized session receives a changed, empty, or repeated host system snapshot
- **THEN** its topology and sweep remain unchanged
- **AND** no writeback or generation job results from the ignored snapshot

#### Scenario: New session after an initialized session
- **WHEN** the user creates a genuinely new session
- **THEN** it initializes from the host independently of any earlier session's ownership

### Requirement: In-session edits reuse the existing system-change behavior

After ownership transfers, every accepted in-session system-configuration edit SHALL be sent to the backend and processed exactly as a host system change is today. Devices SHALL be created, updated, or invalidated, dependent sweep configuration re-evaluated, and generation triggered with the same results as if the host had made the same edit. Sweep settings and assignments are therefore preserved or invalidated under the existing rules, and auto-configuration SHALL NOT rerun.

#### Scenario: Module removed or replaced in session
- **WHEN** the user removes or replaces an assigned module in the session editor
- **THEN** the outcome matches the same change arriving from the host before this feature

#### Scenario: Unaffected configuration
- **WHEN** an in-session edit does not touch assigned hardware
- **THEN** existing sweep settings and assignments are unchanged

### Requirement: System edits stay local to the session

In-session system edits SHALL NOT update host system settings.

#### Scenario: Editing a session-owned system
- **WHEN** the user changes the name, nodes, or slots in the session editor
- **THEN** the session and its evaluated sweep update
- **AND** host system settings are unchanged

### Requirement: Editor supports the agreed topology scope

The Rust/Dioxus editor SHALL support zero or one system, with one local node when a system exists and zero or more remote nodes. Local-node and remote-node model choices SHALL be the host-supported models, so mixed setups (for example a 2450 local node with an MP5103 remote node) can be shown. Slot choices SHALL follow the selected model's module options. Remote node IDs SHALL be unique within 1-63. The imported system name SHALL be editable.

#### Scenario: Mixed-model system is shown
- **WHEN** the host system has a 2450 local node and an MP5103 node[1]
- **THEN** the editor shows both nodes with their models, mirroring the host configuration
- **AND** only MP5103 slots contribute sweep devices, as today

### Requirement: System editor opens in a dismissible popup

The system editor SHALL open from a Systems button beside Timing in a popup styled like the Timing popup. Accepted edits SHALL take effect immediately, and dismissing the popup SHALL NOT undo them.

#### Scenario: Open and dismiss the Systems popup
- **WHEN** the user selects Systems beside Timing
- **THEN** the system editor opens in a popup styled like the Timing popup
- **AND** the user can dismiss it with an X button
- **AND** accepted edits remain applied after dismissal

### Requirement: Empty owned configurations retain the initialized experience

Removing the system or emptying every slot SHALL retain session ownership and the initialized editor/sweep view. The application SHALL NOT return to the empty-config message or resume importing host snapshots. Devices are invalidated as today.

#### Scenario: System removed
- **WHEN** the user removes the system after initialization
- **THEN** the editor stays available to create a replacement
- **AND** later host changes remain ignored

#### Scenario: All slots emptied
- **WHEN** every slot becomes empty after initialization
- **THEN** the initialized view remains available for repair

### Requirement: Host line-frequency behavior is unchanged

Ownership transfer SHALL NOT change host line-frequency handling.

#### Scenario: Host refresh carries both values
- **WHEN** an initialized session receives a host line-frequency update with a system snapshot
- **THEN** frequency is applied as before
- **AND** the system snapshot is ignored

### Requirement: Saved sessions restore their owned topology

Session persistence SHALL retain the editable topology with the sweep. Recall SHALL restore it as session-owned without importing the current host topology or rerunning auto-configuration. An explicitly saved empty topology SHALL NOT be treated as missing legacy topology.

#### Scenario: Recall with a different host system
- **WHEN** a session with saved topology is reopened and the host system differs
- **THEN** the saved topology and sweep are restored and host snapshots cannot overwrite them, including during recall

#### Scenario: Recall of an intentionally empty topology
- **WHEN** a session saved after system removal is reopened
- **THEN** it restores an empty, editable, session-owned configuration with no host import or reconstruction

#### Scenario: Sweep edit preserves topology
- **WHEN** sweep parameters are edited and the session is saved and reopened
- **THEN** the system name, nodes, slots, and ownership are preserved

### Requirement: Legacy sessions reconstruct topology from saved devices

Recall of a saved session without topology SHALL reconstruct installed-module information from valid saved devices, grouped by node and slot and deduplicated across channels. It SHALL preserve the saved sweep and establish session ownership without host fallback. Invalid historical devices SHALL NOT be restored as installed modules.

#### Scenario: Two channel records for one module
- **WHEN** a legacy payload has two valid channel devices for one node, slot, and model
- **THEN** one module entry is reconstructed for that slot
- **AND** sweep assignments and settings are retained without auto-configuration

#### Scenario: Replaced module in saved history
- **WHEN** a legacy payload has invalid old-model records and valid replacement records at one slot
- **THEN** only the valid replacement is reconstructed as installed
- **AND** invalid records needed by saved assignments stay invalid

#### Scenario: No valid devices
- **WHEN** all saved devices are invalid or the device list is empty
- **THEN** an editable empty session-owned topology is restored and the sweep data is preserved
- **AND** the host is not consulted and the waiting message is not shown

### Requirement: Legacy reconstruction exposes its limitations

Legacy reconstruction SHALL disclose visibly that topology was reconstructed and cannot recover all original information, and SHALL persist the reconstructed topology through normal session saving.

#### Scenario: Missing original details
- **WHEN** a legacy session is reconstructed without its original name or empty nodes
- **THEN** the user sees a reconstruction notice and inferred values are not presented as original facts

#### Scenario: Migrated session recalled again
- **WHEN** a reconstructed session is saved and reopened
- **THEN** its saved topology is used without repeating reconstruction
