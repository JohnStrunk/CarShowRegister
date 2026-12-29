@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While a "Member", "Featured", "Email", or "Phone" filter is active on a secondary tab, the desktop-ui shall display only rows matching the selected "Yes" or "No" state

  As a car club organizer
  I want Yes/No filters on Member, Featured, Email, and Phone columns
  So that I can isolate members, featured vehicles, and records with or without contact details

  Scenario: Owners filters by Member, Phone, and Email Yes/No
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    And the organizer opens the "Owners" filter for "Member"
    And the organizer selects filter option "Yes"
    Then the "Owners" table row keys shall be "3,1"
    When the organizer selects filter option "No"
    Then the "Owners" table row keys shall be "2"
    When the organizer clicks the filter dropdown Reset button
    And the organizer opens the "Owners" filter for "Phone"
    And the organizer selects filter option "No"
    Then the "Owners" table row keys shall be "3"
    When the organizer selects filter option "Yes"
    Then the "Owners" table row keys shall be "2,1"
    When the organizer clicks the filter dropdown Reset button
    And the organizer opens the "Owners" filter for "Email"
    And the organizer selects filter option "No"
    Then the "Owners" table row keys shall be "2"
    When the organizer selects filter option "Yes"
    Then the "Owners" table row keys shall be "3,1"

  Scenario: Vehicles filters by Featured Yes/No and Shirts filters by Phone Yes/No
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer opens the "Vehicles" filter for "Featured"
    And the organizer selects filter option "Yes"
    Then the "Vehicles" table row keys shall be "1,12"
    When the organizer selects filter option "No"
    Then the "Vehicles" table row keys shall be "2,10"
    When the organizer requests switching to tab index 5
    And the organizer opens the "Shirts" filter for "Phone"
    And the organizer selects filter option "Yes"
    Then the "Shirts" table row keys shall be "2,4"
    When the organizer selects filter option "No"
    Then the "Shirts" table row keys shall be "3"

  Scenario: Vendors filters by Phone Yes/No including vendors without phone numbers
    Given a valid show database with vendor records with and without phones exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 4
    And the organizer opens the "Vendors" filter for "Phone"
    And the organizer selects filter option "No"
    Then the "Vendors" table row keys shall be "2"
    When the organizer selects filter option "Yes"
    Then the "Vendors" table row keys shall be "1"
