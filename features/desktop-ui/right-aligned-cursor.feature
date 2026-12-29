@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While a right-aligned text input has focus and the text cursor is positioned after the rightmost character or the field is empty, the desktop-ui shall render the text cursor visibly inside the input text area

  As a car club organizer
  I want to see the text cursor inside right-aligned input fields
  So that I know where typing will appear when a field is empty or at the end of a value

  Scenario: Right-aligned PriceField and FormTextInput keep cursor space inside visible bounds
    Given a valid show database with sample registered people exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then right-aligned inputs shall reserve visible cursor space inside their clipping bounds
