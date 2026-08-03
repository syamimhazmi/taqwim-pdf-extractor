Feature: Extract one month of prayer times from country PDFs
  As a user of taqwim-pdf-extractor
  I want to extract a single month to Excel or CSV
  So that I can use Brunei or Singapore prayer times offline

  Background:
    Given a valid prayer timetable PDF is available

  Scenario: Extract August to xlsx by default
    When I run the extractor for month 8 without specifying format
    Then the tool writes an xlsx file
    And the file contains one data row per day in that month
    And each row includes the expected prayer time columns

  Scenario: Extract to CSV when requested
    When I run the extractor for month 8 with format csv
    Then the tool writes a csv file
    And the csv has a header row and one row per day

  Scenario: Default output path under out/
    When I run the extractor for month 8 without --out
    Then the output is written under the project out/ directory
    And the filename reflects country, year and month

  Scenario: Invalid month is rejected
    When I run the extractor with month 0
    Then the tool fails with a clear error
    And no corrupt output file is left as success

  Scenario: Missing PDF is rejected
    When I run the extractor with a non-existent PDF path
    Then the tool fails with a clear error

  Scenario: Extract Singapore January with derived Imsak and Dhuha
    Given a valid Singapore Prayer Timetable 2026 PDF is available
    When I run the extractor for Singapore month 1 as csv
    Then the tool writes a csv with 31 data rows
    And Imsak is 10 minutes before Subuh
    And Dhuha is 18 minutes after Syuruk
    And Hijri dates match the Brunei Taqwim 2026 map for the same Gregorian day

  Scenario: Auto-detect Singapore default output path
    Given a valid Singapore Prayer Timetable 2026 PDF is available
    When I run the extractor for month 1 without --country or --out
    Then the output is written as out/singapore_2026_01.csv (or xlsx)

  Scenario: Generate zsh completion without PDF or month
    When I run the extractor with --generate-completion zsh
    Then the tool exits successfully
    And stdout contains a non-empty completion script for taqwim-pdf-extractor
    And the script mentions --pdf and --month

  Scenario: Generate completion rejects unknown shell
    When I run the extractor with --generate-completion not-a-shell
    Then the tool fails with a clear error

  Scenario: Extract still requires pdf and month when not generating completion
    When I run the extractor with no arguments
    Then the tool fails with a clear error about required arguments
