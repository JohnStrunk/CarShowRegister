@ears:event-driven
@component:registration-core
@interface:sqlite-file
Feature: When the organizer adds vendor booths or t-shirt orders to a person, the registration-core shall enforce item validation and one line per t-shirt size per person

  As a car club organizer
  I want one person to hold multiple booths and one line per t-shirt size
  So that mixed participant and vendor orders stay organized

  Scenario: One person holds multiple vendor booths, vehicles, and t-shirts
    Given a new schema version 1 show database is open
    When the organizer registers a person with a vehicle, two booths, and two shirt sizes
    Then the person shall own the vehicle, both booths, and both shirt lines

  Scenario: Invalid booth quantities, blank descriptions, and duplicate shirt sizes fail
    Given a new schema version 1 show database is open
    When the organizer submits invalid booths, invalid shirt quantities, or duplicate sizes
    Then every invalid booth or shirt mutation shall be rejected
