@ears:ubiquitous
@component:registration-core
@interface:sqlite-file
Feature: The registration-core shall assign each registered vehicle a unique sequential car number starting at 1 and never reuse removed car numbers

  As a car club organizer
  I want unique sequential car numbers that are never reused
  So that window placards and judging lists never collide

  Scenario: Sequential car numbers are assigned and never reused after deletion
    Given a new schema version 2 show database is open
    When the organizer registers vehicles across people and removes some vehicles
    Then car numbers shall be sequential from 1 and never reused

  Scenario: Random vehicle add and remove sequences preserve unique monotonic numbers
    Given a new schema version 2 show database is open
    When random vehicle additions and removals are executed
    Then every assigned car number shall remain unique and strictly increasing

  Scenario: Invalid vehicle years and blank make or model are rejected
    Given a new schema version 2 show database is open
    When the organizer submits vehicles with invalid year or blank make or model
    Then every invalid vehicle shall be rejected
