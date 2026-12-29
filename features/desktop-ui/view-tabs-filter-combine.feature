@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While multiple column filters are active on a secondary tab, the desktop-ui shall display only rows that satisfy every active column filter on that tab

  As a car club organizer
  I want filters on different columns to combine with logical AND
  So that I can narrow results across multiple criteria at once

  Scenario: Combining Member, Featured, and Year filters narrows Vehicles rows with AND
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer opens the "Vehicles" filter for "Featured"
    And the organizer selects filter option "Yes"
    Then the "Vehicles" table row keys shall be "1,12"
    When the organizer opens the "Vehicles" filter for "Member"
    And the organizer selects filter option "Yes"
    Then the "Vehicles" table row keys shall be "1"
    When the organizer opens the "Vehicles" filter for "Year"
    And the organizer enters "1968" as filter minimum year
    Then the "Vehicles" table shall display 0 rows
    And the "Vehicles" table shall show "No matching records." centered in the empty body
    When the organizer opens the "Vehicles" filter for "Member"
    And the organizer clicks the filter dropdown Reset button
    Then the "Vehicles" table row keys shall be "12"

  Scenario: Property check for filter invariants across arbitrary records and combinations
    When random view table filters are evaluated
    Then all view table filter property invariants shall hold
