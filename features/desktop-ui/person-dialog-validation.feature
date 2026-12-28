@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the person dialog is open, the desktop-ui shall validate all person and item fields, normalize valid phone numbers to dashes, and dynamically recalculate read-only amount owed and amount due

  As a car club organizer
  I want immediate validation feedback, normalized phone numbers, and live fee totals
  So that I can enter accurate registrations and see balances due before saving

  Scenario: Phone normalizes on blur and live owed/due update when toggling membership or editing paid
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer clicks People row 2
    And the organizer sets person phone to "(305) 555.1234" and blurs
    Then the person dialog phone shall be "305-555-1234"
    When the organizer toggles person club member to false
    Then the person dialog fees shall show owed "$45.00", due "($5.00)", overpaid true
    When the organizer sets person paid to "20" and blurs
    Then the person dialog paid shall be "20.00"
    And the person dialog fees shall show owed "$45.00", due "$25.00", overpaid false

  Scenario: Property checks validate phone, email, ZIP, state mapping, and fee invariants
    When random person form inputs are validated and calculated
    Then all person form property invariants shall hold
