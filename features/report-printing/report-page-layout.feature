@ears:ubiquitous
@component:report-printing
@interface:native-print
Feature: The report-printing component shall paginate every report on US Letter portrait pages with 0.5 inch margins, repeated titles and column headings, wrapped cell text, and three-part footers

  As a car club organizer
  I want consistent headers, footers, page numbers, and wrapped text on every sheet
  So that printed pages stay readable and traceable at the car show

  Scenario: Multi-page report repeats headers and three-part footers across pages
    Given a show database has 100 registered vehicles and show metadata "Spring Classic" from "2026-05-15" to "2026-05-17"
    When the "Registered Vehicles" report is generated at "2026-05-15 09:05"
    Then the report page setup shall be US Letter portrait with 0.5 inch margins
    And the generated report shall span multiple pages
    And every report page shall repeat the title "Registered Vehicles" and column headings
    And every report page footer shall show "Spring Classic (05/15/2026 - 05/17/2026)" on the left
    And every report page footer shall number pages sequentially in X/Y format in the center
    And every report page footer shall show "05/15/2026 9:05 AM" on the right

  Scenario: Long text wraps without losing characters and pagination invariants hold
    When report wrapping and pagination are property-tested across random rows and metadata
    Then all report pagination and wrapping invariants shall hold
