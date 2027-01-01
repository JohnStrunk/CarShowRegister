@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Import/Export" tab is selected, the desktop-ui shall display an enabled "Import from CSV..." button with a non-empty hover tooltip next to "Export as CSV..." in the "Registered vehicles" section

  As a car club organizer
  I want an Import from CSV button next to Export as CSV with a tooltip
  So that I can easily import registration data into the active show database

  Scenario: Import from CSV button and tooltip are displayed on a populated database
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 7
    Then the Import/Export tab shall display the "Registered vehicles" section
    And the "Import from CSV..." button shall be enabled
    And the "Export as CSV..." button shall be enabled
    When the pointer hovers over the "Import from CSV..." button
    Then a non-empty tooltip shall be visible

  Scenario: Import from CSV button stays enabled on an empty database
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    And the organizer requests switching to tab index 7
    Then the Import/Export tab shall display the "Registered vehicles" section
    And the "Import from CSV..." button shall be enabled
