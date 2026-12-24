# Uncertain scalar inputs: the C propagate call, result building and conditions.
# An uncertain input is an S3 object of class "uncertain" with the accessors nominal(x) and
# std_dev(x), and optionally correlation(x, y). They are looked up from the calling
# environment, so the package needs no new Imports entry.

is_uncertain <- function(x) {
  is.object(x) && inherits(x, "uncertain")
}

accessor <- function(name, env) {
  get0(name, envir = env, mode = "function", inherits = TRUE)
}

binding_error <- function(class, message, ...) {
  stop(structure(
    class = c(class, "energybasic_binding_error", "error", "condition"),
    list(message = message, call = NULL, ...)
  ))
}

real_number <- function(x, what) {
  if (!is.numeric(x) || is.object(x) || length(x) != 1L) {
    binding_error("energybasic_type_error", paste0(what, " must be a real number"))
  }
  as.double(x)
}

# Return NULL when no argument is uncertain, so that the plain call goes on.
uncertain_call <- function(name, names, values, single, env) {
  for (i in seq_along(values)) {
    x <- values[[i]]
    if (is.list(x) && !is.object(x) && any(vapply(x, is_uncertain, logical(1)))) {
      binding_error("energybasic_type_error", paste0(
        names[i], ": uncertain batch elements are not accepted; call once per element"))
    }
  }
  flags <- vapply(values, is_uncertain, logical(1))
  if (!any(flags)) {
    return(NULL)
  }
  nominal <- accessor("nominal", env)
  deviation <- accessor("std_dev", env)
  if (is.null(nominal) || is.null(deviation)) {
    binding_error("energybasic_type_error", "uncertain inputs need the accessors nominal and std_dev")
  }
  n <- length(values)
  value <- numeric(n)
  sigma <- numeric(n)
  for (i in seq_len(n)) {
    if (flags[i]) {
      value[i] <- real_number(nominal(values[[i]]), paste0(names[i], ": nominal"))
      sigma[i] <- real_number(deviation(values[[i]]), paste0(names[i], ": std_dev"))
    } else {
      value[i] <- real_number(values[[i]], names[i])
    }
  }
  corr <- correlation_matrix(names, values, flags, env)
  result <- checked(.Call(R_propagate, name, value, sigma, corr, single))
  note <- as.integer(result[3])
  grad <- result[-(1:3)]
  position <- note %/% 256L
  if (note %% 256L == 2L) {
    reason <- if (position > 0L && position <= n) {
      paste0(name, ": no uncertainty is available near input ", names[position])
    } else {
      paste0(name, ": no uncertainty is available at a formula seam")
    }
    unavailable <- list(reason)
    names(unavailable) <- name
    binding_error("energybasic_unavailable", reason, unavailable = unavailable)
  }
  total <- NULL
  for (i in which(flags)) {
    term <- grad[i] * (values[[i]] - nominal(values[[i]]))
    total <- if (is.null(total)) term else total + term
  }
  out <- result[1] + total
  if (note %% 256L == 1L) {
    input <- if (position > 0L && position <= n) names[position] else NA_character_
    where <- if (is.na(input)) "a formula seam" else paste0("input ", input)
    warning(structure(
      class = c("near_limit", "warning", "condition"),
      list(message = paste0(name, ": ", where, " is near a limit; the result is valid"),
           call = NULL, input = input)
    ))
  }
  out
}

# Row-major matrix, or NULL when no pair of uncertain inputs has correlation information.
correlation_matrix <- function(names, values, flags, env) {
  n <- length(values)
  ask <- accessor("correlation", env)
  matrix <- diag(n)
  found <- FALSE
  for (i in seq_len(n - 1L)) {
    for (j in (i + 1L):n) {
      if (!(flags[i] && flags[j])) next
      r <- if (identical(values[[i]], values[[j]])) {
        1
      } else if (is.null(ask)) {
        NULL
      } else {
        ask(values[[i]], values[[j]])
      }
      if (is.null(r) || (length(r) == 1L && is.na(r))) next
      matrix[i, j] <- matrix[j, i] <- real_number(r, paste0(names[i], ", ", names[j], ": correlation"))
      found <- TRUE
    }
  }
  if (found) as.vector(t(matrix)) else NULL
}
