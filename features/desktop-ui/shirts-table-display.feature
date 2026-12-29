@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Shirts" tab is selected, the desktop-ui shall display a read-only table with one row per registered person who has at least one shirt order showing Name, Phone, S, M, L, XL, XXL, XXXL, and Amt Due

  As a car club organizer
  I want to see only people who ordered shirts with dashed phone numbers, quantities by size, and overall amount due
  So that I can distribute shirt orders and collect balances accurately

  Scenario: Shirts table filters to shirt buyers and displays dashes for zero quantities and amounts due
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 5
    Then the "Shirts" table shall display headers "Name, Phone, S, M, L, XL, XXL, XXXL, Amt Due"
    And the "Shirts" table shall display 3 rows
    And Shirts row 0 shall show name "Adams, Bob", phone "555-222-3333", sizes "-, 2, 1, -, -, -", amt due "$170", overpaid false
    And Shirts row 1 shall show name "Adams, Carol", phone "<blank>", sizes "1, -, -, -, -, 2", amt due "($15)", overpaid true
    And Shirts row 2 shall show name "Zebra, Zack", phone "555-444-5555", sizes "-, 10, -, 1, -, -", amt due "$0", overpaid false

  Scenario: Saving updated show prices refreshes Amt Due on the Shirts tab
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Shirt Price (M)" to "25.00"
    And the organizer selects "Save" on the Configuration tab
    And the organizer requests switching to tab index 5
    Then Shirts row 0 shall show name "Adams, Bob", phone "555-222-3333", sizes "-, 2, 1, -, -, -", amt due "$180", overpaid false
    And Shirts row 2 shall show name "Zebra, Zack", phone "555-444-5555", sizes "-, 10, -, 1, -, -", amt due "$50", overpaid false
