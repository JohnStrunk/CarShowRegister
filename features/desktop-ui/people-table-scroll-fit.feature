@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "People" tab is selected, the desktop-ui shall auto-size table columns to fit the window without a horizontal scrollbar and provide vertical scrolling when rows exceed the table height

  As a car club organizer
  I want table columns to auto-size to fit the window and scroll vertically when needed
  So that I can view all columns at any window size without horizontal scrolling

  Scenario: Columns auto-size to fit default and resized windows without horizontal scrolling
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then all People table columns shall fit within the window without a horizontal scrollbar
    And the People table shall not require vertical scrolling
    When the window is resized to 1280 by 720
    Then all People table columns shall fit within the window without a horizontal scrollbar
    And the People table shall not require vertical scrolling

  Scenario: Many registered people trigger vertical scrolling without horizontal scrolling
    Given a valid show database with 30 registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then all People table columns shall fit within the window without a horizontal scrollbar
    And the People table shall require vertical scrolling
