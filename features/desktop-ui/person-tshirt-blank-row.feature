@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the person dialog is open, the desktop-ui shall display all six t-shirt quantity fields on one row using blank instead of zero and normalize entered zero to blank on blur

  As a car club organizer
  I want blank t-shirt quantities on a single compact row
  So that the form is easier to scan and edit quickly

  Scenario: T-shirt quantity fields start blank on one line and normalize zero to blank on blur
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    And the organizer clicks the "Add Person..." button
    Then all six t-shirt quantity fields shall be blank and aligned on one row
    When the organizer sets t-shirt size 0 to "0" and blurs
    Then t-shirt size 0 shall be blank
