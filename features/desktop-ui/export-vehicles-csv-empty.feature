@ears:unwanted-behavior
@component:desktop-ui
@interface:desktop-gui
Feature: If no vehicles are registered when the organizer activates "Export as CSV...", then the desktop-ui shall display an informational modal message without opening the file save dialog

  As a car club organizer
  I want a notification when there are no registered vehicles to export
  So that I do not create an empty CSV file by mistake

  Scenario: Empty database shows modal and skips the CSV save dialog
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Export as CSV..." button
    Then the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "no registered vehicles"
    And the CSV file save dialog shall not have been invoked
    And an active database shall remain open

  Scenario: Database with only booths and shirts shows modal and skips the CSV save dialog
    Given a show database is seeded with only non-vehicle registrations
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Export as CSV..." button
    Then the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "no registered vehicles"
    And the CSV file save dialog shall not have been invoked
    And an active database shall remain open
