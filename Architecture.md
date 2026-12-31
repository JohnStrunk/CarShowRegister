# Project Architecture

## Technology and Deployment Constraints

- The implementation language is Rust.
- The graphical user interface (GUI) framework is Slint.
- The primary release artifact is one standalone, portable single-file Windows
  executable (`.exe`).
- It bundles the Slint graphical user interface and a static SQLite engine.
- It requires no installer, no external DLLs, and no external runtime such as
  WebView2.
- Car Show Register is cross-platform and also builds for Linux and macOS. CI
  builds release binaries for Windows and Linux and saves each binary as a
  workflow artifact (macOS CI builds are temporarily disabled).
- Tagged releases validate the semantic version tag against `Cargo.toml`, build
  versioned release binaries for all enabled platforms, and publish them with
  SHA-256 checksums to a draft GitHub Release for manual review and final
  publication.
- It stores each car show locally as one SQLite file, called a show database.
- [`SCHEMA.md`](SCHEMA.md) documents the show database schema and must stay up
  to date with every schema change. It includes an embedded Mermaid
  entity-relationship (ER) diagram (`erDiagram`) with all tables, fields,
  types, keys, relationships, and field descriptions
  (<https://mermaid.js.org/syntax/entityRelationshipDiagram.html#attribute-keys-and-comments>).
- Car Show Register runs fully offline. It manages registrations, stores the
  show database, and formats printable reports locally for the native print
  dialog.

## Main Components

- **`desktop-ui`**: Cross-platform Slint graphical interface, with Windows as
  the primary target and support for Linux and macOS. The organizer uses it to
  create, open, or save a show database and to print reports. The organizer
  also uses it to configure per-show prices and manage people and their items
  (vehicles, vendor booths, and shirt orders). The organizer also views fees
  due and fees paid.
- **`registration-core`**: Domain logic and rules for people, vehicles, vendor
  booths, shirts, per-show unit pricing, dynamically calculated fees due,
  and fees paid. One person can hold any combination of items. When the
  organizer removes a person's last item, `registration-core` removes that
  person. `registration-core` assigns unique sequential car numbers starting at
  1 and never reuses them for that show.
- **`show-storage`**: Local SQLite storage component. It creates, opens,
  initializes, reads, saves, and updates each show database. It tracks schema
  versions and upgrades older show databases automatically when opened. It
  refuses to open show databases with a newer unsupported schema version.
  [`SCHEMA.md`](SCHEMA.md) documents its SQLite schema and stays up to date
  with every schema change.
- **`report-printing`**: Reporting component. It formats and paginates
  registration data from the active show database for the operating system
  native print dialog.
- **`repo-infrastructure`**: Repository automation, continuous integration (CI)
  workflows, cross-platform builds and binary artifact uploads, release
  automation, automated dependency updates, verification pipelines,
  code-quality linters, and merge-gate coordination.

## External Interfaces

- **`desktop-gui`**: Cross-platform desktop windowing, user input, and native
  file-dialog interface on Windows, Linux, and macOS through Slint. The
  organizer operates Car Show Register through this interface.
- **`sqlite-file`**: Local SQLite file interface on disk. Each file stores
  one car show as a show database. The organizer can create, open, save,
  copy, or archive each show database independently.
- **`filesystem`**: Local filesystem interface. Car Show Register uses it to
  browse, open, and save show databases.
- **`native-print`**: Operating system native print dialog and print-job
  interface on Windows, Linux, and macOS. Car Show Register uses it to print
  formatted show reports.
- **`github-actions`**: GitHub Actions event hooks (pull requests, branch
  pushes, tag pushes, and workflow dispatches), the GitHub Checks API, and the
  GitHub Releases API. It reports job conclusions, enforces merge gates for
  branch protection, and creates draft releases with versioned binary assets.
- **`renovate`**: Configuration interface for the Renovate bot. It automates
  dependency updates, pins digests, enforces release-age cooldowns, and
  rebases pull requests.
- **`mergify`**: Automation interface for the Mergify bot. It manages the
  merge queue, qualifies pull requests against CI checks, and merges qualified
  pull requests.
- **`cli`**: Developer and automation command-line interfaces for executing
  build tools, linters, and test runners locally or in CI containers.

## Component Interactions

The diagram and list below show runtime application interactions. They
exclude `repo-infrastructure`, `github-actions`, `renovate`, `mergify`, and
`cli`.

```mermaid
flowchart LR
    desktop_gui["desktop-gui"] <--> desktop_ui["desktop-ui"]
    desktop_ui --> filesystem["filesystem"]
    desktop_ui --> show_storage["show-storage"]
    desktop_ui --> registration_core["registration-core"]
    desktop_ui --> report_printing["report-printing"]
    registration_core --> show_storage
    report_printing --> registration_core
    report_printing --> native_print["native-print"]
    show_storage --> sqlite_file["sqlite-file"]
```

- **Create, open, or save a show database**: `desktop-ui` uses `desktop-gui`
  and `filesystem` to choose a path. It then calls `show-storage` to create,
  open, or save the show database through `sqlite-file`.
- **Enter and edit registrations**: `desktop-ui` sends show price updates and
  person, vehicle, vendor booth, and shirt records to `registration-core`.
  `registration-core` enforces domain rules, calculates fees due, and saves
  the show database through `show-storage` and `sqlite-file`.
- **Print formatted reports**: `desktop-ui` calls `report-printing`.
  `report-printing` reads registration data and show metadata from the active
  show database through `registration-core` (which reads from `show-storage`),
  paginates the report, and sends it to the operating system print dialog
  through `native-print`.
