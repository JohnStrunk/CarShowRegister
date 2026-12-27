@ears:event-driven
@component:show-storage
@interface:sqlite-file
Feature: When show-storage opens a show database with a lower schema version, the show-storage shall upgrade it atomically to the current schema version

  As a car club organizer
  I want older show databases upgraded automatically when opened
  So that existing show files stay usable across application versions

  Scenario: Opening a version 0 database upgrades it to version 1
    Given an uninitialized version 0 SQLite show database exists
    When show-storage opens that existing file
    Then the database schema version shall be 1 with foreign keys enabled
    And all six STRICT tables and default rows shall exist
