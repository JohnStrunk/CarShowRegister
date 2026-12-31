@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Import/Export" tab is selected, the desktop-ui shall display a framed "Registered vehicles" section containing an enabled "Export as CSV..." button and hover tooltips

  As a car club organizer
  I want a Registered vehicles section with an Export as CSV button and tooltips
  So that I can clearly identify and invoke vehicle CSV export

  Scenario: Import/Export tab displays section, enabled button, and tooltips on a populated database
    Given a show database is seeded for vehicle CSV export
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the pointer hovers over the "Import/Export" button
    Then a non-empty tooltip shall be visible
    When the organizer requests switching to tab index 7
    Then the Import/Export tab shall display the "Registered vehicles" section
    And the "Export as CSV..." button shall be enabled
    When the pointer hovers over the "Export as CSV..." button
    Then a non-empty tooltip shall be visible

  Scenario: Export as CSV button stays enabled on an empty database
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    And the organizer requests switching to tab index 7
    Then the Import/Export tab shall display the "Registered vehicles" section
    And the "Export as CSV..." button shall be enabled
