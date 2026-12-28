@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the Configuration form has no unsaved changes, when the organizer selects the "Close Database" button, the desktop-ui shall close the active show database and return to the launch window without prompting

  As a car club organizer
  I want to close a clean show database and return to the launch window immediately
  So that I can open or create a different show database without unnecessary prompts

  Scenario: Closing a clean open database returns to the launch window
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer selects "Close Database"
    Then the active view shall be "launch"
    And no show database shall be active
    And the unsaved-changes modal shall not be visible
