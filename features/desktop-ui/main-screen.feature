@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When show-storage opens or creates a show database, the desktop-ui shall switch to a placeholder main screen displaying the active database path and a "Close Database" button

  As a car club organizer
  I want to see the active database path on the main screen
  So that I can confirm which show database is open and close it when needed

  Scenario: Opening an existing database switches to the main screen
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the active view shall be "main"
    And the main screen shall display the active database path
    And the main screen shall display the "Close Database" button

  Scenario: Creating a new database switches to the main screen
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the active view shall be "main"
    And the main screen shall display the active database path
    And the main screen shall display the "Close Database" button
