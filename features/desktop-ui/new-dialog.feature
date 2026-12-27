@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
@interface:filesystem
Feature: When the organizer selects the "New..." button on the launch window, the desktop-ui shall open a native file-save dialog filtered to ".sqlite" files with an "All Files" fallback

  As a car club organizer
  I want a native file-save dialog filtered to SQLite files
  So that I can name and locate a new show database file

  Scenario: New button requests native save dialog with SQLite and All Files filters
    Given the Car Show Register application is initialized
    When the organizer selects "New..." and cancels the dialog
    Then the file dialog shall have been opened in "save" mode with ".sqlite" and "All Files" filters
