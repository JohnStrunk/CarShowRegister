# Vision

Car Show Register is a standalone cross-platform desktop application written in
Rust with the Slint GUI framework. Its primary objective is one portable
single-file Windows executable (`.exe`). It also supports Linux and macOS. It
manages advance registrations for a car show.

## Product Summary

Car Show Register gives one car club organizer graphical forms to enter and
edit registrations. It tracks entrants, cars, and vendors.

- One **entrant** is a person who can register multiple **cars** for the car
  show.
- Each car receives a unique sequential car number that starts at 1.
- A **vendor** is a merchant who attends the car show and has a separate
  registration record.
- A **show database** is one local SQLite file that stores all records for one
  car show. The organizer can create, open, and save any show database.
- A **PDF report** is a printable PDF file that the organizer takes to the car
  show.

## Target Audience

The target audience is one car club organizer. On a Windows, Linux, or macOS
computer, this organizer manages advance registrations before the car show and
updates records during the car show.

## Why Build Car Show Register

Paper forms and informal spreadsheets cause common errors at a car show. They
cause duplicate car numbers and scattered records for entrants with multiple
cars. They also require manual formatting for printable lists.

Car Show Register replaces those tools with a standalone desktop application.
Its primary release target is one portable single-file Windows executable
(`.exe`). It also builds for Linux and macOS. It requires no installer, no
network connection, and no external runtime dependencies. It stores each car
show in one self-contained show database and creates printable PDF reports.

## Initial Scope

The initial scope covers four capabilities:

- Enter and edit registrations for entrants, cars, and vendors manually, before
  and during the car show.
- Assign each car a unique sequential car number that starts at 1.
- Create, open, and save one show database per car show.
- Create printable PDF reports to use at the car show.
