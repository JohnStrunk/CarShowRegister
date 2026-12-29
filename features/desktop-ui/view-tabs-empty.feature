@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Owners", "Vehicles", "Vendors", or "Shirts" tab is selected and has no matching records, the desktop-ui shall display the column headers and the tab's centered empty-state message in the table body

  As a car club organizer
  I want to see the column headers and an empty-state message when a view has no records
  So that I know the view is empty rather than broken

  Scenario: Empty database shows headers and centered empty-state message on all four view tabs
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    Then the "Owners" table shall display headers "Name, Member, Phone, Email, Vehicle Numbers"
    And the "Owners" table shall display 0 rows
    And the "Owners" table shall show "No owners registered." centered in the empty body
    When the organizer requests switching to tab index 3
    Then the "Vehicles" table shall display headers "Car Number, Year, Make, Model, Name, Featured, Member, Phone"
    And the "Vehicles" table shall display 0 rows
    And the "Vehicles" table shall show "No vehicles registered." centered in the empty body
    When the organizer requests switching to tab index 4
    Then the "Vendors" table shall display headers "Name, Company, Phone, Spaces, Description"
    And the "Vendors" table shall display 0 rows
    And the "Vendors" table shall show "No vendors registered." centered in the empty body
    When the organizer requests switching to tab index 5
    Then the "Shirts" table shall display headers "Name, Phone, S, M, L, XL, XXL, XXXL, Amt Due"
    And the "Shirts" table shall display 0 rows
    And the "Shirts" table shall show "No shirts ordered." centered in the empty body
