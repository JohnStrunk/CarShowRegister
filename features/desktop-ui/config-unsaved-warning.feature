@ears:complex
@component:desktop-ui
@interface:desktop-gui
@interface:sqlite-file
Feature: While the Configuration form has unsaved changes, when the organizer attempts to leave via Close Database, tab switch, or application exit, the desktop-ui shall display an in-window modal offering Cancel, Save, and Discard

  As a car club organizer
  I want an unsaved-changes confirmation modal before leaving Configuration with pending edits
  So that I never lose configuration changes accidentally

  Scenario: Closing database with unsaved changes and choosing Cancel preserves edits
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "60.00"
    And the organizer selects "Close Database"
    Then the unsaved-changes modal shall be visible
    And the active view shall be "main"
    When the organizer chooses "Cancel" in the unsaved-changes modal
    Then the unsaved-changes modal shall not be visible
    And the active view shall be "main"
    And the Configuration field "Member Vehicle Fee" shall equal "60.00"
    And the active show database prices shall remain unchanged from the baseline

  Scenario: Closing database with unsaved changes and choosing Discard closes without saving
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "60.00"
    And the organizer selects "Close Database"
    And the organizer chooses "Discard" in the unsaved-changes modal
    Then the active view shall be "launch"
    And no show database shall be active
    And the original database file prices shall remain unchanged from the baseline

  Scenario: Closing database with unsaved changes and choosing Save persists and closes
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "60.00"
    And the organizer selects "Close Database"
    And the organizer chooses "Save" in the unsaved-changes modal
    Then the active view shall be "launch"
    And no show database shall be active
    And the original database file "Member Vehicle Fee" shall be 6000 cents

  Scenario: Choosing Save in the unsaved-changes modal with invalid data keeps user on Configuration
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "invalid"
    And the organizer selects "Close Database"
    And the organizer chooses "Save" in the unsaved-changes modal
    Then the unsaved-changes modal shall not be visible
    And the in-window error modal shall be visible naming "Member Vehicle Fee" and the expected format
    And the active view shall be "main"
    And the Configuration field "Member Vehicle Fee" shall equal "invalid"

  Scenario: Switching tabs with unsaved changes triggers the three-option modal
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "60.00"
    And the organizer requests switching to tab index 1
    Then the unsaved-changes modal shall be visible
    And the selected tab shall be "Configuration" at index 0

  Scenario: Exiting application with unsaved changes triggers the three-option modal
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "60.00"
    And the organizer requests closing the application window
    Then the unsaved-changes modal shall be visible
    And application exit shall not have been requested
    When the organizer chooses "Discard" in the unsaved-changes modal
    Then application exit shall have been requested
