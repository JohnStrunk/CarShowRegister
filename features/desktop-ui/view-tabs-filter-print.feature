@ears:event-driven
@component:desktop-ui
@interface:native-print
Feature: When the organizer activates the "Print..." button on a filtered secondary tab, the desktop-ui shall invoke the native print dialog using the tab's active sort order, active filters, and filtered totals

  As a car club organizer
  I want printed reports to reflect both active sorting and active filters
  So that handouts match the filtered subset shown on screen

  Scenario: Printing a filtered and sorted Vehicles tab prints only matching rows with filter header and totals
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer clicks the "Vehicles" column header "Car Number"
    And the organizer opens the "Vehicles" filter for "Featured"
    And the organizer selects filter option "Yes"
    And the organizer clicks the "Print..." button
    Then the native print dialog shall have been invoked with report "Registered Vehicles"
    And the printed report first column values shall be "12,1"
    And every printed report page shall show filter text "Filter applied – Featured: Yes"
    And the printed report totals row shall contain "2 vehicles"

  Scenario: Printing a filtered Shirts tab summarizes only matching rows
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 5
    And the organizer opens the "Shirts" filter for "Amt Due"
    And the organizer selects filter option "Owes money"
    And the organizer clicks the "Print..." button
    Then the native print dialog shall have been invoked with report "Shirts Ordered"
    And the printed report body row count shall be 1
    And the printed report row 0 first cell shall be "Adams, Bob"
    And every printed report page shall show filter text "Filter applied – Amt Due: Owes money"
    And the printed report totals row shall contain "Total (1)"
