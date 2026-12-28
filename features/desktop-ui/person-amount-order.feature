@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the person dialog is open, the desktop-ui shall display the Payment Summary amount fields in the order Owed, Paid, and Due

  As a car club organizer
  I want the amount order in the person dialog to match the People table
  So that reading and entering fees is consistent

  Scenario: Payment Summary orders Owed before Paid before Due
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    And the organizer clicks the "Add Person..." button
    Then the Payment Summary fields shall be ordered Owed, Paid, Due
