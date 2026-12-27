@ears:event-driven
@component:show-storage
@interface:sqlite-file
@interface:filesystem
Feature: When the organizer confirms a non-existent target path for a new database, the show-storage shall create a valid SQLite database file at that path with a ".sqlite" extension when none is provided

  As a car club organizer
  I want new show databases initialized as valid SQLite files
  So that every created file can be reopened immediately

  Scenario: Creating a new database without an extension appends .sqlite
    Given a target path without an extension does not exist
    When show-storage creates a new database at that target path
    Then creating the database shall succeed with a ".sqlite" extension
    And the created file shall have a valid SQLite 3 header

  Scenario: Random valid stems without extensions create valid SQLite files
    When show-storage creates new databases for random filename stems
    Then every created file shall end with ".sqlite" and have a valid SQLite 3 header
