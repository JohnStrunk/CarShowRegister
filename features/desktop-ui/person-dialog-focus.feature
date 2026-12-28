@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When the person dialog opens or a new vehicle or booth row is added, the desktop-ui shall focus the first entry field of that form or row

  As a car club organizer
  I want keyboard focus placed on the first input when opening the form or adding rows
  So that I can start typing immediately

  Scenario: Opening the dialog focuses First Name and adding rows focuses Year and Quantity
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    And the organizer clicks the "Add Person..." button
    Then the field labeled "First Name" shall have focus
    When the organizer clicks "+ Add Vehicle" in the person dialog
    Then the field labeled "Vehicle Year" shall have focus
    When the organizer clicks "+ Add Booth" in the person dialog
    Then the field labeled "Booth Quantity" shall have focus
