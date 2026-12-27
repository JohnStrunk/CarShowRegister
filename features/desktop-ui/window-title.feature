@ears:ubiquitous
@component:desktop-ui
@interface:desktop-gui
Feature: The desktop-ui shall display "Car Show Register" in the application window title bar

  As a car club organizer
  I want the application name in the title bar
  So that I can identify the Car Show Register window clearly

  Scenario: Launch window displays application name in title bar
    Given the Car Show Register application is initialized
    Then the window title shall equal "Car Show Register"

  Scenario: Main screen retains application name in title bar
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the window title shall equal "Car Show Register"
