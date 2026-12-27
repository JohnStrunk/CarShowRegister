@ears:unwanted-behavior
@component:desktop-ui
@interface:desktop-gui
Feature: If opening or creating a show database fails, then the desktop-ui shall display a native operating system error alert describing the failure and remain on the launch window

  As a car club organizer
  I want clear error feedback when a database cannot be opened or created
  So that I understand the problem and can try again

  Scenario: Opening a non-SQLite file displays an error alert
    Given a non-SQLite file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that non-SQLite file
    Then a native error alert shall have been displayed with a non-empty message
    And the active view shall be "launch"
    And no show database shall be active

  Scenario: Creating a database over an existing file displays an error alert
    Given a non-SQLite file exists
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that existing file
    Then a native error alert shall have been displayed with a non-empty message
    And the active view shall be "launch"
    And no show database shall be active
