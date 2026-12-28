@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Vendors" tab is selected, the desktop-ui shall display a read-only table with one row per vendor booth record showing Name, Company, Quantity, and Description

  As a car club organizer
  I want to see every vendor booth record with the vendor's name repeated per booth
  So that I can review all booth spaces and product descriptions

  Scenario: Vendors table displays one row per booth record with blank null companies
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 4
    Then the "Vendors" table shall display headers "Name, Company, Quantity, Description"
    And the "Vendors" table shall display 4 rows
    And Vendors row 0 shall show name "Adams, Bob", company "Bob's Parts", qty "2", desc "Parts"
    And Vendors row 1 shall show name "Adams, Bob", company "<blank>", qty "1", desc "Tools"
    And Vendors row 2 shall show name "Adams, Bob", company "<blank>", qty "1", desc "Memorabilia"
    And Vendors row 3 shall show name "Zebra, Zack", company "Zack Co", qty "10", desc "Apparel"
