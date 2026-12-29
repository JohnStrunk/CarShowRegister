@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Vehicles" tab is selected, the desktop-ui shall display a read-only table with one row per registered vehicle showing Car Number, Year, Make, Model, Name, Featured, Member, and Phone

  As a car club organizer
  I want to see every registered vehicle with its featured flag and owner contact details
  So that I can look up cars by number, year, make, model, owner, or phone

  Scenario: Vehicles table displays one row per vehicle sorted by Car Number ascending
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    Then the "Vehicles" table shall display headers "Car Number, Year, Make, Model, Name, Featured, Member, Phone"
    And the "Vehicles" table shall display 4 rows
    And Vehicles row 0 shall show number "1", featured true, year "1965", make "Ford", model "Mustang", name "smith, Alice", member true, phone "555-111-2222"
    And Vehicles row 1 shall show number "2", featured false, year "1969", make "Chevy", model "Camaro", name "Adams, Bob", member false, phone "555-222-3333"
    And Vehicles row 2 shall show number "10", featured false, year "1957", make "Chevy", model "Bel Air", name "Adams, Carol", member true, phone "<blank>"
    And Vehicles row 3 shall show number "12", featured true, year "1970", make "Dodge", model "Charger", name "Adams, Bob", member false, phone "555-222-3333"
    And all "Vehicles" table checkboxes shall be read-only
