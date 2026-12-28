@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
Feature: When focus leaves a valid monetary field on the Configuration tab, the desktop-ui shall normalize the displayed value to whole dollars when cents are zero or two decimal places when cents are non-zero

  As a car club organizer
  I want whole-dollar amounts displayed cleanly while preserving non-zero cents when I leave a field
  So that amounts are easy to read and compare

  Scenario: Valid shorthand monetary values normalize on blur
    Given a valid existing SQLite show database file exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer edits "Member Vehicle Fee" to "25.00" and leaves the field
    And the organizer edits "Non-Member Vehicle Fee" to "30.5" and leaves the field
    And the organizer edits "Vendor Booth Space Fee" to ".5" and leaves the field
    And the organizer edits "T-Shirt Price (S)" to "12." and leaves the field
    Then the Configuration field "Member Vehicle Fee" shall equal "25"
    And the Configuration field "Non-Member Vehicle Fee" shall equal "30.50"
    And the Configuration field "Vendor Booth Space Fee" shall equal "0.50"
    And the Configuration field "T-Shirt Price (S)" shall equal "12"

  Scenario: Random valid dollar inputs normalize to whole dollars or two-decimal strings
    Then random valid dollar inputs shall parse and normalize to exact whole-dollar or cent strings
