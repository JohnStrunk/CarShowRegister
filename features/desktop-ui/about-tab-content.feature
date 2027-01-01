@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "About" tab is selected, the desktop-ui shall display the application name, version, copyright and AGPL-3.0 legal notice, a "View License" button, and clickable GitHub releases and issues links with hover tooltips

  As a car club organizer
  I want app metadata, license details, and release/issue links on the About tab
  So that I know what version I am running, its legal terms, and where to find updates or report problems

  Scenario: About tab displays required information and hover tooltips
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the pointer hovers over the "About" button
    Then a non-empty tooltip shall be visible
    When the organizer requests switching to tab index 8
    Then the About tab shall display the required metadata, legal notice, and GitHub links
    When the pointer hovers over the "View License" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Find the current and previous releases on GitHub" button
    Then a non-empty tooltip shall be visible
    When the pointer hovers over the "Open an issue" button
    Then a non-empty tooltip shall be visible
