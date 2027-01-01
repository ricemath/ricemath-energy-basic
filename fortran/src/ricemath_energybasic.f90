! Fortran binding of the ricemath-energy-basic C library (capi/include/ricemath_energybasic.h).
! Every routine ends with status: 0 is success, any other value is an error code.
! Use error_kind and error_kind_name to read it.
module ricemath_energybasic
  use, intrinsic :: iso_c_binding
  implicit none
  private
  type, bind(c), public :: heating_degree_days
    real(c_double) :: heat_kwh
    real(c_double) :: energy_kwh
  end type heating_degree_days
  type, bind(c), public :: heating_year
    real(c_double) :: base_temperature
    real(c_double) :: degree_days(12)
    real(c_double) :: degree_days_year
    real(c_double) :: energy_kwh_months(12)
    real(c_double) :: energy_kwh_year
    real(c_double) :: heat_kwh_year
    real(c_double) :: mean_power_w
  end type heating_year
  public :: heating_energy_from_degree_days
  public :: heating_energy_year
  public :: error_kind, error_kind_name, version
  integer, parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_NO_VALUE = 2
  integer, parameter, public :: RM_NULL_POINTER = 3, RM_PANIC = 4, RM_UNKNOWN_ERROR = 5
  integer, parameter, public :: RM_KIND_HEATING = 0, RM_KIND_COOLING = 1
  integer, parameter, public :: RM_METHOD_MEAN = 0, RM_METHOD_MET_OFFICE = 1
  integer, parameter, public :: RM_METHOD_SINGLE_SINE = 2
  type, bind(c), public :: error_detail
    integer(c_int32_t) :: code
    real(c_double) :: expected_value
    real(c_double) :: found_value
  end type error_detail
  type, bind(c), public :: two_node
    real(c_double) :: c_air
    real(c_double) :: c_mass
    real(c_double) :: g_air_out
    real(c_double) :: g_air_mass
    real(c_double) :: g_mass_out
  end type two_node
  type, bind(c), public :: two_node_f32
    real(c_float) :: c_air
    real(c_float) :: c_mass
    real(c_float) :: g_air_out
    real(c_float) :: g_air_mass
    real(c_float) :: g_mass_out
  end type two_node_f32
  type, bind(c), public :: fit_result
    real(c_double) :: c
    real(c_double) :: n
    real(c_double) :: r_squared
  end type fit_result
  type, bind(c), public :: fit_result_f32
    real(c_float) :: c
    real(c_float) :: n
    real(c_float) :: r_squared
  end type fit_result_f32
  type, bind(c), public :: five_r_one_c
    real(c_double) :: h_ve
    real(c_double) :: h_is
    real(c_double) :: h_w
    real(c_double) :: h_ms
    real(c_double) :: h_em
    real(c_double) :: c_m
  end type five_r_one_c
  type, bind(c), public :: five_r_one_c_f32
    real(c_float) :: h_ve
    real(c_float) :: h_is
    real(c_float) :: h_w
    real(c_float) :: h_ms
    real(c_float) :: h_em
    real(c_float) :: c_m
  end type five_r_one_c_f32
  type, bind(c), public :: five_r_one_c_input
    real(c_double) :: t_sup
    real(c_double) :: t_ext
    real(c_double) :: phi_air
    real(c_double) :: phi_surface
    real(c_double) :: phi_mass
  end type five_r_one_c_input
  type, bind(c), public :: five_r_one_c_input_f32
    real(c_float) :: t_sup
    real(c_float) :: t_ext
    real(c_float) :: phi_air
    real(c_float) :: phi_surface
    real(c_float) :: phi_mass
  end type five_r_one_c_input_f32
  type, bind(c), public :: five_r_one_c_state
    real(c_double) :: mass_end
    real(c_double) :: mass_mean
    real(c_double) :: surface
    real(c_double) :: air
  end type five_r_one_c_state
  type, bind(c), public :: five_r_one_c_state_f32
    real(c_float) :: mass_end
    real(c_float) :: mass_mean
    real(c_float) :: surface
    real(c_float) :: air
  end type five_r_one_c_state_f32
  public :: degree_day_regression, degree_day_regression_f32, variable_base_fit, variable_base_fit_f32
  public :: ach_from_decay_series, ach_from_decay_series_f32, degree_days_hitchin_months, degree_days_hitchin_months_f32
  public :: two_node_steady, two_node_steady_f32, two_node_time_constants, two_node_time_constants_f32
  public :: two_node_step, two_node_step_f32, power_law_fit, power_law_fit_f32
  public :: hdd_hourly, hdd_hourly_f32, cdd_hourly, cdd_hourly_f32
  public :: degree_day_sum, degree_day_sum_f32, hdd_mean, hdd_mean_f32
  public :: cdd_mean, cdd_mean_f32, hdd_met_office, hdd_met_office_f32
  public :: cdd_met_office, cdd_met_office_f32, hdd_single_sine, hdd_single_sine_f32
  public :: cdd_single_sine, cdd_single_sine_f32, hdd_double_sine, hdd_double_sine_f32
  public :: cdd_double_sine, cdd_double_sine_f32, cdd_single_sine_horizontal, cdd_single_sine_horizontal_f32
  public :: cdd_single_sine_vertical, cdd_single_sine_vertical_f32, cdd_double_sine_horizontal, cdd_double_sine_horizontal_f32
  public :: cdd_double_sine_vertical, cdd_double_sine_vertical_f32, hdd_monthly_erbs, hdd_monthly_erbs_f32
  public :: cdd_monthly_erbs, cdd_monthly_erbs_f32, balance_point, balance_point_f32
  public :: degree_day_energy, degree_day_energy_f32, ua_from_energy, ua_from_energy_f32
  public :: rc1_time_constant, rc1_time_constant_f32, rc1_steady, rc1_steady_f32
  public :: rc1_step, rc1_step_f32, rc1_heat_for_setpoint, rc1_heat_for_setpoint_f32
  public :: sherman_grimsrud_flow, sherman_grimsrud_flow_f32, enhanced_flow, enhanced_flow_f32
  public :: air_changes_per_hour, air_changes_per_hour_f32, stack_pressure, stack_pressure_f32
  public :: wind_pressure, wind_pressure_f32, power_law_flow, power_law_flow_f32
  public :: leakage_area, leakage_area_f32, superpose_flows, superpose_flows_f32
  public :: hdd_single_triangle, hdd_single_triangle_f32, hdd_double_triangle, hdd_double_triangle_f32
  public :: cdd_single_triangle, cdd_single_triangle_f32, cdd_double_triangle, cdd_double_triangle_f32
  public :: ach_from_decay, ach_from_decay_f32, ach_from_constant_injection, ach_from_constant_injection_f32
  public :: hdd_monthly_hitchin, hdd_monthly_hitchin_f32, cdd_monthly_hitchin, cdd_monthly_hitchin_f32
  public :: iso13790_5r1c_step_cn, iso13790_5r1c_step_cn_f32, iso13790_5r1c_step_exact, iso13790_5r1c_step_exact_f32
  public :: iso13790_5r1c_demand_cn, iso13790_5r1c_demand_cn_f32, iso13790_gain_split, iso13790_gain_split_f32
  public :: rc_network_steady, rc_network_steady_f32, rc_network_time_constants, rc_network_time_constants_f32
  public :: rc_network_step_exact, rc_network_step_exact_f32, rc_network_step_cn, rc_network_step_cn_f32
  public :: wind_speed_power_law, wind_speed_power_law_f32, wind_speed_log_law, wind_speed_log_law_f32
  public :: wind_speed_site, wind_speed_site_f32, wind_pressure_at_height, wind_pressure_at_height_f32
  public :: neutral_level, neutral_level_f32, degree_days_from_bins, degree_days_from_bins_f32
  public :: bin_energy, bin_energy_f32, rc1_simulate, rc1_simulate_f32
  public :: rc1_heat_for_setpoints, rc1_heat_for_setpoints_f32, temperature_bins, temperature_bins_f32
  public :: stack_flows, stack_flows_f32, two_node_simulate, two_node_simulate_f32
  interface
    function c_error_kind_name(code) bind(c, name="rm_energybasic_error_kind_name") result(p)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function c_error_kind_name
    function c_error_kind(code) bind(c, name="rm_energybasic_error_kind") result(k)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: k
    end function c_error_kind
    function c_heating_energy_from_degree_days( &
        degree_days_year, &
        ua, &
        efficiency, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_heating_energy_from_degree_days") result(status)
      import :: c_double, c_int32_t, c_size_t, c_ptr, heating_degree_days
      real(c_double), value :: degree_days_year
      real(c_double), value :: ua
      real(c_double), value :: efficiency
      type(heating_degree_days), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_heating_energy_from_degree_days
    function c_heating_energy_year( &
        mean_temperatures, &
        mean_temperatures_len, &
        daily_sigmas, &
        daily_sigmas_len, &
        leap_year, &
        t_set, &
        gains, &
        ua, &
        efficiency, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_heating_energy_year") result(status)
      import :: c_double, c_int32_t, c_size_t, c_ptr, heating_year
      real(c_double), intent(in) :: mean_temperatures(*)
      integer(c_size_t), value :: mean_temperatures_len
      real(c_double), intent(in) :: daily_sigmas(*)
      integer(c_size_t), value :: daily_sigmas_len
      integer(c_int32_t), value :: leap_year
      real(c_double), value :: t_set
      real(c_double), value :: gains
      real(c_double), value :: ua
      real(c_double), value :: efficiency
      type(heating_year), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_heating_energy_year
    function c_version() bind(c, name="rm_energybasic_version") result(p)
      import :: c_ptr
      type(c_ptr) :: p
    end function c_version
    function c_strlen(p) bind(c, name="strlen") result(n)
      import :: c_ptr, c_size_t
      type(c_ptr), value :: p
      integer(c_size_t) :: n
    end function c_strlen
    function c_degree_day_regression(t_mean, &
        t_mean_len, &
        energy, &
        energy_len, &
        base, &
        kind, &
        intercept, &
        slope, &
        r_squared, &
        detail) &
        bind(c, name="rm_energybasic_degree_day_regression") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: t_mean(*)
      integer(c_size_t), value :: t_mean_len
      real(c_double), intent(in) :: energy(*)
      integer(c_size_t), value :: energy_len
      real(c_double), value :: base
      integer(c_int32_t), value :: kind
      real(c_double), intent(out) :: intercept
      real(c_double), intent(out) :: slope
      real(c_double), intent(out) :: r_squared
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_day_regression
    function c_degree_day_regression_f32(t_mean, &
        t_mean_len, &
        energy, &
        energy_len, &
        base, &
        kind, &
        intercept, &
        slope, &
        r_squared, &
        detail) &
        bind(c, name="rm_energybasic_degree_day_regression_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: t_mean(*)
      integer(c_size_t), value :: t_mean_len
      real(c_float), intent(in) :: energy(*)
      integer(c_size_t), value :: energy_len
      real(c_float), value :: base
      integer(c_int32_t), value :: kind
      real(c_float), intent(out) :: intercept
      real(c_float), intent(out) :: slope
      real(c_float), intent(out) :: r_squared
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_day_regression_f32
    function c_variable_base_fit(t_mean, &
        t_mean_len, &
        energy, &
        energy_len, &
        kind, &
        base_lo, &
        base_hi, &
        steps, &
        base_out, &
        intercept, &
        slope, &
        r_squared, &
        detail) &
        bind(c, name="rm_energybasic_variable_base_fit") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: t_mean(*)
      integer(c_size_t), value :: t_mean_len
      real(c_double), intent(in) :: energy(*)
      integer(c_size_t), value :: energy_len
      integer(c_int32_t), value :: kind
      real(c_double), value :: base_lo
      real(c_double), value :: base_hi
      integer(c_size_t), value :: steps
      real(c_double), intent(out) :: base_out
      real(c_double), intent(out) :: intercept
      real(c_double), intent(out) :: slope
      real(c_double), intent(out) :: r_squared
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_variable_base_fit
    function c_variable_base_fit_f32(t_mean, &
        t_mean_len, &
        energy, &
        energy_len, &
        kind, &
        base_lo, &
        base_hi, &
        steps, &
        base_out, &
        intercept, &
        slope, &
        r_squared, &
        detail) &
        bind(c, name="rm_energybasic_variable_base_fit_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: t_mean(*)
      integer(c_size_t), value :: t_mean_len
      real(c_float), intent(in) :: energy(*)
      integer(c_size_t), value :: energy_len
      integer(c_int32_t), value :: kind
      real(c_float), value :: base_lo
      real(c_float), value :: base_hi
      integer(c_size_t), value :: steps
      real(c_float), intent(out) :: base_out
      real(c_float), intent(out) :: intercept
      real(c_float), intent(out) :: slope
      real(c_float), intent(out) :: r_squared
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_variable_base_fit_f32
    function c_ach_from_decay_series(times, &
        times_len, &
        conc, &
        conc_len, &
        c_out, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_ach_from_decay_series") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: times(*)
      integer(c_size_t), value :: times_len
      real(c_double), intent(in) :: conc(*)
      integer(c_size_t), value :: conc_len
      real(c_double), value :: c_out
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_ach_from_decay_series
    function c_ach_from_decay_series_f32(times, &
        times_len, &
        conc, &
        conc_len, &
        c_out, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_ach_from_decay_series_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: times(*)
      integer(c_size_t), value :: times_len
      real(c_float), intent(in) :: conc(*)
      integer(c_size_t), value :: conc_len
      real(c_float), value :: c_out
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_ach_from_decay_series_f32
    function c_degree_days_hitchin_months(months, &
        n, &
        base, &
        k, &
        kind, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_degree_days_hitchin_months") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: months(*)
      integer(c_size_t), value :: n
      real(c_double), value :: base
      real(c_double), value :: k
      integer(c_int32_t), value :: kind
      real(c_double), intent(out) :: out(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_days_hitchin_months
    function c_degree_days_hitchin_months_f32(months, &
        n, &
        base, &
        k, &
        kind, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_degree_days_hitchin_months_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: months(*)
      integer(c_size_t), value :: n
      real(c_float), value :: base
      real(c_float), value :: k
      integer(c_int32_t), value :: kind
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_days_hitchin_months_f32
    function c_two_node_steady(net, &
        t_out, &
        q_air, &
        q_mass, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_two_node_steady") result(status)
      import :: c_double, c_int32_t, c_ptr, two_node
      type(two_node), intent(in) :: net
      real(c_double), value :: t_out
      real(c_double), value :: q_air
      real(c_double), value :: q_mass
      real(c_double), intent(out) :: out(2)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_two_node_steady
    function c_two_node_steady_f32(net, &
        t_out, &
        q_air, &
        q_mass, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_two_node_steady_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, two_node_f32
      type(two_node_f32), intent(in) :: net
      real(c_float), value :: t_out
      real(c_float), value :: q_air
      real(c_float), value :: q_mass
      real(c_float), intent(out) :: out(2)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_two_node_steady_f32
    function c_two_node_time_constants(net, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_two_node_time_constants") result(status)
      import :: c_double, c_int32_t, c_ptr, two_node
      type(two_node), intent(in) :: net
      real(c_double), intent(out) :: out(2)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_two_node_time_constants
    function c_two_node_time_constants_f32(net, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_two_node_time_constants_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, two_node_f32
      type(two_node_f32), intent(in) :: net
      real(c_float), intent(out) :: out(2)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_two_node_time_constants_f32
    function c_two_node_step(net, &
        dt, &
        state, &
        t_out, &
        q_air, &
        q_mass, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_two_node_step") result(status)
      import :: c_double, c_int32_t, c_ptr, two_node
      type(two_node), intent(in) :: net
      real(c_double), value :: dt
      real(c_double), intent(in) :: state(2)
      real(c_double), value :: t_out
      real(c_double), value :: q_air
      real(c_double), value :: q_mass
      real(c_double), intent(out) :: out(2)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_two_node_step
    function c_two_node_step_f32(net, &
        dt, &
        state, &
        t_out, &
        q_air, &
        q_mass, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_two_node_step_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, two_node_f32
      type(two_node_f32), intent(in) :: net
      real(c_float), value :: dt
      real(c_float), intent(in) :: state(2)
      real(c_float), value :: t_out
      real(c_float), value :: q_air
      real(c_float), value :: q_mass
      real(c_float), intent(out) :: out(2)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_two_node_step_f32
    function c_power_law_fit(dp, &
        dp_len, &
        q, &
        q_len, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_power_law_fit") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t, fit_result
      real(c_double), intent(in) :: dp(*)
      integer(c_size_t), value :: dp_len
      real(c_double), intent(in) :: q(*)
      integer(c_size_t), value :: q_len
      type(fit_result), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_power_law_fit
    function c_power_law_fit_f32(dp, &
        dp_len, &
        q, &
        q_len, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_power_law_fit_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t, fit_result_f32
      real(c_float), intent(in) :: dp(*)
      integer(c_size_t), value :: dp_len
      real(c_float), intent(in) :: q(*)
      integer(c_size_t), value :: q_len
      type(fit_result_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_power_law_fit_f32
    function c_hdd_hourly(temps, &
        n, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_hourly") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: temps(*)
      integer(c_size_t), value :: n
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_hourly
    function c_hdd_hourly_f32(temps, &
        n, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_hourly_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: temps(*)
      integer(c_size_t), value :: n
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_hourly_f32
    function c_cdd_hourly(temps, &
        n, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_hourly") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: temps(*)
      integer(c_size_t), value :: n
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_hourly
    function c_cdd_hourly_f32(temps, &
        n, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_hourly_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: temps(*)
      integer(c_size_t), value :: n
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_hourly_f32
    function c_degree_day_sum(days, &
        n, &
        base, &
        kind, &
        method, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_degree_day_sum") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: days(*)
      integer(c_size_t), value :: n
      real(c_double), value :: base
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: method
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_day_sum
    function c_degree_day_sum_f32(days, &
        n, &
        base, &
        kind, &
        method, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_degree_day_sum_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: days(*)
      integer(c_size_t), value :: n
      real(c_float), value :: base
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: method
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_day_sum_f32
    function c_hdd_mean(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_mean") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_mean
    function c_hdd_mean_f32(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_mean_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_mean_f32
    function c_cdd_mean(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_mean") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_mean
    function c_cdd_mean_f32(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_mean_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_mean_f32
    function c_hdd_met_office(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_met_office") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_met_office
    function c_hdd_met_office_f32(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_met_office_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_met_office_f32
    function c_cdd_met_office(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_met_office") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_met_office
    function c_cdd_met_office_f32(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_met_office_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_met_office_f32
    function c_hdd_single_sine(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_single_sine") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_single_sine
    function c_hdd_single_sine_f32(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_single_sine_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_single_sine_f32
    function c_cdd_single_sine(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_single_sine") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_single_sine
    function c_cdd_single_sine_f32(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_single_sine_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_single_sine_f32
    function c_hdd_double_sine(t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_double_sine") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: t_min_next
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_double_sine
    function c_hdd_double_sine_f32(t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_double_sine_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: t_min_next
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_double_sine_f32
    function c_cdd_double_sine(t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_double_sine") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: t_min_next
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_double_sine
    function c_cdd_double_sine_f32(t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_double_sine_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: t_min_next
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_double_sine_f32
    function c_cdd_single_sine_horizontal(t_min, &
        t_max, &
        base, &
        upper, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_single_sine_horizontal") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), value :: upper
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_single_sine_horizontal
    function c_cdd_single_sine_horizontal_f32(t_min, &
        t_max, &
        base, &
        upper, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_single_sine_horizontal_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), value :: upper
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_single_sine_horizontal_f32
    function c_cdd_single_sine_vertical(t_min, &
        t_max, &
        base, &
        upper, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_single_sine_vertical") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), value :: upper
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_single_sine_vertical
    function c_cdd_single_sine_vertical_f32(t_min, &
        t_max, &
        base, &
        upper, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_single_sine_vertical_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), value :: upper
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_single_sine_vertical_f32
    function c_cdd_double_sine_horizontal(t_min, &
        t_max, &
        t_min_next, &
        base, &
        upper, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_double_sine_horizontal") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: t_min_next
      real(c_double), value :: base
      real(c_double), value :: upper
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_double_sine_horizontal
    function c_cdd_double_sine_horizontal_f32(t_min, &
        t_max, &
        t_min_next, &
        base, &
        upper, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_double_sine_horizontal_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: t_min_next
      real(c_float), value :: base
      real(c_float), value :: upper
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_double_sine_horizontal_f32
    function c_cdd_double_sine_vertical(t_min, &
        t_max, &
        t_min_next, &
        base, &
        upper, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_double_sine_vertical") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: t_min_next
      real(c_double), value :: base
      real(c_double), value :: upper
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_double_sine_vertical
    function c_cdd_double_sine_vertical_f32(t_min, &
        t_max, &
        t_min_next, &
        base, &
        upper, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_double_sine_vertical_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: t_min_next
      real(c_float), value :: base
      real(c_float), value :: upper
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_double_sine_vertical_f32
    function c_hdd_monthly_erbs(t_mean, &
        sigma, &
        base, &
        days, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_monthly_erbs") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_mean
      real(c_double), value :: sigma
      real(c_double), value :: base
      real(c_double), value :: days
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_monthly_erbs
    function c_hdd_monthly_erbs_f32(t_mean, &
        sigma, &
        base, &
        days, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_monthly_erbs_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_mean
      real(c_float), value :: sigma
      real(c_float), value :: base
      real(c_float), value :: days
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_monthly_erbs_f32
    function c_cdd_monthly_erbs(t_mean, &
        sigma, &
        base, &
        days, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_monthly_erbs") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_mean
      real(c_double), value :: sigma
      real(c_double), value :: base
      real(c_double), value :: days
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_monthly_erbs
    function c_cdd_monthly_erbs_f32(t_mean, &
        sigma, &
        base, &
        days, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_monthly_erbs_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_mean
      real(c_float), value :: sigma
      real(c_float), value :: base
      real(c_float), value :: days
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_monthly_erbs_f32
    function c_balance_point(t_set, &
        gains, &
        ua, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_balance_point") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_set
      real(c_double), value :: gains
      real(c_double), value :: ua
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_balance_point
    function c_balance_point_f32(t_set, &
        gains, &
        ua, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_balance_point_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_set
      real(c_float), value :: gains
      real(c_float), value :: ua
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_balance_point_f32
    function c_degree_day_energy(ua, &
        degree_days, &
        efficiency, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_degree_day_energy") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: ua
      real(c_double), value :: degree_days
      real(c_double), value :: efficiency
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_day_energy
    function c_degree_day_energy_f32(ua, &
        degree_days, &
        efficiency, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_degree_day_energy_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: ua
      real(c_float), value :: degree_days
      real(c_float), value :: efficiency
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_day_energy_f32
    function c_ua_from_energy(energy, &
        degree_days, &
        efficiency, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_ua_from_energy") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: energy
      real(c_double), value :: degree_days
      real(c_double), value :: efficiency
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_ua_from_energy
    function c_ua_from_energy_f32(energy, &
        degree_days, &
        efficiency, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_ua_from_energy_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: energy
      real(c_float), value :: degree_days
      real(c_float), value :: efficiency
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_ua_from_energy_f32
    function c_rc1_time_constant(r, &
        c, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc1_time_constant") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: r
      real(c_double), value :: c
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_time_constant
    function c_rc1_time_constant_f32(r, &
        c, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc1_time_constant_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: r
      real(c_float), value :: c
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_time_constant_f32
    function c_rc1_steady(r, &
        t_out, &
        q, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc1_steady") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: r
      real(c_double), value :: t_out
      real(c_double), value :: q
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_steady
    function c_rc1_steady_f32(r, &
        t_out, &
        q, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc1_steady_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: r
      real(c_float), value :: t_out
      real(c_float), value :: q
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_steady_f32
    function c_rc1_step(r, &
        c, &
        dt, &
        t0, &
        t_out, &
        q, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc1_step") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: r
      real(c_double), value :: c
      real(c_double), value :: dt
      real(c_double), value :: t0
      real(c_double), value :: t_out
      real(c_double), value :: q
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_step
    function c_rc1_step_f32(r, &
        c, &
        dt, &
        t0, &
        t_out, &
        q, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc1_step_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: r
      real(c_float), value :: c
      real(c_float), value :: dt
      real(c_float), value :: t0
      real(c_float), value :: t_out
      real(c_float), value :: q
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_step_f32
    function c_rc1_heat_for_setpoint(r, &
        c, &
        dt, &
        t0, &
        t_out, &
        t_set, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc1_heat_for_setpoint") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: r
      real(c_double), value :: c
      real(c_double), value :: dt
      real(c_double), value :: t0
      real(c_double), value :: t_out
      real(c_double), value :: t_set
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_heat_for_setpoint
    function c_rc1_heat_for_setpoint_f32(r, &
        c, &
        dt, &
        t0, &
        t_out, &
        t_set, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc1_heat_for_setpoint_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: r
      real(c_float), value :: c
      real(c_float), value :: dt
      real(c_float), value :: t0
      real(c_float), value :: t_out
      real(c_float), value :: t_set
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_heat_for_setpoint_f32
    function c_sherman_grimsrud_flow(ela, &
        dt, &
        wind, &
        c_stack, &
        c_wind, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_sherman_grimsrud_flow") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: ela
      real(c_double), value :: dt
      real(c_double), value :: wind
      real(c_double), value :: c_stack
      real(c_double), value :: c_wind
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_sherman_grimsrud_flow
    function c_sherman_grimsrud_flow_f32(ela, &
        dt, &
        wind, &
        c_stack, &
        c_wind, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_sherman_grimsrud_flow_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: ela
      real(c_float), value :: dt
      real(c_float), value :: wind
      real(c_float), value :: c_stack
      real(c_float), value :: c_wind
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_sherman_grimsrud_flow_f32
    function c_enhanced_flow(c, &
        n, &
        dt, &
        wind, &
        c_stack, &
        c_wind, &
        shelter, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_enhanced_flow") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: c
      real(c_double), value :: n
      real(c_double), value :: dt
      real(c_double), value :: wind
      real(c_double), value :: c_stack
      real(c_double), value :: c_wind
      real(c_double), value :: shelter
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_enhanced_flow
    function c_enhanced_flow_f32(c, &
        n, &
        dt, &
        wind, &
        c_stack, &
        c_wind, &
        shelter, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_enhanced_flow_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: c
      real(c_float), value :: n
      real(c_float), value :: dt
      real(c_float), value :: wind
      real(c_float), value :: c_stack
      real(c_float), value :: c_wind
      real(c_float), value :: shelter
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_enhanced_flow_f32
    function c_air_changes_per_hour(flow, &
        volume, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_air_changes_per_hour") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: flow
      real(c_double), value :: volume
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_air_changes_per_hour
    function c_air_changes_per_hour_f32(flow, &
        volume, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_air_changes_per_hour_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: flow
      real(c_float), value :: volume
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_air_changes_per_hour_f32
    function c_stack_pressure(rho_out, &
        g, &
        height, &
        t_in, &
        t_out, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_stack_pressure") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: rho_out
      real(c_double), value :: g
      real(c_double), value :: height
      real(c_double), value :: t_in
      real(c_double), value :: t_out
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_stack_pressure
    function c_stack_pressure_f32(rho_out, &
        g, &
        height, &
        t_in, &
        t_out, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_stack_pressure_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: rho_out
      real(c_float), value :: g
      real(c_float), value :: height
      real(c_float), value :: t_in
      real(c_float), value :: t_out
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_stack_pressure_f32
    function c_wind_pressure(rho, &
        cp, &
        speed, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_pressure") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: rho
      real(c_double), value :: cp
      real(c_double), value :: speed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_pressure
    function c_wind_pressure_f32(rho, &
        cp, &
        speed, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_pressure_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: rho
      real(c_float), value :: cp
      real(c_float), value :: speed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_pressure_f32
    function c_power_law_flow(c, &
        n, &
        dp, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_power_law_flow") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: c
      real(c_double), value :: n
      real(c_double), value :: dp
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_power_law_flow
    function c_power_law_flow_f32(c, &
        n, &
        dp, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_power_law_flow_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: c
      real(c_float), value :: n
      real(c_float), value :: dp
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_power_law_flow_f32
    function c_leakage_area(c, &
        n, &
        dp_ref, &
        rho, &
        cd, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_leakage_area") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: c
      real(c_double), value :: n
      real(c_double), value :: dp_ref
      real(c_double), value :: rho
      real(c_double), value :: cd
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_leakage_area
    function c_leakage_area_f32(c, &
        n, &
        dp_ref, &
        rho, &
        cd, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_leakage_area_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: c
      real(c_float), value :: n
      real(c_float), value :: dp_ref
      real(c_float), value :: rho
      real(c_float), value :: cd
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_leakage_area_f32
    function c_superpose_flows(q_stack, &
        q_wind, &
        n, &
        b, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_superpose_flows") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: q_stack
      real(c_double), value :: q_wind
      real(c_double), value :: n
      real(c_double), value :: b
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_superpose_flows
    function c_superpose_flows_f32(q_stack, &
        q_wind, &
        n, &
        b, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_superpose_flows_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: q_stack
      real(c_float), value :: q_wind
      real(c_float), value :: n
      real(c_float), value :: b
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_superpose_flows_f32
    function c_hdd_single_triangle(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_single_triangle") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_single_triangle
    function c_hdd_single_triangle_f32(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_single_triangle_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_single_triangle_f32
    function c_hdd_double_triangle(t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_double_triangle") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: t_min_next
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_double_triangle
    function c_hdd_double_triangle_f32(t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_double_triangle_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: t_min_next
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_double_triangle_f32
    function c_cdd_single_triangle(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_single_triangle") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_single_triangle
    function c_cdd_single_triangle_f32(t_min, &
        t_max, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_single_triangle_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_single_triangle_f32
    function c_cdd_double_triangle(t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_double_triangle") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), value :: t_min_next
      real(c_double), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_double_triangle
    function c_cdd_double_triangle_f32(t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_double_triangle_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), value :: t_min_next
      real(c_float), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_double_triangle_f32
    function c_ach_from_decay(c0, &
        c1, &
        c_out, &
        dt, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_ach_from_decay") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: c0
      real(c_double), value :: c1
      real(c_double), value :: c_out
      real(c_double), value :: dt
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_ach_from_decay
    function c_ach_from_decay_f32(c0, &
        c1, &
        c_out, &
        dt, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_ach_from_decay_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: c0
      real(c_float), value :: c1
      real(c_float), value :: c_out
      real(c_float), value :: dt
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_ach_from_decay_f32
    function c_ach_from_constant_injection(rate, &
        conc, &
        c_out, &
        volume, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_ach_from_constant_injection") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: rate
      real(c_double), value :: conc
      real(c_double), value :: c_out
      real(c_double), value :: volume
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_ach_from_constant_injection
    function c_ach_from_constant_injection_f32(rate, &
        conc, &
        c_out, &
        volume, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_ach_from_constant_injection_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: rate
      real(c_float), value :: conc
      real(c_float), value :: c_out
      real(c_float), value :: volume
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_ach_from_constant_injection_f32
    function c_hdd_monthly_hitchin(t_mean, &
        base, &
        k, &
        days, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_monthly_hitchin") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_mean
      real(c_double), value :: base
      real(c_double), value :: k
      real(c_double), value :: days
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_monthly_hitchin
    function c_hdd_monthly_hitchin_f32(t_mean, &
        base, &
        k, &
        days, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_hdd_monthly_hitchin_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_mean
      real(c_float), value :: base
      real(c_float), value :: k
      real(c_float), value :: days
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_hdd_monthly_hitchin_f32
    function c_cdd_monthly_hitchin(t_mean, &
        base, &
        k, &
        days, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_monthly_hitchin") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: t_mean
      real(c_double), value :: base
      real(c_double), value :: k
      real(c_double), value :: days
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_monthly_hitchin
    function c_cdd_monthly_hitchin_f32(t_mean, &
        base, &
        k, &
        days, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_cdd_monthly_hitchin_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: t_mean
      real(c_float), value :: base
      real(c_float), value :: k
      real(c_float), value :: days
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_cdd_monthly_hitchin_f32
    function c_iso13790_5r1c_step_cn(building, &
        dt, &
        mass, &
        input, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_iso13790_5r1c_step_cn") result(status)
      import :: c_double, c_int32_t, c_ptr, five_r_one_c, five_r_one_c_input, five_r_one_c_state
      type(five_r_one_c), intent(in) :: building
      real(c_double), value :: dt
      real(c_double), value :: mass
      type(five_r_one_c_input), intent(in) :: input
      type(five_r_one_c_state), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_iso13790_5r1c_step_cn
    function c_iso13790_5r1c_step_cn_f32(building, &
        dt, &
        mass, &
        input, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_iso13790_5r1c_step_cn_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, five_r_one_c_f32, five_r_one_c_input_f32, five_r_one_c_state_f32
      type(five_r_one_c_f32), intent(in) :: building
      real(c_float), value :: dt
      real(c_float), value :: mass
      type(five_r_one_c_input_f32), intent(in) :: input
      type(five_r_one_c_state_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_iso13790_5r1c_step_cn_f32
    function c_iso13790_5r1c_step_exact(building, &
        dt, &
        mass, &
        input, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_iso13790_5r1c_step_exact") result(status)
      import :: c_double, c_int32_t, c_ptr, five_r_one_c, five_r_one_c_input, five_r_one_c_state
      type(five_r_one_c), intent(in) :: building
      real(c_double), value :: dt
      real(c_double), value :: mass
      type(five_r_one_c_input), intent(in) :: input
      type(five_r_one_c_state), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_iso13790_5r1c_step_exact
    function c_iso13790_5r1c_step_exact_f32(building, &
        dt, &
        mass, &
        input, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_iso13790_5r1c_step_exact_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, five_r_one_c_f32, five_r_one_c_input_f32, five_r_one_c_state_f32
      type(five_r_one_c_f32), intent(in) :: building
      real(c_float), value :: dt
      real(c_float), value :: mass
      type(five_r_one_c_input_f32), intent(in) :: input
      type(five_r_one_c_state_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_iso13790_5r1c_step_exact_f32
    function c_iso13790_5r1c_demand_cn(building, &
        dt, &
        mass, &
        input, &
        set_air, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_iso13790_5r1c_demand_cn") result(status)
      import :: c_double, c_int32_t, c_ptr, five_r_one_c, five_r_one_c_input
      type(five_r_one_c), intent(in) :: building
      real(c_double), value :: dt
      real(c_double), value :: mass
      type(five_r_one_c_input), intent(in) :: input
      real(c_double), value :: set_air
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_iso13790_5r1c_demand_cn
    function c_iso13790_5r1c_demand_cn_f32(building, &
        dt, &
        mass, &
        input, &
        set_air, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_iso13790_5r1c_demand_cn_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, five_r_one_c_f32, five_r_one_c_input_f32
      type(five_r_one_c_f32), intent(in) :: building
      real(c_float), value :: dt
      real(c_float), value :: mass
      type(five_r_one_c_input_f32), intent(in) :: input
      real(c_float), value :: set_air
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_iso13790_5r1c_demand_cn_f32
    function c_iso13790_gain_split(phi_int, &
        phi_sol, &
        air_fraction, &
        a_m, &
        a_t, &
        h_w, &
        h_surface, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_iso13790_gain_split") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: phi_int
      real(c_double), value :: phi_sol
      real(c_double), value :: air_fraction
      real(c_double), value :: a_m
      real(c_double), value :: a_t
      real(c_double), value :: h_w
      real(c_double), value :: h_surface
      real(c_double), intent(out) :: out(3)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_iso13790_gain_split
    function c_iso13790_gain_split_f32(phi_int, &
        phi_sol, &
        air_fraction, &
        a_m, &
        a_t, &
        h_w, &
        h_surface, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_iso13790_gain_split_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: phi_int
      real(c_float), value :: phi_sol
      real(c_float), value :: air_fraction
      real(c_float), value :: a_m
      real(c_float), value :: a_t
      real(c_float), value :: h_w
      real(c_float), value :: h_surface
      real(c_float), intent(out) :: out(3)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_iso13790_gain_split_f32
    function c_rc_network_steady(n, &
        capacitance, &
        g_out, &
        g, &
        t_out, &
        heat, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc_network_steady") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: capacitance(*)
      real(c_double), intent(in) :: g_out(*)
      real(c_double), intent(in) :: g(*)
      real(c_double), value :: t_out
      real(c_double), intent(in) :: heat(*)
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc_network_steady
    function c_rc_network_steady_f32(n, &
        capacitance, &
        g_out, &
        g, &
        t_out, &
        heat, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc_network_steady_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: capacitance(*)
      real(c_float), intent(in) :: g_out(*)
      real(c_float), intent(in) :: g(*)
      real(c_float), value :: t_out
      real(c_float), intent(in) :: heat(*)
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc_network_steady_f32
    function c_rc_network_time_constants(n, &
        capacitance, &
        g_out, &
        g, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc_network_time_constants") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: capacitance(*)
      real(c_double), intent(in) :: g_out(*)
      real(c_double), intent(in) :: g(*)
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc_network_time_constants
    function c_rc_network_time_constants_f32(n, &
        capacitance, &
        g_out, &
        g, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc_network_time_constants_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: capacitance(*)
      real(c_float), intent(in) :: g_out(*)
      real(c_float), intent(in) :: g(*)
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc_network_time_constants_f32
    function c_rc_network_step_exact(n, &
        capacitance, &
        g_out, &
        g, &
        dt, &
        state, &
        t_out, &
        heat, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc_network_step_exact") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: capacitance(*)
      real(c_double), intent(in) :: g_out(*)
      real(c_double), intent(in) :: g(*)
      real(c_double), value :: dt
      real(c_double), intent(in) :: state(*)
      real(c_double), value :: t_out
      real(c_double), intent(in) :: heat(*)
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc_network_step_exact
    function c_rc_network_step_exact_f32(n, &
        capacitance, &
        g_out, &
        g, &
        dt, &
        state, &
        t_out, &
        heat, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc_network_step_exact_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: capacitance(*)
      real(c_float), intent(in) :: g_out(*)
      real(c_float), intent(in) :: g(*)
      real(c_float), value :: dt
      real(c_float), intent(in) :: state(*)
      real(c_float), value :: t_out
      real(c_float), intent(in) :: heat(*)
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc_network_step_exact_f32
    function c_rc_network_step_cn(n, &
        capacitance, &
        g_out, &
        g, &
        dt, &
        state, &
        t_out, &
        heat, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc_network_step_cn") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: capacitance(*)
      real(c_double), intent(in) :: g_out(*)
      real(c_double), intent(in) :: g(*)
      real(c_double), value :: dt
      real(c_double), intent(in) :: state(*)
      real(c_double), value :: t_out
      real(c_double), intent(in) :: heat(*)
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc_network_step_cn
    function c_rc_network_step_cn_f32(n, &
        capacitance, &
        g_out, &
        g, &
        dt, &
        state, &
        t_out, &
        heat, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_rc_network_step_cn_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: capacitance(*)
      real(c_float), intent(in) :: g_out(*)
      real(c_float), intent(in) :: g(*)
      real(c_float), value :: dt
      real(c_float), intent(in) :: state(*)
      real(c_float), value :: t_out
      real(c_float), intent(in) :: heat(*)
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc_network_step_cn_f32
    function c_wind_speed_power_law(speed_ref, &
        z_ref, &
        z, &
        alpha, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_speed_power_law") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: speed_ref
      real(c_double), value :: z_ref
      real(c_double), value :: z
      real(c_double), value :: alpha
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_speed_power_law
    function c_wind_speed_power_law_f32(speed_ref, &
        z_ref, &
        z, &
        alpha, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_speed_power_law_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: speed_ref
      real(c_float), value :: z_ref
      real(c_float), value :: z
      real(c_float), value :: alpha
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_speed_power_law_f32
    function c_wind_speed_log_law(speed_ref, &
        z_ref, &
        z, &
        z0, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_speed_log_law") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: speed_ref
      real(c_double), value :: z_ref
      real(c_double), value :: z
      real(c_double), value :: z0
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_speed_log_law
    function c_wind_speed_log_law_f32(speed_ref, &
        z_ref, &
        z, &
        z0, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_speed_log_law_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: speed_ref
      real(c_float), value :: z_ref
      real(c_float), value :: z
      real(c_float), value :: z0
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_speed_log_law_f32
    function c_wind_speed_site(speed_met, &
        z_met, &
        alpha_met, &
        delta_met, &
        z, &
        alpha, &
        delta, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_speed_site") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: speed_met
      real(c_double), value :: z_met
      real(c_double), value :: alpha_met
      real(c_double), value :: delta_met
      real(c_double), value :: z
      real(c_double), value :: alpha
      real(c_double), value :: delta
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_speed_site
    function c_wind_speed_site_f32(speed_met, &
        z_met, &
        alpha_met, &
        delta_met, &
        z, &
        alpha, &
        delta, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_speed_site_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: speed_met
      real(c_float), value :: z_met
      real(c_float), value :: alpha_met
      real(c_float), value :: delta_met
      real(c_float), value :: z
      real(c_float), value :: alpha
      real(c_float), value :: delta
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_speed_site_f32
    function c_wind_pressure_at_height(rho, &
        cp, &
        speed_ref, &
        z_ref, &
        z, &
        alpha, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_pressure_at_height") result(status)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: rho
      real(c_double), value :: cp
      real(c_double), value :: speed_ref
      real(c_double), value :: z_ref
      real(c_double), value :: z
      real(c_double), value :: alpha
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_pressure_at_height
    function c_wind_pressure_at_height_f32(rho, &
        cp, &
        speed_ref, &
        z_ref, &
        z, &
        alpha, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_wind_pressure_at_height_f32") result(status)
      import :: c_float, c_int32_t, c_ptr
      real(c_float), value :: rho
      real(c_float), value :: cp
      real(c_float), value :: speed_ref
      real(c_float), value :: z_ref
      real(c_float), value :: z
      real(c_float), value :: alpha
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_wind_pressure_at_height_f32
    function c_neutral_level(leaks, &
        leaks_len, &
        rho_out, &
        g, &
        t_in, &
        t_out, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_neutral_level") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: leaks(*)
      integer(c_size_t), value :: leaks_len
      real(c_double), value :: rho_out
      real(c_double), value :: g
      real(c_double), value :: t_in
      real(c_double), value :: t_out
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_neutral_level
    function c_neutral_level_f32(leaks, &
        leaks_len, &
        rho_out, &
        g, &
        t_in, &
        t_out, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_neutral_level_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: leaks(*)
      integer(c_size_t), value :: leaks_len
      real(c_float), value :: rho_out
      real(c_float), value :: g
      real(c_float), value :: t_in
      real(c_float), value :: t_out
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_neutral_level_f32
    function c_degree_days_from_bins(bin_temps, &
        bin_temps_len, &
        hours, &
        hours_len, &
        base, &
        kind, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_degree_days_from_bins") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: bin_temps(*)
      integer(c_size_t), value :: bin_temps_len
      real(c_double), intent(in) :: hours(*)
      integer(c_size_t), value :: hours_len
      real(c_double), value :: base
      integer(c_int32_t), value :: kind
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_days_from_bins
    function c_degree_days_from_bins_f32(bin_temps, &
        bin_temps_len, &
        hours, &
        hours_len, &
        base, &
        kind, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_degree_days_from_bins_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: bin_temps(*)
      integer(c_size_t), value :: bin_temps_len
      real(c_float), intent(in) :: hours(*)
      integer(c_size_t), value :: hours_len
      real(c_float), value :: base
      integer(c_int32_t), value :: kind
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_degree_days_from_bins_f32
    function c_bin_energy(bin_temps, &
        bin_temps_len, &
        hours, &
        hours_len, &
        ua, &
        balance, &
        efficiency, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_bin_energy") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: bin_temps(*)
      integer(c_size_t), value :: bin_temps_len
      real(c_double), intent(in) :: hours(*)
      integer(c_size_t), value :: hours_len
      real(c_double), value :: ua
      real(c_double), value :: balance
      real(c_double), value :: efficiency
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_bin_energy
    function c_bin_energy_f32(bin_temps, &
        bin_temps_len, &
        hours, &
        hours_len, &
        ua, &
        balance, &
        efficiency, &
        out, &
        detail) &
        bind(c, name="rm_energybasic_bin_energy_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: bin_temps(*)
      integer(c_size_t), value :: bin_temps_len
      real(c_float), intent(in) :: hours(*)
      integer(c_size_t), value :: hours_len
      real(c_float), value :: ua
      real(c_float), value :: balance
      real(c_float), value :: efficiency
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_bin_energy_f32
    function c_rc1_simulate(r, &
        c, &
        dt, &
        t0, &
        t_out, &
        t_out_len, &
        q, &
        q_len, &
        out, &
        out_len, &
        detail) &
        bind(c, name="rm_energybasic_rc1_simulate") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), value :: r
      real(c_double), value :: c
      real(c_double), value :: dt
      real(c_double), value :: t0
      real(c_double), intent(in) :: t_out(*)
      integer(c_size_t), value :: t_out_len
      real(c_double), intent(in) :: q(*)
      integer(c_size_t), value :: q_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_simulate
    function c_rc1_simulate_f32(r, &
        c, &
        dt, &
        t0, &
        t_out, &
        t_out_len, &
        q, &
        q_len, &
        out, &
        out_len, &
        detail) &
        bind(c, name="rm_energybasic_rc1_simulate_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), value :: r
      real(c_float), value :: c
      real(c_float), value :: dt
      real(c_float), value :: t0
      real(c_float), intent(in) :: t_out(*)
      integer(c_size_t), value :: t_out_len
      real(c_float), intent(in) :: q(*)
      integer(c_size_t), value :: q_len
      real(c_float), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_simulate_f32
    function c_rc1_heat_for_setpoints(r, &
        c, &
        dt, &
        t0, &
        t_out, &
        t_out_len, &
        t_set, &
        t_set_len, &
        out, &
        out_len, &
        detail) &
        bind(c, name="rm_energybasic_rc1_heat_for_setpoints") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), value :: r
      real(c_double), value :: c
      real(c_double), value :: dt
      real(c_double), value :: t0
      real(c_double), intent(in) :: t_out(*)
      integer(c_size_t), value :: t_out_len
      real(c_double), intent(in) :: t_set(*)
      integer(c_size_t), value :: t_set_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_heat_for_setpoints
    function c_rc1_heat_for_setpoints_f32(r, &
        c, &
        dt, &
        t0, &
        t_out, &
        t_out_len, &
        t_set, &
        t_set_len, &
        out, &
        out_len, &
        detail) &
        bind(c, name="rm_energybasic_rc1_heat_for_setpoints_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), value :: r
      real(c_float), value :: c
      real(c_float), value :: dt
      real(c_float), value :: t0
      real(c_float), intent(in) :: t_out(*)
      integer(c_size_t), value :: t_out_len
      real(c_float), intent(in) :: t_set(*)
      integer(c_size_t), value :: t_set_len
      real(c_float), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_rc1_heat_for_setpoints_f32
    function c_temperature_bins(temps, &
        temps_len, &
        lowest, &
        width, &
        out, &
        out_len, &
        detail) &
        bind(c, name="rm_energybasic_temperature_bins") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: temps(*)
      integer(c_size_t), value :: temps_len
      real(c_double), value :: lowest
      real(c_double), value :: width
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_temperature_bins
    function c_temperature_bins_f32(temps, &
        temps_len, &
        lowest, &
        width, &
        out, &
        out_len, &
        detail) &
        bind(c, name="rm_energybasic_temperature_bins_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: temps(*)
      integer(c_size_t), value :: temps_len
      real(c_float), value :: lowest
      real(c_float), value :: width
      real(c_float), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_temperature_bins_f32
    function c_stack_flows(leaks, &
        leaks_len, &
        rho_out, &
        g, &
        t_in, &
        t_out, &
        out, &
        out_len, &
        inflow, &
        detail) &
        bind(c, name="rm_energybasic_stack_flows") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: leaks(*)
      integer(c_size_t), value :: leaks_len
      real(c_double), value :: rho_out
      real(c_double), value :: g
      real(c_double), value :: t_in
      real(c_double), value :: t_out
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(out) :: inflow
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_stack_flows
    function c_stack_flows_f32(leaks, &
        leaks_len, &
        rho_out, &
        g, &
        t_in, &
        t_out, &
        out, &
        out_len, &
        inflow, &
        detail) &
        bind(c, name="rm_energybasic_stack_flows_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t
      real(c_float), intent(in) :: leaks(*)
      integer(c_size_t), value :: leaks_len
      real(c_float), value :: rho_out
      real(c_float), value :: g
      real(c_float), value :: t_in
      real(c_float), value :: t_out
      real(c_float), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(out) :: inflow
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_stack_flows_f32
    function c_two_node_simulate(net, &
        dt, &
        state, &
        t_out, &
        t_out_len, &
        q_air, &
        q_air_len, &
        q_mass, &
        q_mass_len, &
        out, &
        out_len, &
        detail) &
        bind(c, name="rm_energybasic_two_node_simulate") result(status)
      import :: c_double, c_int32_t, c_ptr, c_size_t, two_node
      type(two_node), intent(in) :: net
      real(c_double), value :: dt
      real(c_double), intent(in) :: state(2)
      real(c_double), intent(in) :: t_out(*)
      integer(c_size_t), value :: t_out_len
      real(c_double), intent(in) :: q_air(*)
      integer(c_size_t), value :: q_air_len
      real(c_double), intent(in) :: q_mass(*)
      integer(c_size_t), value :: q_mass_len
      real(c_double), intent(out) :: out(2)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_two_node_simulate
    function c_two_node_simulate_f32(net, &
        dt, &
        state, &
        t_out, &
        t_out_len, &
        q_air, &
        q_air_len, &
        q_mass, &
        q_mass_len, &
        out, &
        out_len, &
        detail) &
        bind(c, name="rm_energybasic_two_node_simulate_f32") result(status)
      import :: c_float, c_int32_t, c_ptr, c_size_t, two_node_f32
      type(two_node_f32), intent(in) :: net
      real(c_float), value :: dt
      real(c_float), intent(in) :: state(2)
      real(c_float), intent(in) :: t_out(*)
      integer(c_size_t), value :: t_out_len
      real(c_float), intent(in) :: q_air(*)
      integer(c_size_t), value :: q_air_len
      real(c_float), intent(in) :: q_mass(*)
      integer(c_size_t), value :: q_mass_len
      real(c_float), intent(out) :: out(2)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function c_two_node_simulate_f32
  end interface
contains
  subroutine degree_day_regression(t_mean, &
      energy, &
      base, &
      kind, &
      intercept, &
      slope, &
      r_squared, &
      status)
    real(c_double), intent(in) :: t_mean(:)
    real(c_double), intent(in) :: energy(:)
    real(c_double), intent(in) :: base
    integer, intent(in) :: kind
    real(c_double), intent(out) :: intercept
    real(c_double), intent(out) :: slope
    real(c_double), intent(out) :: r_squared
    integer, intent(out) :: status
    status = int(c_degree_day_regression( &
        t_mean, &
        int(size(t_mean), c_size_t), &
        energy, &
        int(size(energy), c_size_t), &
        base, &
        int(kind, c_int32_t), &
        intercept, &
        slope, &
        r_squared, &
        c_null_ptr &
        ))
  end subroutine degree_day_regression
  subroutine degree_day_regression_f32(t_mean, &
      energy, &
      base, &
      kind, &
      intercept, &
      slope, &
      r_squared, &
      status)
    real(c_float), intent(in) :: t_mean(:)
    real(c_float), intent(in) :: energy(:)
    real(c_float), intent(in) :: base
    integer, intent(in) :: kind
    real(c_float), intent(out) :: intercept
    real(c_float), intent(out) :: slope
    real(c_float), intent(out) :: r_squared
    integer, intent(out) :: status
    status = int(c_degree_day_regression_f32( &
        t_mean, &
        int(size(t_mean), c_size_t), &
        energy, &
        int(size(energy), c_size_t), &
        base, &
        int(kind, c_int32_t), &
        intercept, &
        slope, &
        r_squared, &
        c_null_ptr &
        ))
  end subroutine degree_day_regression_f32
  subroutine variable_base_fit(t_mean, &
      energy, &
      kind, &
      base_lo, &
      base_hi, &
      steps, &
      base_out, &
      intercept, &
      slope, &
      r_squared, &
      status)
    real(c_double), intent(in) :: t_mean(:)
    real(c_double), intent(in) :: energy(:)
    integer, intent(in) :: kind
    real(c_double), intent(in) :: base_lo
    real(c_double), intent(in) :: base_hi
    integer, intent(in) :: steps
    real(c_double), intent(out) :: base_out
    real(c_double), intent(out) :: intercept
    real(c_double), intent(out) :: slope
    real(c_double), intent(out) :: r_squared
    integer, intent(out) :: status
    status = int(c_variable_base_fit( &
        t_mean, &
        int(size(t_mean), c_size_t), &
        energy, &
        int(size(energy), c_size_t), &
        int(kind, c_int32_t), &
        base_lo, &
        base_hi, &
        int(steps, c_size_t), &
        base_out, &
        intercept, &
        slope, &
        r_squared, &
        c_null_ptr &
        ))
  end subroutine variable_base_fit
  subroutine variable_base_fit_f32(t_mean, &
      energy, &
      kind, &
      base_lo, &
      base_hi, &
      steps, &
      base_out, &
      intercept, &
      slope, &
      r_squared, &
      status)
    real(c_float), intent(in) :: t_mean(:)
    real(c_float), intent(in) :: energy(:)
    integer, intent(in) :: kind
    real(c_float), intent(in) :: base_lo
    real(c_float), intent(in) :: base_hi
    integer, intent(in) :: steps
    real(c_float), intent(out) :: base_out
    real(c_float), intent(out) :: intercept
    real(c_float), intent(out) :: slope
    real(c_float), intent(out) :: r_squared
    integer, intent(out) :: status
    status = int(c_variable_base_fit_f32( &
        t_mean, &
        int(size(t_mean), c_size_t), &
        energy, &
        int(size(energy), c_size_t), &
        int(kind, c_int32_t), &
        base_lo, &
        base_hi, &
        int(steps, c_size_t), &
        base_out, &
        intercept, &
        slope, &
        r_squared, &
        c_null_ptr &
        ))
  end subroutine variable_base_fit_f32
  subroutine ach_from_decay_series(times, &
      conc, &
      c_out, &
      out, &
      status)
    real(c_double), intent(in) :: times(:)
    real(c_double), intent(in) :: conc(:)
    real(c_double), intent(in) :: c_out
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_ach_from_decay_series( &
        times, &
        int(size(times), c_size_t), &
        conc, &
        int(size(conc), c_size_t), &
        c_out, &
        out, &
        c_null_ptr &
        ))
  end subroutine ach_from_decay_series
  subroutine ach_from_decay_series_f32(times, &
      conc, &
      c_out, &
      out, &
      status)
    real(c_float), intent(in) :: times(:)
    real(c_float), intent(in) :: conc(:)
    real(c_float), intent(in) :: c_out
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_ach_from_decay_series_f32( &
        times, &
        int(size(times), c_size_t), &
        conc, &
        int(size(conc), c_size_t), &
        c_out, &
        out, &
        c_null_ptr &
        ))
  end subroutine ach_from_decay_series_f32
  subroutine degree_days_hitchin_months(months, &
      base, &
      k, &
      kind, &
      out, &
      status)
    real(c_double), intent(in) :: months(:)
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: k
    integer, intent(in) :: kind
    real(c_double), intent(out) :: out(:)
    integer, intent(out) :: status
    status = int(c_degree_days_hitchin_months( &
        months, &
        int(size(months), c_size_t), &
        base, &
        k, &
        int(kind, c_int32_t), &
        out, &
        c_null_ptr &
        ))
  end subroutine degree_days_hitchin_months
  subroutine degree_days_hitchin_months_f32(months, &
      base, &
      k, &
      kind, &
      out, &
      status)
    real(c_float), intent(in) :: months(:)
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: k
    integer, intent(in) :: kind
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_degree_days_hitchin_months_f32( &
        months, &
        int(size(months), c_size_t), &
        base, &
        k, &
        int(kind, c_int32_t), &
        out, &
        c_null_ptr &
        ))
  end subroutine degree_days_hitchin_months_f32
  subroutine two_node_steady(net, &
      t_out, &
      q_air, &
      q_mass, &
      out, &
      status)
    type(two_node), intent(in) :: net
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: q_air
    real(c_double), intent(in) :: q_mass
    real(c_double), intent(out) :: out(2)
    integer, intent(out) :: status
    status = int(c_two_node_steady( &
        net, &
        t_out, &
        q_air, &
        q_mass, &
        out, &
        c_null_ptr &
        ))
  end subroutine two_node_steady
  subroutine two_node_steady_f32(net, &
      t_out, &
      q_air, &
      q_mass, &
      out, &
      status)
    type(two_node_f32), intent(in) :: net
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: q_air
    real(c_float), intent(in) :: q_mass
    real(c_float), intent(out) :: out(2)
    integer, intent(out) :: status
    status = int(c_two_node_steady_f32( &
        net, &
        t_out, &
        q_air, &
        q_mass, &
        out, &
        c_null_ptr &
        ))
  end subroutine two_node_steady_f32
  subroutine two_node_time_constants(net, &
      out, &
      status)
    type(two_node), intent(in) :: net
    real(c_double), intent(out) :: out(2)
    integer, intent(out) :: status
    status = int(c_two_node_time_constants( &
        net, &
        out, &
        c_null_ptr &
        ))
  end subroutine two_node_time_constants
  subroutine two_node_time_constants_f32(net, &
      out, &
      status)
    type(two_node_f32), intent(in) :: net
    real(c_float), intent(out) :: out(2)
    integer, intent(out) :: status
    status = int(c_two_node_time_constants_f32( &
        net, &
        out, &
        c_null_ptr &
        ))
  end subroutine two_node_time_constants_f32
  subroutine two_node_step(net, &
      dt, &
      state, &
      t_out, &
      q_air, &
      q_mass, &
      out, &
      status)
    type(two_node), intent(in) :: net
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: state(2)
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: q_air
    real(c_double), intent(in) :: q_mass
    real(c_double), intent(out) :: out(2)
    integer, intent(out) :: status
    status = int(c_two_node_step( &
        net, &
        dt, &
        state, &
        t_out, &
        q_air, &
        q_mass, &
        out, &
        c_null_ptr &
        ))
  end subroutine two_node_step
  subroutine two_node_step_f32(net, &
      dt, &
      state, &
      t_out, &
      q_air, &
      q_mass, &
      out, &
      status)
    type(two_node_f32), intent(in) :: net
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: state(2)
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: q_air
    real(c_float), intent(in) :: q_mass
    real(c_float), intent(out) :: out(2)
    integer, intent(out) :: status
    status = int(c_two_node_step_f32( &
        net, &
        dt, &
        state, &
        t_out, &
        q_air, &
        q_mass, &
        out, &
        c_null_ptr &
        ))
  end subroutine two_node_step_f32
  subroutine power_law_fit(dp, &
      q, &
      out, &
      status)
    real(c_double), intent(in) :: dp(:)
    real(c_double), intent(in) :: q(:)
    type(fit_result), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_power_law_fit( &
        dp, &
        int(size(dp), c_size_t), &
        q, &
        int(size(q), c_size_t), &
        out, &
        c_null_ptr &
        ))
  end subroutine power_law_fit
  subroutine power_law_fit_f32(dp, &
      q, &
      out, &
      status)
    real(c_float), intent(in) :: dp(:)
    real(c_float), intent(in) :: q(:)
    type(fit_result_f32), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_power_law_fit_f32( &
        dp, &
        int(size(dp), c_size_t), &
        q, &
        int(size(q), c_size_t), &
        out, &
        c_null_ptr &
        ))
  end subroutine power_law_fit_f32
  subroutine hdd_hourly(temps, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: temps(:)
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_hourly( &
        temps, &
        int(size(temps), c_size_t), &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_hourly
  subroutine hdd_hourly_f32(temps, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: temps(:)
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_hourly_f32( &
        temps, &
        int(size(temps), c_size_t), &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_hourly_f32
  subroutine cdd_hourly(temps, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: temps(:)
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_hourly( &
        temps, &
        int(size(temps), c_size_t), &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_hourly
  subroutine cdd_hourly_f32(temps, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: temps(:)
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_hourly_f32( &
        temps, &
        int(size(temps), c_size_t), &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_hourly_f32
  subroutine degree_day_sum(days, &
      base, &
      kind, &
      method, &
      out, &
      status)
    real(c_double), intent(in) :: days(:)
    real(c_double), intent(in) :: base
    integer, intent(in) :: kind
    integer, intent(in) :: method
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_degree_day_sum( &
        days, &
        int(size(days) / 2, c_size_t), &
        base, &
        int(kind, c_int32_t), &
        int(method, c_int32_t), &
        out, &
        c_null_ptr &
        ))
  end subroutine degree_day_sum
  subroutine degree_day_sum_f32(days, &
      base, &
      kind, &
      method, &
      out, &
      status)
    real(c_float), intent(in) :: days(:)
    real(c_float), intent(in) :: base
    integer, intent(in) :: kind
    integer, intent(in) :: method
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_degree_day_sum_f32( &
        days, &
        int(size(days) / 2, c_size_t), &
        base, &
        int(kind, c_int32_t), &
        int(method, c_int32_t), &
        out, &
        c_null_ptr &
        ))
  end subroutine degree_day_sum_f32
  subroutine hdd_mean(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_mean( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_mean
  subroutine hdd_mean_f32(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_mean_f32( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_mean_f32
  subroutine cdd_mean(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_mean( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_mean
  subroutine cdd_mean_f32(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_mean_f32( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_mean_f32
  subroutine hdd_met_office(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_met_office( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_met_office
  subroutine hdd_met_office_f32(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_met_office_f32( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_met_office_f32
  subroutine cdd_met_office(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_met_office( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_met_office
  subroutine cdd_met_office_f32(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_met_office_f32( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_met_office_f32
  subroutine hdd_single_sine(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_single_sine( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_single_sine
  subroutine hdd_single_sine_f32(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_single_sine_f32( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_single_sine_f32
  subroutine cdd_single_sine(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_single_sine( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_single_sine
  subroutine cdd_single_sine_f32(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_single_sine_f32( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_single_sine_f32
  subroutine hdd_double_sine(t_min, &
      t_max, &
      t_min_next, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: t_min_next
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_double_sine( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_double_sine
  subroutine hdd_double_sine_f32(t_min, &
      t_max, &
      t_min_next, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: t_min_next
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_double_sine_f32( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_double_sine_f32
  subroutine cdd_double_sine(t_min, &
      t_max, &
      t_min_next, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: t_min_next
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_double_sine( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_double_sine
  subroutine cdd_double_sine_f32(t_min, &
      t_max, &
      t_min_next, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: t_min_next
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_double_sine_f32( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_double_sine_f32
  subroutine cdd_single_sine_horizontal(t_min, &
      t_max, &
      base, &
      upper, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: upper
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_single_sine_horizontal( &
        t_min, &
        t_max, &
        base, &
        upper, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_single_sine_horizontal
  subroutine cdd_single_sine_horizontal_f32(t_min, &
      t_max, &
      base, &
      upper, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: upper
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_single_sine_horizontal_f32( &
        t_min, &
        t_max, &
        base, &
        upper, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_single_sine_horizontal_f32
  subroutine cdd_single_sine_vertical(t_min, &
      t_max, &
      base, &
      upper, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: upper
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_single_sine_vertical( &
        t_min, &
        t_max, &
        base, &
        upper, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_single_sine_vertical
  subroutine cdd_single_sine_vertical_f32(t_min, &
      t_max, &
      base, &
      upper, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: upper
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_single_sine_vertical_f32( &
        t_min, &
        t_max, &
        base, &
        upper, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_single_sine_vertical_f32
  subroutine cdd_double_sine_horizontal(t_min, &
      t_max, &
      t_min_next, &
      base, &
      upper, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: t_min_next
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: upper
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_double_sine_horizontal( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        upper, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_double_sine_horizontal
  subroutine cdd_double_sine_horizontal_f32(t_min, &
      t_max, &
      t_min_next, &
      base, &
      upper, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: t_min_next
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: upper
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_double_sine_horizontal_f32( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        upper, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_double_sine_horizontal_f32
  subroutine cdd_double_sine_vertical(t_min, &
      t_max, &
      t_min_next, &
      base, &
      upper, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: t_min_next
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: upper
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_double_sine_vertical( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        upper, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_double_sine_vertical
  subroutine cdd_double_sine_vertical_f32(t_min, &
      t_max, &
      t_min_next, &
      base, &
      upper, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: t_min_next
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: upper
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_double_sine_vertical_f32( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        upper, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_double_sine_vertical_f32
  subroutine hdd_monthly_erbs(t_mean, &
      sigma, &
      base, &
      days, &
      out, &
      status)
    real(c_double), intent(in) :: t_mean
    real(c_double), intent(in) :: sigma
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: days
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_monthly_erbs( &
        t_mean, &
        sigma, &
        base, &
        days, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_monthly_erbs
  subroutine hdd_monthly_erbs_f32(t_mean, &
      sigma, &
      base, &
      days, &
      out, &
      status)
    real(c_float), intent(in) :: t_mean
    real(c_float), intent(in) :: sigma
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: days
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_monthly_erbs_f32( &
        t_mean, &
        sigma, &
        base, &
        days, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_monthly_erbs_f32
  subroutine cdd_monthly_erbs(t_mean, &
      sigma, &
      base, &
      days, &
      out, &
      status)
    real(c_double), intent(in) :: t_mean
    real(c_double), intent(in) :: sigma
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: days
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_monthly_erbs( &
        t_mean, &
        sigma, &
        base, &
        days, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_monthly_erbs
  subroutine cdd_monthly_erbs_f32(t_mean, &
      sigma, &
      base, &
      days, &
      out, &
      status)
    real(c_float), intent(in) :: t_mean
    real(c_float), intent(in) :: sigma
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: days
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_monthly_erbs_f32( &
        t_mean, &
        sigma, &
        base, &
        days, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_monthly_erbs_f32
  subroutine balance_point(t_set, &
      gains, &
      ua, &
      out, &
      status)
    real(c_double), intent(in) :: t_set
    real(c_double), intent(in) :: gains
    real(c_double), intent(in) :: ua
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_balance_point( &
        t_set, &
        gains, &
        ua, &
        out, &
        c_null_ptr &
        ))
  end subroutine balance_point
  subroutine balance_point_f32(t_set, &
      gains, &
      ua, &
      out, &
      status)
    real(c_float), intent(in) :: t_set
    real(c_float), intent(in) :: gains
    real(c_float), intent(in) :: ua
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_balance_point_f32( &
        t_set, &
        gains, &
        ua, &
        out, &
        c_null_ptr &
        ))
  end subroutine balance_point_f32
  subroutine degree_day_energy(ua, &
      degree_days, &
      efficiency, &
      out, &
      status)
    real(c_double), intent(in) :: ua
    real(c_double), intent(in) :: degree_days
    real(c_double), intent(in) :: efficiency
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_degree_day_energy( &
        ua, &
        degree_days, &
        efficiency, &
        out, &
        c_null_ptr &
        ))
  end subroutine degree_day_energy
  subroutine degree_day_energy_f32(ua, &
      degree_days, &
      efficiency, &
      out, &
      status)
    real(c_float), intent(in) :: ua
    real(c_float), intent(in) :: degree_days
    real(c_float), intent(in) :: efficiency
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_degree_day_energy_f32( &
        ua, &
        degree_days, &
        efficiency, &
        out, &
        c_null_ptr &
        ))
  end subroutine degree_day_energy_f32
  subroutine ua_from_energy(energy, &
      degree_days, &
      efficiency, &
      out, &
      status)
    real(c_double), intent(in) :: energy
    real(c_double), intent(in) :: degree_days
    real(c_double), intent(in) :: efficiency
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_ua_from_energy( &
        energy, &
        degree_days, &
        efficiency, &
        out, &
        c_null_ptr &
        ))
  end subroutine ua_from_energy
  subroutine ua_from_energy_f32(energy, &
      degree_days, &
      efficiency, &
      out, &
      status)
    real(c_float), intent(in) :: energy
    real(c_float), intent(in) :: degree_days
    real(c_float), intent(in) :: efficiency
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_ua_from_energy_f32( &
        energy, &
        degree_days, &
        efficiency, &
        out, &
        c_null_ptr &
        ))
  end subroutine ua_from_energy_f32
  subroutine rc1_time_constant(r, &
      c, &
      out, &
      status)
    real(c_double), intent(in) :: r
    real(c_double), intent(in) :: c
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc1_time_constant( &
        r, &
        c, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc1_time_constant
  subroutine rc1_time_constant_f32(r, &
      c, &
      out, &
      status)
    real(c_float), intent(in) :: r
    real(c_float), intent(in) :: c
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc1_time_constant_f32( &
        r, &
        c, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc1_time_constant_f32
  subroutine rc1_steady(r, &
      t_out, &
      q, &
      out, &
      status)
    real(c_double), intent(in) :: r
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc1_steady( &
        r, &
        t_out, &
        q, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc1_steady
  subroutine rc1_steady_f32(r, &
      t_out, &
      q, &
      out, &
      status)
    real(c_float), intent(in) :: r
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc1_steady_f32( &
        r, &
        t_out, &
        q, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc1_steady_f32
  subroutine rc1_step(r, &
      c, &
      dt, &
      t0, &
      t_out, &
      q, &
      out, &
      status)
    real(c_double), intent(in) :: r
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc1_step( &
        r, &
        c, &
        dt, &
        t0, &
        t_out, &
        q, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc1_step
  subroutine rc1_step_f32(r, &
      c, &
      dt, &
      t0, &
      t_out, &
      q, &
      out, &
      status)
    real(c_float), intent(in) :: r
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc1_step_f32( &
        r, &
        c, &
        dt, &
        t0, &
        t_out, &
        q, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc1_step_f32
  subroutine rc1_heat_for_setpoint(r, &
      c, &
      dt, &
      t0, &
      t_out, &
      t_set, &
      out, &
      status)
    real(c_double), intent(in) :: r
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: t_set
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc1_heat_for_setpoint( &
        r, &
        c, &
        dt, &
        t0, &
        t_out, &
        t_set, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc1_heat_for_setpoint
  subroutine rc1_heat_for_setpoint_f32(r, &
      c, &
      dt, &
      t0, &
      t_out, &
      t_set, &
      out, &
      status)
    real(c_float), intent(in) :: r
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: t_set
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc1_heat_for_setpoint_f32( &
        r, &
        c, &
        dt, &
        t0, &
        t_out, &
        t_set, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc1_heat_for_setpoint_f32
  subroutine sherman_grimsrud_flow(ela, &
      dt, &
      wind, &
      c_stack, &
      c_wind, &
      out, &
      status)
    real(c_double), intent(in) :: ela
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: wind
    real(c_double), intent(in) :: c_stack
    real(c_double), intent(in) :: c_wind
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_sherman_grimsrud_flow( &
        ela, &
        dt, &
        wind, &
        c_stack, &
        c_wind, &
        out, &
        c_null_ptr &
        ))
  end subroutine sherman_grimsrud_flow
  subroutine sherman_grimsrud_flow_f32(ela, &
      dt, &
      wind, &
      c_stack, &
      c_wind, &
      out, &
      status)
    real(c_float), intent(in) :: ela
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: wind
    real(c_float), intent(in) :: c_stack
    real(c_float), intent(in) :: c_wind
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_sherman_grimsrud_flow_f32( &
        ela, &
        dt, &
        wind, &
        c_stack, &
        c_wind, &
        out, &
        c_null_ptr &
        ))
  end subroutine sherman_grimsrud_flow_f32
  subroutine enhanced_flow(c, &
      n, &
      dt, &
      wind, &
      c_stack, &
      c_wind, &
      shelter, &
      out, &
      status)
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: wind
    real(c_double), intent(in) :: c_stack
    real(c_double), intent(in) :: c_wind
    real(c_double), intent(in) :: shelter
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_enhanced_flow( &
        c, &
        n, &
        dt, &
        wind, &
        c_stack, &
        c_wind, &
        shelter, &
        out, &
        c_null_ptr &
        ))
  end subroutine enhanced_flow
  subroutine enhanced_flow_f32(c, &
      n, &
      dt, &
      wind, &
      c_stack, &
      c_wind, &
      shelter, &
      out, &
      status)
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: wind
    real(c_float), intent(in) :: c_stack
    real(c_float), intent(in) :: c_wind
    real(c_float), intent(in) :: shelter
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_enhanced_flow_f32( &
        c, &
        n, &
        dt, &
        wind, &
        c_stack, &
        c_wind, &
        shelter, &
        out, &
        c_null_ptr &
        ))
  end subroutine enhanced_flow_f32
  subroutine air_changes_per_hour(flow, &
      volume, &
      out, &
      status)
    real(c_double), intent(in) :: flow
    real(c_double), intent(in) :: volume
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_air_changes_per_hour( &
        flow, &
        volume, &
        out, &
        c_null_ptr &
        ))
  end subroutine air_changes_per_hour
  subroutine air_changes_per_hour_f32(flow, &
      volume, &
      out, &
      status)
    real(c_float), intent(in) :: flow
    real(c_float), intent(in) :: volume
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_air_changes_per_hour_f32( &
        flow, &
        volume, &
        out, &
        c_null_ptr &
        ))
  end subroutine air_changes_per_hour_f32
  subroutine stack_pressure(rho_out, &
      g, &
      height, &
      t_in, &
      t_out, &
      out, &
      status)
    real(c_double), intent(in) :: rho_out
    real(c_double), intent(in) :: g
    real(c_double), intent(in) :: height
    real(c_double), intent(in) :: t_in
    real(c_double), intent(in) :: t_out
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_stack_pressure( &
        rho_out, &
        g, &
        height, &
        t_in, &
        t_out, &
        out, &
        c_null_ptr &
        ))
  end subroutine stack_pressure
  subroutine stack_pressure_f32(rho_out, &
      g, &
      height, &
      t_in, &
      t_out, &
      out, &
      status)
    real(c_float), intent(in) :: rho_out
    real(c_float), intent(in) :: g
    real(c_float), intent(in) :: height
    real(c_float), intent(in) :: t_in
    real(c_float), intent(in) :: t_out
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_stack_pressure_f32( &
        rho_out, &
        g, &
        height, &
        t_in, &
        t_out, &
        out, &
        c_null_ptr &
        ))
  end subroutine stack_pressure_f32
  subroutine wind_pressure(rho, &
      cp, &
      speed, &
      out, &
      status)
    real(c_double), intent(in) :: rho
    real(c_double), intent(in) :: cp
    real(c_double), intent(in) :: speed
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_pressure( &
        rho, &
        cp, &
        speed, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_pressure
  subroutine wind_pressure_f32(rho, &
      cp, &
      speed, &
      out, &
      status)
    real(c_float), intent(in) :: rho
    real(c_float), intent(in) :: cp
    real(c_float), intent(in) :: speed
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_pressure_f32( &
        rho, &
        cp, &
        speed, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_pressure_f32
  subroutine power_law_flow(c, &
      n, &
      dp, &
      out, &
      status)
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: dp
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_power_law_flow( &
        c, &
        n, &
        dp, &
        out, &
        c_null_ptr &
        ))
  end subroutine power_law_flow
  subroutine power_law_flow_f32(c, &
      n, &
      dp, &
      out, &
      status)
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: dp
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_power_law_flow_f32( &
        c, &
        n, &
        dp, &
        out, &
        c_null_ptr &
        ))
  end subroutine power_law_flow_f32
  subroutine leakage_area(c, &
      n, &
      dp_ref, &
      rho, &
      cd, &
      out, &
      status)
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: dp_ref
    real(c_double), intent(in) :: rho
    real(c_double), intent(in) :: cd
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_leakage_area( &
        c, &
        n, &
        dp_ref, &
        rho, &
        cd, &
        out, &
        c_null_ptr &
        ))
  end subroutine leakage_area
  subroutine leakage_area_f32(c, &
      n, &
      dp_ref, &
      rho, &
      cd, &
      out, &
      status)
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: dp_ref
    real(c_float), intent(in) :: rho
    real(c_float), intent(in) :: cd
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_leakage_area_f32( &
        c, &
        n, &
        dp_ref, &
        rho, &
        cd, &
        out, &
        c_null_ptr &
        ))
  end subroutine leakage_area_f32
  subroutine superpose_flows(q_stack, &
      q_wind, &
      n, &
      b, &
      out, &
      status)
    real(c_double), intent(in) :: q_stack
    real(c_double), intent(in) :: q_wind
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: b
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_superpose_flows( &
        q_stack, &
        q_wind, &
        n, &
        b, &
        out, &
        c_null_ptr &
        ))
  end subroutine superpose_flows
  subroutine superpose_flows_f32(q_stack, &
      q_wind, &
      n, &
      b, &
      out, &
      status)
    real(c_float), intent(in) :: q_stack
    real(c_float), intent(in) :: q_wind
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: b
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_superpose_flows_f32( &
        q_stack, &
        q_wind, &
        n, &
        b, &
        out, &
        c_null_ptr &
        ))
  end subroutine superpose_flows_f32
  subroutine hdd_single_triangle(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_single_triangle( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_single_triangle
  subroutine hdd_single_triangle_f32(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_single_triangle_f32( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_single_triangle_f32
  subroutine hdd_double_triangle(t_min, &
      t_max, &
      t_min_next, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: t_min_next
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_double_triangle( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_double_triangle
  subroutine hdd_double_triangle_f32(t_min, &
      t_max, &
      t_min_next, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: t_min_next
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_double_triangle_f32( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_double_triangle_f32
  subroutine cdd_single_triangle(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_single_triangle( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_single_triangle
  subroutine cdd_single_triangle_f32(t_min, &
      t_max, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_single_triangle_f32( &
        t_min, &
        t_max, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_single_triangle_f32
  subroutine cdd_double_triangle(t_min, &
      t_max, &
      t_min_next, &
      base, &
      out, &
      status)
    real(c_double), intent(in) :: t_min
    real(c_double), intent(in) :: t_max
    real(c_double), intent(in) :: t_min_next
    real(c_double), intent(in) :: base
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_double_triangle( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_double_triangle
  subroutine cdd_double_triangle_f32(t_min, &
      t_max, &
      t_min_next, &
      base, &
      out, &
      status)
    real(c_float), intent(in) :: t_min
    real(c_float), intent(in) :: t_max
    real(c_float), intent(in) :: t_min_next
    real(c_float), intent(in) :: base
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_double_triangle_f32( &
        t_min, &
        t_max, &
        t_min_next, &
        base, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_double_triangle_f32
  subroutine ach_from_decay(c0, &
      c1, &
      c_out, &
      dt, &
      out, &
      status)
    real(c_double), intent(in) :: c0
    real(c_double), intent(in) :: c1
    real(c_double), intent(in) :: c_out
    real(c_double), intent(in) :: dt
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_ach_from_decay( &
        c0, &
        c1, &
        c_out, &
        dt, &
        out, &
        c_null_ptr &
        ))
  end subroutine ach_from_decay
  subroutine ach_from_decay_f32(c0, &
      c1, &
      c_out, &
      dt, &
      out, &
      status)
    real(c_float), intent(in) :: c0
    real(c_float), intent(in) :: c1
    real(c_float), intent(in) :: c_out
    real(c_float), intent(in) :: dt
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_ach_from_decay_f32( &
        c0, &
        c1, &
        c_out, &
        dt, &
        out, &
        c_null_ptr &
        ))
  end subroutine ach_from_decay_f32
  subroutine ach_from_constant_injection(rate, &
      conc, &
      c_out, &
      volume, &
      out, &
      status)
    real(c_double), intent(in) :: rate
    real(c_double), intent(in) :: conc
    real(c_double), intent(in) :: c_out
    real(c_double), intent(in) :: volume
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_ach_from_constant_injection( &
        rate, &
        conc, &
        c_out, &
        volume, &
        out, &
        c_null_ptr &
        ))
  end subroutine ach_from_constant_injection
  subroutine ach_from_constant_injection_f32(rate, &
      conc, &
      c_out, &
      volume, &
      out, &
      status)
    real(c_float), intent(in) :: rate
    real(c_float), intent(in) :: conc
    real(c_float), intent(in) :: c_out
    real(c_float), intent(in) :: volume
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_ach_from_constant_injection_f32( &
        rate, &
        conc, &
        c_out, &
        volume, &
        out, &
        c_null_ptr &
        ))
  end subroutine ach_from_constant_injection_f32
  subroutine hdd_monthly_hitchin(t_mean, &
      base, &
      k, &
      days, &
      out, &
      status)
    real(c_double), intent(in) :: t_mean
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: days
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_monthly_hitchin( &
        t_mean, &
        base, &
        k, &
        days, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_monthly_hitchin
  subroutine hdd_monthly_hitchin_f32(t_mean, &
      base, &
      k, &
      days, &
      out, &
      status)
    real(c_float), intent(in) :: t_mean
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: days
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_hdd_monthly_hitchin_f32( &
        t_mean, &
        base, &
        k, &
        days, &
        out, &
        c_null_ptr &
        ))
  end subroutine hdd_monthly_hitchin_f32
  subroutine cdd_monthly_hitchin(t_mean, &
      base, &
      k, &
      days, &
      out, &
      status)
    real(c_double), intent(in) :: t_mean
    real(c_double), intent(in) :: base
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: days
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_monthly_hitchin( &
        t_mean, &
        base, &
        k, &
        days, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_monthly_hitchin
  subroutine cdd_monthly_hitchin_f32(t_mean, &
      base, &
      k, &
      days, &
      out, &
      status)
    real(c_float), intent(in) :: t_mean
    real(c_float), intent(in) :: base
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: days
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_cdd_monthly_hitchin_f32( &
        t_mean, &
        base, &
        k, &
        days, &
        out, &
        c_null_ptr &
        ))
  end subroutine cdd_monthly_hitchin_f32
  subroutine iso13790_5r1c_step_cn(building, &
      dt, &
      mass, &
      input, &
      out, &
      status)
    type(five_r_one_c), intent(in) :: building
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mass
    type(five_r_one_c_input), intent(in) :: input
    type(five_r_one_c_state), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_iso13790_5r1c_step_cn( &
        building, &
        dt, &
        mass, &
        input, &
        out, &
        c_null_ptr &
        ))
  end subroutine iso13790_5r1c_step_cn
  subroutine iso13790_5r1c_step_cn_f32(building, &
      dt, &
      mass, &
      input, &
      out, &
      status)
    type(five_r_one_c_f32), intent(in) :: building
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mass
    type(five_r_one_c_input_f32), intent(in) :: input
    type(five_r_one_c_state_f32), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_iso13790_5r1c_step_cn_f32( &
        building, &
        dt, &
        mass, &
        input, &
        out, &
        c_null_ptr &
        ))
  end subroutine iso13790_5r1c_step_cn_f32
  subroutine iso13790_5r1c_step_exact(building, &
      dt, &
      mass, &
      input, &
      out, &
      status)
    type(five_r_one_c), intent(in) :: building
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mass
    type(five_r_one_c_input), intent(in) :: input
    type(five_r_one_c_state), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_iso13790_5r1c_step_exact( &
        building, &
        dt, &
        mass, &
        input, &
        out, &
        c_null_ptr &
        ))
  end subroutine iso13790_5r1c_step_exact
  subroutine iso13790_5r1c_step_exact_f32(building, &
      dt, &
      mass, &
      input, &
      out, &
      status)
    type(five_r_one_c_f32), intent(in) :: building
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mass
    type(five_r_one_c_input_f32), intent(in) :: input
    type(five_r_one_c_state_f32), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_iso13790_5r1c_step_exact_f32( &
        building, &
        dt, &
        mass, &
        input, &
        out, &
        c_null_ptr &
        ))
  end subroutine iso13790_5r1c_step_exact_f32
  subroutine iso13790_5r1c_demand_cn(building, &
      dt, &
      mass, &
      input, &
      set_air, &
      out, &
      status)
    type(five_r_one_c), intent(in) :: building
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mass
    type(five_r_one_c_input), intent(in) :: input
    real(c_double), intent(in) :: set_air
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_iso13790_5r1c_demand_cn( &
        building, &
        dt, &
        mass, &
        input, &
        set_air, &
        out, &
        c_null_ptr &
        ))
  end subroutine iso13790_5r1c_demand_cn
  subroutine iso13790_5r1c_demand_cn_f32(building, &
      dt, &
      mass, &
      input, &
      set_air, &
      out, &
      status)
    type(five_r_one_c_f32), intent(in) :: building
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mass
    type(five_r_one_c_input_f32), intent(in) :: input
    real(c_float), intent(in) :: set_air
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_iso13790_5r1c_demand_cn_f32( &
        building, &
        dt, &
        mass, &
        input, &
        set_air, &
        out, &
        c_null_ptr &
        ))
  end subroutine iso13790_5r1c_demand_cn_f32
  subroutine iso13790_gain_split(phi_int, &
      phi_sol, &
      air_fraction, &
      a_m, &
      a_t, &
      h_w, &
      h_surface, &
      out, &
      status)
    real(c_double), intent(in) :: phi_int
    real(c_double), intent(in) :: phi_sol
    real(c_double), intent(in) :: air_fraction
    real(c_double), intent(in) :: a_m
    real(c_double), intent(in) :: a_t
    real(c_double), intent(in) :: h_w
    real(c_double), intent(in) :: h_surface
    real(c_double), intent(out) :: out(3)
    integer, intent(out) :: status
    status = int(c_iso13790_gain_split( &
        phi_int, &
        phi_sol, &
        air_fraction, &
        a_m, &
        a_t, &
        h_w, &
        h_surface, &
        out, &
        c_null_ptr &
        ))
  end subroutine iso13790_gain_split
  subroutine iso13790_gain_split_f32(phi_int, &
      phi_sol, &
      air_fraction, &
      a_m, &
      a_t, &
      h_w, &
      h_surface, &
      out, &
      status)
    real(c_float), intent(in) :: phi_int
    real(c_float), intent(in) :: phi_sol
    real(c_float), intent(in) :: air_fraction
    real(c_float), intent(in) :: a_m
    real(c_float), intent(in) :: a_t
    real(c_float), intent(in) :: h_w
    real(c_float), intent(in) :: h_surface
    real(c_float), intent(out) :: out(3)
    integer, intent(out) :: status
    status = int(c_iso13790_gain_split_f32( &
        phi_int, &
        phi_sol, &
        air_fraction, &
        a_m, &
        a_t, &
        h_w, &
        h_surface, &
        out, &
        c_null_ptr &
        ))
  end subroutine iso13790_gain_split_f32
  subroutine rc_network_steady(n, &
      capacitance, &
      g_out, &
      g, &
      t_out, &
      heat, &
      out, &
      status)
    integer, intent(in) :: n
    real(c_double), intent(in) :: capacitance(:)
    real(c_double), intent(in) :: g_out(:)
    real(c_double), intent(in) :: g(:)
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: heat(:)
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc_network_steady( &
        int(n, c_size_t), &
        capacitance, &
        g_out, &
        g, &
        t_out, &
        heat, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc_network_steady
  subroutine rc_network_steady_f32(n, &
      capacitance, &
      g_out, &
      g, &
      t_out, &
      heat, &
      out, &
      status)
    integer, intent(in) :: n
    real(c_float), intent(in) :: capacitance(:)
    real(c_float), intent(in) :: g_out(:)
    real(c_float), intent(in) :: g(:)
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: heat(:)
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc_network_steady_f32( &
        int(n, c_size_t), &
        capacitance, &
        g_out, &
        g, &
        t_out, &
        heat, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc_network_steady_f32
  subroutine rc_network_time_constants(n, &
      capacitance, &
      g_out, &
      g, &
      out, &
      status)
    integer, intent(in) :: n
    real(c_double), intent(in) :: capacitance(:)
    real(c_double), intent(in) :: g_out(:)
    real(c_double), intent(in) :: g(:)
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc_network_time_constants( &
        int(n, c_size_t), &
        capacitance, &
        g_out, &
        g, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc_network_time_constants
  subroutine rc_network_time_constants_f32(n, &
      capacitance, &
      g_out, &
      g, &
      out, &
      status)
    integer, intent(in) :: n
    real(c_float), intent(in) :: capacitance(:)
    real(c_float), intent(in) :: g_out(:)
    real(c_float), intent(in) :: g(:)
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc_network_time_constants_f32( &
        int(n, c_size_t), &
        capacitance, &
        g_out, &
        g, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc_network_time_constants_f32
  subroutine rc_network_step_exact(n, &
      capacitance, &
      g_out, &
      g, &
      dt, &
      state, &
      t_out, &
      heat, &
      out, &
      status)
    integer, intent(in) :: n
    real(c_double), intent(in) :: capacitance(:)
    real(c_double), intent(in) :: g_out(:)
    real(c_double), intent(in) :: g(:)
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: state(:)
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: heat(:)
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc_network_step_exact( &
        int(n, c_size_t), &
        capacitance, &
        g_out, &
        g, &
        dt, &
        state, &
        t_out, &
        heat, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc_network_step_exact
  subroutine rc_network_step_exact_f32(n, &
      capacitance, &
      g_out, &
      g, &
      dt, &
      state, &
      t_out, &
      heat, &
      out, &
      status)
    integer, intent(in) :: n
    real(c_float), intent(in) :: capacitance(:)
    real(c_float), intent(in) :: g_out(:)
    real(c_float), intent(in) :: g(:)
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: state(:)
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: heat(:)
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc_network_step_exact_f32( &
        int(n, c_size_t), &
        capacitance, &
        g_out, &
        g, &
        dt, &
        state, &
        t_out, &
        heat, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc_network_step_exact_f32
  subroutine rc_network_step_cn(n, &
      capacitance, &
      g_out, &
      g, &
      dt, &
      state, &
      t_out, &
      heat, &
      out, &
      status)
    integer, intent(in) :: n
    real(c_double), intent(in) :: capacitance(:)
    real(c_double), intent(in) :: g_out(:)
    real(c_double), intent(in) :: g(:)
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: state(:)
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: heat(:)
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc_network_step_cn( &
        int(n, c_size_t), &
        capacitance, &
        g_out, &
        g, &
        dt, &
        state, &
        t_out, &
        heat, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc_network_step_cn
  subroutine rc_network_step_cn_f32(n, &
      capacitance, &
      g_out, &
      g, &
      dt, &
      state, &
      t_out, &
      heat, &
      out, &
      status)
    integer, intent(in) :: n
    real(c_float), intent(in) :: capacitance(:)
    real(c_float), intent(in) :: g_out(:)
    real(c_float), intent(in) :: g(:)
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: state(:)
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: heat(:)
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_rc_network_step_cn_f32( &
        int(n, c_size_t), &
        capacitance, &
        g_out, &
        g, &
        dt, &
        state, &
        t_out, &
        heat, &
        out, &
        c_null_ptr &
        ))
  end subroutine rc_network_step_cn_f32
  subroutine wind_speed_power_law(speed_ref, &
      z_ref, &
      z, &
      alpha, &
      out, &
      status)
    real(c_double), intent(in) :: speed_ref
    real(c_double), intent(in) :: z_ref
    real(c_double), intent(in) :: z
    real(c_double), intent(in) :: alpha
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_speed_power_law( &
        speed_ref, &
        z_ref, &
        z, &
        alpha, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_speed_power_law
  subroutine wind_speed_power_law_f32(speed_ref, &
      z_ref, &
      z, &
      alpha, &
      out, &
      status)
    real(c_float), intent(in) :: speed_ref
    real(c_float), intent(in) :: z_ref
    real(c_float), intent(in) :: z
    real(c_float), intent(in) :: alpha
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_speed_power_law_f32( &
        speed_ref, &
        z_ref, &
        z, &
        alpha, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_speed_power_law_f32
  subroutine wind_speed_log_law(speed_ref, &
      z_ref, &
      z, &
      z0, &
      out, &
      status)
    real(c_double), intent(in) :: speed_ref
    real(c_double), intent(in) :: z_ref
    real(c_double), intent(in) :: z
    real(c_double), intent(in) :: z0
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_speed_log_law( &
        speed_ref, &
        z_ref, &
        z, &
        z0, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_speed_log_law
  subroutine wind_speed_log_law_f32(speed_ref, &
      z_ref, &
      z, &
      z0, &
      out, &
      status)
    real(c_float), intent(in) :: speed_ref
    real(c_float), intent(in) :: z_ref
    real(c_float), intent(in) :: z
    real(c_float), intent(in) :: z0
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_speed_log_law_f32( &
        speed_ref, &
        z_ref, &
        z, &
        z0, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_speed_log_law_f32
  subroutine wind_speed_site(speed_met, &
      z_met, &
      alpha_met, &
      delta_met, &
      z, &
      alpha, &
      delta, &
      out, &
      status)
    real(c_double), intent(in) :: speed_met
    real(c_double), intent(in) :: z_met
    real(c_double), intent(in) :: alpha_met
    real(c_double), intent(in) :: delta_met
    real(c_double), intent(in) :: z
    real(c_double), intent(in) :: alpha
    real(c_double), intent(in) :: delta
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_speed_site( &
        speed_met, &
        z_met, &
        alpha_met, &
        delta_met, &
        z, &
        alpha, &
        delta, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_speed_site
  subroutine wind_speed_site_f32(speed_met, &
      z_met, &
      alpha_met, &
      delta_met, &
      z, &
      alpha, &
      delta, &
      out, &
      status)
    real(c_float), intent(in) :: speed_met
    real(c_float), intent(in) :: z_met
    real(c_float), intent(in) :: alpha_met
    real(c_float), intent(in) :: delta_met
    real(c_float), intent(in) :: z
    real(c_float), intent(in) :: alpha
    real(c_float), intent(in) :: delta
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_speed_site_f32( &
        speed_met, &
        z_met, &
        alpha_met, &
        delta_met, &
        z, &
        alpha, &
        delta, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_speed_site_f32
  subroutine wind_pressure_at_height(rho, &
      cp, &
      speed_ref, &
      z_ref, &
      z, &
      alpha, &
      out, &
      status)
    real(c_double), intent(in) :: rho
    real(c_double), intent(in) :: cp
    real(c_double), intent(in) :: speed_ref
    real(c_double), intent(in) :: z_ref
    real(c_double), intent(in) :: z
    real(c_double), intent(in) :: alpha
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_pressure_at_height( &
        rho, &
        cp, &
        speed_ref, &
        z_ref, &
        z, &
        alpha, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_pressure_at_height
  subroutine wind_pressure_at_height_f32(rho, &
      cp, &
      speed_ref, &
      z_ref, &
      z, &
      alpha, &
      out, &
      status)
    real(c_float), intent(in) :: rho
    real(c_float), intent(in) :: cp
    real(c_float), intent(in) :: speed_ref
    real(c_float), intent(in) :: z_ref
    real(c_float), intent(in) :: z
    real(c_float), intent(in) :: alpha
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_wind_pressure_at_height_f32( &
        rho, &
        cp, &
        speed_ref, &
        z_ref, &
        z, &
        alpha, &
        out, &
        c_null_ptr &
        ))
  end subroutine wind_pressure_at_height_f32
  subroutine neutral_level(leaks, &
      rho_out, &
      g, &
      t_in, &
      t_out, &
      out, &
      status)
    real(c_double), intent(in) :: leaks(:)
    real(c_double), intent(in) :: rho_out
    real(c_double), intent(in) :: g
    real(c_double), intent(in) :: t_in
    real(c_double), intent(in) :: t_out
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_neutral_level( &
        leaks, &
        int(size(leaks), c_size_t), &
        rho_out, &
        g, &
        t_in, &
        t_out, &
        out, &
        c_null_ptr &
        ))
  end subroutine neutral_level
  subroutine neutral_level_f32(leaks, &
      rho_out, &
      g, &
      t_in, &
      t_out, &
      out, &
      status)
    real(c_float), intent(in) :: leaks(:)
    real(c_float), intent(in) :: rho_out
    real(c_float), intent(in) :: g
    real(c_float), intent(in) :: t_in
    real(c_float), intent(in) :: t_out
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_neutral_level_f32( &
        leaks, &
        int(size(leaks), c_size_t), &
        rho_out, &
        g, &
        t_in, &
        t_out, &
        out, &
        c_null_ptr &
        ))
  end subroutine neutral_level_f32
  subroutine degree_days_from_bins(bin_temps, &
      hours, &
      base, &
      kind, &
      out, &
      status)
    real(c_double), intent(in) :: bin_temps(:)
    real(c_double), intent(in) :: hours(:)
    real(c_double), intent(in) :: base
    integer, intent(in) :: kind
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_degree_days_from_bins( &
        bin_temps, &
        int(size(bin_temps), c_size_t), &
        hours, &
        int(size(hours), c_size_t), &
        base, &
        int(kind, c_int32_t), &
        out, &
        c_null_ptr &
        ))
  end subroutine degree_days_from_bins
  subroutine degree_days_from_bins_f32(bin_temps, &
      hours, &
      base, &
      kind, &
      out, &
      status)
    real(c_float), intent(in) :: bin_temps(:)
    real(c_float), intent(in) :: hours(:)
    real(c_float), intent(in) :: base
    integer, intent(in) :: kind
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_degree_days_from_bins_f32( &
        bin_temps, &
        int(size(bin_temps), c_size_t), &
        hours, &
        int(size(hours), c_size_t), &
        base, &
        int(kind, c_int32_t), &
        out, &
        c_null_ptr &
        ))
  end subroutine degree_days_from_bins_f32
  subroutine bin_energy(bin_temps, &
      hours, &
      ua, &
      balance, &
      efficiency, &
      out, &
      status)
    real(c_double), intent(in) :: bin_temps(:)
    real(c_double), intent(in) :: hours(:)
    real(c_double), intent(in) :: ua
    real(c_double), intent(in) :: balance
    real(c_double), intent(in) :: efficiency
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_bin_energy( &
        bin_temps, &
        int(size(bin_temps), c_size_t), &
        hours, &
        int(size(hours), c_size_t), &
        ua, &
        balance, &
        efficiency, &
        out, &
        c_null_ptr &
        ))
  end subroutine bin_energy
  subroutine bin_energy_f32(bin_temps, &
      hours, &
      ua, &
      balance, &
      efficiency, &
      out, &
      status)
    real(c_float), intent(in) :: bin_temps(:)
    real(c_float), intent(in) :: hours(:)
    real(c_float), intent(in) :: ua
    real(c_float), intent(in) :: balance
    real(c_float), intent(in) :: efficiency
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_bin_energy_f32( &
        bin_temps, &
        int(size(bin_temps), c_size_t), &
        hours, &
        int(size(hours), c_size_t), &
        ua, &
        balance, &
        efficiency, &
        out, &
        c_null_ptr &
        ))
  end subroutine bin_energy_f32
  subroutine rc1_simulate(r, &
      c, &
      dt, &
      t0, &
      t_out, &
      q, &
      out, &
      status)
    real(c_double), intent(in) :: r
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: t_out(:)
    real(c_double), intent(in) :: q(:)
    real(c_double), intent(out) :: out(:)
    integer, intent(out) :: status
    status = int(c_rc1_simulate( &
        r, &
        c, &
        dt, &
        t0, &
        t_out, &
        int(size(t_out), c_size_t), &
        q, &
        int(size(q), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr &
        ))
  end subroutine rc1_simulate
  subroutine rc1_simulate_f32(r, &
      c, &
      dt, &
      t0, &
      t_out, &
      q, &
      out, &
      status)
    real(c_float), intent(in) :: r
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: t_out(:)
    real(c_float), intent(in) :: q(:)
    real(c_float), intent(out) :: out(:)
    integer, intent(out) :: status
    status = int(c_rc1_simulate_f32( &
        r, &
        c, &
        dt, &
        t0, &
        t_out, &
        int(size(t_out), c_size_t), &
        q, &
        int(size(q), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr &
        ))
  end subroutine rc1_simulate_f32
  subroutine rc1_heat_for_setpoints(r, &
      c, &
      dt, &
      t0, &
      t_out, &
      t_set, &
      out, &
      status)
    real(c_double), intent(in) :: r
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: t_out(:)
    real(c_double), intent(in) :: t_set(:)
    real(c_double), intent(out) :: out(:)
    integer, intent(out) :: status
    status = int(c_rc1_heat_for_setpoints( &
        r, &
        c, &
        dt, &
        t0, &
        t_out, &
        int(size(t_out), c_size_t), &
        t_set, &
        int(size(t_set), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr &
        ))
  end subroutine rc1_heat_for_setpoints
  subroutine rc1_heat_for_setpoints_f32(r, &
      c, &
      dt, &
      t0, &
      t_out, &
      t_set, &
      out, &
      status)
    real(c_float), intent(in) :: r
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: t_out(:)
    real(c_float), intent(in) :: t_set(:)
    real(c_float), intent(out) :: out(:)
    integer, intent(out) :: status
    status = int(c_rc1_heat_for_setpoints_f32( &
        r, &
        c, &
        dt, &
        t0, &
        t_out, &
        int(size(t_out), c_size_t), &
        t_set, &
        int(size(t_set), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr &
        ))
  end subroutine rc1_heat_for_setpoints_f32
  subroutine temperature_bins(temps, &
      lowest, &
      width, &
      out, &
      status)
    real(c_double), intent(in) :: temps(:)
    real(c_double), intent(in) :: lowest
    real(c_double), intent(in) :: width
    real(c_double), intent(out) :: out(:)
    integer, intent(out) :: status
    status = int(c_temperature_bins( &
        temps, &
        int(size(temps), c_size_t), &
        lowest, &
        width, &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr &
        ))
  end subroutine temperature_bins
  subroutine temperature_bins_f32(temps, &
      lowest, &
      width, &
      out, &
      status)
    real(c_float), intent(in) :: temps(:)
    real(c_float), intent(in) :: lowest
    real(c_float), intent(in) :: width
    real(c_float), intent(out) :: out(:)
    integer, intent(out) :: status
    status = int(c_temperature_bins_f32( &
        temps, &
        int(size(temps), c_size_t), &
        lowest, &
        width, &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr &
        ))
  end subroutine temperature_bins_f32
  subroutine stack_flows(leaks, &
      rho_out, &
      g, &
      t_in, &
      t_out, &
      out, &
      inflow, &
      status)
    real(c_double), intent(in) :: leaks(:)
    real(c_double), intent(in) :: rho_out
    real(c_double), intent(in) :: g
    real(c_double), intent(in) :: t_in
    real(c_double), intent(in) :: t_out
    real(c_double), intent(out) :: out(:)
    real(c_double), intent(out) :: inflow
    integer, intent(out) :: status
    status = int(c_stack_flows( &
        leaks, &
        int(size(leaks), c_size_t), &
        rho_out, &
        g, &
        t_in, &
        t_out, &
        out, &
        int(size(out), c_size_t), &
        inflow, &
        c_null_ptr &
        ))
  end subroutine stack_flows
  subroutine stack_flows_f32(leaks, &
      rho_out, &
      g, &
      t_in, &
      t_out, &
      out, &
      inflow, &
      status)
    real(c_float), intent(in) :: leaks(:)
    real(c_float), intent(in) :: rho_out
    real(c_float), intent(in) :: g
    real(c_float), intent(in) :: t_in
    real(c_float), intent(in) :: t_out
    real(c_float), intent(out) :: out(:)
    real(c_float), intent(out) :: inflow
    integer, intent(out) :: status
    status = int(c_stack_flows_f32( &
        leaks, &
        int(size(leaks), c_size_t), &
        rho_out, &
        g, &
        t_in, &
        t_out, &
        out, &
        int(size(out), c_size_t), &
        inflow, &
        c_null_ptr &
        ))
  end subroutine stack_flows_f32
  subroutine two_node_simulate(net, &
      dt, &
      state, &
      t_out, &
      q_air, &
      q_mass, &
      out, &
      out_len, &
      status)
    type(two_node), intent(in) :: net
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: state(2)
    real(c_double), intent(in) :: t_out(:)
    real(c_double), intent(in) :: q_air(:)
    real(c_double), intent(in) :: q_mass(:)
    real(c_double), intent(out) :: out(2)
    integer, intent(in) :: out_len
    integer, intent(out) :: status
    status = int(c_two_node_simulate( &
        net, &
        dt, &
        state, &
        t_out, &
        int(size(t_out), c_size_t), &
        q_air, &
        int(size(q_air), c_size_t), &
        q_mass, &
        int(size(q_mass), c_size_t), &
        out, &
        int(out_len, c_size_t), &
        c_null_ptr &
        ))
  end subroutine two_node_simulate
  subroutine two_node_simulate_f32(net, &
      dt, &
      state, &
      t_out, &
      q_air, &
      q_mass, &
      out, &
      out_len, &
      status)
    type(two_node_f32), intent(in) :: net
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: state(2)
    real(c_float), intent(in) :: t_out(:)
    real(c_float), intent(in) :: q_air(:)
    real(c_float), intent(in) :: q_mass(:)
    real(c_float), intent(out) :: out(2)
    integer, intent(in) :: out_len
    integer, intent(out) :: status
    status = int(c_two_node_simulate_f32( &
        net, &
        dt, &
        state, &
        t_out, &
        int(size(t_out), c_size_t), &
        q_air, &
        int(size(q_air), c_size_t), &
        q_mass, &
        int(size(q_mass), c_size_t), &
        out, &
        int(out_len, c_size_t), &
        c_null_ptr &
        ))
  end subroutine two_node_simulate_f32
  subroutine heating_energy_from_degree_days( &
      degree_days_year, &
      ua, &
      efficiency, &
      out, &
      status)
    real(c_double), intent(in) :: degree_days_year
    real(c_double), intent(in) :: ua
    real(c_double), intent(in) :: efficiency
    type(heating_degree_days), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_heating_energy_from_degree_days( &
        degree_days_year, &
        ua, &
        efficiency, &
        out, &
        c_null_ptr))
  end subroutine heating_energy_from_degree_days
  subroutine heating_energy_year( &
      mean_temperatures, &
      daily_sigmas, &
      leap_year, &
      t_set, &
      gains, &
      ua, &
      efficiency, &
      out, &
      status)
    real(c_double), intent(in) :: mean_temperatures(:)
    real(c_double), intent(in) :: daily_sigmas(:)
    logical, intent(in) :: leap_year
    real(c_double), intent(in) :: t_set
    real(c_double), intent(in) :: gains
    real(c_double), intent(in) :: ua
    real(c_double), intent(in) :: efficiency
    type(heating_year), intent(out) :: out
    integer, intent(out) :: status
    status = int(c_heating_energy_year( &
        mean_temperatures, &
        size(mean_temperatures, kind=c_size_t), &
        daily_sigmas, &
        size(daily_sigmas, kind=c_size_t), &
        merge(1_c_int32_t, 0_c_int32_t, leap_year), &
        t_set, &
        gains, &
        ua, &
        efficiency, &
        out, &
        c_null_ptr))
  end subroutine heating_energy_year
  integer function error_kind(code)
    integer, intent(in) :: code
    error_kind = int(c_error_kind(int(code, c_int32_t)))
  end function error_kind
  function error_kind_name(code) result(text)
    integer, intent(in) :: code
    character(len=:), allocatable :: text
    text = c_text(c_error_kind_name(int(code, c_int32_t)))
  end function error_kind_name
  function version() result(text)
    character(len=:), allocatable :: text
    text = c_text(c_version())
  end function version
  function c_text(p) result(text)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    if (.not. c_associated(p)) then
      text = ""
      return
    end if
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function c_text
end module ricemath_energybasic
