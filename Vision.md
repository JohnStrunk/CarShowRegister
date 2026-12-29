# Vision

Car Show Register is a standalone cross-platform desktop application written in
Rust with the Slint GUI framework. Its primary objective is one portable
single-file Windows executable (`.exe`). It also supports Linux and macOS. It
manages advance registrations for a car show.

## Product Summary

Car Show Register gives one car club organizer graphical forms to enter and
edit registrations. It tracks people and the items they register or purchase:
vehicles, vendor booths, and t-shirts.

- One **person** has one registration record that the organizer can update to
  add or remove items. A person can hold any mix of vehicles, vendor booths,
  and t-shirts (for example, both a vehicle and a vendor booth). When the
  organizer removes all items from a person, the application removes that
  person record.
- Each **vehicle** receives a unique sequential car registration number
  (`car_number`) that starts at 1. The application never reuses a car number
  for that show.
- A **vendor booth** records the quantity of booth spaces purchased, an
  optional company name, and a required description of products for sale or
  items demonstrated. One person can purchase multiple vendor booth records.
- A **t-shirt order** records a size (`S`, `M`, `L`, `XL`, `XXL`, or `XXXL`)
  and quantity, with at most one line per size per person.
- The organizer configures unit prices per show. These prices include separate
  vehicle registration fees for local club members and non-members, a fee per
  vendor booth space, and a price per t-shirt size. The application tracks
  dynamically calculated fees due and total fees paid for each person in
  dollars and cents.
- A **show database** is one local SQLite file that stores all records for one
  car show. The organizer can create, open, and save any show database.
- A **report** is a formatted, printable table that the organizer sends to
  the operating system native print dialog (including printer drivers such as
  Print to PDF).

## Target Audience

The target audience is one car club organizer. On a Windows, Linux, or macOS
computer, this organizer manages advance registrations before the car show and
updates records during the car show.

## Why Build Car Show Register

Paper forms and informal spreadsheets cause common errors at a car show. They
cause duplicate car numbers and scattered records for people with multiple
cars. They also require manual formatting for printable lists.

Car Show Register replaces those tools with a standalone desktop application.
Its primary release target is one portable single-file Windows executable
(`.exe`). It also builds for Linux and macOS. It requires no installer, no
network connection, and no external runtime dependencies. It stores each car
show in one self-contained show database and prints formatted reports through the native
print dialog.

## Initial Scope

The initial scope covers five capabilities:

- Enter and edit registrations for people, vehicles, vendor booths, and
  t-shirts manually, before and during the car show.
- Assign each vehicle a unique sequential car number that starts at 1. The
  application never reuses a car number for that show.
- Configure per-show unit prices. These include member and non-member vehicle
  fees, a fee per vendor booth space, and per-size t-shirt prices.
  Track dynamically calculated fees due and total fees paid per person.
- Create, open, and save one show database per car show.
- Print formatted reports through the operating system native print dialog
  for use at the car show.
