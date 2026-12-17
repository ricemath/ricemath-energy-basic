! Example of fortran/README.md: heating degree days of one day, and one rejected input.
program example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  integer, parameter :: dp = c_double
  real(dp) :: degree_days
  integer :: status

  call hdd_mean(-2.0_dp, 6.0_dp, 15.0_dp, degree_days, status)
  if (status == 0) print '(a,f6.2)', 'heating degree days: ', degree_days

  call hdd_mean(6.0_dp, -2.0_dp, 15.0_dp, degree_days, status)
  if (status /= 0) print '(2a)', 'rejected: ', error_kind_name(error_kind(status))
end program example
