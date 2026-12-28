@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
@interface:sqlite-file
Feature: When a show database is opened or created, the desktop-ui shall populate the Configuration tab with all nine show unit prices formatted as whole dollars (or two decimal places when cents are non-zero) and display the read-only next car number

  As a car club organizer
  I want to see the current show prices and next car number immediately when opening a database
  So that I can verify and manage the show configuration accurately

  Scenario: Opening a database with configured prices populates the form
    Given a valid existing SQLite show database with custom configuration exists
    And the Car Show Register application is initialized
    When the organizer selects "Open..." and confirms that database file
    Then the Configuration form shall display all nine stored unit prices formatted as whole dollars or cents
    And the next car number shall be displayed read-only matching the database

  Scenario: Creating a new database populates zero prices and car number 1
    Given a target path for a new show database does not exist
    And the Car Show Register application is initialized
    When the organizer selects "New..." and confirms that target path
    Then the Configuration form shall display all nine prices as "0"
    And the next car number shall be displayed read-only as "1"
