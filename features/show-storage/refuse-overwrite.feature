@ears:unwanted-behavior
@component:show-storage
@interface:sqlite-file
@interface:filesystem
Feature: If the target path for a new database already exists, then the show-storage shall refuse to overwrite the file and return an error without modifying its contents

  As a car club organizer
  I want existing files protected from accidental overwrite
  So that I never lose data when creating a new show database

  Scenario: Creating a new database at an existing file path fails without modifying it
    Given a non-SQLite file exists
    When show-storage attempts to create a new database at that existing file path
    Then creating the database shall fail with an already-exists error
    And the file contents shall be unchanged

  Scenario: Arbitrary existing files are never overwritten by create_new
    When show-storage attempts to create new databases over random existing files
    Then every attempt shall fail without modifying the existing file
