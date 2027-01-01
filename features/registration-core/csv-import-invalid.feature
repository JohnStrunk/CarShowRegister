@ears:unwanted-behavior
@component:registration-core
@interface:filesystem
Feature: If a registration CSV file has missing or duplicate required headers, malformed RFC 4180 syntax, or invalid data rows, then the registration-core shall reject the import without modifying the show database and report every invalid row number and reason

  As a car club organizer
  I want invalid CSV files to abort cleanly and list all bad rows
  So that I can fix the spreadsheet without leaving partial data in the database

  Scenario: Missing or duplicate required headers are rejected
    When vehicle CSV import parses a CSV with missing and duplicate headers
    Then the CSV import error shall describe the header failure

  Scenario: Malformed RFC 4180 CSV syntax is rejected
    When vehicle CSV import parses a CSV with an unterminated quote
    Then the CSV import error shall describe the syntax failure

  Scenario: Multiple invalid data rows are all reported and abort atomically
    When vehicle CSV import parses a CSV with multiple invalid rows
    Then the CSV import error shall list every invalid row number
