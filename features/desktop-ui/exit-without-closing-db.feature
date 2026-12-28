@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the Configuration form has no unsaved changes, the desktop-ui shall allow exiting the application while a show database is open without prompting or requiring the organizer to close the database first

  As a car club organizer
  I want to exit directly when a show database is open and has no unsaved edits
  So that closing the application is never blocked when no edits are at risk

  Scenario: Exiting with a clean active database succeeds without closing first
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the application exits while the show database is open
    Then application exit shall complete without error
