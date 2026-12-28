@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "People" tab is selected, the desktop-ui shall display a read-only table with one row per registered person showing Name, Member, Cars, Booths, T-Shirts, Owed, Paid, and Due

  As a car club organizer
  I want to see every registered person with their item counts and fee totals in one read-only table
  So that I can quickly review registrations and balances due

  Scenario: People table displays formatted rows with summed quantities and overpayment styling
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the People table shall display headers "Name, Member, Cars, Booths, T-Shirts, Owed, Paid, Due"
    And the People table shall display 5 rows
    And People row 0 shall show "Adams, Bob", member false, cars "2", booths "3", tshirts "3", owed "$262.00", paid "$100.00", due "$162.00", overpaid false
    And People row 1 shall show "Adams, Bob", member false, cars "1", booths "1", tshirts "0", owed "$75.00", paid "$75.00", due "$0.00", overpaid false
    And People row 2 shall show "Adams, Carol", member true, cars "1", booths "0", tshirts "1", owed "$35.00", paid "$50.00", due "($15.00)", overpaid true
    And People row 3 shall show "Zebra, Zack", member false, cars "0", booths "0", tshirts "10", owed "$200.00", paid "$200.00", due "$0.00", overpaid false
    And People row 4 shall show "smith, Alice", member true, cars "1", booths "0", tshirts "0", owed "$15.00", paid "$15.00", due "$0.00", overpaid false
    And all People table cells including Member checkboxes shall be read-only

  Scenario: Saving updated show prices refreshes Owed and Due on the People tab
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "20.00"
    And the organizer selects "Save" on the Configuration tab
    And the organizer requests switching to tab index 1
    Then People row 2 shall show "Adams, Carol", member true, cars "1", booths "0", tshirts "1", owed "$40.00", paid "$50.00", due "($10.00)", overpaid true
    And People row 4 shall show "smith, Alice", member true, cars "1", booths "0", tshirts "0", owed "$20.00", paid "$15.00", due "$5.00", overpaid false

  Scenario: Property check for People row formatting across random inputs
    When random people rows are formatted and validated
    Then all People table property invariants shall hold
