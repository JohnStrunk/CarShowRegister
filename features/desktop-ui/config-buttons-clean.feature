@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While all Configuration fields are valid and equal to the active show database values, the desktop-ui shall disable the Save and Reset buttons

  As a car club organizer
  I want Save and Reset disabled whenever there are no pending changes
  So that I can tell at a glance whether my configuration matches the database

  Scenario: Save and Reset are disabled on load and after manually undoing an edit
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the "Save" button shall be disabled
    And the "Reset" button shall be disabled
    When the organizer edits "Member Vehicle Fee" to "55.00"
    Then the "Save" button shall be enabled
    And the "Reset" button shall be enabled
    When the organizer edits "Member Vehicle Fee" back to its stored value
    Then the "Save" button shall be disabled
    And the "Reset" button shall be disabled
