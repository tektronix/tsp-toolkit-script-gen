#!/usr/bin/env just --justfile

set windows-shell := ['powershell']

vendor := if os() == 'windows' { "-pc" } else if os() == 'darwin' { "-apple" } else { "-unknown" }
build := if os() == 'windows' { "-msvc" } else if os() == 'darwin' { "" } else { "-gnu" }
vsc-os := if os() == 'windows' { "win32" } else { os() }
vsc-arch := if arch() == "x86_64" { "x64" } else { "arm64" } # we only support x86_64 or ARM-64

package-name := replace_regex(`npm pkg get name`, "\"", "")
orig-package-os := replace_regex(`npm pkg get os`, "\\{}", "")
orig-package-cpu := replace_regex(`npm pkg get cpu`, "\\{}", "")

native-triple := (arch() + vendor +"-" + os() + build)
native-vscode-platform := (vsc-os + "-" + vsc-arch)

# Version of the Dioxus CLI (`dx`) used to build script-gen-ui-rs.
dx-version := "0.7.9"

default triple=native-triple:
    @echo "{{package-name}}"
    @just --list

pr triple=native-triple: init fmt lint (build triple) test (package triple)

init: init-script-gen-ui-rs init-rust init-root

check-fmt: check-fmt-script-gen-ui-rs check-fmt-rust

fmt: fmt-script-gen-ui-rs fmt-rust

lint: lint-script-gen-ui-rs lint-rust

build triple=native-triple: build-script-gen-ui-rs (build-rust triple)

build-release triple=native-triple:
    just build-release-script-gen-ui-rs
    just build-release-rust {{triple}}

test: test-rust test-script-gen-ui-rs

test-cov: test-cov-rust test-cov-script-gen-ui-rs

sbom: sbom-script-gen-ui-rs sbom-rust sbom-root

pre-package triple=native-triple target-dir="": (build-release triple) pre-package-script-gen-ui-rs (pre-package-rust triple)
    {{if target-dir != "" { "rm -r " + target-dir + "/bin" + "/*" } else { "" } }}
    {{if target-dir != "" { "cp -r bin/* '" + target-dir + "/bin'" } else { "" } }}

package vscode-platform=native-vscode-platform os=os() cpu=arch() triple=native-triple: && packaging-cleanup
    npm pkg set "name={{package-name}}-{{vscode-platform}}" --verbose
    npm pkg set "os[0]={{os}}" --verbose
    npm pkg set "cpu[0]={{cpu}}" --verbose
    cat package.json
    npm pack

packaging-cleanup:
    npm pkg set "name={{package-name}}" --verbose
    npm pkg {{if orig-package-os != "" { 'set "os[0]={{orig-package-os}}"' } else { 'delete "os"'} }} --verbose
    npm pkg {{if orig-package-cpu != "" { 'set "cpu[0]={{orig-package-cpu}}"' } else { 'delete "cpu"'} }} --verbose

################################################################################
# INIT #########################################################################
################################################################################

# Initialize the root npm project
[group("init")]
init-root:
    npm install --devDependencies

# Initialize the script-gen-ui-rs (Dioxus) project: wasm32 compile target
[group("init")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
init-script-gen-ui-rs:
    rustup target add wasm32-unknown-unknown

# Install the Dioxus CLI (dx) used to bundle script-gen-ui-rs (no-op if already installed)
[group("init")]
[group("script-gen-ui-rs")]
install-dx:
    cargo install dioxus-cli --version {{dx-version}} --locked

# Initialize all rust projects
[group("init")]
[group("rust")]
init-rust:
    cargo check

################################################################################
# CHECK-FMT ####################################################################
################################################################################

# script-gen-ui-rs
[group("check-fmt")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
check-fmt-script-gen-ui-rs:
    cargo fmt --check

# Rust
[group("check-fmt")]
[group("rust")]
check-fmt-rust:
    cargo fmt --check

################################################################################
# FMT ##########################################################################
################################################################################

# script-gen-ui-rs
[group("fmt")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
fmt-script-gen-ui-rs:
    cargo fmt

# Rust
[group("fmt")]
[group("rust")]
fmt-rust:
    cargo fmt

################################################################################
# LINT #########################################################################
################################################################################

# script-gen-ui-rs (wasm32 for the real app, native for the unit tests)
[group("lint")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
lint-script-gen-ui-rs: init-script-gen-ui-rs
    cargo clippy --target wasm32-unknown-unknown
    cargo clippy --tests

# Rust
[group("lint")]
[group("rust")]
lint-rust: init-root
    cargo clippy
    cargo clippy --tests

################################################################################
# BUILD ########################################################################
################################################################################

# script-gen-ui-rs
[group("build")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
build-script-gen-ui-rs: init-script-gen-ui-rs install-dx
    -rm -r target/dx/script-gen-ui-rs/debug/web/public
    dx build --platform web

# Rust
[group("build")]
[group("rust")]
build-rust triple=native-triple:
    cargo build --target {{triple}}

################################################################################
# BUILD-RELEASE ################################################################
################################################################################

# script-gen-ui-rs
[group("build-release")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
build-release-script-gen-ui-rs: init-script-gen-ui-rs install-dx
    -rm -r target/dx/script-gen-ui-rs/release/web/public
    dx build --platform web --release

# Rust
[group("build-release")]
[group("rust")]
build-release-rust triple=native-triple:
    cargo build --release --target {{triple}}

# All
[group("build-release")]
[group("all")]
compile-toolkit:
    code . --"{{env("TOOLKIT_DIR", "\\")}}"
    code --profile-temp --extensionDevelopmentPath="{{env("TOOLKIT_DIR", "\\")}}"

build-release-dev triple=native-triple:
    just build-release {{triple}}
    just pre-package {{triple}} "{{env("TARGET_DIR", "\\")}}"
    just compile-toolkit

################################################################################
# TEST #########################################################################
################################################################################

# script-gen-ui-rs (pure-Rust unit tests; they run natively, no browser needed)
[group("test")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
test-script-gen-ui-rs:
    cargo test

# Rust
[group("test")]
[group("rust")]
test-rust:
    -rm -r "{{env("TEST_DIR", "test-results")}}"
    -mkdir -p '{{env("TEST_DIR", "test-results")}}'
    cargo nextest r --all --all-targets
    @mv test-results/default/* "{{env("TEST_DIR", "test-results")}}"
    @rm -r test-results/default

################################################################################
# TEST-COV #####################################################################
################################################################################

# script-gen-ui-rs: coverage isn't collected for the wasm crate yet, but the
# unit tests still run so CI exercises them.
[group("test-cov")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
test-cov-script-gen-ui-rs:
    cargo test

# Rust
[group("test-cov")]
[group("rust")]
test-cov-rust $CARGO_TERM_VERBOSE="true":
    -rm -r "{{env("TEST_DIR", "test-results")}}"
    -mkdir -p '{{env("TEST_DIR", "test-results")}}'
    cargo llvm-cov nextest --cobertura --branch > "{{env("TEST_DIR", "test-results")}}/script-gen-rust.cobertura.xml"
    @mv test-results/default/* "{{env("TEST_DIR", "test-results")}}"
    @rm -r test-results/default

################################################################################
# SBOM #########################################################################
################################################################################

[group("sbom")]
[group("root")]
sbom-root: init-root
    npx @cyclonedx/cyclonedx-npm --output-format JSON --package-lock-only --output-reproducible --output-file root.npm.cdx.json

# script-gen-ui-rs (its own workspace, so `sbom-rust --all` doesn't cover it)
[group("sbom")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
sbom-script-gen-ui-rs:
    cargo cyclonedx --format json --describe crate -vvv

# Rust
[group("sbom")]
[group("rust")]
sbom-rust:
    cargo cyclonedx --format json --all --describe crate -vvv

################################################################################
# PACKAGE ######################################################################
################################################################################

prep-package:
    -rm -r bin
    -mkdir -p bin

# Build must be run first. Not a hard requirement here because we don't want to build again in CI.
# kic-script-gen serves the UI from a `browser` dir next to its executable, so the dx output goes in bin/browser.
[group("package")]
[group("script-gen-ui-rs")]
[working-directory: 'script-gen-ui-rs']
pre-package-script-gen-ui-rs: prep-package
    -mkdir -p ../bin/browser
    cp -r target/dx/script-gen-ui-rs/release/web/public/* ../bin/browser

# Build must be run first. Not a hard requirement here because we don't want to build
# again in CI
[group("package")]
[group("rust")]
pre-package-rust triple=native-triple:  prep-package
    cp target/{{triple}}/release/kic-* ./bin
    -rm bin/*.pdb
    -rm bin/*.d
