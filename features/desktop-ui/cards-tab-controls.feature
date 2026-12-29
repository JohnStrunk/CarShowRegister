@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Cards" tab is selected, the desktop-ui shall display a card selection dropdown defaulting to "All" with options "All", "Blank", "Featured Only", and "Member Only", an enabled "Print..." button, and hover tooltips

  As a car club organizer
  I want a simple dropdown and Print button on the Cards tab
  So that I can choose which windshield cards to print

  Scenario: Cards tab displays default dropdown options, enabled Print button, and tooltips
    Given a show database is seeded with member, featured, and regular vehicles
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the pointer hovers over the "Cards" button
    Then a non-empty tooltip shall be visible
    When the organizer requests switching to tab index 6
    Then the card selection dropdown shall show "All" with options "All,Blank,Featured Only,Member Only"
    And the "Print..." button shall be enabled
    When the pointer hovers over the "Print..." button
    Then a non-empty tooltip shall be visible

  Scenario: Reopening a database resets the card selection dropdown to All
    Given a show database is seeded with member, featured, and regular vehicles
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer selects card option "Member Only"
    Then the card selection dropdown shall show "Member Only" with options "All,Blank,Featured Only,Member Only"
    When the organizer selects "Close Database"
    And the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    Then the card selection dropdown shall show "All" with options "All,Blank,Featured Only,Member Only"
