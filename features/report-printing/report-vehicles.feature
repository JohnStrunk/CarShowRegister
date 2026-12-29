@ears:event-driven
@component:report-printing
@interface:native-print
Feature: When generating the "Registered Vehicles" report, the report-printing component shall list all vehicles sorted numerically by vehicle number with owner details and totals

  As a car club organizer
  I want a printable Registered Vehicles report with totals
  So that I can look up cars by registration number during check-in and judging

  Scenario: Registered Vehicles report formats columns, sorts by vehicle number, and includes totals
    Given a show database is seeded with owners, vehicles, vendors, and t-shirts
    When the "Registered Vehicles" report is generated at "2026-12-28 20:11"
    Then the report columns shall be "Vehicle Number,Year,Make,Model,Owner Name,Member,Phone"
    And the report rows shall be sorted numerically ascending by vehicle number
    And the report totals row shall summarize total and member vehicle counts

  Scenario: Registered Vehicles report preserves sorting and totals invariants
    When the "Registered Vehicles" report is property-tested across random registrations
    Then all report sorting and totals invariants shall hold
