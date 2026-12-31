@ears:event-driven
@component:desktop-ui
@interface:filesystem
Feature: When the organizer cancels the registered vehicles CSV save dialog, the desktop-ui shall write no file and keep the active show database open

  As a car club organizer
  I want canceling the CSV save dialog to abort cleanly
  So that no file is created and I can keep working on my show database

  Scenario: Canceling the CSV save dialog writes no file and preserves the database
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And the CSV save dialog will be canceled
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Export as CSV..." button
    Then the CSV file save dialog shall have been invoked with CSV filters and default filename "registered-vehicles.csv"
    And no CSV export file shall be created
    And the in-window error modal shall not be visible
    And an active database shall remain open
