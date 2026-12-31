@ears:event-driven
@component:desktop-ui
@interface:filesystem
Feature: When the organizer selects a registration CSV file via "Import from CSV...", the desktop-ui shall present a record-level conflict-resolution modal for conflicts, commit atomically on completion, refresh all views, and display a summary modal

  As a car club organizer
  I want to import registrations through a guided conflict-resolution UI
  So that I can review and decide every conflict before my show database changes

  Scenario: Importing a clean CSV opens the CSV file dialog, commits, refreshes views, and shows summary
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    And a clean registration CSV file is ready to import
    When the organizer selects "New..." and confirms that target path
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Import from CSV..." button
    Then the CSV file open dialog shall have been invoked with CSV filters
    And the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "Import complete."
    And the active database shall contain the imported registrations

  Scenario: Conflict modal resolves person conflict with Use Imported and commits cleanly
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And a conflicting registration CSV file is ready to import
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Import from CSV..." button
    Then the import conflict modal shall be visible
    When the organizer clicks "Use Imported" in the import conflict modal
    Then the import conflict modal shall not be visible
    And the in-window error modal shall contain "Import complete."
    And the active database shall reflect the updated imported person

  Scenario: Canceling inside the conflict modal leaves the active database unchanged
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And a conflicting registration CSV file is ready to import
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Import from CSV..." button
    Then the import conflict modal shall be visible
    When the organizer clicks "Cancel Import" in the import conflict modal
    Then the import conflict modal shall not be visible
    And the active database shall remain unchanged from the seeded state
