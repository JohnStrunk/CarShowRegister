@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the pointer hovers over an interactive GUI control, the desktop-ui shall display a descriptive tooltip for that control

  As a car club organizer
  I want hover tooltips on every interactive control
  So that I can quickly see what each button and tab does

  Scenario: Hovering over each launch button displays a tooltip
    Given the Car Show Register application is initialized
    When the pointer hovers over the "Open..." button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "New..." button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Exit" button
    Then a non-empty tooltip shall be visible

  Scenario: Hovering over Configuration tab controls displays tooltips
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the pointer hovers over the "Configuration" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Save" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Reset" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Close Database" button
    Then a non-empty tooltip shall be visible

  Scenario: Hovering over People tab controls displays tooltips
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the pointer hovers over the "People" button
    Then a non-empty tooltip shall be visible
    When the organizer requests switching to tab index 1
    And the pointer hovers over the "Add Person..." button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Name" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Member" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Cars" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Booths" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Shirts" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Owed" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Paid" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Due" button
    Then a non-empty tooltip shall be visible

  Scenario: Hovering over view tab buttons and Print controls displays tooltips
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    When the pointer hovers over the "Owners" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Vehicles" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Vendors" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Shirts" button
    Then a non-empty tooltip shall be visible
    When the organizer requests switching to tab index 2
    And the pointer hovers over the "Print..." button
    Then a non-empty tooltip shall be visible
    When the organizer requests switching to tab index 3
    And the pointer hovers over the "Print..." button
    Then a non-empty tooltip shall be visible
    When the organizer requests switching to tab index 4
    And the pointer hovers over the "Print..." button
    Then a non-empty tooltip shall be visible
    When the organizer requests switching to tab index 5
    And the pointer hovers over the "Print..." button
    Then a non-empty tooltip shall be visible
