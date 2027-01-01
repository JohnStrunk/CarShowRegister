@ears:event-driven
@component:registration-core
@interface:sqlite-file
Feature: When Pass 2 reconciles vehicles and commits the resolved import plan, the registration-core shall silently skip exact year-make-model duplicates, emit conflicts for 2-of-3 near-matches, enforce defaults and sequential car numbers, preserve existing non-CSV fields, and commit atomically

  As a car club organizer
  I want Pass 2 to deduplicate vehicles and commit all changes safely
  So that car numbers stay sequential and existing booths, shirts, and payments are preserved

  Scenario: Re-importing an exported CSV silently deduplicates exact vehicles with zero changes
    When an exported seeded CSV is imported back into its source database
    Then the import summary shall report zero added and zero updated records

  Scenario: Near-match vehicle matching two of three fields emits a Pass 2 conflict
    When Pass 2 reconciles a vehicle matching year and make with a different model
    Then the Pass 2 import session shall emit a vehicle near-match conflict

  Scenario: Committing preserves existing fees, booths, shirts, car numbers, and featured flags while enforcing defaults
    When a resolved CSV import with new and updated records is committed
    Then the committed database shall preserve existing fields and apply defaults to new records

  Scenario: Skipping all vehicles of a brand-new person prevents inserting an itemless person
    When a brand-new person has all vehicles skipped during Pass 2
    Then the committed database shall not contain the itemless new person
