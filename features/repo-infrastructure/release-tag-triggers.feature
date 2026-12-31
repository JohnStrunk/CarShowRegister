@ears:event-driven
@component:repo-infrastructure
@interface:github-actions
Feature: When a semantic version tag is pushed, the release workflow shall validate the tag against Cargo.toml and build release binaries

  As a repository maintainer
  I want pushes of semantic version tags to trigger strict validation and release builds
  So that every release matches the crate version and marks pre-release tags accurately

  Scenario: Release workflow triggers on semantic version tag pushes
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the release workflow configuration is inspected
    Then the release workflow shall trigger on semantic version tag pushes

  Scenario: Release workflow validates strict SemVer format and matches Cargo.toml version
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the release workflow configuration is inspected
    Then the release workflow shall validate the tag against strict SemVer and Cargo.toml

  Scenario: Release workflow marks hyphenated pre-release tags as pre-releases
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the release workflow configuration is inspected
    Then the release workflow shall flag hyphenated tags as pre-releases
