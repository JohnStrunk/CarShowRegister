@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When show-storage opens or creates a show database, the desktop-ui shall switch to a tabbed main interface with "Configuration" selected as the first tab and display the active database path in a bottom status bar

  As a car club organizer
  I want a tabbed interface opening to Configuration with the active database path in a bottom status bar
  So that I can see which show database is open and configure the show immediately

  Scenario: Opening an existing database switches to the tabbed main screen
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the active view shall be "main"
    And the selected tab shall be "Configuration" at index 0
    And the bottom status bar shall display the active database path
    And the main screen shall display the "Close Database" button

  Scenario: Creating a new database switches to the tabbed main screen
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the active view shall be "main"
    And the selected tab shall be "Configuration" at index 0
    And the bottom status bar shall display the active database path
    And the main screen shall display the "Close Database" button
