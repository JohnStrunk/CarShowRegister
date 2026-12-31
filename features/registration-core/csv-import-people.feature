@ears:event-driven
@component:registration-core
@interface:sqlite-file
Feature: When Pass 1 reconciles imported CSV rows into people, the registration-core shall match case-insensitively on first and last name plus one of 10-digit phone, email, or street address, silently merge non-conflicting matches, treat blank Member as false, and emit conflicts for disagreements or multi-matches

  As a car club organizer
  I want Pass 1 to pair rows with people and flag conflicts accurately
  So that multi-car owners stay unified and duplicate people are caught

  Scenario: Non-conflicting match fills blank optional fields silently and normalizes state
    When Pass 1 reconciles matching people with blank optional fields and state names
    Then all Pass 1 person property checks shall pass

  Scenario: Blank Member cell conflicts with existing club member status
    When Pass 1 reconciles a blank Member row against an existing club member
    Then the Pass 1 import session shall emit a person conflict on Member

  Scenario: Intra-CSV person disagreement emits a Pass 1 conflict before database matching
    When Pass 1 reconciles two CSV rows for the same person with differing phone numbers
    Then the Pass 1 import session shall emit an intra-CSV person conflict

  Scenario: Incoming person matching multiple existing people emits a multi-match conflict
    When Pass 1 reconciles a row matching two existing people
    Then the Pass 1 import session shall emit a multi-match person conflict
