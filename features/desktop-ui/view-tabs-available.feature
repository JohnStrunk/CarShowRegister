@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When show-storage opens or creates a show database, the desktop-ui shall include selectable "Owners", "Vehicles", "Vendors", and "T-Shirts" tabs in that order after the "People" tab

  As a car club organizer
  I want Owners, Vehicles, Vendors, and T-Shirts tabs positioned in order after People
  So that I can switch between filtered views of the active show

  Scenario: Opening an existing database displays all four view tabs in order and allows selecting each
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the active view shall be "main"
    And the selected tab shall be "Configuration" at index 0
    And the main screen shall display the "People" tab at index 1
    And the main screen shall display the "Owners" tab at index 2
    And the main screen shall display the "Vehicles" tab at index 3
    And the main screen shall display the "Vendors" tab at index 4
    And the main screen shall display the "T-Shirts" tab at index 5
    When the organizer requests switching to tab index 2
    Then the selected tab shall be "Owners" at index 2
    When the organizer requests switching to tab index 3
    Then the selected tab shall be "Vehicles" at index 3
    When the organizer requests switching to tab index 4
    Then the selected tab shall be "Vendors" at index 4
    When the organizer requests switching to tab index 5
    Then the selected tab shall be "T-Shirts" at index 5

  Scenario: Creating a new database displays all four view tabs in order
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the active view shall be "main"
    And the selected tab shall be "Configuration" at index 0
    And the main screen shall display the "Owners" tab at index 2
    And the main screen shall display the "Vehicles" tab at index 3
    And the main screen shall display the "Vendors" tab at index 4
    And the main screen shall display the "T-Shirts" tab at index 5
