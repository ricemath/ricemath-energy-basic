# Given the mpmath reference rows of tests/data, when each 5R1C and network function is called
# from R, then the values agree at the tolerance of the Rust tests; a bad input is an error.

reference_rows <- function(file) {
  lines <- readLines(file.path("..", "..", "..", "tests", "data", file))
  strsplit(lines[-1], "\t", fixed = TRUE)
}

numbers_of <- function(text) as.numeric(strsplit(text, ";", fixed = TRUE)[[1]])

close_to <- function(got, want, tol) {
  expect_true(all(abs(got - want) <= tol * pmax(abs(want), 1)))
}

fields <- function(values, names) stats::setNames(as.list(values), names)

test_that("5R1C functions agree with iso13790.tsv", {
  rows <- reference_rows("iso13790.tsv")
  expect_identical(length(rows), 62L)
  for (single in c(FALSE, TRUE)) {
    tol <- if (single) 1e-4 else 1e-12
    suffix <- if (single) "_f32" else ""
    get_fn <- function(name) get(paste0(name, suffix), envir = asNamespace("ricemath.energybasic"))
    for (row in rows) {
      want <- numbers_of(row[4])
      if (row[1] == "split") {
        a <- numbers_of(row[3])
        close_to(unname(do.call(get_fn("iso13790_gain_split"), as.list(a))), want, tol)
        next
      }
      b <- numbers_of(row[2])
      s <- numbers_of(row[3])
      building <- fields(b, c("h_ve", "h_is", "h_w", "h_ms", "h_em", "c_m"))
      input <- fields(s[3:7], c("t_sup", "t_ext", "phi_air", "phi_surface", "phi_mass"))
      if (row[1] == "demand") {
        got <- get_fn("iso13790_5r1c_demand_cn")(building, s[1], s[2], input, s[8])
        expect_true(abs(got - want) <= tol * (b[1] + b[2]) * 20)
      } else {
        name <- if (row[1] == "cn") "iso13790_5r1c_step_cn" else "iso13790_5r1c_step_exact"
        got <- get_fn(name)(building, s[1], s[2], input)
        expect_identical(names(got), c("mass_end", "mass_mean", "surface", "air"))
        close_to(unlist(got, use.names = FALSE), want, tol)
      }
    }
  }
})

test_that("network functions agree with rc_network.tsv", {
  rows <- reference_rows("rc_network.tsv")
  expect_identical(length(rows), 14L)
  for (single in c(FALSE, TRUE)) {
    tol <- if (single) 2e-3 else 1e-11
    suffix <- if (single) "_f32" else ""
    get_fn <- function(name) get(paste0(name, suffix), envir = asNamespace("ricemath.energybasic"))
    for (row in rows) {
      f <- strsplit(row[3], "|", fixed = TRUE)[[1]]
      capacitance <- numbers_of(f[1])
      n <- length(capacitance)
      g <- matrix(numbers_of(f[3]), nrow = n, byrow = TRUE)
      g_out <- numbers_of(f[2])
      heat <- numbers_of(f[4])
      t_out <- numbers_of(f[5])
      state <- numbers_of(f[6])
      dt <- numbers_of(f[7])
      got <- switch(row[1],
        exact = get_fn("rc_network_step_exact")(capacitance, g_out, g, dt, state, t_out, heat),
        cn = get_fn("rc_network_step_cn")(capacitance, g_out, g, dt, state, t_out, heat),
        steady = get_fn("rc_network_steady")(capacitance, g_out, g, t_out, heat),
        get_fn("rc_network_time_constants")(capacitance, g_out, g)
      )
      close_to(got, numbers_of(row[4]), tol)
    }
  }
})

test_that("bad input to the new functions is an error that R can catch", {
  building <- c(h_ve = 60, h_is = 1500, h_w = 25, h_ms = 1100, h_em = 90, c_m = 16.5e6)
  input <- c(t_sup = -5, t_ext = -5, phi_air = 200, phi_surface = 0, phi_mass = 0)
  problem <- expect_error(iso13790_5r1c_step_cn(building, -1, 18, input), class = "energybasic_error")
  expect_identical(problem$field, "dt")
  problem <- expect_error(iso13790_gain_split(1, 1, 1.5, 1, 2, 0, 9), class = "energybasic_error")
  expect_identical(problem$field, "air_fraction")
  expect_error(iso13790_5r1c_demand_cn(unname(building[-1]), 1, 18, input, 21), "building must have")
  g <- matrix(c(0, 5, 5, 0), 2)
  expect_error(rc_network_steady(c(1, 1), c(1, 1, 1), g, 0, c(0, 0)), "wrong length")
  expect_error(rc_network_time_constants(c(1, -1), c(1, 1), g), class = "energybasic_error")
})
