# Car Show Register

Car Show Register is a standalone cross-platform desktop application written in
Rust with the Slint GUI framework and a statically bundled SQLite engine. Its
primary target is one portable single-file Windows executable (`.exe`). It also
supports Linux and macOS. One car club organizer uses it to manage advance
registrations for people, vehicles, vendor booths, and t-shirts at a car show.
Each car show uses one local SQLite file, called a show database. Car Show
Register creates printable PDF reports for the car show.

This repository contains authoritative documentation, infrastructure
specifications, and the initial Car Show Register application. It includes a
Cargo workspace with the `check-path-lengths` utility
([`tools/check-path-lengths/`](tools/check-path-lengths/)), the `rstest-bdd`
test harness ([`tests/bdd.rs`](tests/bdd.rs)) and step definitions
([`features/steps/`](features/steps/)), and the pointer interaction tests
([`tests/ui_pointer.rs`](tests/ui_pointer.rs)).

## Initial Application

The initial application implements launch, database open, create, and close,
and a placeholder main screen. `show-storage` initializes the schema version 1 tables in
[`SCHEMA.md`](SCHEMA.md), enables `PRAGMA foreign_keys = ON`, upgrades
supported lower schema versions (`0` to `1`), rejects negative
`PRAGMA user_version` values, and rejects higher schema versions.
`registration-core` implements the data model rules and dynamic fee
calculation. Graphical registration forms and PDF reports are planned
capabilities described in [`Vision.md`](Vision.md).

The application starts on a launch window titled `Car Show Register`. It uses
Slint's `native` style without Qt to match the host platform while keeping one
standalone executable.

- **`Open...`**: Opens a native file-open dialog filtered to `.sqlite` files
  (with an `All Files` fallback). It validates the selected SQLite database
  without modifying its bytes.
- **`New...`**: Opens a native file-save dialog filtered to `.sqlite` files
  (with an `All Files` fallback). It adds `.sqlite` when the path has no
  extension. It refuses to overwrite any existing file.
- **`Exit`**: Exits the application cleanly from the launch window. If the
  application closes while a database is open (for example, through the window
  close control or exit callback), it does not require closing the database
  first.

Each launch window button shows a description next to the button. Each
interactive control (`Open...`, `New...`, `Exit`, and `Close Database`) shows
a floating tooltip near the control on hover. Canceling a file dialog
returns quietly to the launch window. Open or create errors show a native error
alert from the operating system and keep the launch window open.

After opening or creating a valid show database, the window switches to a
placeholder main screen. That screen shows the active database path and a
`Close Database` button to return to the launch window. Newly created show
databases use `journal_mode = DELETE` and `synchronous = FULL`. Opened existing
databases set connection-local `synchronous = FULL` and keep their existing
`journal_mode` so opening does not modify file bytes. Standalone statements
persist immediately to the SQLite file on disk.

## Authoritative Specifications

The following files and directories define the project vision, architecture,
show database schema, methodology, and format for feature specifications:

- [`Vision.md`](Vision.md): Project goals, target audience, and initial scope.
- [`Architecture.md`](Architecture.md): High-level components, external
  interfaces, interactions, and technology constraints.
- [`AGENTS.md`](AGENTS.md): Development methodology, skills, and subagent
  roles.
- [`SCHEMA.md`](SCHEMA.md): Documents the show database schema and stays up
  to date with every schema change. It uses an embedded Mermaid
  entity-relationship (ER) diagram (`erDiagram`) to show all tables, fields,
  types, keys, relationships, and field descriptions.
- [`features/AGENTS.md`](features/AGENTS.md): Gherkin schema, Easy Approach to
  Requirements Syntax (EARS) rules, tagging standards, and step definition
  layout.
- [`features/`](features/): Feature specifications and step definitions,
  including `features/desktop-ui/`, `features/show-storage/`,
  `features/registration-core/`, and `features/repo-infrastructure/`.
- [`.agents/`](.agents/): Skills and subagent definitions for this repository.

## Skills and Agents

This repository includes these skills in [`.agents/skills/`](.agents/skills/):

- `workflow-software-development`: Research, clarify, implement, document, and
  review a change.
- `workflow-software-review`: Review a change in ordered passes, from an
  independent correctness audit to documentation accuracy.
- `workflow-technical-writing`: Write and update technical documentation.
- `review-pr`: Fetch a pull request, run `workflow-software-review` in PR mode,
  and format the review output.
- `asd-ste100`: Rewrite ambiguous English into ASD-STE100 Simplified Technical
  English. This repository keeps a vendored copy from
  `danyuchn/asd-ste100-skill` and tracks it in
  [`skills-lock.json`](skills-lock.json).
- `eliciting-requirements`: Turn goals and feature requests into precise EARS
  requirements. This repository keeps a vendored copy from
  `redhat-et/ProtoBot` and tracks it in [`skills-lock.json`](skills-lock.json).

Restore the locked skills with `npx skills install --frozen-lockfile`.

[`.agents/agents/`](.agents/agents/) defines the subagents that these skills
use. Antigravity/agy discovers subagents in that directory:

- `senior-developer`: Writes and updates source code and tests.
- `test-engineer`: Reviews correctness, compatibility, security, and
  requirements.
- `technical-writer`: Writes and updates documentation.
- `editor`: Proofreads and reviews writing for factual accuracy, grammar,
  style, and `asd-ste100` conformance.
- `general`: Executes arbitrary tasks, such as running tests and reporting
  results.
- `explore`: Investigates the codebase and documentation in read-only mode.

Antigravity/agy does not include `general` or `explore` as built-in agents, so
this repository defines them.

## Development Workflow

All behavior follows the spec-driven workflow defined in
[`AGENTS.md`](AGENTS.md):

1. Elicit EARS requirements with the `eliciting-requirements` skill.
2. Add each EARS rule as a `.feature` file in `features/`, according to
   [`features/AGENTS.md`](features/AGENTS.md).
3. Write step definitions and property-based tests under
   `features/steps/{given,when,then}/`. Run them to prove they fail (Red
   phase).
4. Implement the behavior with the `workflow-software-development` skill.
5. Update the documentation with the `workflow-technical-writing` skill.
6. Review the change with the `workflow-software-review` skill.

## Development Setup (Windows)

Use `winget` to install the Visual Studio 2022 Build Tools (MSVC linker and
Windows SDK) and `rustup`.

1. Install the Visual Studio 2022 Build Tools with the C++ workload:

   ```powershell
   winget install --id Microsoft.VisualStudio.2022.BuildTools -e --accept-source-agreements --accept-package-agreements --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```

2. Install `rustup` (the Rust toolchain manager):

   ```powershell
   winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements
   ```

3. Open a new terminal to load the updated `PATH`. Check the installation:

   ```powershell
   rustc --version
   cargo --version
   ```

The [`rust-toolchain.toml`](rust-toolchain.toml) file pins Rust `1.100.1` with
`rustfmt` and `clippy`. `rustup` installs that toolchain automatically when you
run `cargo` or `rustc` inside this repository.

The [`.cargo/config.toml`](.cargo/config.toml) file enforces a 10-day minimum
publish age (`global-min-publish-age`) for Cargo registry dependencies. This
10-day cooldown matches the global minimum release age in
[`.github/renovate.json5`](.github/renovate.json5) and requires Cargo `1.100`
or later. Rust `1.89` remains the MSRV checked by CI with `--locked`, while
`rust-toolchain.toml` pins `1.100.1` so lockfile updates enforce the cooldown.
Builds using an existing `Cargo.lock` (`--locked`) still pass if a security
patch is newer than 10 days. For an urgent security update in PowerShell,
override the policy for one command:

```powershell
$env:CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE = "allow"
cargo update -p <crate-name> --precise <version>
Remove-Item Env:CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE
```

Renovate handles `vulnerabilityAlerts` with `minimumReleaseAge: "0 days"`.
If an automated security PR fails Cargo resolution under `deny`, run the
override command above on the PR branch to update `Cargo.lock`.

## Verification

The `features/` directory contains specifications for the desktop UI
(`features/desktop-ui/`), local SQLite storage (`features/show-storage/`),
registration domain logic (`features/registration-core/`), and repository
infrastructure (`features/repo-infrastructure/`).

Run the `check-path-lengths` unit tests, pointer interaction tests
([`tests/ui_pointer.rs`](tests/ui_pointer.rs)), and `rstest-bdd`
specifications ([`tests/bdd.rs`](tests/bdd.rs)):

```bash
cargo test --workspace --locked
```

Check that every repository-relative file pathname is 127 characters or
shorter. The utility excludes `.git/` and `__pycache__/` at any depth, and
`target/` at the root:

```bash
cargo run --locked -p check-path-lengths -- .
```
