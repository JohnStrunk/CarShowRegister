@ears:ubiquitous
@component:registration-core
@interface:sqlite-file
Feature: The registration-core shall calculate each person's fees due dynamically from current show prices and allow overpayment

  As a car club organizer
  I want accurate dynamic fee totals and refund visibility
  So that I always know what each person owes or is due back

  Scenario: Member and non-member pricing, membership toggle, and overpayment
    Given a new schema version 2 show database is open
    When show prices are set and member and non-member fees are checked with overpayment
    Then fees due and refund due shall match current prices and negative payments shall fail

  Scenario: Fee calculation invariant holds across random prices and items
    Given a new schema version 2 show database is open
    When fees are evaluated for random prices, memberships, and item mixes
    Then calculated fees due and refund due shall always match the pricing formula
