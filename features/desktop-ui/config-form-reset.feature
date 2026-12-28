@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
@interface:sqlite-file
Feature: When the organizer selects Reset on the Configuration tab, the desktop-ui shall revert all Configuration fields to the stored database values, clear invalid highlights, and disable Save and Reset

  As a car club organizer
  I want to revert my buffered configuration changes back to what is stored in the database
  So that I can undo mistakes cleanly

  Scenario: Resetting reverts valid and invalid edits to database values
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "77.00"
    And the organizer edits "T-Shirt Price (L)" to "bad"
    And the organizer selects "Reset" on the Configuration tab
    Then the Configuration form shall display all nine stored unit prices formatted as whole dollars or cents
    And the Configuration field "T-Shirt Price (L)" shall not be marked invalid
    And the "Save" button shall be disabled
    And the "Reset" button shall be disabled
    And the active show database prices shall remain unchanged from the baseline
