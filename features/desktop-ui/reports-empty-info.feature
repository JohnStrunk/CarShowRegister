@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When the organizer activates a report button with zero matching records, the desktop-ui shall display an informational dialog instead of launching the native print dialog

  As a car club organizer
  I want an informational dialog when a report has no data
  So that I do not waste paper or confuse an empty table with a printing error

  Scenario Outline: Clicking each report button on an empty database shows an informational dialog
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer clicks the "<button>" report button
    Then an informational dialog shall display "<message>"
    And the native print dialog shall not have been invoked

    Examples:
      | button              | message                 |
      | Registered Owners   | No owners registered.   |
      | Registered Vehicles | No vehicles registered. |
      | Registered Vendors  | No vendors registered.  |
      | T-Shirts Ordered    | No t-shirts ordered.    |
