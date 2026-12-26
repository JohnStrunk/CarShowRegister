@ears:event-driven
@component:repo-infrastructure
@interface:github-actions
@interface:cli
Feature: When repository lint checks are executed, the CI workflow shall reject any repository-relative file pathname of 128 characters or longer

  As a repository contributor
  I want all repository-relative file pathnames to stay strictly under 128 characters
  So that the repository remains compatible with systems that do not support long filenames

  Scenario: CI workflow configures path length linting
    Given the repository working tree contains source files and documentation
    When the CI workflow executes the path length linter
    Then the CI workflow shall run the path length checker as a required lint job

  Scenario: Current repository files stay under 128 characters
    Given the repository working tree contains source files and documentation
    When the path length checker runs against the repository root
    Then the path length check shall succeed

  Scenario: Boundary pathname of 127 characters passes and .git is excluded
    When the path length checker runs on a temporary repository containing a 127-character pathname and a long .git file
    Then the path length check shall succeed

  Scenario Outline: Pathnames of 128 characters or longer fail with diagnostic details
    When the path length checker runs on a temporary repository containing a <length>-character pathname
    Then the path length check shall fail reporting length <length> and limit 127

    Examples:
      | length |
      | 128    |
      | 150    |
