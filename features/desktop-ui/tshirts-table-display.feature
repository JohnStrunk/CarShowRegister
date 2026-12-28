@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "T-Shirts" tab is selected, the desktop-ui shall display a read-only table with one row per registered person who has at least one t-shirt order showing Name, Phone, S, M, L, XL, XXL, and XXXL

  As a car club organizer
  I want to see only people who ordered t-shirts with dashed phone numbers and quantities by size
  So that I can distribute shirt orders accurately

  Scenario: T-Shirts table filters to shirt buyers and displays dashes for zero quantities
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 5
    Then the "T-Shirts" table shall display headers "Name, Phone, S, M, L, XL, XXL, XXXL"
    And the "T-Shirts" table shall display 3 rows
    And T-Shirts row 0 shall show name "Adams, Bob", phone "555-222-3333", sizes "-, 2, 1, -, -, -"
    And T-Shirts row 1 shall show name "Adams, Carol", phone "<blank>", sizes "1, -, -, -, -, 2"
    And T-Shirts row 2 shall show name "Zebra, Zack", phone "555-444-5555", sizes "-, 10, -, 1, -, -"
