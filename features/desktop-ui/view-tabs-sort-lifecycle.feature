@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the same show database remains open, the desktop-ui shall retain each view tab's sort order across tab switches and reset each view tab to its first column ascending whenever a show database is opened or created

  As a car club organizer
  I want each view tab to remember its sort while switching tabs and reset on database open or create
  So that my working sort persists without carrying stale state across shows

  Scenario: Each view tab keeps its sort across switches and resets after closing and reopening
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer clicks the "Vehicles" column header "Car Number"
    Then the "Vehicles" sort indicator shall be column "Car Number" descending
    And the "Vehicles" table row keys shall be "12,10,2,1"
    When the organizer requests switching to tab index 5
    And the organizer clicks the "T-Shirts" column header "M"
    And the organizer clicks the "T-Shirts" column header "M"
    Then the "T-Shirts" sort indicator shall be column "M" descending
    And the "T-Shirts" table row keys shall be "4,2,3"
    When the organizer requests switching to tab index 3
    Then the "Vehicles" sort indicator shall be column "Car Number" descending
    And the "Vehicles" table row keys shall be "12,10,2,1"
    When the organizer requests switching to tab index 0
    And the organizer selects "Close Database"
    And the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    Then the "Vehicles" sort indicator shall be column "Car Number" ascending
    And the "Vehicles" table row keys shall be "1,2,10,12"
    When the organizer requests switching to tab index 5
    Then the "T-Shirts" sort indicator shall be column "Name" ascending
    And the "T-Shirts" table row keys shall be "2,3,4"
