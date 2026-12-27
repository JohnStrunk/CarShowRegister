@ears:event-driven
@component:desktop-ui
@interface:desktop-gui
@interface:filesystem
Feature: When the organizer selects the "Open..." button on the launch window, the desktop-ui shall open a native file-open dialog filtered to ".sqlite" files with an "All Files" fallback

  As a car club organizer
  I want a native file-open dialog filtered to SQLite files
  So that I can select an existing show database or browse all files

  Scenario: Open button requests native open dialog with SQLite and All Files filters
    Given the Car Show Register application is initialized
    When the organizer selects "Open..." and cancels the dialog
    Then the file dialog shall have been opened in "open" mode with ".sqlite" and "All Files" filters
