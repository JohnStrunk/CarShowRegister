@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Vendors" tab is selected, the desktop-ui shall display a read-only table with one row per vendor booth record showing Name, Company, Phone, Spaces, Description, and Amt Due

  As a car club organizer
  I want to see every vendor booth record with the vendor's name, phone, spaces, product description, and overall amount due
  So that I can review all booth spaces, contact vendors, and collect balances from one view

  Scenario: Vendors table displays one row per booth record with blank null companies and amounts due
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 4
    Then the "Vendors" table shall display headers "Name, Company, Phone, Spaces, Description, Amt Due"
    And the "Vendors" table shall display 4 rows
    And Vendors row 0 shall show name "Adams, Bob", company "Bob's Parts", phone "555-222-3333", spaces "2", desc "Parts", amt due "$170", overpaid false
    And Vendors row 1 shall show name "Adams, Bob", company "<blank>", phone "555-222-3333", spaces "1", desc "Tools", amt due "$170", overpaid false
    And Vendors row 2 shall show name "Adams, Bob", company "<blank>", phone "555-555-6666", spaces "1", desc "Memorabilia", amt due "$0", overpaid false
    And Vendors row 3 shall show name "Zebra, Zack", company "Zack Co", phone "555-444-5555", spaces "10", desc "Apparel", amt due "$0", overpaid false
