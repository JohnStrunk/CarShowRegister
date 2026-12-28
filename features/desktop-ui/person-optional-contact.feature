@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
@interface:sqlite-file
Feature: While the person dialog is open, the desktop-ui shall accept optional phone and email fields when at least one valid contact method is provided

  As a car club organizer
  I want phone and email to be optional individually while requiring at least one
  So that I can register people who only share either a phone number or an email address

  Scenario: Phone-only and email-only registrations save while omitting both is rejected
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    When the organizer tests phone-only, email-only, and missing-both contacts in the person dialog
    Then phone-only and email-only shall persist as nullable fields and missing-both shall fail
