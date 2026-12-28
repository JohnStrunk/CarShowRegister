@ears:unwanted-behavior
@component:desktop-ui
@interface:desktop-gui
@interface:sqlite-file
Feature: If saving Configuration fails due to invalid fields or a storage error, then the desktop-ui shall display an in-window error modal naming the problem, stay on the Configuration tab, and preserve all buffered edits

  As a car club organizer
  I want clear error feedback when saving fails without losing my edits
  So that I can fix the problem and save again

  Scenario: Pressing Save with invalid fields displays an error modal naming each invalid field
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "abc"
    And the organizer edits "T-Shirt Price (M)" to "12.345"
    And the organizer selects "Save" on the Configuration tab
    Then the in-window error modal shall be visible naming "Member Vehicle Fee" and "T-Shirt Price (M)" and the expected format
    And the active view shall be "main"
    And the Configuration field "Member Vehicle Fee" shall equal "abc"
    And the Configuration field "T-Shirt Price (M)" shall equal "12.345"
    And the active show database prices shall remain unchanged from the baseline

  Scenario: Storage write failure displays an error modal and preserves buffered edits
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the database rejects price updates via a SQLite trigger
    And the organizer edits "Member Vehicle Fee" to "99.00"
    And the organizer selects "Save" on the Configuration tab
    Then the in-window error modal shall be visible with a non-empty message
    And the active view shall be "main"
    And the Configuration field "Member Vehicle Fee" shall equal "99.00"
    And the "Save" button shall be enabled
    When the organizer dismisses the error modal
    Then the in-window error modal shall not be visible
