@ears:unwanted-behavior
@component:show-storage
@interface:sqlite-file
Feature: If a show database has a schema version higher than supported, then the show-storage shall refuse to open it without modifying the file

  As a car club organizer
  I want newer incompatible show databases rejected safely
  So that an older application version never corrupts my data

  Scenario: Opening a database with a higher schema version fails safely
    Given a SQLite show database with an unsupported higher schema version exists
    When show-storage opens that existing file
    Then opening shall fail with an unsupported schema version error
    And the file contents shall be unchanged

  Scenario: Arbitrary higher schema versions are rejected without altering bytes
    When show-storage opens random higher schema version databases
    Then every higher schema version shall be rejected without modifying the file
