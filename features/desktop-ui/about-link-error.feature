@ears:unwanted-behavior
@component:desktop-ui
@interface:desktop-gui
Feature: If opening a link from the "About" tab fails, then the desktop-ui shall display an in-window error modal naming the URL and failure reason while keeping the active database open

  As a car club organizer
  I want a clear error message if my browser cannot open a GitHub link
  So that I know what happened and can visit the URL manually without losing my session

  Scenario: Failing to open the releases link shows an in-window error modal
    Given a valid existing SQLite show database file exists
    And opening a URL in the browser fails with "no browser found"
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 8
    And the organizer clicks the "Find the current and previous releases on GitHub" control on the About tab
    Then the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "https://github.com/JohnStrunk/CarShowRegister/releases"
    And the in-window error modal shall contain "no browser found"
    And an active database shall remain open
    And the selected tab shall be "About" at index 8

  Scenario: Failing to open the issues link shows an in-window error modal
    Given a valid existing SQLite show database file exists
    And opening a URL in the browser fails with "browser launch error"
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 8
    And the organizer clicks the "Open an issue" control on the About tab
    Then the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "https://github.com/JohnStrunk/CarShowRegister/issues"
    And the in-window error modal shall contain "browser launch error"
    And an active database shall remain open
    And the selected tab shall be "About" at index 8
