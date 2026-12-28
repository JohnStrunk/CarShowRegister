@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Owners", "Vehicles", "Vendors", or "T-Shirts" tab is selected, the desktop-ui shall auto-size table columns to fit the window without a horizontal scrollbar and provide vertical scrolling when rows exceed the table height

  As a car club organizer
  I want all view tables to fit the window width and scroll vertically when needed
  So that I can view every column without horizontal scrolling

  Scenario: All four view tables fit default, minimum, and resized windows without horizontal scrolling
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    Then all "Owners" table columns shall fit within the window without a horizontal scrollbar
    When the organizer requests switching to tab index 3
    Then all "Vehicles" table columns shall fit within the window without a horizontal scrollbar
    When the organizer requests switching to tab index 4
    Then all "Vendors" table columns shall fit within the window without a horizontal scrollbar
    When the organizer requests switching to tab index 5
    Then all "T-Shirts" table columns shall fit within the window without a horizontal scrollbar
    When the window is resized to 1280 by 720
    Then all "T-Shirts" table columns shall fit within the window without a horizontal scrollbar

  Scenario: Many records trigger vertical scrolling without horizontal scrolling on view tabs
    Given a valid show database with 30 view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    Then all "Owners" table columns shall fit within the window without a horizontal scrollbar
    And the "Owners" table shall require vertical scrolling
    When the organizer requests switching to tab index 3
    Then all "Vehicles" table columns shall fit within the window without a horizontal scrollbar
    And the "Vehicles" table shall require vertical scrolling
    When the organizer requests switching to tab index 4
    Then all "Vendors" table columns shall fit within the window without a horizontal scrollbar
    And the "Vendors" table shall require vertical scrolling
    When the organizer requests switching to tab index 5
    Then all "T-Shirts" table columns shall fit within the window without a horizontal scrollbar
    And the "T-Shirts" table shall require vertical scrolling
