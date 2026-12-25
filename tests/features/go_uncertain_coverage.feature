Feature: Coverage of the Go uncertainty forms

  Scenario: Every C uncertainty form has a Go form
    Given the C header in capi/include/ and the source in go/
    When the coverage check runs on the repository
    Then no function is missing

  Scenario: A removed form fails the check
    Given a temporary copy of the Go source with one uncertainty form removed
    When the coverage check runs on the copy
    Then the check fails and names the removed function

  Scenario: An entry without a real reason fails the check
    Given an entry in the reasoned list with an empty reason or the reason Not written yet
    When the reasoned list is checked
    Then the check fails and names the entry

  Scenario: The gate runs the coverage test
    Given the file tools/gate.sh
    When the gate text is read
    Then it runs the coverage test under set -e

  Scenario: The user page shows the uncertainty forms
    Given the user page docs/go.md
    When the page is read
    Then it names each function with an uncertainty form and shows a plain and an uncertain call
