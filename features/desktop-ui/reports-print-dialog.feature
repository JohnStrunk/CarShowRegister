@ears:event-driven
@component:desktop-ui
@interface:native-print
Feature: When the organizer activates the "Print..." button on a populated view tab, the desktop-ui shall invoke the native print dialog for that tab's report using the tab's active sort order

  As a car club organizer
  I want clicking Print on a view tab to open the native print dialog with the current tab sorting
  So that I can print the view to any printer or PDF driver in the exact order shown on screen

  Scenario Outline: Clicking Print on each populated view tab launches the native print dialog
    Given a show database is seeded with owners, vehicles, vendors, and shirts
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index <tab_index>
    And the organizer clicks the "Print..." button
    Then the native print dialog shall have been invoked with report "<report>"
    And no error alert shall have been displayed

    Examples:
      | tab_index | report              |
      | 2         | Registered Owners   |
      | 3         | Registered Vehicles |
      | 4         | Registered Vendors  |
      | 5         | Shirts Ordered      |

  Scenario: Sorting a view tab before clicking Print prints rows in the active sort order
    Given a show database is seeded with owners, vehicles, vendors, and shirts
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer clicks the "Vehicles" column header "Car Number"
    And the organizer clicks the "Print..." button
    Then the native print dialog shall have been invoked with report "Registered Vehicles"
    And the printed report first column values shall be "12,11,10,1"

  Scenario: Canceling the native print dialog returns cleanly without error
    Given a show database is seeded with owners, vehicles, vendors, and shirts
    And the Car Show Register application is initialized
    And the native print dialog will be cancelled by the organizer
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    And the organizer clicks the "Print..." button
    Then the native print dialog shall have been invoked with report "Registered Owners"
    And no error alert shall have been displayed
    And an active database shall remain open
