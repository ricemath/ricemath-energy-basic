# Helpers of the generated functions.

checked <- function(value) {
  if (!is.list(value)) {
    return(value)
  }
  if (!nzchar(value$field)) {
    value$field <- NA_character_
  }
  stop(structure(
    class = c("energybasic_error", "error", "condition"),
    c(list(message = value$reason, call = NULL), value)
  ))
}

#' @export
conditionMessage.energybasic_error <- function(c) {
  paste0(c$kind, if (!is.na(c$field)) paste0(" (", c$field, ")"), ": ", c$reason)
}

code_of <- function(value, names) {
  if (!is.character(value)) {
    return(value)
  }
  match.arg(value, names) |> match(names) - 1L
}

records <- function(value, width, name) {
  if (is.matrix(value)) {
    if (ncol(value) != width) {
      stop(name, " must have ", width, " columns")
    }
    return(as.vector(t(value)))
  }
  if (length(value) %% width != 0) {
    stop("the length of ", name, " must be a multiple of ", width)
  }
  value
}

net_values <- function(net) {
  fields <- c("c_air", "c_mass", "g_air_out", "g_air_mass", "g_mass_out")
  if (!all(fields %in% names(net))) {
    stop("net needs the names ", paste(fields, collapse = ", "))
  }
  unlist(net[fields], use.names = FALSE)
}

energybasic_version <- function() {
  .Call(R_version)
}
