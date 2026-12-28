@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
@interface:sqlite-file
Feature: When the organizer selects Save with valid buffered changes, the desktop-ui shall persist all nine unit prices to the active show database and disable Save and Reset

  As a car club organizer
  I want to save my valid configuration edits to the show database
  So that updated prices persist when the database is reopened

  Scenario: Saving valid edits persists prices and disables Save and Reset
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "15.5"
    And the organizer edits "T-Shirt Price (XXXL)" to "32"
    And the organizer selects "Save" on the Configuration tab
    Then the Configuration field "Member Vehicle Fee" shall equal "15.50"
    And the Configuration field "T-Shirt Price (XXXL)" shall equal "32.00"
    And the active show database prices shall match the saved Configuration values
    And the "Save" button shall be disabled
    And the "Reset" button shall be disabled

  Scenario: Random valid price sets persist accurately through Configuration Save
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then saving random valid ShowPrices through Configuration shall persist every price accurately
