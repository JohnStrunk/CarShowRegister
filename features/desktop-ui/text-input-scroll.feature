@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While text entered into a text field exceeds the visible width, the desktop-ui shall scroll the text horizontally to keep the cursor visible

  As a car club organizer
  I want long text inputs to scroll horizontally as I type
  So that I can see what I am typing and confirm input is accepted

  Scenario: Entering long text into First Name scrolls the input horizontally
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    And the organizer clicks the "Add Person..." button
    Then typing long text into "First Name" shall scroll it horizontally
