@ears:event-driven
@component:repo-infrastructure
@interface:github-actions
Feature: When the CI workflow runs, the CI workflow shall test and build release binaries for Windows and Linux and save each binary as a workflow artifact

  As a repository maintainer
  I want CI to run tests and build release binaries for Windows and Linux
  So that every active CI platform builds cleanly and each built binary is saved as a workflow artifact

  Scenario: Automated tests run on Windows and Linux
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the CI workflow cross-platform build configuration is inspected
    Then the CI test job shall target windows-latest and ubuntu-latest

  Scenario: Release binaries are built and uploaded as artifacts for Windows and Linux
    Given the repository contains YAML files and GitHub Actions workflow definitions
    When the CI workflow cross-platform build configuration is inspected
    Then the CI build job shall target windows-latest and ubuntu-latest
    And the CI build job shall compile and upload each platform binary as a workflow artifact
