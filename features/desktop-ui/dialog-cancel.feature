@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When the organizer cancels the open or new-database file dialog, the desktop-ui shall remain on the launch window without changing application state or displaying an error alert

  As a car club organizer
  I want cancelling a file dialog to return quietly
  So that I can choose a different action without seeing an error

  Scenario: Cancelling the Open dialog keeps the launch window active
    Given the Car Show Register application is initialized
    When the organizer selects "Open..." and cancels the dialog
    Then the active view shall be "launch"
    And no show database shall be active
    And no error alert shall have been displayed

  Scenario: Cancelling the New dialog keeps the launch window active
    Given the Car Show Register application is initialized
    When the organizer selects "New..." and cancels the dialog
    Then the active view shall be "launch"
    And no show database shall be active
    And no error alert shall have been displayed
