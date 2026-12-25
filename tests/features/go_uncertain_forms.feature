Feature: First half of the missing Go uncertainty forms

  Scenario: First half of the missing forms is exported
    Given the Go package in go/
    When the Go tests named TestFirstHalfValuesHavePlainBits run
    Then each first-half function has its U and Propagate forms

  Scenario: First-half forms agree with the reference data
    Given the rows of tests/data/uncertain_reference.tsv for the first-half functions
    When the Go test named TestUncertainReferenceReplay runs
    Then each value and variance agrees within the tolerance of the present Go tests

  Scenario: First-half values have the bits of the plain call
    Given the same inputs for a plain call and its new U form
    When the Go test named TestFirstHalfValuesHavePlainBits runs
    Then the value of the uncertain result has the same bits as the plain result

  Scenario: First-half correlated, seam and near-limit cases
    Given a correlated case, a seam case and a near-limit case
    When the Go tests named TestFirstHalfCorrelatedVariance and TestFirstHalfSeamAndNearLimit run
    Then the variance, the near_limit warning and the unavailable output agree with the Rust core

  Scenario: All remaining forms are exported
    Given the Go package in go/
    When the Go tests named TestRemainingValuesHavePlainBits run
    Then each remaining function has its U and Propagate forms

  Scenario: Remaining forms agree with the reference data
    Given the rows of tests/data/uncertain_reference.tsv for the remaining functions
    When the Go test named TestUncertainReferenceReplay runs
    Then each value and variance agrees within the tolerance of the present Go tests

  Scenario: Remaining values have the bits of the plain call
    Given the same inputs for a plain call and its new U form
    When the Go test named TestRemainingValuesHavePlainBits runs
    Then the value of the uncertain result has the same bits as the plain result

  Scenario: Remaining correlated, seam and near-limit cases
    Given a correlated case, a seam case and a near-limit case
    When the Go tests named TestRemainingCorrelatedVariance and TestRemainingSeamAndNearLimit run
    Then the variance, the near_limit warning and the unavailable output agree with the Rust core
