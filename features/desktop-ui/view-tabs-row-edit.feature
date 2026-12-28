@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Owners", "Vehicles", "Vendors", or "T-Shirts" tab is selected, when the organizer clicks a row in the table, the desktop-ui shall open the person dialog in edit mode populated with that row's person details, normalized phone number, and calculated fees

  As a car club organizer
  I want clicking a row on any view tab to open that person's edit dialog
  So that I can edit their registration directly from any view

  Scenario: Clicking a row on each view tab opens Edit Person for the owning person
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    When the organizer clicks "Owners" row 0
    Then the person dialog shall be visible in Edit mode for "Adams, Bob"
    When the organizer clicks Cancel in the person dialog
    And the organizer requests switching to tab index 3
    When the organizer clicks "Vehicles" row 3
    Then the person dialog shall be visible in Edit mode for "Adams, Bob"
    When the organizer clicks Cancel in the person dialog
    And the organizer requests switching to tab index 4
    When the organizer clicks "Vendors" row 1
    Then the person dialog shall be visible in Edit mode for "Adams, Bob"
    When the organizer clicks Cancel in the person dialog
    And the organizer requests switching to tab index 5
    When the organizer clicks "T-Shirts" row 2
    Then the person dialog shall be visible in Edit mode for "Zebra, Zack"
