@ears:event-driven
@component:registration-core
@interface:sqlite-file
Feature: When the organizer updates show name and dates, the registration-core shall persist optional trimmed text and paired ISO-8601 dates with end date on or after start date

  As a car club organizer
  I want to record the car show name and dates in the show database
  So that each show file identifies its event and valid date range

  Scenario: Valid show name and dates persist across database reopen
    Given a new schema version 2 show database is open
    When the organizer updates show name and valid start and end dates and reopens
    Then the persisted show name and ISO dates shall match

  Scenario: Invalid date ranges and malformed dates are rejected
    Given a new schema version 2 show database is open
    When the organizer submits invalid show date ranges or malformed dates
    Then every invalid show info update shall be rejected
