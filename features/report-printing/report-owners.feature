@ears:event-driven
@component:report-printing
@interface:native-print
Feature: When generating the "Registered Owners" report, the report-printing component shall list vehicle owners using the requested sort order with contact info, comma-separated vehicle numbers, overall amount due, and totals

  As a car club organizer
  I want a printable Registered Owners report with totals matching the Owners tab
  So that I can look up vehicle owners, their assigned car numbers, and remaining balances

  Scenario: Registered Owners report formats columns, sorts by name, and includes totals
    Given a show database is seeded with owners, vehicles, vendors, and shirts
    When the "Registered Owners" report is generated at "2026-12-28 20:11"
    Then the report columns shall be "Name,Member,Phone,Email,Vehicle Numbers,Amt Due"
    And the report rows shall be sorted ascending by owner name with checkmark membership and comma-separated vehicle numbers
    And the report totals row shall summarize owner, member, vehicle counts, and total amount due

  Scenario: Registered Owners report preserves sorting and totals invariants
    When the "Registered Owners" report is property-tested across random registrations
    Then all report sorting and totals invariants shall hold
