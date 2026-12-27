@ears:ubiquitous
@component:desktop-ui
@interface:desktop-gui
Feature: The desktop-ui shall allow exiting the application while a show database is open without requiring the organizer to close the database first

  As a car club organizer
  I want to exit directly even when a show database is open
  So that closing the application is never blocked by an open database

  Scenario: Exiting with an active database succeeds without closing first
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the application exits while the show database is open
    Then application exit shall complete without error
