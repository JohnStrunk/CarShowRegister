@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Owners", "Vehicles", "Vendors", or "Shirts" tab is selected, the desktop-ui shall display a "Print..." button in the top-right header that is enabled when the table has at least one row and disabled when it has zero rows

  As a car club organizer
  I want a Print button in the top-right of each view tab
  So that I can print that tab directly when it has rows and clearly see when nothing is available to print

  Scenario: Print button is disabled on empty view tabs and omitted on Configuration and People
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the "Print..." button shall not be present
    When the organizer requests switching to tab index 1
    Then the "Print..." button shall not be present
    When the organizer requests switching to tab index 2
    Then the "Print..." button shall be disabled
    When the organizer requests switching to tab index 3
    Then the "Print..." button shall be disabled
    When the organizer requests switching to tab index 4
    Then the "Print..." button shall be disabled
    When the organizer requests switching to tab index 5
    Then the "Print..." button shall be disabled

  Scenario: Print button is enabled on populated view tabs
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    Then the "Print..." button shall be enabled
    When the organizer requests switching to tab index 3
    Then the "Print..." button shall be enabled
    When the organizer requests switching to tab index 4
    Then the "Print..." button shall be enabled
    When the organizer requests switching to tab index 5
    Then the "Print..." button shall be enabled
