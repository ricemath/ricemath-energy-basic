library(ricemath.energybasic)

# Heating degree days of one day, then of three days.
print(hdd_mean(2, 12, 15.5))
days <- matrix(c(2, 12, 5, 16, -1, 7), ncol = 2, byrow = TRUE)
print(degree_day_sum(days, 15.5, "heating", "mean"))

# The highest temperature cannot be below the lowest one.
problem <- tryCatch(hdd_mean(12, 2, 15.5), energybasic_error = function(e) e)
cat(conditionMessage(problem), "\n")

# Two rooms in a network: steady node temperatures, then the gain split of the 5R1C model.
g <- matrix(c(0, 500, 500, 0), 2)
print(rc_network_steady(c(1e6, 1e7), c(100, 20), g, -5, c(900, 50)))
print(iso13790_gain_split(100, 0, 0.5, 1, 4, 0, 8))
