@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the person dialog is open, when the organizer saves valid inputs, the desktop-ui shall persist the person registration and fees paid, refresh the People table, or confirm deletion when all items are removed

  As a car club organizer
  I want Save to persist new and edited people atomically and confirm before deleting an emptied record
  So that registrations stay consistent without accidental data loss

  Scenario: Saving a valid new person adds the row, assigns a sequential car number, and closes the dialog
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks the "Add Person..." button
    And the organizer fills a valid new person "Elena" "Rostova" with a vehicle and paid "30.00"
    And the organizer clicks Save in the person dialog
    Then the person dialog shall be hidden
    And the People table shall display 6 rows
    And the database shall contain "Rostova, Elena" with state "FL", phone "3055550199", paid 3000

  Scenario: Saving an invalid or zero-item new person shows an error modal and keeps the dialog open
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks the "Add Person..." button
    And the organizer sets person first name to "Bad"
    And the organizer clicks Save in the person dialog
    Then the in-window error modal shall be visible with a non-empty message
    And the person dialog shall remain visible

  Scenario: Saving an edited person with all items removed prompts and deletes when confirmed
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks People row 4
    And the organizer removes all items in the person dialog
    And the organizer clicks Save in the person dialog
    Then the delete confirmation modal shall be visible
    When the organizer confirms deleting the person
    Then the delete confirmation modal shall be hidden
    And the person dialog shall be hidden
    And the People table shall display 4 rows
