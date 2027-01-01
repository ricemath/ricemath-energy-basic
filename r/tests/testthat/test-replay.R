# Given the results of the C library for the fixtures, when each row is called from R,
# then status, result bits and error field agree.

decode <- function(text) {
  if (!nzchar(text)) {
    return(numeric(0))
  }
  digits <- utf8ToInt(gsub(",", "", text, fixed = TRUE)) - 48L
  digits <- digits - 39L * (digits > 9L)
  bytes <- digits[c(TRUE, FALSE)] * 16L + digits[c(FALSE, TRUE)]
  readBin(as.raw(bytes), "double", n = length(bytes) / 8, size = 8, endian = "big")
}

bits <- function(values) {
  if (!length(values)) {
    return("")
  }
  hex <- matrix(as.character(writeBin(as.double(values), raw(), endian = "big")), nrow = 8)
  words <- paste0(
    hex[1, ], hex[2, ], hex[3, ], hex[4, ], hex[5, ], hex[6, ], hex[7, ], hex[8, ]
  )
  paste(words, collapse = ",")
}

# Name: count of leading scalars, then the widths of the length-prefixed lists, then the order.
shapes <- list(
  degree_days_hitchin_months = list(3, 2, c(4, 1, 2, 3)),
  ach_from_decay_series = list(1, c(1, 1), c(2, 3, 1)),
  degree_day_regression = list(2, c(1, 1), c(3, 4, 1, 2)),
  variable_base_fit = list(4, c(1, 1), c(5, 6, 1, 2, 3, 4)),
  neutral_level = list(4, 3, c(5, 1, 2, 3, 4)),
  stack_flows = list(4, c(3, 1), c(5, 1, 2, 3, 4, 6)),
  rc1_simulate = list(4, c(1, 1, 1), 1:7),
  rc1_heat_for_setpoints = list(4, c(1, 1, 1), 1:7),
  two_node_simulate = list(8, c(1, 1, 1, 2), 1:12),
  temperature_bins = list(2, c(1, 1), c(3, 1, 2, 4)),
  degree_days_from_bins = list(2, c(1, 1), c(3, 4, 1, 2)),
  bin_energy = list(3, c(1, 1), c(4, 5, 1, 2, 3))
)

take <- function(values, shape) {
  at <- shape[[1]]
  args <- as.list(values[seq_len(at)])
  for (width in shape[[2]]) {
    size <- values[at + 1] * width
    list_values <- values[at + 1 + seq_len(size)]
    at <- at + 1 + size
    args <- c(args, list(list_values))
  }
  stopifnot(at == length(values))
  args[shape[[3]]]
}

arguments <- function(name, values) {
  args <- if (is.null(shapes[[name]])) as.list(values) else take(values, shapes[[name]])
  if (startsWith(name, "two_node_")) {
    net <- stats::setNames(values[1:5], c("c_air", "c_mass", "g_air_out", "g_air_mass", "g_mass_out"))
    args <- args[-(1:5)]
    if (name %in% c("two_node_step", "two_node_simulate")) {
      args <- c(args[1], list(unlist(args[2:3])), args[-(1:3)])
    }
    if (name == "two_node_simulate") {
      args[[length(args)]] <- matrix(args[[length(args)]], ncol = 2, byrow = TRUE)
    }
    return(c(list(net), args))
  }
  if (name == "power_law_fit") {
    n <- values[1]
    return(list(values[2 + seq_len(n)], values[-seq_len(2 + n)]))
  }
  if (name %in% c("hdd_hourly", "cdd_hourly")) {
    return(list(values[-1], values[1]))
  }
  if (name == "degree_day_sum") {
    return(c(list(values[-(1:3)]), as.list(values[1:3])))
  }
  args
}

replay <- function(row) {
  fn <- get(paste0(row[3], if (row[2] == "f32") "_f32" else ""),
    envir = asNamespace("ricemath.energybasic"))
  args <- arguments(row[3], decode(row[5]))
  actual <- tryCatch(
    {
      result <- do.call(fn, args)
      if (row[3] == "stack_flows") {
        result <- c(result$inflow, result$flows)
      } else if (is.matrix(result)) {
        result <- t(result)
      }
      c("0", bits(unlist(result)), "-")
    },
    energybasic_error = function(e) {
      c(as.character(e$status), "-", if (is.na(e$field)) "-" else e$field)
    }
  )
  identical(actual, row[6:8])
}

test_that("every function agrees with the C library on the fixtures", {
  path <- Sys.getenv("RICEMATH_ENERGY_BASIC_RESULTS")
  expect_true(nzchar(path), info = "set RICEMATH_ENERGY_BASIC_RESULTS")
  lines <- readLines(path)
  rows <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  expect_identical(lines[length(lines)], paste("END", length(rows)))
  agree <- vapply(rows, replay, logical(1))
  expect_identical(utils::head(lines[which(!agree)], 5), character(0))
  seen <- unique(vapply(rows, function(r) paste0(r[3], if (r[2] == "f32") "_f32" else ""), ""))
  # The 5R1C, network and heating records are replayed from tests/data in test-reference.R.
  exports <- setdiff(getNamespaceExports("ricemath.energybasic"), "energybasic_version")
  exports <- setdiff(exports, c("heating_energy_year", "heating_energy_from_degree_days"))
  exports <- exports[!grepl("^(iso13790_|rc_network_)", exports)]
  expect_identical(sort(seen), sort(exports))
})
