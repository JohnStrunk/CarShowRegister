@ears:ubiquitous
@component:report-printing
@interface:native-print
Feature: The report-printing component shall shade alternating data rows on every printed report page with #f2f2f2 starting unshaded on each page and render both the column header band and the totals row with #ebebeb fill and bold text

  As a car club organizer
  I want alternating shaded rows on printed reports with distinct headers and totals
  So that I can read wide rows accurately across printed pages

  Scenario: Single-page report shades alternating data rows and highlights header and totals
    Given a show database is seeded with owners, vehicles, vendors, and t-shirts
    When the "Registered Vehicles" report is generated at "2026-12-28 20:11"
    Then every report page row shading model shall alternate #f2f2f2 starting unshaded per page with #ebebeb totals
    And the rendered PDF shall shade alternating data rows with #f2f2f2 and render headers and totals with #ebebeb bold

  Scenario: Multi-page report resets row shading on every page
    Given a show database has 100 registered vehicles and show metadata "Spring Classic" from "2026-05-15" to "2026-05-17"
    When the "Registered Vehicles" report is generated at "2026-05-15 09:05"
    Then the generated report shall span multiple pages
    And every report page row shading model shall alternate #f2f2f2 starting unshaded per page with #ebebeb totals
    And the rendered PDF shall shade alternating data rows with #f2f2f2 and render headers and totals with #ebebeb bold

  Scenario: Row shading invariants hold across random reports and row counts
    When report row shading is property-tested across random reports and row counts
    Then all report row shading invariants shall hold
