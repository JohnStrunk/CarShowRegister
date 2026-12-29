@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Vehicles" tab is selected, the desktop-ui shall provide alphabetically sorted unique multi-select filters for "Make" and "Model" that match any selected value, clear when all items are unchecked, and prune removed values

  As a car club organizer
  I want multi-select dropdowns for Make and Model
  So that I can view vehicles matching one or more makes or models

  Scenario: Make and Model dropdowns list unique alphabetical options and support multi-select and clear
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer opens the "Vehicles" filter for "Make"
    Then the filter multi-select options shall be "Chevy, Dodge, Ford"
    When the organizer toggles filter multi-select option "Chevy"
    Then the "Vehicles" table row keys shall be "2,10"
    And the "Vehicles" filter icon for "Make" shall be active
    When the organizer toggles filter multi-select option "Ford"
    Then the "Vehicles" table row keys shall be "1,2,10"
    When the organizer toggles filter multi-select option "Chevy"
    And the organizer toggles filter multi-select option "Ford"
    Then the "Vehicles" table row keys shall be "1,2,10,12"
    And the "Vehicles" filter icon for "Make" shall be inactive
    When the organizer opens the "Vehicles" filter for "Model"
    Then the filter multi-select options shall be "Bel Air, Camaro, Charger, Mustang"
    When the organizer toggles filter multi-select option "Charger"
    And the organizer toggles filter multi-select option "Mustang"
    Then the "Vehicles" table row keys shall be "1,12"

  Scenario: Removing all vehicles of a selected Make automatically prunes the stale selection
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    And the organizer opens the "Vehicles" filter for "Make"
    And the organizer toggles filter multi-select option "Ford"
    Then the "Vehicles" table row keys shall be "1"
    And the "Vehicles" filter icon for "Make" shall be active
    When the organizer deletes person 1 from the active database and refreshes views
    Then the "Vehicles" filter icon for "Make" shall be inactive
    And the "Vehicles" table row keys shall be "2,10,12"
