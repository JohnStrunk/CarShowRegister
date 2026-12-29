@ears:event-driven
@component:report-printing
@interface:native-print
Feature: When generating the "Registered Vendors" report, the report-printing component shall list one row per vendor booth record using the requested sort order with spaces total

  As a car club organizer
  I want a printable Registered Vendors report with total spaces matching the Vendors tab
  So that I can manage vendor booth assignments and contact vendors

  Scenario: Registered Vendors report includes one row per booth, sorts by name, and totals spaces
    Given a show database is seeded with owners, vehicles, vendors, and shirts
    When the "Registered Vendors" report is generated at "2026-12-28 20:11"
    Then the report columns shall be "Name,Company,Phone,Spaces,Description"
    And the report shall list one row per vendor booth record sorted ascending by vendor name
    And the report totals row shall sum vendor spaces across all booth records

  Scenario: Registered Vendors report preserves sorting and totals invariants
    When the "Registered Vendors" report is property-tested across random registrations
    Then all report sorting and totals invariants shall hold
