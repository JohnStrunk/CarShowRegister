@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When the organizer selects the "Exit" button on the launch window, the desktop-ui shall request normal application termination

  As a car club organizer
  I want an Exit button on the launch window
  So that I can close the application explicitly

  Scenario: Selecting Exit requests application termination
    Given the Car Show Register application is initialized
    When the organizer selects "Exit"
    Then application exit shall have been requested
