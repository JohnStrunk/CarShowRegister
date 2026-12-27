@ears:ubiquitous
@component:show-storage
@interface:sqlite-file
@interface:filesystem
Feature: The show-storage shall persist every database modification immediately to the SQLite file on disk

  As a car club organizer
  I want every change written directly to the show database file
  So that my data is safe even if I exit without closing the database

  Scenario: A modification is immediately visible from an independent reader
    Given a target path for a new show database does not exist
    When show-storage creates a new database and executes an immediate update
    Then an independent SQLite connection shall observe the committed change immediately
