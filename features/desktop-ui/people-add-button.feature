@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the "People" tab is selected, when the organizer activates the "Add Person..." button, the desktop-ui shall open the person dialog initialized for a new person with Florida selected and zeroed fees

  As a car club organizer
  I want clicking "Add Person..." to open a blank person form defaulting to Florida
  So that I can quickly register a new person and their items

  Scenario: Add Person button is enabled, positioned top-right, and opens initialized dialog
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the "Add Person..." button shall be enabled
    And the "Add Person..." button shall be positioned in the top-right above the table
    When the organizer clicks the "Add Person..." button
    Then the person dialog shall be visible in Add mode with Florida selected and zeroed fees
    And the person dialog Save and Reset buttons shall be disabled
