@ears:ubiquitous
@component:report-printing
@interface:native-print
Feature: The report-printing component shall display a sort direction arrow on the active sorted column heading on every printed report page

  As a car club organizer
  I want printed report column headings to show the active sort arrow
  So that I can immediately tell how a printed report is sorted

  Scenario: Multi-page report shows ascending arrow only on the active sorted column heading
    Given a show database has 100 registered vehicles and show metadata "Spring Classic" from "2026-05-15" to "2026-05-17"
    When the "Registered Vehicles" report is generated at "2026-05-15 09:05"
    Then the generated report shall span multiple pages
    And every report page shall show sort arrow "▲" only on column "Car Number"

  Scenario: Descending sorted report shows descending arrow only on the active sorted column heading
    Given a show database is seeded with owners, vehicles, vendors, and shirts
    When the "Registered Vehicles" report is generated at "2026-12-28 20:11" sorted by "Car Number" descending
    Then every report page shall show sort arrow "▼" only on column "Car Number"

  Scenario: Report sort indicators preserve invariants across all report kinds, columns, and directions
    When report sort indicators are property-tested across all reports, columns, and directions
    Then all report sort indicator invariants shall hold
