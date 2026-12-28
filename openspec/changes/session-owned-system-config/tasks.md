# Tasks

Review draft only; nothing is implemented. Legacy reconstruction is the last implementation phase.

## 1. Review and Contract

- [ ] 1.1 Agree the topology representation (including non-MP5103 nodes, absent versus empty) and the host-versus-session marker; verify with sample new, empty, and legacy payloads.
- [ ] 1.2 Review proposal, spec, design, and phases; verify `openspec validate session-owned-system-config --strict` passes.

## 2. Backend Ownership

- [ ] 2.1 Add explicit waiting/session-owned state with reset on new session; verify tests for no valid config, first valid config, repeated host snapshots, and a following new session.
- [ ] 2.2 Drop host system snapshots when session-owned, including save and generation side effects, leaving line frequency unchanged; verify ignored snapshots change nothing and frequency still applies.
- [ ] 2.3 Route in-session edits through the existing reconciliation, evaluation, and generation; verify results equal the same change arriving from the host (removal, replacement, re-add, all-empty).
- [ ] 2.4 Apply the existing backend validation to session edits; verify a malformed edit reports an error and keeps accepted state.

## 3. Topology Model and Persistence

- [ ] 3.1 Add the optional topology to the saved model and Dioxus models; verify serialization round-trips preserve name, nodes, models, slots, and empty-versus-absent.
- [ ] 3.2 Persist topology with normal session updates and restore it as session-owned before host snapshots can act; verify edit/save/reopen with a different host system and ordinary sweep edits.
- [ ] 3.3 Document the saved-format change; verify existing session storage and line-frequency behavior remain intact.

## 4. Rust/Dioxus System Editor

- [ ] 4.1 Pass the host's runtime model metadata to the editor, then add the Systems button beside Timing and the dismissible popup with name, local node, remote node, and slot controls; verify the model choices mirror the host and a 2450 local node with an MP5103 node[1] displays correctly.
- [ ] 4.2 Send each accepted edit immediately to the backend and apply the returned state; verify errors display and valid edits update dependent sweep configuration, and popup dismissal does not undo edits.
- [ ] 4.3 Preserve the existing initialized-view behavior when adding the system editor; verify the empty-config message still appears only before initialization and never after removal or all-empty slots.
- [ ] 4.4 Add focused UI and message tests; verify frontend checks pass and demonstrate initialization, edit, removal, and repair.

## 5. Legacy Recall and Reconstruction - Final Phase

- [ ] 5.1 Detect missing topology without confusing explicit empty topology; verify existing saved-model backfill behavior is unchanged.
- [ ] 5.2 Reconstruct modules from valid devices grouped by node/slot with the approved placeholders; verify local/remote, partially empty, and remote-only fixtures.
- [ ] 5.3 Preserve invalid assignments, historical devices, and sweep settings without auto-configuration; verify replaced-module history is not shown as installed hardware.
- [ ] 5.4 Implement no-valid-device recovery without host fallback; verify fully invalid saved setups restore an editable empty topology and preserve sweep data.
- [ ] 5.5 Show the agreed reconstruction notice (and local-node prompt when unknown) and save through the normal flow; verify later recall uses the saved topology and document the limitations.
- [ ] 5.6 Verify new-session, owned-empty, new-format recall, and legacy recall end to end with the smallest relevant backend and frontend checks, confirm Angular and Trigger Flow are unaffected, and validate the OpenSpec artifacts.
