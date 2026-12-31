@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When the organizer selects "View License" on the "About" tab, the desktop-ui shall display an in-window modal containing the full GNU AGPL v3.0 license text

  As a car club organizer
  I want to read the full license offline inside the app
  So that I can review the GNU AGPL v3.0 terms without needing internet access

  Scenario: Viewing and closing the full license modal
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 8
    And the organizer clicks the "View License" control on the About tab
    Then the license modal shall be visible with the full AGPL-3.0 license text
    When the organizer closes the license modal
    Then the license modal shall not be visible
    And the selected tab shall be "About" at index 8
