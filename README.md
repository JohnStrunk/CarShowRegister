# Car Show Register

Car Show Register is a standalone cross-platform desktop application written in
Rust with the Slint GUI framework and a statically bundled SQLite engine. Its
primary target is one portable single-file Windows executable (`.exe`). It also
supports Linux and macOS. Its target user is one car club organizer who
manages advance registrations for people, vehicles, vendor booths, and
shirts. Each car show uses one local SQLite file, called a show database.
The application supports graphical registration forms and native printing of
formatted reports.

This repository contains authoritative documentation, infrastructure
specifications, and the initial Car Show Register application. It includes:

- The `check-path-lengths` utility
  ([`tools/check-path-lengths/`](tools/check-path-lengths/)) in the Cargo
  workspace.
- The `rstest-bdd` test harness ([`tests/bdd.rs`](tests/bdd.rs)) and step
  definitions ([`features/steps/`](features/steps/)).
- The pointer interaction tests ([`tests/ui_pointer.rs`](tests/ui_pointer.rs)).

## Initial Application

The initial application implements the launch window, database
open/create/close, and a tabbed main screen with the `Configuration`,
`People`, `Owners`, `Vehicles`, `Vendors`, `Shirts`, `Cards`,
`Import/Export`, and `About` tabs.
`show-storage` initializes the schema version 2 tables in
[`SCHEMA.md`](SCHEMA.md) and enables `PRAGMA foreign_keys = ON`. It upgrades
version `0` and version `1` databases to version `2`, rejects negative
`PRAGMA user_version` values, and rejects higher schema versions. `registration-core` implements the
data model rules and dynamic fee calculation. `report-printing` implements
native printable reports described in [`Vision.md`](Vision.md).

The application starts on a launch window titled `Car Show Register`. It uses
Slint's `native` style without Qt to match the host platform while keeping one
standalone executable.

- **`Open...`**: Opens a native file-open dialog filtered to `.sqlite` files
  (with an `All Files` fallback). It validates the selected SQLite database.
  It does not modify files that are already at schema version `2` or files that
  fail validation. It upgrades valid version `0` and version `1` databases
  atomically to version `2`.
- **`New...`**: Opens a native file-save dialog filtered to `.sqlite` files
  (with an `All Files` fallback). It adds `.sqlite` when the path has no
  extension. It refuses to overwrite any existing file.
- **`Exit`**: Closes the application from the launch window. When the
  `Configuration` tab has no unsaved changes, closing the application window
  with an open database does not require clicking `Close Database` first.

Each launch window button shows a description next to the button. The
`Open...`, `New...`, `Exit`, `Configuration`, `People`, `Owners`, `Vehicles`,
`Vendors`, `Shirts`, `Cards`, `Import/Export`, `About`, `Save`, `Reset`,
`Close Database`, `Add Person...`, `Print...`, `Export as CSV...`,
`Import from CSV...`, `View License`,
`Find the current and previous releases on GitHub`, and `Open an issue`
controls show a floating tooltip near each control on hover.
Each column header in the `People`, `Owners`, `Vehicles`, `Vendors`,
and `Shirts` tables also shows a floating tooltip near the header on hover.
Each filter icon on the `Owners`, `Vehicles`, `Vendors`, and `Shirts` tables
also shows a floating tooltip on hover.

The modal buttons (`Cancel`, `Discard`, `Save`, `Reset`, `OK`, `Close`,
`Keep Editing`, and `Delete`) and the `Pick Start Date` and `Pick End Date`
calendar icon buttons also show floating hover tooltips. The `Reset` button inside a filter
dropdown has no hover tooltip. The nine price input fields and `Amount Paid`
expose tooltip text only as accessibility descriptions. Canceling a file dialog
returns quietly to the launch window. Open or create errors show a native error
alert from the operating system and keep the launch window open.

After you open or create a valid show database, the window switches to a tabbed
interface with `Configuration` selected first. A status bar at the bottom
displays the active database path. The `Configuration` tab shows optional show
details (`Show Name`, `Start Date`, and `End Date` with calendar date pickers),
the read-only next car number, and all nine per-show unit prices:

- Member vehicle fee
- Non-member vehicle fee
- Vendor booth space fee
- Shirt unit prices for `S`, `M`, `L`, `XL`, `XXL`, and `XXXL`

The `Configuration` tab applies these rules:

- Monetary fields accept non-negative dollars and cents with up to 2 decimal
  places. When focus leaves a valid field, the UI displays whole dollars when
  cents are zero (for example, `12`) and two decimal places when cents are
  non-zero (for example, `12.34`). The database stores integer cents.
- The `Show Name` field capitalizes the first letter of each word on blur.
- The application shades invalid monetary fields red.
- The `Configuration` tab buffers edits until you select `Save`. `Reset`
  reverts all fields to the values stored in the database and clears invalid
  highlights.
- The application disables `Save` and `Reset` when all fields are valid and
  match the database. This includes after you manually undo an edit.
- `Save` stays enabled when an edit is invalid. If you select `Save` with
  invalid fields or a storage write error occurs, the application shows an
  in-window error modal naming the problem. It stays on the `Configuration` tab
  and preserves buffered edits.
- The in-window error modal stays within the window bounds so the title and
  `OK` button remain visible. When a message exceeds the available space, the
  message area scrolls vertically without horizontal overflow.
- When `Configuration` has unsaved changes, the application shows an in-window
  modal with `Cancel`, `Discard`, and `Save`. This modal appears when you
  select `Close Database`, switch to another tab (`People`, `Owners`,
  `Vehicles`, `Vendors`, `Shirts`, `Cards`, `Import/Export`, or `About`), or
  close the application window.

The `People` tab is the second tab after `Configuration`. It displays an
enabled `Add Person...` button in the top-right corner above a read-only
table. Click `Add Person...` to open the dialog for a new person. Click any
table row to open the dialog for that person. The `Close Database` button
appears only on the `Configuration` tab.
The table shows one row per registered person with eight columns:

- `Name`: Displays `Last, First`.
- `Member`: Displays a read-only checkbox for local club membership.
- `Cars`: Displays the total number of registered vehicles.
- `Booths`: Displays the sum of `quantity` across vendor booth records.
- `Shirts`: Displays the sum of `quantity` across shirt order lines.
- `Owed`: Displays total fees owed in USD as whole dollars when cents are zero
  (for example, `$12`) or with 2 decimal places when cents are non-zero (for
  example, `$12.34`).
- `Paid`: Displays total fees paid in USD using the same whole-dollar/cents
  format.
- `Due`: Displays `Owed - Paid` in USD using the same whole-dollar/cents
  format. Overpayment (`Paid > Owed`) appears in bold red text inside
  parentheses, such as `($10)` or `($10.50)`.

The `People` tab applies these rules:

- When no people are registered, the table shows all eight column headers and
  displays `No people registered.` centered in the table body.
- Columns auto-size proportionally to fit the window without a horizontal
  scrollbar. A vertical scrollbar appears when rows exceed the table height.
- When at least one person is displayed, a non-scrolling totals status row is
  pinned at the bottom of the table showing `Total (<count>)` under `Name`,
  the club member count under `Member`, summed totals under `Cars`, `Booths`,
  `Shirts`, and `Due` (bold red parentheses when negative), and blank cells
  under `Owed` and `Paid`. The totals row is hidden when the table is empty.
- When you click an inactive column header, the table sorts by that column
  in ascending order. When you click the active column header, the table
  toggles between ascending (`▲`) and descending (`▼`) order.
- `Name` sorts case-insensitively (Unicode) by last name, then first name;
  names that differ only in letter case fall through to the next field or
  tie-breaker.
- `Member` sorts club members first on ascending sort.
- Numeric and monetary columns sort numerically, including negative
  overpayment balances in `Due`.
- For both ascending and descending sorts, the table breaks ties by `Name`
  ascending, then by person ID ascending.
- The default sort on database open or create is `Name` ascending.
- The table keeps the active sort while you switch between tabs with the same
  database open. Closing and reopening a database, or restarting the
  application, resets sorting to `Name` ascending.
- Saving updated prices on `Configuration` refreshes `Owed` and `Due` on
  `People` while keeping the active sort order.

The main screen includes four additional read-only table tabs after `People`:
`Owners`, `Vehicles`, `Vendors`, and `Shirts`. These four tabs omit the
`Add Person...` button and display a `Print...` button in the top-right corner
above the table. The `Print...` button is enabled when the table has at least
one row and disabled when the table has zero rows. Click any row on these tabs
to open the Edit Person dialog for that row's person. Saving or deleting a
person refreshes all tables immediately while keeping the active tab, its sort
order, and its active filters.

- **`Owners`**: Shows one row per person with at least one vehicle. Empty
  message: `No owners registered.` Columns are `Name` (`Last, First`),
  `Member` (read-only checkbox), `Phone` (`XXX-XXX-XXXX`, or blank when empty),
  `Email` (or blank when empty), `Vehicle Numbers` (ascending comma-separated
  car numbers, sorted numerically), and `Amt Due` (`Owed - Paid`, matching
  `People` tab formatting and bold red overpayment parentheses, sorted
  numerically). Default sort is `Name` ascending.
- **`Vehicles`**: Shows one row per vehicle. Empty message:
  `No vehicles registered.` Columns are `Car Number` (sorted numerically),
  `Year` (sorted numerically), `Make`, `Model`, `Name` (`Last, First`),
  `Featured` (read-only checkbox), `Member` (read-only checkbox), and `Phone`
  (`XXX-XXX-XXXX`, or blank when empty). Default sort is `Car Number`
  ascending.
- **`Vendors`**: Shows one row per vendor booth record, repeating `Name` when a
  person has multiple booths. Empty message: `No vendors registered.` Columns
  are `Name` (`Last, First`), `Company` (or blank when empty), `Phone`
  (`XXX-XXX-XXXX`, or blank when empty), `Spaces` (sorted numerically),
  `Description`, and `Amt Due` (`Owed - Paid`, matching `People` tab formatting
  and bold red overpayment parentheses, sorted numerically). Default sort is
  `Name` ascending.
- **`Shirts`**: Shows one row per person with at least one shirt order. Empty
  message: `No shirts ordered.` Columns are `Name` (`Last, First`), `Phone`
  (`XXX-XXX-XXXX`, or blank when empty), size columns `S`, `M`, `L`, `XL`,
  `XXL`, and `XXXL` (`-` for zero, sorted numerically), and `Amt Due`
  (`Owed - Paid`, matching `People` tab formatting and bold red overpayment
  parentheses, sorted numerically). Default sort is `Name` ascending.

All four view tables share these sorting, filtering, and layout rules:

- Clicking an inactive column header sorts that column ascending (`▲`).
- Clicking the active column header toggles between ascending (`▲`) and
  descending (`▼`).
- All text columns (`Name`, `Email`, `Make`, `Model`, `Company`, and
  `Description`) sort case-insensitively (Unicode). Values that differ only in
  letter case fall through to the next field or tie-breaker.
- Boolean columns sort `true` first on ascending sort.
- `Owners` and `Shirts` break ties by `Name` ascending, then person ID
  ascending. `Vehicles` breaks ties by `Car Number` ascending, then vehicle
  ID ascending. `Vendors` breaks ties by `Name` ascending, then booth ID
  ascending.
- Columns auto-size proportionally without a horizontal scrollbar. A vertical
  scrollbar appears when rows exceed the table height.
- When at least one row is visible, a non-scrolling totals status row is pinned
  at the bottom of each table showing the same column totals as the
  corresponding printed report, computed over the currently filtered rows.
  When a tab has no rows or active filters match zero rows, the totals row is
  hidden.
- Each tab keeps its own sort and filter state across tab switches while the
  database stays open. Opening, creating, or closing a database resets every
  tab to its first column ascending and clears all filters.

The `Owners`, `Vehicles`, `Vendors`, and `Shirts` tabs support per-column
filtering (`Configuration` and `People` do not):

- **`Owners`**: `Member` (Yes/No), `Phone` (Yes/No), `Email` (Yes/No),
  `Amt Due` (`Owes money` for balances above `$0`, `Needs refund` for balances
  below `$0`).
- **`Vehicles`**: `Year` (inclusive optional min–max range), `Make`
  (multi-select), `Model` (multi-select), `Featured` (Yes/No), `Member`
  (Yes/No), `Phone` (Yes/No).
- **`Vendors`**: `Phone` (Yes/No), `Amt Due` (`Owes money` for balances above
  `$0`, `Needs refund` for balances below `$0`).
- **`Shirts`**: `Phone` (Yes/No), `Amt Due` (`Owes money` for balances above
  `$0`, `Needs refund` for balances below `$0`).

Each filterable column header shows a funnel icon next to the sort label:

- The icon is hollow (outline) when the filter is clear and solid (filled) when
  the filter is active. Hovering the icon displays a tooltip naming the filter
  and its active value when set.
- Clicking a filter icon opens that column's dropdown without changing sort
  order. Changes apply immediately.
- Every dropdown includes a `Reset` button that clears only that column's
  filter. Clicking outside the dropdown (including on the filter icon, another
  tab, or a row) or pressing `Escape` closes the dropdown without activating
  the underlying control. Switching tabs, opening the Edit Person dialog, or
  opening, creating, or closing a database programmatically also closes it.
- For `Email` and `Phone`, `Yes` matches non-empty values and `No` matches
  blank values.
- `Make` and `Model` list all unique values in the show sorted alphabetically
  (case-insensitive). Multiple selections within one column match any selected
  value. Unchecking all items clears that column's filter. If edits or
  deletions remove a selected value from the show, the application removes that
  selection automatically.
- `Year` accepts ASCII digits only for its optional minimum and maximum bounds.
  If minimum is greater than maximum, zero rows match without error.
- Active filters across different columns on a tab combine with logical AND.
- When a tab has underlying records but active filters match zero rows, the
  table displays `No matching records.` centered in the body and disables
  `Print...`.

Clicking `Print...` on `Owners`, `Vehicles`, `Vendors`, or `Shirts` opens the
operating system native print workflow (on macOS, opens the PDF in Preview) for
that tab's report. The report uses the tab's columns, active sort order, and
active filters. Pages use US Letter portrait format with `0.5"` margins.
Filtered report totals summarize only the matching rows. When one or more
filters are active, every page repeats the filter summary between the report
title and column headers. It uses the format
`Filter applied – <Column>: <Value>; ...` and wraps within page margins.
Unfiltered reports omit the filter summary line.

- **`Registered Owners`**: `Name` (`Last, First`), `Member` (`✓` or blank),
  `Phone`, `Email`, `Vehicle Numbers` (ascending comma-separated car numbers),
  and overall `Amt Due`. Totals summarize owners, members, vehicles, and total
  amount due.
- **`Registered Vehicles`**: `Car Number`, `Year`, `Make`, `Model`, `Name`,
  `Featured` (`✓` or blank), `Member` (`✓` or blank), and `Phone`. Totals
  summarize vehicles, featured vehicles, and member vehicles.
- **`Registered Vendors`**: `Name`, `Company`, `Phone`, `Spaces`,
  `Description` (one row per vendor booth record), and overall `Amt Due`.
  Totals summarize booth records, total spaces, and total amount due counted
  once per unique vendor.
- **`Shirts Ordered`**: `Name`, `Phone`, quantities for `S` through `XXXL`
  (`-` for zero), and overall `Amt Due`. Totals show the count of people with
  shirt orders, the summed quantity per size (`-` for zero), and the total
  amount due.

Every page repeats the report title and column headers at the top. The active
sorted column header displays a direction arrow (`▲` for ascending or `▼` for
descending). Data rows
alternate between unshaded and `#f2f2f2` shaded backgrounds. This pattern
resets on each page, so the first data row is unshaded. Both the column header
band on each page and the final totals row use a `#ebebeb` shaded background
with bold text. Long cell values wrap within their column widths so all text
stays visible. Each page footer shows three items:

- Left: the optional show name and dates (`MM/DD/YYYY` or
  `MM/DD/YYYY - MM/DD/YYYY`). When both are set, the dates appear in
  parentheses after the show name. When neither is set, this area is blank.
- Center: the page number in `X/Y` format.
- Right: the local generation timestamp (`MM/DD/YYYY h:mm AM/PM`).

If printing fails, the application shows an error alert and keeps the active
database open.

The `Cards` tab is the tab after `Shirts`. It lets you print windshield
cards for registered vehicles through the operating system native print
workflow (on macOS, opens the PDF in Preview).

- The `Cards to Print:` dropdown contains `All`, `Blank`, `Featured Only`, and
  `Member Only`. It defaults to `All` and resets to `All` when you open,
  create, or close a database.
- **`All`**: Prints one blank card first, followed by all registered vehicles
  in ascending car number order.
- **`Blank`**: Prints one blank card only.
- **`Featured Only`**: Prints all featured vehicles (without a blank card) in
  ascending car number order.
- **`Member Only`**: Prints all vehicles owned by local club members (without
  a blank card) in ascending car number order.
- Each matching vehicle prints once, even when it matches both featured and
  member status.
- If zero cards match the selected option when you select `Print...`, the
  application displays an in-window modal (`No Cards to Print`:
  `There are no matching cards to print.`), does not open the print dialog,
  and keeps the active database open.
- If printing fails, the application shows an error alert and keeps the active
  database open.

Each windshield card prints on one US Letter landscape page (`11" x 8.5"`):

- The top-left shows the optional show name, or leaves that area blank when no
  show name is set.
- The upper-right box displays `REGISTRATION NUMBER`. Vehicle cards show the
  car number centered inside the box; the blank card leaves the interior
  empty.
- On vehicle cards, the owner name appears rotated on the left side as
  `Last, First`. The bottom shows three underlined fields: `YEAR/MAKE:`
  (`<year>/<make>`), `MODEL:` (`<model>`), and `CITY:` (`<city>, <state>`).
  The blank card omits the owner name and leaves the underlined lines empty.
- Cards for club member vehicles include `Do Not Judge` inside the
  `REGISTRATION NUMBER` box and `Member Vehicle` below the box. This applies
  when member cards print under `All`, `Featured Only`, or `Member Only`.
  Non-member vehicle cards and blank cards omit both texts.

The `Import/Export` tab follows `Cards`. It includes a framed
`Registered vehicles` section with enabled `Export as CSV...` and
`Import from CSV...` buttons.

- When zero vehicles are registered and you select `Export as CSV...`, the
  application shows an in-window modal (`No Registered Vehicles`:
  `There are no registered vehicles to export.`), skips the file save dialog,
  and keeps the active database open.
- When at least one vehicle is registered, `Export as CSV...` opens a native
  file-save dialog filtered to `CSV Files` (`.csv`) and `All Files` (`*`), with
  `registered-vehicles.csv` pre-filled. It appends `.csv` when the chosen path
  does not end with `.csv` (case-insensitive) and overwrites an existing file
  after confirmation.
- The exported UTF-8 RFC 4180 CSV file contains a header row with these twelve
  columns in order: `Last Name`, `First Name`, `Phone Number`, `Address`,
  `City`, `State` (2-letter USPS code), `Zip Code`, `Email`, `Make`, `Year`,
  `Model`, and `Member` (`X` for club members, blank for non-members).
- Rows contain one entry per registered vehicle (repeating owner details for
  multi-vehicle owners and excluding people without vehicles), sorted
  case-insensitively by `Last Name` then `First Name`. `Phone Number` uses 10
  raw ASCII digits, and missing `Phone Number` or `Email` exports as a blank
  cell.
- After a successful export, the application shows an in-window modal
  (`Export Complete`: `Successfully exported <count> records.`).
- Canceling the save dialog writes no file and keeps the active database open.
- If writing the CSV file fails, the application shows a native error alert and
  keeps the active database open.

`Import from CSV...` imports registered vehicles from a UTF-8 RFC 4180 CSV file
into the active show database using a two-pass reconciliation workflow:

- Selecting `Import from CSV...` opens a native file-open dialog filtered to
  `CSV Files` (`.csv`) and `All Files` (`*`). Canceling the dialog makes no
  changes and shows no error. If reading the file fails, the application shows
  a native error alert and keeps the active database open.
- Required headers (case-insensitive, trimmed, in any order): `Last Name`,
  `First Name`, `Phone Number`, `Address`, `City`, `State`, `Zip Code`,
  `Email`, `Make`, `Year`, `Model`, and `Member`. Extra unknown columns are
  ignored. Missing or duplicate required headers, malformed CSV syntax, or any
  invalid data row abort the import with zero database changes and list every
  invalid 1-based row number and reason. A header-only CSV shows an
  informational modal (`No Registration Rows`) and leaves the database
  unchanged.
- `Member` accepts `x`, `true`, `yes`, `y`, and `1` (case-insensitive) as true,
  and blank, `false`, `no`, `n`, and `0` as false. Any other value fails row
  validation.
- **Pass 1 (People):** Matches rows by case-insensitive trimmed `First Name`
  and `Last Name` plus at least one of matching 10-digit `Phone Number`,
  case-insensitive `Email`, or case-insensitive street `Address`. Recognized US
  state names and 2-letter codes compare as equivalent. Blank optional `Phone
  Number` or `Email` cells do not conflict and fill missing values on silent
  merge. A blank `Member` cell represents false and conflicts with an existing
  club member. Disagreements within the CSV, disagreements with an existing
  person, or matches against multiple existing people open the conflict
  resolution modal.
- **Pass 2 (Vehicles):** For each non-skipped person, exact `(Year, Make,
  Model)` matches (case-insensitive) are skipped silently. Near-matches where
  2 of the 3 fields match open the conflict resolution modal.
- The conflict resolution modal compares records side-by-side, highlights
  differing fields, and provides record-level actions: `Use Imported`,
  `Use Existing`, `Keep Both`, `Skip Import`, and `Cancel Import`. Multi-match
  conflicts include `Previous Match` and `Next Match` controls.
- Changes commit atomically in a single SQLite transaction only after both
  passes finish without cancellation. New people default to `$0.00` paid and
  are omitted if all of their vehicles are skipped. New vehicles default to
  non-featured with sequential non-reused car numbers. Existing payments,
  vendor booths, shirt orders, car numbers, and featured flags are preserved.
  After commit, all registration views refresh and an `Import Complete` modal
  summarizes added, updated, and skipped people and vehicles.

The `About` tab is the last tab after `Import/Export`. It displays the
application name (`Car Show Register`), the version from `Cargo.toml`
(`Version <version>`), the copyright and GNU AGPL v3.0 notice (including the
no-warranty statement), a `View License` button, and clickable links to the
GitHub releases and issues pages.

- Selecting `View License` opens an in-window modal displaying the full
  bundled `LICENSE` text for offline reading. Select `Close` or press `Escape`
  or `Return` to dismiss the modal.
- Selecting `Find the current and previous releases on GitHub` opens
  `https://github.com/JohnStrunk/CarShowRegister/releases` in the operating
  system default web browser.
- Selecting `Open an issue` opens
  `https://github.com/JohnStrunk/CarShowRegister/issues` in the operating
  system default web browser.
- If opening either URL fails, the application displays an in-window error
  modal naming the URL and failure reason while keeping the active database
  open.

The Add/Edit Person dialog lets you add or update a person, their contact
information, their items (vehicles, vendor booths, and shirt orders), and
their amount paid:

- Opening the dialog places focus on `First Name`. Pressing `+ Add Vehicle`
  places focus on the new row's `Year` field. Pressing `+ Add Booth` places
  focus on the new row's `Qty` field.
- `First Name`, `Last Name`, `Street Address`, `City`, vehicle `Make` and
  `Model`, and booth `Company` capitalize the first letter of each word
  separated by whitespace or a hyphen when focus leaves the field or when you
  select `Save`, while preserving existing uppercase letters.
- The `State` dropdown lists all 50 US states and the District of Columbia by
  full name and defaults to `Florida`. While focused, pressing a letter key
  jumps to the first state whose name begins with that letter. The database
  stores the 2-letter USPS code.
- `Phone` accepts digits with or without dashes, parentheses, spaces, or dots.
  Valid 10-digit numbers normalize to `XXX-XXX-XXXX` for display and store 10
  digits in the database.
- When provided, `Email` requires a `user@domain.tld` address. At least one
  of `Phone` or `Email` is required. `ZIP` requires 5 digits or `ZIP+4` format.
- All six shirt quantity fields (`S`, `M`, `L`, `XL`, `XXL`, `XXXL`) appear
  on one row, display blank instead of `0`, and normalize an entered `0` to
  blank on blur.
- Single-line text entry fields scroll horizontally when text exceeds the
  visible field width. Right-aligned input fields keep the text cursor visible
  when the field is empty or the cursor is after the rightmost character.
- Payment Summary displays `Amount Owed`, `Amount Paid`, and `Amount Due` in
  that order. `Amount Paid` accepts non-negative dollars and cents with up to
  2 decimal places and normalizes on blur to whole dollars (or two decimal
  places for non-zero cents).
- Read-only `Amount Owed` and `Amount Due` fields update immediately as items,
  club membership, or `Amount Paid` change. Overpaid (`Due < 0`) balances use
  the same bold red parentheses format as the `People` table, such as `($10)`
  or `($10.50)`.
- `Save` and `Reset` enable only when the dialog has unsaved edits. `Cancel`
  closes the dialog immediately without saving.
- A new person must have at least one vehicle, vendor booth, or shirt order.
  If you remove all items while editing an existing person and select `Save`,
  a confirmation modal asks before deleting that person.

Newly created show databases use `journal_mode = DELETE` and
`synchronous = FULL`. When `show-storage` opens an existing database, it sets
connection-local `synchronous = FULL` and keeps the existing `journal_mode`.
Opening a database that is already at schema version `2` does not modify file
bytes. Opening a valid version `0` or version `1` database upgrades it to
version `2` on disk.
Standalone statements persist immediately to the SQLite file on disk.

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
  `features/registration-core/`, `features/report-printing/`, and
  `features/repo-infrastructure/`.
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
or later. Rust `1.95` remains the minimum supported Rust version (MSRV) checked by CI
with `--locked`. `rust-toolchain.toml` pins `1.100.1` so lockfile updates
enforce the cooldown.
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
PowerShell override commands above on the PR branch to update `Cargo.lock`.

## Verification

The `features/` directory contains specifications for the desktop UI
(`features/desktop-ui/`), local SQLite storage (`features/show-storage/`),
registration domain logic (`features/registration-core/`), report printing
(`features/report-printing/`), and repository infrastructure
(`features/repo-infrastructure/`).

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
