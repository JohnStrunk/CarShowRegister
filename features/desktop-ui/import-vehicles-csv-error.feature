@ears:unwanted-behavior
@component:desktop-ui
@interface:filesystem
Feature: If reading the selected registration CSV file fails, then the desktop-ui shall display a native error alert and preserve the active show database

  As a car club organizer
  I want a clear error alert when a CSV file cannot be read
  So that my active show database stays safely open and unchanged

  Scenario: Unreadable CSV file displays a native error alert and keeps the database open
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And the CSV open dialog will confirm an unreadable directory path
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Import from CSV..." button
    Then a native error alert shall have been displayed with a non-empty message
    And the in-window error modal shall not be visible
    And an active database shall remain open
