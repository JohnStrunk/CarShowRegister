@ears:event-driven
@component:desktop-ui
@interface:filesystem
Feature: When the organizer cancels the CSV file open dialog, the desktop-ui shall leave the active show database unchanged without displaying an error

  As a car club organizer
  I want canceling the CSV open dialog to abort cleanly
  So that I can continue working without modifying my show database

  Scenario: Canceling the CSV open dialog makes no changes and shows no error
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    And the CSV open dialog will be canceled
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    And the organizer clicks the "Import from CSV..." button
    Then the CSV file open dialog shall have been invoked with CSV filters
    And the in-window error modal shall not be visible
    And no error alert shall have been displayed
    And an active database shall remain open
