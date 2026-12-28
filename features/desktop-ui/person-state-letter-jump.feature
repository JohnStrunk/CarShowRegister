@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the State dropdown in the person dialog is focused, when the organizer presses a letter key, the desktop-ui shall select the first state whose name begins with that letter

  As a car club organizer
  I want to press a letter key to jump in the State dropdown
  So that I can select a state quickly with the keyboard

  Scenario: Pressing A or V jumps to Alabama or Vermont and Z leaves selection unchanged
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    And the organizer clicks the "Add Person..." button
    And the organizer presses letter "a" on the State dropdown
    Then the person dialog state index shall be 0
    When the organizer presses letter "V" on the State dropdown
    Then the person dialog state index shall be 45
    When the organizer presses letter "z" on the State dropdown
    Then the person dialog state index shall be 45
