@ears:ubiquitous
@component:repo-infrastructure
@interface:cli
Feature: The Cargo configuration shall enforce a minimum publish age of 10 days for registry dependencies

  As a repository maintainer
  I want Cargo to wait 10 days before resolving newly published crates
  So that Cargo registry dependencies follow the same global minimum release age as Renovate

  Scenario: Cargo enforces a ten-day global minimum publish age and denies incompatible ages
    Given the repository contains a Cargo configuration file
    When the Cargo configuration is evaluated
    Then the Cargo global minimum publish age shall be "10 days"
    And the Cargo resolver incompatible publish age policy shall be "deny"
