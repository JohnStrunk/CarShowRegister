@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When show-storage opens or creates a show database, the desktop-ui shall include a selectable "Reports" tab at index 6 after the "T-Shirts" tab

  As a car club organizer
  I want a Reports tab positioned after T-Shirts
  So that I can access printable reports for the active show

  Scenario: Opening an existing database displays the Reports tab and allows selecting it
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the active view shall be "main"
    And the main screen shall display the "T-Shirts" tab at index 5
    And the main screen shall display the "Reports" tab at index 6
    When the organizer requests switching to tab index 6
    Then the selected tab shall be "Reports" at index 6

  Scenario: Creating a new database displays the Reports tab
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the active view shall be "main"
    And the selected tab shall be "Configuration" at index 0
    And the main screen shall display the "Reports" tab at index 6
