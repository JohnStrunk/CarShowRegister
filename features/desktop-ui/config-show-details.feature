@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
@interface:sqlite-file
Feature: When the organizer edits show name or start and end dates at the top of the Configuration tab, the desktop-ui shall allow MM/DD/YYYY entry or calendar picking and enforce end date on or after start date

  As a car club organizer
  I want show name and date picker fields at the top of the Configuration tab
  So that I can set and validate the event details alongside show prices

  Scenario: Show name and calendar-picked dates persist on Save and reject end before start
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer sets show name and picks valid start and end dates
    Then the Configuration show details shall be saved in the database and normalized to MM/DD/YYYY
