@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Owners" tab is selected, the desktop-ui shall display a read-only table with one row per registered person who owns at least one vehicle showing Name, Member, Phone, Email, and Vehicle Numbers

  As a car club organizer
  I want to see only people who own at least one vehicle with their contact info and sorted car numbers
  So that I can review vehicle owners at a glance

  Scenario: Owners table filters to people with vehicles and formats contact fields and car numbers
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    Then the "Owners" table shall display headers "Name, Member, Phone, Email, Vehicle Numbers"
    And the "Owners" table shall display 3 rows
    And Owners row 0 shall show "Adams, Bob", member false, phone "555-222-3333", email "<blank>", cars "2, 12"
    And Owners row 1 shall show "Adams, Carol", member true, phone "<blank>", email "carol@example.com", cars "10"
    And Owners row 2 shall show "smith, Alice", member true, phone "555-111-2222", email "alice@example.com", cars "1"
    And all "Owners" table checkboxes shall be read-only

  Scenario: Property check for Owners table filtering, formatting, and sorting
    When random view tables are formatted and sorted
    Then all view table property invariants shall hold
