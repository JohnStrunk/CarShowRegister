@ears:event-driven
@component:repo-infrastructure
@interface:github-actions
Feature: When the CI workflow runs, the CI workflow shall test and build release binaries for Windows, Linux, and macOS and save each binary as a workflow artifact

  As a repository maintainer
  I want CI to run tests and build release binaries for Windows, Linux, and macOS
  So that every platform builds cleanly and each built binary is saved as a workflow artifact

  Scenario: Automated tests run on Windows, Linux, and macOS
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the CI workflow cross-platform build configuration is inspected
    Then the CI test job shall target windows-latest, ubuntu-latest, and macos-15-intel

  Scenario: Release binaries are built and uploaded as artifacts for Windows, Linux, and macOS
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the CI workflow cross-platform build configuration is inspected
    Then the CI build job shall target windows-latest, ubuntu-latest, and macos-15-intel
    And the CI build job shall compile and upload each platform binary as a workflow artifact
