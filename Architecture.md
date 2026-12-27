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
  builds release binaries for Windows, Linux, and macOS and saves each binary
  as a workflow artifact.
- It stores each car show locally as one SQLite file, called a show database.
- When the show database schema is defined, `SCHEMA.md` must document it and
  stay up to date with every schema change. `SCHEMA.md` must include an
  embedded Mermaid ER diagram (`erDiagram`) with all database fields, keys,
  and field descriptions
  (<https://mermaid.js.org/syntax/entityRelationshipDiagram.html#attribute-keys-and-comments>).
- It runs fully offline. Car Show Register manages registrations, stores the
  show database, and creates PDF reports locally.

## Main Components

- **`desktop-ui`**: Cross-platform Slint graphical interface, with Windows as
  the primary target and support for Linux and macOS. The organizer uses it to
  create, open, or save a show database. The organizer also uses it to enter
  and edit entrant, car, and vendor records and to create PDF reports.
- **`registration-core`**: Domain logic and rules for entrants, cars, and
  vendors. It allows one entrant to register multiple cars and enforces unique
  sequential car numbers that start at 1.
- **`show-storage`**: Local SQLite storage component. It creates, opens,
  initializes, reads, saves, and updates each show database. When its SQLite
  schema is defined, `SCHEMA.md` documents it and stays up to date with every
  schema change.
- **`pdf-reporting`**: Reporting component. It formats registration data from
  the active show database into printable PDF reports.
- **`repo-infrastructure`**: Repository automation, continuous integration (CI)
  workflows, cross-platform builds and binary artifact uploads, automated
  dependency updates, verification pipelines, code-quality linters, and
  merge-gate coordination.

## External Interfaces

- **`desktop-gui`**: Cross-platform desktop windowing, user input, and native
  file-dialog interface on Windows, Linux, and macOS through Slint. The
  organizer operates Car Show Register through this interface.
- **`sqlite-file`**: Local SQLite file interface on disk. Each file stores
  one car show as a show database. The organizer can create, open, save,
  copy, or archive each show database independently.
- **`filesystem`**: Local filesystem interface. Car Show Register uses it to
  browse, open, and save show databases and PDF reports.
- **`github-actions`**: GitHub Actions event hooks (pull requests, branch
  pushes, and workflow dispatches) and the GitHub Checks API. It reports job
  conclusions and enforces merge gates for branch protection.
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
    desktop_ui --> pdf_reporting["pdf-reporting"]
    registration_core --> show_storage
    pdf_reporting --> registration_core
    pdf_reporting --> filesystem
    show_storage --> sqlite_file["sqlite-file"]
```

- **Create, open, or save a show database**: `desktop-ui` uses `desktop-gui`
  and `filesystem` to choose a path. It then calls `show-storage` to create,
  open, or save the show database through `sqlite-file`.
- **Enter and edit registrations**: `desktop-ui` sends entrant, car, and
  vendor records to `registration-core`. `registration-core` enforces rules
  and saves the show database through `show-storage` and `sqlite-file`.
- **Create printable PDF reports**: `desktop-ui` calls `pdf-reporting`.
  `pdf-reporting` reads registration data from the show database through
  `registration-core` (which reads from `show-storage`) and writes PDF reports
  through `filesystem`.
