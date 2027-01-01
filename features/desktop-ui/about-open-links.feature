@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When the organizer activates the releases or issues link on the "About" tab, the desktop-ui shall open the corresponding GitHub URL in the operating system default web browser

  As a car club organizer
  I want clickable GitHub links on the About tab
  So that I can quickly check for new releases or report bugs and request features

  Scenario: Activating the releases link opens the GitHub releases page
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 8
    And the organizer clicks the "Find the current and previous releases on GitHub" control on the About tab
    Then the browser shall have been asked to open "https://github.com/JohnStrunk/CarShowRegister/releases"

  Scenario: Activating the issues link opens the GitHub issues page
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 8
    And the organizer clicks the "Open an issue" control on the About tab
    Then the browser shall have been asked to open "https://github.com/JohnStrunk/CarShowRegister/issues"
