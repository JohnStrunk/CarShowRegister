@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the "People" tab is selected, when the organizer clicks a person row in the table, the desktop-ui shall open the person dialog populated with that person's stored details, normalized phone number, and calculated fees

  As a car club organizer
  I want clicking a row in the People table to open that person's editable record
  So that I can update their contact info, items, membership, or amount paid

  Scenario: Clicking an overpaid person row populates dialog fields, state name, dashed phone, and red owed balance
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks People row 2
    Then the person dialog shall be visible in Edit mode for "Adams, Carol"
    And the person dialog shall show state "Illinois", phone "555-123-4567", paid "50.00", owed "$35.00", due "($15.00)", overpaid true
    And the person dialog Save and Reset buttons shall be disabled
