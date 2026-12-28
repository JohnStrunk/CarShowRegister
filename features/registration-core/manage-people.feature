@ears:event-driven
@component:registration-core
@interface:sqlite-file
Feature: When the organizer creates or updates a person registration, the registration-core shall normalize and validate required person fields, require phone or email, and require at least one item

  As a car club organizer
  I want clean and complete registrant records
  So that contact information and active registrations remain accurate

  Scenario: Creating a person trims text, normalizes phone, and clears empty company
    Given a new schema version 2 show database is open
    When the organizer creates a person with padded text, formatted phone, and blank company
    Then stored text fields shall be trimmed, phone standardized to 10 digits, and company null

  Scenario: Invalid person inputs and zero-item registrations are rejected
    Given a new schema version 2 show database is open
    When the organizer submits invalid person inputs or zero items
    Then every invalid person registration shall be rejected

  Scenario: Removing a person's last item deletes the person and cascade works
    Given a new schema version 2 show database is open
    When the organizer removes the last item from a person and deletes another with items
    Then both people and all cascaded items shall be removed
