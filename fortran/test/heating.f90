! Replay the generated whole-task reference fields and check invalid inputs.
program heating_replay
  use, intrinsic :: iso_c_binding
  use ricemath_energybasic
  implicit none
  type(heating_year) :: boiler, pump, bad
  type(heating_degree_days) :: dd
  real(c_double) :: means(12), sigmas(12), expected, actual
  character(len=512) :: line
  character(len=64) :: fn, case_name, field
  integer :: status, unit, ios, i, first, second, third, count
  means = [0.5_c_double, 1.5_c_double, 5.0_c_double, 9.0_c_double, 14.0_c_double, 17.0_c_double, &
           19.0_c_double, 18.5_c_double, 14.5_c_double, 9.5_c_double, 4.5_c_double, 1.5_c_double]
  sigmas = 3
  call heating_energy_year(means, sigmas, .false., 20.0_c_double, 500.0_c_double, &
                           200.0_c_double, 0.9_c_double, boiler, status)
  if (status /= 0) stop 1
  call heating_energy_year(spread(5.0_c_double, 1, 12), spread(2.0_c_double, 1, 12), .true., &
                           20.0_c_double, 0.0_c_double, 150.0_c_double, 3.0_c_double, pump, status)
  if (status /= 0) stop 1
  call heating_energy_from_degree_days(2000.0_c_double, 200.0_c_double, 0.8_c_double, dd, status)
  if (status /= 0) stop 1
  open(newunit=unit, file='tests/data/whole_task.tsv', status='old', action='read')
  count = 0
  do
    read(unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#') cycle
    first = index(line, achar(9)); second = first + index(line(first+1:), achar(9))
    third = second + index(line(second+1:), achar(9))
    fn = line(:first-1); case_name = line(first+1:second-1); field = line(second+1:third-1)
    read(line(third+1:), *) expected
    if (trim(fn) == 'heating_energy_from_degree_days_u') cycle
    if (trim(fn) == 'heating_energy_from_degree_days') then
      actual = dd%heat_kwh
      if (trim(field) == 'energy_kwh') actual = dd%energy_kwh
    else
      bad = boiler
      if (trim(case_name) == 'heat_pump_leap') bad = pump
      select case(trim(field))
      case('base_temperature'); actual = bad%base_temperature
      case('degree_days_year'); actual = bad%degree_days_year
      case('energy_kwh_year'); actual = bad%energy_kwh_year
      case('heat_kwh_year'); actual = bad%heat_kwh_year
      case('mean_power_w'); actual = bad%mean_power_w
      case default
        if (index(field, 'energy_kwh_months_') == 1) then
          read(field(19:), *) i
          actual = bad%energy_kwh_months(i)
        else
          read(field(13:), *) i
          actual = bad%degree_days(i)
        end if
      end select
    end if
    if (abs(actual-expected) > 1e-12_c_double * max(1.0_c_double, abs(expected))) stop 1
    count = count + 1
  end do
  close(unit)
  if (count /= 60) stop 1
  call heating_energy_year(means(:11), sigmas, .false., 20.0_c_double, 0.0_c_double, &
                           200.0_c_double, 1.0_c_double, bad, status)
  if (error_kind(status) /= RM_INVALID_INPUT) stop 1
  call heating_energy_from_degree_days(-1.0_c_double, 200.0_c_double, 1.0_c_double, dd, status)
  if (error_kind(status) /= RM_INVALID_INPUT) stop 1
  call heating_energy_from_degree_days(0.0_c_double, 200.0_c_double, 1.0_c_double, dd, status)
  if (status /= 0 .or. abs(dd%energy_kwh) > tiny(1.0_c_double)) stop 1
  print '(a,i0)', 'Fortran heating replay passed: ', count
end program heating_replay
