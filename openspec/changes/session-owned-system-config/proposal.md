# Session-owned system configuration

## Why

Script Generation currently continues applying host system changes after a session is initialized. Sessions need their own editable system configuration so that workspace changes cannot unexpectedly modify an existing sweep and saved sessions can restore their own setup.

## What Changes

The change is mainly an **ownership hand-off**: once a session is initialized from the host, system-config changes come from the session's UI instead of the host. Everything downstream of a system-config change stays as it is today.

- Hand off system-config ownership: the first accepted host configuration initializes the sweep as today; afterwards the backend ignores host system snapshots for that session.
- Add a system editor to the Rust/Dioxus webview, opened from a Systems button beside Timing in a dismissible popup: zero or one system, a local node, optional remote nodes, editable name, unique remote node IDs in the host's 1-63 range. Model dropdowns offer the host-supported models (not only MP5103), so setups such as a 2450 local node with an MP5103 `node[1]` can be shown and mirrored. Accepted edits take effect immediately; dismissing the popup does not undo them.
- Every accepted in-session edit sends the full system configuration to the backend, which processes it through the **same existing path** used for host changes (device create/update/delete, invalidation, evaluation, generation). Sweep settings and assignments behave exactly as if the host had made that edit.
- Keep in-session edits local; never write them to host settings.
- Keep the initialized editor/sweep view available after the system is removed or all slots become empty; no return to the waiting message or to host ownership (devices are invalidated as today).
- Persist the session-owned topology with the session and restore it independently of the current host configuration.
- Reconstruct missing topology for legacy saved sessions from valid saved devices, as the final implementation phase of this change.

## Existing behavior this change relies on (not changing)

- No active host system configuration: a Script Generation session cannot be created.
- A system configured but with no valid slots: the session can be created and shows only the existing empty-config message.
- Host configuration sending, active-system selection, device creation/update/deletion, backend validation, and line-frequency handling.

This is a review draft only. No application implementation is authorized by the presence of these documents.

## Capabilities

### New Capabilities

- `session-system-configuration`: Host initialization, session ownership, local topology editing, persistence, and legacy topology reconstruction.

### Modified Capabilities

None. There are no existing main specs in this checkout.

## Impact

- Backend ownership state, reset, recall, and routing of host versus in-session system configs: `kic-script-gen/src/back_end/data_model.rs` and `client_server.rs`. Device reconciliation and validation in `script-gen-manager` are reused as-is.
- Rust/Dioxus models, message handling, and the new editor UI: `script-gen-ui-rs/src/`.
- Saved session payloads gain topology data and require backward-compatible recall.
- Host: no change to session creation or system-config sending. Add a small metadata hand-off to provide the editor with the host's runtime supported-model list and per-model slot/module options.
- Angular UI, Trigger Flow behavior, the host system editor, and hardware discovery are not being redesigned.
- No new dependency is proposed.

## Review Entry Points

- [Behavior and acceptance scenarios](specs/session-system-configuration/spec.md)
- [Design, verified current behavior, and decisions requiring review](design.md)
- [Implementation phases and verification checklist](tasks.md)

Resolve the design's review blockers before implementation. Legacy recall remains the last implementation phase.
