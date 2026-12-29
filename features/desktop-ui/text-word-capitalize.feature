@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When focus leaves a name, address, city, make, model, company, or show name field, the desktop-ui shall capitalize the first letter of each word

  As a car club organizer
  I want consistent title-style capitalization on text fields
  So that registrations look clean without manual shifting

  Scenario: Specified fields capitalize each word on blur while preserving internal capitals
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits show name to "spring car show" and blurs
    Then the Configuration show name shall be "Spring Car Show"
    When the organizer selects "Save" on the Configuration tab
    And the organizer requests switching to tab index 1
    And the organizer clicks the "Add Person..." button
    And the organizer blurs capitalized person, vehicle, and booth fields
    Then all capitalized person, vehicle, and booth fields shall match expected casing

  Scenario: Typing into Vehicle Make, Vehicle Model, and Company Name visibly capitalizes on Tab blur
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    And the organizer clicks the "Add Person..." button
    And the organizer types lowercase vehicle and booth fields and tabs out
    Then visible vehicle and booth inputs shall show capitalized text

  Scenario: Saving without blurring first capitalizes and persists all seven fields
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    And the organizer clicks the "Add Person..." button
    And the organizer fills uncapitalized person, vehicle, and booth fields and saves without blurring
    Then the saved database record shall contain capitalized person, vehicle, and booth fields

  Scenario: Property checks validate word capitalization invariants
    When random strings are passed to word capitalization
    Then all word capitalization property invariants shall hold
