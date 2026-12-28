@ears:event-driven
@component:show-storage
@interface:sqlite-file
@interface:filesystem
Feature: When show-storage creates a new show database, the show-storage shall initialize schema version 2 with STRICT tables, default show settings, and all six t-shirt sizes

  As a car club organizer
  I want new show databases initialized with the complete schema
  So that registrations and prices are validated by SQLite from the start

  Scenario: New show database initializes schema version 2 and defaults
    Given a target path for a new show database does not exist
    When show-storage initializes a new show database
    Then the database schema version shall be 2 with foreign keys enabled
    And all six STRICT tables and default rows shall exist

  Scenario: SQLite constraints reject invalid rows in schema version 2
    Given a new schema version 2 show database is open
    When invalid rows violating SQLite constraints are inserted directly
    Then SQLite shall reject every invalid constraint violation
