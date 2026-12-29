@ears:state-driven
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Owners", "Vehicles", "Vendors", or "Shirts" tab is selected, the desktop-ui shall display a filter icon button on each filterable column header that is hollow when clear, solid when active, and shows a descriptive tooltip on hover

  As a car club organizer
  I want visual filter icons and tooltips on supported secondary tab column headers
  So that I can tell which columns are filterable and which filters are active

  Scenario: Filter icons appear only on supported secondary tab columns and reflect clear or active state
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 1
    Then the "People" table shall have filter icons on columns "none"
    When the organizer requests switching to tab index 2
    Then the "Owners" table shall have filter icons on columns "Member, Phone, Email, Amt Due"
    And the "Owners" filter icon for "Member" shall be inactive
    When the organizer hovers over the "Owners" filter icon for "Member"
    Then a non-empty filter tooltip shall be visible containing "Filter Member"
    When the organizer opens the "Owners" filter for "Member"
    And the organizer selects filter option "Yes"
    Then the "Owners" filter icon for "Member" shall be active
    When the organizer closes the filter dropdown with Escape
    And the organizer hovers over the "Owners" filter icon for "Member"
    Then a non-empty filter tooltip shall be visible containing "active"
    When the organizer requests switching to tab index 3
    Then the "Vehicles" table shall have filter icons on columns "Year, Make, Model, Featured, Member, Phone"
    When the organizer requests switching to tab index 4
    Then the "Vendors" table shall have filter icons on columns "Phone, Amt Due"
    When the organizer requests switching to tab index 5
    Then the "Shirts" table shall have filter icons on columns "Phone, Amt Due"
