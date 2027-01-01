@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When show-storage opens or creates a show database, the desktop-ui shall include a selectable "About" tab after the "Import/Export" tab

  As a car club organizer
  I want an About tab positioned after Import/Export
  So that I can view app version, license, release, and issue information

  Scenario: Opening an existing database displays the About tab at index 8 and allows selecting it
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the active view shall be "main"
    And the main screen shall display the "Import/Export" tab at index 7
    And the main screen shall display the "About" tab at index 8
    When the organizer requests switching to tab index 8
    Then the selected tab shall be "About" at index 8

  Scenario: Creating a new database displays the About tab at index 8
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the active view shall be "main"
    And the main screen shall display the "About" tab at index 8
