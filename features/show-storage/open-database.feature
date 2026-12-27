@ears:event-driven
@component:show-storage
@interface:sqlite-file
@interface:filesystem
Feature: When the organizer selects an existing file to open, the show-storage shall open and validate that the file is a readable SQLite database without modifying its contents

  As a car club organizer
  I want only valid SQLite files opened without altering their bytes
  So that my show databases remain safe and corrupt files are rejected

  Scenario: Opening a valid SQLite database succeeds without modifying its bytes
    Given a valid existing SQLite show database file exists
    When show-storage opens that existing file
    Then opening the database shall succeed
    And the file contents shall be unchanged

  Scenario: Arbitrary non-SQLite payloads are rejected without modifying the file
    When show-storage opens random non-SQLite file payloads
    Then every invalid payload shall be rejected without modifying the file
