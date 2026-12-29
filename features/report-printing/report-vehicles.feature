@ears:event-driven
@component:report-printing
@interface:native-print
Feature: When generating the "Registered Vehicles" report, the report-printing component shall list all vehicles using the requested sort order with owner details and totals

  As a car club organizer
  I want a printable Registered Vehicles report with totals matching the Vehicles tab
  So that I can look up cars by registration number, featured status, or owner contact details

  Scenario: Registered Vehicles report formats columns, sorts by car number, and includes totals
    Given a show database is seeded with owners, vehicles, vendors, and shirts
    When the "Registered Vehicles" report is generated at "2026-12-28 20:11"
    Then the report columns shall be "Car Number,Year,Make,Model,Name,Featured,Member,Phone"
    And the report rows shall be sorted numerically ascending by vehicle number
    And the report totals row shall summarize total, featured, and member vehicle counts

  Scenario: Registered Vehicles report preserves sorting and totals invariants
    When the "Registered Vehicles" report is property-tested across random registrations
    Then all report sorting and totals invariants shall hold
