@ears:unwanted-behavior
@component:desktop-ui
@interface:native-print
Feature: If printing a report fails, then the desktop-ui shall display an error alert and preserve the active show database

  As a car club organizer
  I want a clear error alert if the print service fails
  So that I know the report did not print and my database stays safely open

  Scenario: Print failure shows an error alert and keeps the database open
    Given a show database is seeded with owners, vehicles, vendors, and t-shirts
    And the Car Show Register application is initialized
    And the native print service will fail with "Printer offline"
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer clicks the "Registered Vehicles" report button
    Then an error alert shall be displayed containing "Printer offline"
    And an active database shall remain open
