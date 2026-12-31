@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When show-storage opens or creates a show database, the desktop-ui shall include a selectable "Import/Export" tab after the "Cards" tab

  As a car club organizer
  I want an Import/Export tab positioned after Cards
  So that I can export show data to external files

  Scenario: Opening an existing database displays the Import/Export tab at index 7 and allows selecting it
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the active view shall be "main"
    And the main screen shall display the "Cards" tab at index 6
    And the main screen shall display the "Import/Export" tab at index 7
    When the organizer requests switching to tab index 7
    Then the selected tab shall be "Import/Export" at index 7

  Scenario: Creating a new database displays the Import/Export tab at index 7
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the active view shall be "main"
    And the main screen shall display the "Import/Export" tab at index 7
