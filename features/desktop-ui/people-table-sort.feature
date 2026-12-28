@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the "People" tab is selected, when the organizer clicks a column header, the desktop-ui shall sort the table ascending on a new column or toggle between ascending and descending on the active column with an arrow indicator

  As a car club organizer
  I want to sort the People table by clicking column headers
  So that I can quickly find people by name, membership, item count, or balance

  Scenario: Default sort is case-sensitive Name ascending with ID tie-breaker
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the People sort indicator shall be column "Name" ascending
    And the People table row IDs shall be "2,4,3,5,1"
    When the organizer clicks the People column header "Name"
    Then the People sort indicator shall be column "Name" descending
    And the People table row IDs shall be "1,5,3,2,4"

  Scenario: Member sorts club members first by default and toggles to non-members first
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks the People column header "Member"
    Then the People sort indicator shall be column "Member" ascending
    And the People table row IDs shall be "3,1,2,4,5"
    When the organizer clicks the People column header "Member"
    Then the People sort indicator shall be column "Member" descending
    And the People table row IDs shall be "2,4,5,3,1"

  Scenario: Numeric and monetary columns sort numerically including negative overpayments
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks the People column header "Cars"
    Then the People sort indicator shall be column "Cars" ascending
    And the People table row IDs shall be "5,4,3,1,2"
    When the organizer clicks the People column header "Booths"
    Then the People sort indicator shall be column "Booths" ascending
    And the People table row IDs shall be "3,5,1,4,2"
    When the organizer clicks the People column header "T-Shirts"
    Then the People sort indicator shall be column "T-Shirts" ascending
    And the People table row IDs shall be "4,1,3,2,5"
    When the organizer clicks the People column header "Owed"
    Then the People sort indicator shall be column "Owed" ascending
    And the People table row IDs shall be "1,3,4,5,2"
    When the organizer clicks the People column header "Paid"
    Then the People sort indicator shall be column "Paid" ascending
    And the People table row IDs shall be "1,3,4,2,5"
    When the organizer clicks the People column header "Due"
    Then the People sort indicator shall be column "Due" ascending
    And the People table row IDs shall be "3,4,5,1,2"
    When the organizer clicks the People column header "Due"
    Then the People sort indicator shall be column "Due" descending
    And the People table row IDs shall be "2,4,5,1,3"

  Scenario: Property check for People table sorting across random inputs
    When random people tables are sorted across all columns
    Then all People table property invariants shall hold
