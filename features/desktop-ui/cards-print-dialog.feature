@ears:event-driven
@component:desktop-ui
@interface:native-print
Feature: When the organizer activates the "Print..." button on the "Cards" tab with matching cards, the desktop-ui shall invoke the native print dialog with the generated windshield cards

  As a car club organizer
  I want clicking Print on the Cards tab to launch the native print dialog
  So that I can print windshield cards to any printer or PDF driver

  Scenario Outline: Selecting each card option and clicking Print sends the matching card count
    Given a show database is seeded with member, featured, and regular vehicles
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer selects card option "<option>"
    And the organizer clicks the "Print..." button
    Then the native print dialog shall have been invoked with <count> windshield cards
    And no error alert shall have been displayed

    Examples:
      | option        | count |
      | All           | 5     |
      | Blank         | 1     |
      | Featured Only | 2     |
      | Member Only   | 2     |

  Scenario: Canceling the native print dialog for windshield cards returns cleanly without error
    Given a show database is seeded with member, featured, and regular vehicles
    And the Car Show Register application is initialized
    And the native print dialog will be cancelled by the organizer
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer clicks the "Print..." button
    Then the native print dialog shall have been invoked with 5 windshield cards
    And no error alert shall have been displayed
    And an active database shall remain open
