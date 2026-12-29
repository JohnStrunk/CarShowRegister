@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While a "Year" range filter is active on the "Vehicles" tab, the desktop-ui shall display only vehicles whose year falls inclusively between the optional minimum and maximum bounds while rejecting non-digit input

  As a car club organizer
  I want to filter vehicles by an inclusive Year min-max range
  So that I can view vehicles from a specific era or model year

  Scenario: Year filter supports min-only, max-only, inclusive bounds, non-digit rejection, and inverted ranges
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer opens the "Vehicles" filter for "Year"
    When the organizer enters "196a5" as filter minimum year
    Then the filter minimum year input shall be "1965"
    And the "Vehicles" table row keys shall be "1,2,12"
    And the "Vehicles" filter icon for "Year" shall be active
    When the organizer enters "1969x" as filter maximum year
    Then the filter maximum year input shall be "1969"
    And the "Vehicles" table row keys shall be "1,2"
    When the organizer enters "1975" as filter minimum year
    Then the "Vehicles" table shall display 0 rows
    And the "Vehicles" table shall show "No matching records." centered in the empty body
    When the organizer clears the filter minimum year
    And the organizer enters "1965" as filter maximum year
    Then the "Vehicles" table row keys shall be "1,10"
    When the organizer clicks the filter dropdown Reset button
    Then the "Vehicles" table row keys shall be "1,2,10,12"
    And the "Vehicles" filter icon for "Year" shall be inactive
