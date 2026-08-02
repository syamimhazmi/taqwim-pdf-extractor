Feature: Extract one month of prayer times from Taqwim PDF
  As a user of taqwim-pdf-extractor
  I want to extract a single month to Excel or CSV
  So that I can use Brunei prayer times offline

  Background:
    Given a valid Taqwim 2026 PDF is available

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
    And the filename reflects year and month

  Scenario: Invalid month is rejected
    When I run the extractor with month 0
    Then the tool fails with a clear error
    And no corrupt output file is left as success

  Scenario: Missing PDF is rejected
    When I run the extractor with a non-existent PDF path
    Then the tool fails with a clear error
