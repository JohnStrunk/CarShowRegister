@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While active filters match zero rows on a populated secondary tab, the desktop-ui shall display "No matching records." centered in the table body and disable the "Print..." button

  As a car club organizer
  I want a distinct empty-filter message and disabled Print button when filters hide all rows
  So that I know the show has records that are hidden by my current filters

  Scenario: Conflicting filters show No matching records and disable Print until reset
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    And the organizer opens the "Owners" filter for "Member"
    And the organizer selects filter option "No"
    And the organizer opens the "Owners" filter for "Phone"
    And the organizer selects filter option "No"
    Then the "Owners" table shall display 0 rows
    And the "Owners" table shall show "No matching records." centered in the empty body
    And the "Print..." button shall be disabled
    When the organizer clicks the filter dropdown Reset button
    Then the "Owners" table row keys shall be "2"
    And the "Print..." button shall be enabled
