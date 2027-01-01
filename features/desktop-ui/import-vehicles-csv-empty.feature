@ears:unwanted-behavior
@component:desktop-ui
@interface:desktop-gui
Feature: If a selected registration CSV file contains valid headers and zero data rows, then the desktop-ui shall display an informational modal and leave the active show database unchanged

  As a car club organizer
  I want feedback when importing a header-only CSV file
  So that I know no registrations were imported

  Scenario: Header-only CSV displays informational modal and leaves database unchanged
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And a header-only registration CSV file is ready to import
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Import from CSV..." button
    Then the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "no registration rows"
    And the active database shall remain unchanged from the seeded state
