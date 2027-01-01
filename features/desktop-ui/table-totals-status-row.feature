@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "People", "Owners", "Vehicles", "Vendors", or "Shirts" tab has at least one visible row, the desktop-ui shall display a non-scrolling totals status row at the bottom of the table matching the filtered column totals

  As a car club organizer
  I want a fixed totals status row at the bottom of each data table matching printed reports
  So that I can see column totals immediately as I browse and filter registrations

  Scenario: Populated database displays pinned totals status rows on all five tabs
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the "People" totals row shall be pinned below the scrollable list
    And the "People" totals row shall be "Total (5) | 2 | 4 | 14 | 17 |  |  | $155"
    When the organizer requests switching to tab index 2
    Then the "Owners" totals row shall be pinned below the scrollable list
    And the "Owners" totals row shall be "Total (3) | 2 |  |  | 4 vehicles | $155"
    When the organizer requests switching to tab index 3
    Then the "Vehicles" totals row shall be pinned below the scrollable list
    And the "Vehicles" totals row shall be "Total |  | 4 vehicles |  |  | 2 | 2 | "
    When the organizer requests switching to tab index 4
    Then the "Vendors" totals row shall be pinned below the scrollable list
    And the "Vendors" totals row shall be "Total (4) |  |  | 14 |  | $170"
    When the organizer requests switching to tab index 5
    Then the "Shirts" totals row shall be pinned below the scrollable list
    And the "Shirts" totals row shall be "Total (3) |  | 1 | 12 | 1 | 1 | - | 2 | $155"

  Scenario: Filters update view tab totals and hide the totals row when zero rows match
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    And the organizer opens the "Owners" filter for "Amt Due"
    And the organizer selects filter option "Needs refund"
    Then the "Owners" totals row shall be "Total (1) | 1 |  |  | 1 vehicle | ($15)"
    When the organizer clicks the filter dropdown Reset button
    Then the "Owners" totals row shall be "Total (3) | 2 |  |  | 4 vehicles | $155"
    When the organizer requests switching to tab index 3
    And the organizer opens the "Vehicles" filter for "Featured"
    And the organizer selects filter option "Yes"
    Then the "Vehicles" totals row shall be "Total |  | 2 vehicles |  |  | 2 | 1 | "
    When the organizer requests switching to tab index 4
    And the organizer opens the "Vendors" filter for "Amt Due"
    And the organizer selects filter option "Owes money"
    Then the "Vendors" totals row shall be "Total (2) |  |  | 3 |  | $170"
    When the organizer selects filter option "Needs refund"
    Then the "Vendors" totals row shall be hidden
    When the organizer clicks the filter dropdown Reset button
    Then the "Vendors" totals row shall be "Total (4) |  |  | 14 |  | $170"
    When the organizer requests switching to tab index 5
    And the organizer opens the "Shirts" filter for "Amt Due"
    And the organizer selects filter option "Needs refund"
    Then the "Shirts" totals row shall be "Total (1) |  | 1 | - | - | - | - | 2 | ($15)"

  Scenario: Empty database hides totals status rows on all five tabs
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the "People" totals row shall be hidden
    When the organizer requests switching to tab index 2
    Then the "Owners" totals row shall be hidden
    When the organizer requests switching to tab index 3
    Then the "Vehicles" totals row shall be hidden
    When the organizer requests switching to tab index 4
    Then the "Vendors" totals row shall be hidden
    When the organizer requests switching to tab index 5
    Then the "Shirts" totals row shall be hidden

  Scenario: Table totals preserve invariants and match printed reports across random data
    When table totals are property-tested across random registrations and filters
    Then all table totals invariants shall hold
