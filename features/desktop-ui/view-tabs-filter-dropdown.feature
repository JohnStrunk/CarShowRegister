@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When the organizer activates a column filter icon on a secondary tab, the desktop-ui shall open a dropdown with a reset button without changing sort order and close it on icon re-click, outside click, or Escape

  As a car club organizer
  I want filter dropdowns that open cleanly without affecting sorting and close predictably
  So that I can adjust or reset column filters efficiently

  Scenario: Opening, resetting, and dismissing a filter dropdown preserves sort order
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer clicks the "Vehicles" column header "Car Number"
    Then the "Vehicles" sort indicator shall be column "Car Number" descending
    When the organizer opens the "Vehicles" filter for "Member"
    Then the filter dropdown shall be visible for "Vehicles" column "Member"
    And the "Vehicles" sort indicator shall be column "Car Number" descending
    When the organizer selects filter option "Yes"
    Then the "Vehicles" table row keys shall be "10,1"
    And the "Vehicles" filter icon for "Member" shall be active
    When the organizer clicks the filter dropdown Reset button
    Then the "Vehicles" table row keys shall be "12,10,2,1"
    And the "Vehicles" filter icon for "Member" shall be inactive
    When the organizer closes the filter dropdown with Escape
    Then the filter dropdown shall be hidden
    When the organizer opens the "Vehicles" filter for "Member"
    Then the filter dropdown shall be visible for "Vehicles" column "Member"
    When the organizer toggles the "Vehicles" filter icon for "Member"
    Then the filter dropdown shall be hidden
    When the organizer opens the "Vehicles" filter for "Member"
    Then the filter dropdown shall be visible for "Vehicles" column "Member"
    When the organizer clicks outside the filter dropdown
    Then the filter dropdown shall be hidden
