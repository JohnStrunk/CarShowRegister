@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Owners", "Vehicles", "Vendors", or "T-Shirts" tab is selected, the desktop-ui shall omit the "Add Person..." button

  As a car club organizer
  I want the Add Person button omitted on the filtered view tabs
  So that adding new people remains centralized on the People tab

  Scenario: None of the four additional view tabs display the Add Person button
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    Then the "Add Person..." button shall not be present
    When the organizer requests switching to tab index 3
    Then the "Add Person..." button shall not be present
    When the organizer requests switching to tab index 4
    Then the "Add Person..." button shall not be present
    When the organizer requests switching to tab index 5
    Then the "Add Person..." button shall not be present
    When the organizer requests switching to tab index 1
    Then the "Add Person..." button shall be enabled
