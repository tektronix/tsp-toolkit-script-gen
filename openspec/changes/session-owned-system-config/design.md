# Design

## Status

Review draft. Requirements are in the [capability spec](specs/session-system-configuration/spec.md); motivation and scope are in [proposal.md](proposal.md). Nothing here is implemented.

## Context

Verified current behavior:

- Session creation is blocked when the host has no system configuration (`ScriptGenWebViewManager.createNewSession`). A configured system with no valid slots allows creation and shows only the empty-config message. Both stay unchanged.
- Host system configs and line frequency are sent together to the backend over stdin; the backend routes a `systems` line to `DataModel.process_system_config`.
- `process_system_config` initializes (create devices, auto-configure, evaluate) when the device list is empty, otherwise reconciles via `update_devices_for_changed_slots`, which creates/updates/invalidates devices, removes unused invalid channels, and evaluates.
- Host import already selects the single active system, and uses MP5103 local/remote mainframes with at least one non-`Empty` slot. Mixed-model systems already work (non-MP5103 mainframes are skipped).
- The host editor offers remote node IDs 1-63 with duplicate checks. Supported models come from `SUPPORTED_MODELS_DETAILS` in `resourceManager.ts`: models are read from the instrument command-set directory at runtime, and only MP5103 defines slots (3) and module options (`Empty`, `MPSU50-2ST`, `MSMU60-2`, `MSMU200-2`). Other models have no slots.
- `SweepModel` holds only the sweep config. Saved devices keep node, slot, channel, model, validity, and usage, but not the system name or mainframe model.
- The empty-config message already appears only at the beginning of a session, until the first valid system configuration arrives. It does not reappear after initialization, even if the system is removed or all slots become empty. This existing behavior stays unchanged.

## Goals / Non-Goals

**Goals**
- Hand off system-config ownership to the session with minimal change: the device create/update/delete, validation, evaluation, and generation flow is reused unchanged.
- Make the hand-off explicit and enforced in the backend.
- Persist and restore session-owned topology; reconstruct it for legacy sessions.

**Non-Goals**
- Changing host session creation, host config sending, active-system selection, device reconciliation, or validation.
- Angular UI, Trigger Flow, writing edits back to host settings, a "re-sync from host" action, or changing line-frequency ownership.

## Decisions

### 1. Explicit ownership state in the backend

| State | Host system snapshots | In-session system edits | UI |
| --- | --- | --- | --- |
| Waiting for host | Accepted (initialize on first valid) | Not available | Existing empty-config message |
| Session-owned | Ignored | Accepted | System editor + sweep view, even if empty |

The first valid import initializes the sweep and sets session-owned in one step. A genuinely new session resets to waiting. Restoring any saved session sets session-owned. Ownership is an explicit flag, not inferred from the device list, so removing all devices cannot reopen host ownership.

Rejected: inferring ownership from an empty device list. It cannot distinguish an uninitialized session from an intentionally emptied one.

### 2. In-session edits reuse the host path

The editor sends the full system configuration, in the same shape the host sends today, with a marker distinguishing in-session edits from host snapshots. When session-owned, the backend:

- drops host-marked snapshots before any mutation, save, or generation side effect (line frequency is handled separately and unchanged);
- processes session-marked edits through the existing reconciliation (`update_devices_for_changed_slots`), evaluation, and generation exactly as a host change is processed today.

No new reconciliation logic is introduced, so preservation and invalidation of assignments is identical to the host-driven behavior. Existing backend validation is applied to session edits; a malformed edit returns a visible error and leaves accepted state unchanged. The zero-or-one-system limit and node IDs 1-63 with uniqueness are enforced by the editor controls (as in the host editor), so they are not backend error cases.

The guard lives in the backend; host-side suppression is optional and not relied on.

### 3. Topology is persisted with the session

Add an optional topology field to the saved model (backend and Dioxus). It carries name, local node, remote nodes, and slots. Absent field means legacy; a present but empty topology means "owned, intentionally empty". Ordinary sweep edits must round-trip the topology unchanged. Recall applies the saved topology and sets session-owned without auto-configuration, and before any host snapshot can act.

### 4. Editor uses model metadata supplied by the host

The host supplies the supported-model metadata to the session editor. Model names are derived at runtime from the installed instrument library's command-set directories, while slot and module options come from the host's `SUPPORTED_MODELS_DETAILS`. Pass this metadata to the backend/webview rather than duplicating a static model list in Rust. This keeps editor choices aligned with the models available in the installed host environment.

The editor mirrors the host editor: model choices are the host-supported models, and slots follow the selected model's module options (MP5103 has three; other models have none). Imported systems may therefore mix models (2450 local node, MP5103 `node[1]`). Keep all nodes and their models in the session's system configuration and display them in the editor. Sweep-device extraction continues to use only populated MP5103 slots, as today; other models remain in the system configuration but do not contribute sweep devices.

### 5. Open the editor in a dismissible Systems popup

Place a **Systems** button next to the existing Timing button. It opens the system editor in a popup styled like the Timing popup. System edits take effect immediately: each accepted edit is sent to the backend and the resulting dependent sweep configuration is updated using the existing host-change path. Dismiss the popup with an **X** button like the Timing popup; dismissing it does not undo edits. There is no Apply or Cancel action.

### 6. Preserve the existing initialized-view behavior

Today, the empty-config message is shown only until the first valid system configuration arrives and does not reappear afterwards. Preserve that behavior when adding the system editor; this is not a new visibility change.

### 7. Legacy reconstruction (final phase)

For saved payloads without topology:

1. Use valid saved devices as evidence of installed modules (invalid devices are historical only).
2. Group by node and slot; collapse the two channel records into one module.
3. Represent each node found; fill remaining slots as editable `Empty`.
4. Preserve the existing sweep, invalid assignments, and device records; do not auto-configure.
5. Set session-owned even if no valid device remains; never fall back to the host.
6. Name the reconstructed system `Reconstructed system`.
7. If valid saved devices exist for `localnode`, infer its model as MP5103. Otherwise mark its model unspecified and require the user to select/update it; remote device records cannot establish the local-node model.
8. Show a one-time notice that topology was reconstructed, and persist it via the normal save. Use: “System configuration was reconstructed from saved devices. Some details, including the original name and empty nodes, could not be recovered. Review it in Systems.” If the local-node model is unknown, also show: “Local-node model could not be recovered. Select the correct model in Systems.”

Rejected: importing the host once on legacy recall, because current hardware may differ from the saved session and recall would depend on workspace settings.

Not recoverable from devices: original system name, entirely empty nodes, non-MP5103 nodes, and local-node model when no valid local-node devices exist. The placeholder system name is `Reconstructed system`; an unknown local-node model remains unspecified until the user selects/updates it.

## Risks / Trade-offs

- [Host snapshot races recall/reset] -> Enforce ownership and message ordering in the backend; test delayed and repeated host messages.
- [Ignored snapshot still saves or generates] -> Guard side effects as well as model mutation.
- [Round-trip drops topology] -> Update backend and Dioxus models together; test edit/save/recall.
- [Empty topology mistaken for legacy] -> Distinguish absent from present-empty.
- [Legacy history shows as installed hardware] -> Reconstruct from valid devices only.
- [Reconstruction is lossy] -> Notice plus explicit placeholders.

## Migration Plan

Phases are in [tasks.md](tasks.md), legacy recall last. Legacy payloads stay readable and are migrated only when normally saved; no bulk rewrite. Check older-executable behavior before changing the payload, since an older build may drop the new field on save.

## Implementation-Time UI Decisions

Defer exact popup styling and notice placement until implementing those UI items. The interaction is already decided: edits apply immediately and the X dismisses the popup without undoing changes.
