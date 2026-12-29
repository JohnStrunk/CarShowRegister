@ears:event-driven
@component:desktop-ui
@interface:native-print
Feature: When the organizer activates a report button with matching records, the desktop-ui shall invoke the native print dialog for that report

  As a car club organizer
  I want clicking a report button to open the native print dialog
  So that I can print the report to any printer or PDF driver

  Scenario Outline: Clicking each report button with data launches the native print dialog
    Given a show database is seeded with owners, vehicles, vendors, and t-shirts
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer clicks the "<button>" report button
    Then the native print dialog shall have been invoked with report "<button>"
    And no informational dialog shall have been displayed
    And no error alert shall have been displayed

    Examples:
      | button              |
      | Registered Owners   |
      | Registered Vehicles |
      | Registered Vendors  |
      | T-Shirts Ordered    |

  Scenario: Canceling the native print dialog returns cleanly without error
    Given a show database is seeded with owners, vehicles, vendors, and t-shirts
    And the Car Show Register application is initialized
    And the native print dialog will be cancelled by the organizer
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer clicks the "Registered Owners" report button
    Then the native print dialog shall have been invoked with report "Registered Owners"
    And no error alert shall have been displayed
    And an active database shall remain open
