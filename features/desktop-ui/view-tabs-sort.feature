@ears:complex
@component:desktop-ui
@interface:desktop-gui
Feature: While the "Owners", "Vehicles", "Vendors", or "Shirts" tab is selected, when the organizer clicks a column header, the desktop-ui shall sort that table ascending on a new column or toggle between ascending and descending on the active column with an arrow indicator

  As a car club organizer
  I want to sort every view table by clicking column headers
  So that I can locate owners, vehicles, vendors, and shirt orders quickly

  Scenario: Owners sorts numerically by Vehicle Numbers and booleans with members first
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 2
    Then the "Owners" sort indicator shall be column "Name" ascending
    And the "Owners" table row keys shall be "2,3,1"
    When the organizer clicks the "Owners" column header "Vehicle Numbers"
    Then the "Owners" sort indicator shall be column "Vehicle Numbers" ascending
    And the "Owners" table row keys shall be "1,2,3"
    When the organizer clicks the "Owners" column header "Vehicle Numbers"
    Then the "Owners" sort indicator shall be column "Vehicle Numbers" descending
    And the "Owners" table row keys shall be "3,2,1"
    When the organizer clicks the "Owners" column header "Member"
    Then the "Owners" sort indicator shall be column "Member" ascending
    And the "Owners" table row keys shall be "3,1,2"
    When the organizer clicks the "Owners" column header "Amt Due"
    Then the "Owners" sort indicator shall be column "Amt Due" ascending
    And the "Owners" table row keys shall be "3,1,2"
    When the organizer clicks the "Owners" column header "Amt Due"
    Then the "Owners" sort indicator shall be column "Amt Due" descending
    And the "Owners" table row keys shall be "2,1,3"

  Scenario: Vehicles sorts numerically by Car Number and Year, flags Featured first, and sorts by Phone
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 3
    Then the "Vehicles" sort indicator shall be column "Car Number" ascending
    And the "Vehicles" table row keys shall be "1,2,10,12"
    When the organizer clicks the "Vehicles" column header "Car Number"
    Then the "Vehicles" sort indicator shall be column "Car Number" descending
    And the "Vehicles" table row keys shall be "12,10,2,1"
    When the organizer clicks the "Vehicles" column header "Featured"
    Then the "Vehicles" sort indicator shall be column "Featured" ascending
    And the "Vehicles" table row keys shall be "1,12,2,10"
    When the organizer clicks the "Vehicles" column header "Year"
    Then the "Vehicles" sort indicator shall be column "Year" ascending
    And the "Vehicles" table row keys shall be "10,1,2,12"
    When the organizer clicks the "Vehicles" column header "Phone"
    Then the "Vehicles" sort indicator shall be column "Phone" ascending
    And the "Vehicles" table row keys shall be "10,1,2,12"

  Scenario: Vendors sorts blank companies first, spaces numerically, and by Phone
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 4
    Then the "Vendors" sort indicator shall be column "Name" ascending
    And the "Vendors" table row keys shall be "1,2,4,3"
    When the organizer clicks the "Vendors" column header "Spaces"
    Then the "Vendors" sort indicator shall be column "Spaces" ascending
    And the "Vendors" table row keys shall be "2,4,1,3"
    When the organizer clicks the "Vendors" column header "Company"
    Then the "Vendors" sort indicator shall be column "Company" ascending
    And the "Vendors" table row keys shall be "2,4,1,3"
    When the organizer clicks the "Vendors" column header "Phone"
    Then the "Vendors" sort indicator shall be column "Phone" ascending
    And the "Vendors" table row keys shall be "1,2,3,4"
    When the organizer clicks the "Vendors" column header "Amt Due"
    Then the "Vendors" sort indicator shall be column "Amt Due" ascending
    And the "Vendors" table row keys shall be "4,3,1,2"
    When the organizer clicks the "Vendors" column header "Amt Due"
    Then the "Vendors" sort indicator shall be column "Amt Due" descending
    And the "Vendors" table row keys shall be "1,2,4,3"

  Scenario: Shirts sorts shirt size columns numerically treating dashes as zero and sorts Amt Due numerically
    Given a valid show database with sample view records exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    And the organizer requests switching to tab index 5
    Then the "Shirts" sort indicator shall be column "Name" ascending
    And the "Shirts" table row keys shall be "2,3,4"
    When the organizer clicks the "Shirts" column header "M"
    Then the "Shirts" sort indicator shall be column "M" ascending
    And the "Shirts" table row keys shall be "3,2,4"
    When the organizer clicks the "Shirts" column header "M"
    Then the "Shirts" sort indicator shall be column "M" descending
    And the "Shirts" table row keys shall be "4,2,3"
    When the organizer clicks the "Shirts" column header "Amt Due"
    Then the "Shirts" sort indicator shall be column "Amt Due" ascending
    And the "Shirts" table row keys shall be "3,4,2"
    When the organizer clicks the "Shirts" column header "Amt Due"
    Then the "Shirts" sort indicator shall be column "Amt Due" descending
    And the "Shirts" table row keys shall be "2,4,3"
