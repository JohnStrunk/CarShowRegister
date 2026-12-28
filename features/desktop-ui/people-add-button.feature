@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "People" tab is selected, the desktop-ui shall display an inactive "Add Person..." button in the top-right corner above the table

  As a car club organizer
  I want the inactive "Add Person..." button visible in the top-right above the table
  So that the interface reserves the place for adding people without enabling incomplete behavior

  Scenario: Add Person button is disabled, positioned top-right, and ignores clicks
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the "Add Person..." button shall be disabled
    And the "Add Person..." button shall be positioned in the top-right above the table
    When the organizer clicks the "Add Person..." button
    Then clicking "Add Person..." shall leave the People tab unchanged
