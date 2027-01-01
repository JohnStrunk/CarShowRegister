@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the in-window error modal is visible, the desktop-ui shall constrain the modal within the window bounds, keep the title and OK button visible, and provide vertical scrolling for long messages

  As a car club organizer
  I want long error messages to scroll inside the error modal
  So that the modal and its OK button never extend off screen

  Scenario: Long multi-line error message stays inside default and compact windows with scrolling
    Given the Car Show Register application is initialized
    When the error modal is shown with "80" error lines
    Then the error modal shall fit within the window with visible controls and a scrollable message area
    When the window is resized to 640 by 400
    Then the error modal shall fit within the window with visible controls and a scrollable message area

  Scenario: Short error message fits compactly without requiring vertical scrolling
    Given the Car Show Register application is initialized
    When the error modal is shown with message "One field is invalid."
    Then the error modal shall fit within the window without requiring vertical scrolling
