@ears:unwanted-behavior
@component:desktop-ui
@interface:filesystem
Feature: If writing the registered vehicles CSV file fails, then the desktop-ui shall display an error alert and preserve the active show database

  As a car club organizer
  I want a clear error alert if writing the CSV file fails
  So that I know the export did not succeed and my database stays safely open

  Scenario: Failing to write CSV displays a native error alert and keeps the database open
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And the CSV save dialog will confirm an unwritable directory path
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Export as CSV..." button
    Then a native error alert shall have been displayed with a non-empty message
    And the in-window error modal shall not be visible
    And an active database shall remain open
