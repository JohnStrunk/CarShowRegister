@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the same show database remains open, the desktop-ui shall retain the "People" table sort order across tab switches and reset it to Name ascending whenever a show database is opened or created

  As a car club organizer
  I want the People table to remember my sort while switching tabs but reset when opening or creating a database
  So that my working sort stays intact without carrying stale state across sessions

  Scenario: Sort order persists across tab switches and resets after closing and reopening
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    And the organizer clicks the People column header "Due"
    And the organizer clicks the People column header "Due"
    Then the People sort indicator shall be column "Due" descending
    And the People table row IDs shall be "2,4,5,1,3"
    When the organizer requests switching to tab index 0
    And the organizer requests switching to tab index 1
    Then the People sort indicator shall be column "Due" descending
    And the People table row IDs shall be "2,4,5,1,3"
    When the organizer requests switching to tab index 0
    And the organizer selects "Close Database"
    And the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the People sort indicator shall be column "Name" ascending
    And the People table row IDs shall be "2,4,3,5,1"
