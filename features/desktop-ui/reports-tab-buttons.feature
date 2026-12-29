@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Reports" tab is selected, the desktop-ui shall display buttons for "Registered Owners", "Registered Vehicles", "Registered Vendors", and "T-Shirts Ordered"

  As a car club organizer
  I want one button per fixed report on the Reports tab
  So that I can print any show report with one click

  Scenario: Selecting the Reports tab displays all four report buttons
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    Then the Reports tab shall display report button "Registered Owners"
    And the Reports tab shall display report button "Registered Vehicles"
    And the Reports tab shall display report button "Registered Vendors"
    And the Reports tab shall display report button "T-Shirts Ordered"
