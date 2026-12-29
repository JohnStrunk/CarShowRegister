@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the same show database remains open, the desktop-ui shall retain each secondary tab's active filters across tab switches and reset all filters to clear whenever a show database is opened, created, or closed

  As a car club organizer
  I want each secondary tab to remember its filters while switching tabs and reset them on open or create
  So that my working filters persist within a show without leaking across shows

  Scenario: Filters persist across tab switches and reset when closing and reopening the database
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer opens the "Vehicles" filter for "Featured"
    And the organizer selects filter option "Yes"
    Then the "Vehicles" table row keys shall be "1,12"
    When the organizer requests switching to tab index 5
    And the organizer opens the "Shirts" filter for "Amt Due"
    And the organizer selects filter option "Owes money"
    Then the "Shirts" table row keys shall be "2"
    When the organizer requests switching to tab index 3
    Then the "Vehicles" table row keys shall be "1,12"
    And the "Vehicles" filter icon for "Featured" shall be active
    And the filter dropdown shall be hidden
    When the organizer requests switching to tab index 0
    And the organizer selects "Close Database"
    And the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    Then the "Vehicles" table row keys shall be "1,2,10,12"
    And the "Vehicles" filter icon for "Featured" shall be inactive
    When the organizer requests switching to tab index 5
    Then the "Shirts" table row keys shall be "2,3,4"
    And the "Shirts" filter icon for "Amt Due" shall be inactive
