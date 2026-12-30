@ears:ubiquitous
@component:desktop-ui
@interface:desktop-gui
Feature: The desktop-ui shall sort text columns in all registration tables case-insensitively using Unicode case folding and fall through to the next field or tie-breaker when values differ only in letter case

  As a car club organizer
  I want all text columns across tables and reports to sort case-insensitively
  So that names, emails, makes, models, companies, and descriptions appear in natural alphabetical order regardless of capitalization or accented letters

  Scenario: Mixed-case and Unicode text values sort case-insensitively across all tables and list_people
    When mixed-case and Unicode text values are sorted across all registration tables
    Then all case-insensitive text sorting checks shall pass

  Scenario: Property check for case-insensitive Unicode text sorting across all tables
    When random mixed-case and Unicode text values are sorted across all registration tables
    Then all case-insensitive text sorting checks shall pass
