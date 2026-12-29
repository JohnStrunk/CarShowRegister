@ears:ubiquitous
@component:report-printing
@interface:native-print
Feature: The report-printing component shall render each windshield card on one US Letter landscape page with optional show name, registration number box, underlined vehicle fields, rotated owner name on vehicle cards, and member text only on member vehicle cards

  As a car club organizer
  I want windshield cards printed one per landscape US Letter page matching the club layout
  So that every card fits cleanly on vehicle dashboards

  Scenario: Member cards render all fields and member markings on US Letter landscape pages
    Given a show database is seeded with member, featured, and regular vehicles
    When windshield cards are generated for "Member Only"
    Then the windshield card PDF shall be US Letter landscape with 2 pages
    And the windshield card PDF shall contain "2026 Celebration of Cars"
    And the windshield card PDF shall contain "REGISTRATION NUMBER"
    And the windshield card PDF shall contain "Do Not Judge"
    And the windshield card PDF shall contain "Member Vehicle"
    And the windshield card PDF shall contain "Ahlgreen, Rolf"
    And the windshield card PDF shall contain "1962/Volvo"
    And the windshield card PDF shall contain "P210"
    And the windshield card PDF shall contain "Merritt Island, FL"

  Scenario: Blank card omits owner name, vehicle values, and member markings
    Given a show database is seeded with member, featured, and regular vehicles
    When windshield cards are generated for "Blank"
    Then the windshield card PDF shall be US Letter landscape with 1 pages
    And the windshield card PDF shall contain "2026 Celebration of Cars"
    And the windshield card PDF shall contain "REGISTRATION NUMBER"
    And the windshield card PDF shall not contain "Do Not Judge"
    And the windshield card PDF shall not contain "Member Vehicle"
    And the windshield card PDF shall not contain "Ahlgreen, Rolf"

  Scenario: Windshield card PDF layout invariants hold across random inputs
    When windshield card PDF layout is property-tested
    Then all windshield card invariants shall hold
