@ears:event-driven
@component:repo-infrastructure
@interface:github-actions
Feature: When release binaries finish building, the release workflow shall create a draft release with versioned binaries and checksums

  As a repository maintainer
  I want release builds attached to a draft GitHub Release with SHA-256 checksums
  So that I can review the draft and publish it manually with verifiable versioned binaries

  Scenario: Release build job builds all enabled platforms with platform, architecture, and tag suffixes
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the release workflow configuration is inspected
    Then the release build job shall build and upload versioned binaries for enabled platforms

  Scenario: Draft release job uses least-privilege permissions and creates a draft release with binaries and SHA-256 checksums
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the release workflow configuration is inspected
    Then the draft release job shall create a draft release with assets and SHA-256 checksums
