@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While an "Amt Due" filter is active on the "Shirts" tab, the desktop-ui shall display only rows with a positive balance for "Owes money" or a negative balance for "Needs refund"

  As a car club organizer
  I want to filter shirt orders by Owes money or Needs refund
  So that I can quickly follow up on unpaid balances and refunds

  Scenario: Amt Due filters to Owes money, Needs refund, and resets to show zero balances too
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 5
    And the organizer opens the "Shirts" filter for "Amt Due"
    And the organizer selects filter option "Owes money"
    Then the "Shirts" table row keys shall be "2"
    And the "Shirts" filter icon for "Amt Due" shall be active
    When the organizer selects filter option "Needs refund"
    Then the "Shirts" table row keys shall be "3"
    When the organizer clicks the filter dropdown Reset button
    Then the "Shirts" table row keys shall be "2,3,4"
    And the "Shirts" filter icon for "Amt Due" shall be inactive
