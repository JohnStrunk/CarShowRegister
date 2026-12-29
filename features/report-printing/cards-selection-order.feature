@ears:event-driven
@component:report-printing
@interface:native-print
Feature: When windshield cards are generated for a selected option, the report-printing component shall emit at most one card per vehicle in ascending car number order, placing one blank card first for "All" and "Blank"

  As a car club organizer
  I want predictable card ordering without duplicate cards
  So that every vehicle gets exactly one windshield card in car-number order

  Scenario Outline: Each selection emits the expected sequence of blank and vehicle cards
    Given a show database is seeded with member, featured, and regular vehicles
    When windshield cards are generated for "<option>"
    Then the windshield card sequence shall be "<sequence>"

    Examples:
      | option        | sequence      |
      | All           | blank,1,2,3,4 |
      | Blank         | blank         |
      | Featured Only | 1,4           |
      | Member Only   | 1,3           |

  Scenario: Member vehicles keep Member Vehicle and Do Not Judge markings in All and Featured Only
    Given a show database is seeded with member, featured, and regular vehicles
    When windshield cards are generated for "All"
    Then windshield card 0 shall have member markings false
    And windshield card 1 shall have member markings true
    And windshield card 2 shall have member markings false
    And windshield card 3 shall have member markings true
    And windshield card 4 shall have member markings false
    When windshield cards are generated for "Featured Only"
    Then windshield card 0 shall have member markings true
    And windshield card 1 shall have member markings false

  Scenario: Card selection, ordering, deduplication, and member flag invariants hold
    When windshield card selection and ordering are property-tested
    Then all windshield card invariants shall hold
