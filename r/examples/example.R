library(ricemath.energybasic)

# Heating degree days of one day, then of three days.
print(hdd_mean(2, 12, 15.5))
days <- matrix(c(2, 12, 5, 16, -1, 7), ncol = 2, byrow = TRUE)
print(degree_day_sum(days, 15.5, "heating", "mean"))

# The highest temperature cannot be below the lowest one.
problem <- tryCatch(hdd_mean(12, 2, 15.5), energybasic_error = function(e) e)
cat(conditionMessage(problem), "\n")
