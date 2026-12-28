@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While a Configuration monetary field contains an invalid value, the desktop-ui shall shade that field background red and keep the Save button enabled

  As a car club organizer
  I want invalid monetary fields highlighted in red while Save remains clickable
  So that I can immediately spot bad entries and get a clear error message if I press Save

  Scenario: Invalid monetary value shades the field red and keeps Save enabled
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "-5.00"
    Then the Configuration field "Member Vehicle Fee" shall be marked invalid
    And the "Save" button shall be enabled
    And the "Reset" button shall be enabled

  Scenario: Random malformed monetary inputs are rejected as invalid
    Then random malformed monetary inputs shall be marked invalid
