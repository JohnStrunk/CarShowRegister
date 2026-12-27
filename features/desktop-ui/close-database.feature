@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When the organizer selects the "Close Database" button on the main screen, the desktop-ui shall close the active show database and return to the launch window

  As a car club organizer
  I want to close the current show database and return to the launch window
  So that I can open or create a different show database without restarting

  Scenario: Closing an open database returns to the launch window
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer selects "Close Database"
    Then the active view shall be "launch"
    And no show database shall be active
