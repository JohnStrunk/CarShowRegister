@ears:event-driven
@component:registration-core
@interface:filesystem
Feature: When a registration CSV file is parsed, the registration-core shall accept UTF-8 RFC 4180 input containing all 12 required headers in any order case-insensitively while ignoring unknown extra columns and mapping Member truthy and blank or falsy values

  As a car club organizer
  I want to import exported CSV files and spreadsheets with reordered or extra columns
  So that I can load registration data without manually reformatting columns

  Scenario: Parsing an exported vehicles CSV round-trips all valid rows
    When vehicle CSV import parses an exported seeded CSV
    Then the parsed CSV import rows shall match the seeded vehicle records

  Scenario: Parsing accepts reordered case-insensitive headers, BOM, extra columns, and Member values
    When vehicle CSV import parses a flexible CSV with reordered headers and Member variants
    Then the parsed CSV import rows shall reflect the expected Member flags and normalized fields

  Scenario: Property-based invariant check on CSV export and import round-trip
    When vehicle CSV import round-trip is evaluated across random registrations
    Then all CSV import property checks shall pass
