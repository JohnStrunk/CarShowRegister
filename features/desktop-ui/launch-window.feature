@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When Car Show Register launches, the desktop-ui shall display a launch window with "Open...", "New...", and "Exit" buttons and a visible description for each button

  As a car club organizer
  I want clear launch buttons with descriptions
  So that I know how to open an existing database, create a new database, or exit

  Scenario: Launch window displays all three buttons and descriptions
    Given the Car Show Register application is initialized
    Then the active view shall be "launch"
    And the launch window shall display the "Open..." button with a non-empty description
    And the launch window shall display the "New..." button with a non-empty description
    And the launch window shall display the "Exit" button with a non-empty description
