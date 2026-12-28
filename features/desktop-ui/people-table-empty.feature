@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "People" tab is selected and no people are registered, the desktop-ui shall display the column headers and the centered "No people registered." message in the table body

  As a car club organizer
  I want to see the column headers and a clear empty-state message when no one is registered
  So that I know the People table is empty rather than broken

  Scenario: Empty database shows headers and centered empty-state message
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the People table shall display headers "Name, Member, Cars, Booths, T-Shirts, Owed, Paid, Due"
    And the People table shall display 0 rows
    And the People table shall show "No people registered." centered in the empty body
