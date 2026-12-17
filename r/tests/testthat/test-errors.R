# Given input the library rejects, when a function is called, then R gets an error and goes on.
test_that("rejected input is an energybasic_error with its field", {
  problem <- expect_error(hdd_mean(12, 2, 15.5), class = "energybasic_error")
  expect_identical(problem$kind, "invalid_input")
  expect_identical(problem$field, "t_max")
  expect_error(hdd_mean_f32(NaN, 2, 15.5), class = "energybasic_error")
  expect_error(hdd_mean(NA, 2, 15.5), class = "energybasic_error")
  expect_error(degree_day_sum(numeric(0), 15, 9, 0), class = "energybasic_error")
  expect_identical(hdd_mean(2, 12, 15.5), 8.5)
})

test_that("input of the wrong R type or shape is a plain error", {
  expect_error(hdd_mean("a", 2, 3), "t_min must be numeric")
  expect_error(hdd_mean(c(1, 2), 2, 3), "one number")
  expect_error(degree_day_sum(c(1, 2, 3), 15, 0, 0), "multiple of 2")
  expect_error(degree_day_sum(c(1, 2), 15, 0.5, 0), "whole number")
  expect_error(two_node_time_constants(list(c_air = 1)), "net needs")
  expect_error(two_node_step(c(c_air = 1, c_mass = 1, g_air_out = 1, g_air_mass = 1,
    g_mass_out = 1), 1, 0, 0, 0, 0), "state")
})

test_that("named kind and method equal their codes", {
  days <- matrix(c(2, 12, 5, 16), ncol = 2, byrow = TRUE)
  expect_identical(
    degree_day_sum(days, 15, "cooling", "single_sine"),
    degree_day_sum(days, 15, 1, 2)
  )
})
