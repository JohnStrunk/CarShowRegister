@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When show-storage opens or creates a show database, the desktop-ui shall include a selectable "Cards" tab after the "Shirts" tab

  As a car club organizer
  I want a Cards tab positioned after Shirts
  So that I can print windshield cards for registered vehicles

  Scenario: Opening an existing database displays the Cards tab at index 6 and allows selecting it
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the active view shall be "main"
    And the main screen shall display the "Shirts" tab at index 5
    And the main screen shall display the "Cards" tab at index 6
    When the organizer requests switching to tab index 6
    Then the selected tab shall be "Cards" at index 6

  Scenario: Creating a new database displays the Cards tab at index 6
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the active view shall be "main"
    And the main screen shall display the "Cards" tab at index 6
