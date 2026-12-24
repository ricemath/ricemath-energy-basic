# Offline S3 test double: a linear form in independent unit sources.
# Given/When/Then of each scenario is in the comment above its test.
unc <- function(nominal, std_dev, id) {
  structure(list(nominal = nominal, terms = stats::setNames(std_dev, id), raw = std_dev), class = "uncertain")
}
nominal <- function(x) x$nominal
std_dev <- function(x) if (is.null(x$raw)) sqrt(sum(x$terms^2)) else x$raw
correlation <- function(x, y) NULL
combine <- function(a, b, sign) {
  ids <- union(names(a$terms), names(b$terms))
  t <- stats::setNames(numeric(length(ids)), ids)
  t[names(a$terms)] <- a$terms
  t[names(b$terms)] <- t[names(b$terms)] + sign * b$terms
  t
}
Ops.uncertain <- function(e1, e2) {
  num <- function(x) {
    if (inherits(x, "uncertain")) x else structure(list(nominal = x, terms = numeric(0)), class = "uncertain")
  }
  if (.Generic == "*") {
    k <- if (inherits(e1, "uncertain")) e2 else e1
    x <- if (inherits(e1, "uncertain")) e1 else e2
    return(structure(list(nominal = x$nominal * k, terms = x$terms * k), class = "uncertain"))
  }
  a <- num(e1)
  b <- num(e2)
  sign <- if (.Generic == "-") -1 else 1
  structure(list(nominal = a$nominal + sign * b$nominal, terms = combine(a, b, sign)), class = "uncertain")
}

registerS3method("Ops", "uncertain", Ops.uncertain)

reference <- function() {
  path <- "../../../tests/data/uncertain_reference.tsv"
  skip_if_not(file.exists(path), "reference file not found")
  utils::read.delim(path, comment.char = "#", header = FALSE, stringsAsFactors = FALSE)
}
numbers_of <- function(text) as.numeric(strsplit(text, ",")[[1]])

# Scenario Plain R calls: Given plain numbers, when called, then bits and errors are unchanged.
test_that("plain calls are unchanged", {
  expect_identical(hdd_mean(2, 12, 15.5), 8.5)
  expect_identical(hdd_mean(2L, 12L, 15L), hdd_mean(2, 12, 15))
  expect_error(hdd_mean(12, 2, 15.5), class = "energybasic_error")
  expect_error(hdd_mean("a", 2, 3), "t_min must be numeric")
  expect_error(hdd_mean(c(1, 2), 2, 3), "one number")
})

# Scenario Mixed R measurements: nominal bits equal the plain result, deviations match the file.
test_that("measurements match the reference file", {
  rows <- reference()
  bound <- rows[rows$V1 %in% c("balance_point", "degree_day_energy", "ua_from_energy"), ]
  expect_gt(nrow(bound), 0)
  for (i in seq_len(nrow(bound))) {
    v <- numbers_of(bound$V2[i])
    s <- numbers_of(bound$V3[i])
    f <- get(bound$V1[i])
    args <- lapply(seq_along(v), function(k) unc(v[k], s[k], paste0("k", k)))
    result <- do.call(f, args)
    expect_identical(nominal(result), do.call(f, as.list(v)))
    expect_equal(std_dev(result), as.numeric(bound$V5[i]), tolerance = 1e-9)
  }
  mixed <- hdd_mean(unc(2, 0.1, "a"), 12, unc(15.5, 0.2, "b"))
  expect_identical(nominal(mixed), hdd_mean(2, 12, 15.5))
  exact <- hdd_mean(unc(2, 0, "a"), unc(12, 0, "b"), unc(15.5, 0, "c"))
  expect_identical(std_dev(exact), 0)
})

# Scenario R correlation across calls: a shared input cancels in a difference.
test_that("a shared measurement cancels across calls", {
  base <- unc(15.5, 0.3, "shared")
  one <- hdd_mean(2, 12, base)
  two <- hdd_mean(2, 12, base)
  expect_identical(std_dev(one - two), 0)
  other <- hdd_mean(2, 12, unc(15.5, 0.3, "other"))
  expect_gt(std_dev(one - other), 0)
})

# Scenario Invalid R measurements: errors name std_dev or the input; batches are rejected.
test_that("invalid measurements are rejected", {
  for (bad in c(-1, Inf, NaN)) {
    problem <- expect_error(hdd_mean(2, 12, unc(15.5, bad, "b")), class = "energybasic_error")
    expect_identical(problem$field, "std_dev")
  }
  problem <- expect_error(hdd_mean(12, unc(2, 0.1, "a"), 15.5), class = "energybasic_error")
  expect_identical(problem$field, "t_max")
  expect_error(hdd_mean(list(unc(2, 0.1, "a"), unc(3, 0.1, "b")), 12, 15),
    class = "energybasic_type_error")
})

# Scenario R limit and corner warnings: a near_limit condition names the input; result is full.
test_that("near a seam warns with near_limit", {
  caught <- NULL
  value <- withCallingHandlers(
    hdd_mean(2, 12, unc(7, 0.5, "b")),
    near_limit = function(w) {
      caught <<- w
      invokeRestart("muffleWarning")
    }
  )
  expect_s3_class(caught, "near_limit")
  expect_identical(caught$input, "base")
  expect_gt(std_dev(value), 0)
})

# Scenario R change guardrails: the single precision variant runs.
test_that("single precision path works", {
  value <- hdd_mean_f32(2, 12, unc(15.5, 0.3, "b"))
  expect_equal(nominal(value), hdd_mean_f32(2, 12, 15.5))
})
