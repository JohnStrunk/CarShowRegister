@ears:event-driven
@component:report-printing
@interface:native-print
Feature: When generating the "Shirts Ordered" report, the report-printing component shall list shirt quantities for S through XXXL using dash for zero, overall amount due, and totals

  As a car club organizer
  I want a printable Shirts Ordered report with overall balances due and size totals matching the Shirts tab
  So that I can distribute shirts and collect remaining balances at the show

  Scenario: Shirts Ordered report shows size quantities, overall amount due, and totals
    Given a show database is seeded with owners, vehicles, vendors, and shirts
    When the "Shirts Ordered" report is generated at "2026-12-28 20:11"
    Then the report columns shall be "Name,Phone,S,M,L,XL,XXL,XXXL,Amt Due"
    And the report rows shall show dash for zero shirt quantities and overall amount due
    And the report totals row shall sum shirt quantities per size and total amount due

  Scenario: Shirts Ordered report preserves sorting and totals invariants
    When the "Shirts Ordered" report is property-tested across random registrations
    Then all report sorting and totals invariants shall hold
