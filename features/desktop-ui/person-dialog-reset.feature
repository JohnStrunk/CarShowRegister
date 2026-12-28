@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the person dialog is open, when the organizer activates Reset, the desktop-ui shall restore all dialog fields to their initial values, clear validation errors, and disable Save and Reset

  As a car club organizer
  I want Reset to undo my edits in the person dialog
  So that I can start over without closing the dialog

  Scenario: Reset restores edited person values and clears invalid flags
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks People row 2
    And the organizer sets person first name to " "
    And the organizer sets person paid to "99.00"
    Then the person dialog Save and Reset buttons shall be enabled
    When the organizer clicks Reset in the person dialog
    Then the person dialog shall show state "Illinois", phone "555-123-4567", paid "50.00", owed "$35.00", due "($15.00)", overpaid true
    And the person dialog Save and Reset buttons shall be disabled
