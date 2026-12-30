# script-gen-ui-rs

A [Dioxus](https://dioxuslabs.com) (Rust → WebAssembly) implementation of the
TSP Script Generation web view, functionally equivalent to the Angular
`script-gen-ui` project. It talks to `kic-script-gen` over the same
WebSocket protocol (`ws://localhost:27950/ws`) and to the VS Code extension
host through `acquireVsCodeApi().postMessage`, so neither side needs to
change.

## Prerequisites

```sh
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.9 --locked
```

Keep `dx` and the `dioxus` crate on the same version: `dx` is pinned to 0.7.9
in the `justfile` (`dx-version`), and `Cargo.lock` pins `dioxus` to 0.7.9 to
match. `just install-dx` installs the pinned CLI.

This crate is its own Cargo workspace (it is excluded from the root workspace
because it targets `wasm32` and is driven by `dx` rather than `cargo build`).

## Development

```sh
cd script-gen-ui-rs
dx serve --platform web      # hot-reloading dev server on http://localhost:8080
```

Start `kic-script-gen` separately so the WebSocket has something to connect
to. Outside of VS Code the `acquireVsCodeApi` bridge is a logged no-op, so the
UI renders but IPC messages to the extension host are skipped.

## Build, lint, test

```sh
dx build --platform web --release                 # output: target/dx/script-gen-ui-rs/release/web/public
cargo clippy --target wasm32-unknown-unknown      # pedantic clippy, warnings denied
cargo test                                        # pure-Rust unit tests, run natively
```

Or from the repository root: `just build-release-script-gen-ui-rs`,
`just lint-script-gen-ui-rs`, `just test-script-gen-ui-rs`, and
`just pre-package-script-gen-ui-rs` (copies the build into `bin/browser`,
where `kic-script-gen` serves it from).

## Layout

```
src/
  main.rs                 launches components::app::App
  model/                  serde structs mirroring the backend JSON (SweepConfig, channels, IpcData, …)
  services/
    websocket.rs          WebSocket coroutine, 30 KB chunking, request/response handling, AppData/Backend context
    vscode.rs             acquireVsCodeApi bridge
    status.rs             global status banner state
  util/
    si.rs                 SI prefix parsing/formatting (parse_to_decimal, format_si, format_tick, …)
    timing.rs             total-time-per-step calculation (NPLC/aperture/delays)
    plot.rs               range padding and min/max downsampling
  components/
    app.rs                root: Banner + MainSweep | EmptyConfig
    banner.rs             status banner and the empty-configuration message
    main_sweep/           orchestrator: UI state, section headers, bias/step/sweep sections
    bias.rs step.rs sweep.rs channel_card.rs
                          channel cards and their shared pieces
    timing.rs list.rs     Timing popup and the list-sweep / list-step editor
    draggable.rs          draggable popup (replaces CDK drag)
    controls/             Dropdown, ChannelDropdown, InputNumeric, InputPlain, InputToggle, Tooltip, icons
    plot/                 SVG preview plots: trace computation (data.rs) and rendering (svg.rs)
assets/
  main.css                port of the Angular SCSS, keyed on VS Code CSS variables
  favicon.ico
index.html                template; dx injects the script tag. kic-script-gen rewrites every
                          src/href (including <base href="/">) to http://127.0.0.1:27950/…
```

## Behavioural notes

- Automation IDs / `aria-label`s match the Angular UI (including the
  `-Disabled` suffix on disabled controls) so existing UI tests keep working.
- Numeric and SI inputs are uncontrolled DOM inputs that commit on blur/Enter
  and revert on invalid entry, exactly like the Angular controls.
- Plots are rendered as inline SVG using VS Code theme variables directly,
  so no theme observer or colour conversion is needed.
