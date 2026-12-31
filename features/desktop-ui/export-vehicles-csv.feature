@ears:event-driven
@component:desktop-ui
@interface:filesystem
Feature: When the organizer confirms a destination path for registered vehicles CSV export, the desktop-ui shall write a sorted RFC 4180 UTF-8 CSV file with exact headers, append ".csv" when absent, allow overwrite, and display a confirmation modal with the exported record count

  As a car club organizer
  I want to export all registered vehicles to a sorted CSV file
  So that I can open and share the registration list in spreadsheet software

  Scenario: Exporting seeded vehicles uses CSV filters, default filename, sorts alphabetically, formats cells, and shows confirmation
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And the CSV save dialog will confirm a target file named "vehicles-export.csv"
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Export as CSV..." button
    Then the CSV file save dialog shall have been invoked with CSV filters and default filename "registered-vehicles.csv"
    And the exported vehicles CSV file shall match the expected seeded output
    And the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "Successfully exported 4 records."
    And an active database shall remain open

  Scenario: Exporting with a filename missing .csv auto-appends .csv even when the name contains a dot
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And the CSV save dialog will confirm a target file named "show.2026"
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Export as CSV..." button
    Then the exported vehicles CSV file at "show.2026.csv" shall exist and match the expected seeded output
    And the in-window error modal shall contain "Successfully exported 4 records."

  Scenario: Exporting to an existing CSV file overwrites its previous contents
    Given a show database is seeded for vehicle CSV export
    And an existing CSV target file named "existing.csv" contains "old content"
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Export as CSV..." button
    Then the exported vehicles CSV file shall match the expected seeded output
    And the in-window error modal shall contain "Successfully exported 4 records."

  Scenario: Property-based invariant check on vehicle CSV export formatting, quoting, and ordering
    When vehicle CSV export is evaluated across random registrations
    Then all vehicle CSV export property checks shall pass
