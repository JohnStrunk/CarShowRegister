@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When show-storage opens or creates a show database, the desktop-ui shall include a selectable "People" tab as the second tab after "Configuration"

  As a car club organizer
  I want a selectable People tab positioned second after Configuration
  So that I can switch between show configuration and the people roster

  Scenario: Opening an existing database shows People as the second tab while keeping Configuration active
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the active view shall be "main"
    And the selected tab shall be "Configuration" at index 0
    And the main screen shall display the "People" tab at index 1
    When the organizer requests switching to tab index 1
    Then the selected tab shall be "People" at index 1

  Scenario: Creating a new database shows People as the second tab while keeping Configuration active
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the active view shall be "main"
    And the selected tab shall be "Configuration" at index 0
    And the main screen shall display the "People" tab at index 1
