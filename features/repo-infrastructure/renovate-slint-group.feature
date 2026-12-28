@ears:ubiquitous
@component:repo-infrastructure
@interface:renovate
Feature: The Renovate configuration shall group Slint Cargo crate updates from the slint-ui/slint repository into a single pull request

  As a repository maintainer
  I want Renovate to group updates for all Slint Cargo crates from the slint-ui/slint repository
  So that interdependent Slint crates are upgraded together in one pull request

  Scenario: Slint Cargo crates are grouped by source repository
    Given the repository contains a Renovate configuration file
    When the Renovate configuration is evaluated
    Then a package rule shall match Slint Cargo crates by source URL
    And the Slint package rule shall specify a group name
