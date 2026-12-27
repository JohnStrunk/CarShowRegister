@ears:event-driven
@component:registration-core
@interface:sqlite-file
Feature: When the organizer updates show unit prices, the registration-core shall persist non-negative cent prices and recalculate fees due immediately

  As a car club organizer
  I want configurable unit prices per show
  So that vehicle, booth, and t-shirt fees match each event

  Scenario: Updating show unit prices persists across reopen and updates fees
    Given a new schema version 1 show database is open
    And a non-member person has one vehicle, one booth, and one t-shirt
    When the organizer updates show unit prices and reopens the database
    Then the persisted show unit prices shall match the updated values
    And the person's fees due shall reflect the updated unit prices

  Scenario: Negative show unit prices are rejected
    Given a new schema version 1 show database is open
    When the organizer attempts to save negative show unit prices
    Then every negative price update shall be rejected
