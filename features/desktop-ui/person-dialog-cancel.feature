@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the person dialog is open, when the organizer activates Cancel, the desktop-ui shall close the dialog immediately without modifying the show database

  As a car club organizer
  I want Cancel to dismiss the person dialog immediately without saving
  So that I can abandon changes safely

  Scenario: Cancel closes Edit dialog immediately without persisting changes
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks People row 2
    And the organizer sets person first name to "Changed"
    And the organizer sets person paid to "99.00"
    When the organizer clicks Cancel in the person dialog
    Then the person dialog shall be hidden
    And the People table shall display 5 rows
    And People row 2 shall show "Adams, Carol", member true, cars "1", booths "0", tshirts "1", owed "$35.00", paid "$50.00", due "($15.00)", overpaid true
