/* UDF(C function, Excel id, shape, function help with units). */
UDF(balance_point, BALANCE_POINT, scalar3, "Returns the balance-point temperature from set point and gains. Result in the same temperature unit; gains in W and ua in W/degree.")
UDF(degree_day_energy, DEGREE_DAY_ENERGY, scalar3, "Estimates energy from degree days and a heat loss coefficient. Result in Wh for ua in W/K and kelvin days; efficiency dimensionless.")
UDF(ua_from_energy, UA_FROM_ENERGY, scalar3, "Returns the heat loss coefficient from metered energy and degree days. Result in W/K for Wh and kelvin days; efficiency dimensionless.")
UDF(hdd_mean, HDD_MEAN, scalar3, "Returns heating degree days by the daily mean method. Minimum, maximum and base in one temperature unit; result in temperature-days.")
