@ears:unwanted-behavior
@component:desktop-ui
@interface:desktop-gui
Feature: If no windshield cards match the selected option when the organizer activates "Print...", then the desktop-ui shall display an informational modal message without invoking the native print dialog

  As a car club organizer
  I want a clear message when there are no matching cards to print
  So that I know nothing was sent to the printer

  Scenario: Featured Only with no featured vehicles shows a modal and skips printing
    Given a show database is seeded with no featured vehicles
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer selects card option "Featured Only"
    And the organizer clicks the "Print..." button
    Then the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "no matching cards"
    And the native print dialog shall not have been invoked for windshield cards
    And an active database shall remain open

  Scenario: Member Only with no member vehicles shows a modal and skips printing
    Given a show database is seeded with no member vehicles
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 6
    And the organizer selects card option "Member Only"
    And the organizer clicks the "Print..." button
    Then the in-window error modal shall be visible with a non-empty message
    And the in-window error modal shall contain "no matching cards"
    And the native print dialog shall not have been invoked for windshield cards
    And an active database shall remain open
