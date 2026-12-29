@ears:state-driven
@component:report-printing
@interface:native-print
Feature: While a report is generated with one or more active filters, the report-printing component shall repeat wrapped "Filter applied – <Column>: <Value>; ..." text between the title and column headings on every page

  As a car club organizer
  I want active filter details repeated at the top of every printed page
  So that readers know each page represents a filtered subset of the show

  Scenario: Multi-page filtered report repeats the filter summary between title and column headings
    Given a show database has 100 registered vehicles and show metadata "Spring Classic" from "2026-05-15" to "2026-05-17"
    When the "Registered Vehicles" report is generated at "2026-05-15 09:05" filtered by member "Yes"
    Then the generated report shall span multiple pages
    And every report page shall repeat the title "Registered Vehicles" and column headings
    And every report page shall show filter text "Filter applied – Member: Yes"

  Scenario: Unfiltered report omits filter header text
    Given a show database has 100 registered vehicles and show metadata "Spring Classic" from "2026-05-15" to "2026-05-17"
    When the "Registered Vehicles" report is generated at "2026-05-15 09:05"
    Then every report page shall omit filter text

  Scenario: Filtered report pagination preserves wrapping and header invariants
    When filtered report pagination is property-tested across random filter summaries
    Then all filtered report pagination invariants shall hold
