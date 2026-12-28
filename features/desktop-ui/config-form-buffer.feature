@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
@interface:sqlite-file
Feature: While the organizer edits Configuration form fields without pressing Save, the desktop-ui shall buffer the edits in the form without modifying the active show database

  As a car club organizer
  I want my configuration edits buffered until I press Save
  So that half-finished edits never alter the stored show database

  Scenario: Editing multiple price fields leaves the database unchanged until Save
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "42.50"
    And the organizer edits "T-Shirt Price (XL)" to "28"
    Then the Configuration field "Member Vehicle Fee" shall equal "42.50"
    And the Configuration field "T-Shirt Price (XL)" shall equal "28"
    And the active show database prices shall remain unchanged from the baseline
