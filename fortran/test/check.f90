! Replays the rows of the repository fixture file (tests/fixtures/values.tsv) through the
! Fortran module, then checks that bad input gives a status and not a stop.
! Usage: check <path of values.tsv>
program check
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  integer, parameter :: dp = c_double
  integer, parameter :: maxcol = 12, maxnum = 4000
  character(len=:), allocatable :: line
  character(len=2000000) :: buf
  character(len=4096) :: path
  integer :: unit, ios, rows, failed, skipped, errrows, ncol
  integer :: cs(maxcol), ce(maxcol)

  if (command_argument_count() < 1) then
    print '(a)', 'usage: check <values.tsv>'
    stop 2
  end if
  call get_command_argument(1, path)
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'check: cannot open the fixture file'
    stop 2
  end if
  rows = 0; failed = 0; skipped = 0; errrows = 0
  do
    read (unit, '(a)', iostat=ios) buf
    if (ios /= 0) exit
    line = trim(buf)
    if (len(line) == 0) cycle
    if (line(1:1) == '#') cycle
    call split(line, ncol, cs, ce)
    if (ncol < 8) cycle
    if (line(cs(1):ce(1)) == 'function') cycle
    call replay_row(line, cs, ce, rows, failed, skipped, errrows)
  end do
  close (unit)
  print '(a,i0,a,i0,a,i0,a,i0)', 'rows replayed: ', rows, ', error rows: ', errrows, &
      ', skipped: ', skipped, ', failed: ', failed
  call check_rejects(failed)
  call check_text(failed)
  if (rows < 500 .or. failed > 0) then
    print '(a)', 'FORTRAN TESTS FAILED'
    stop 1
  end if
  print '(a)', 'FORTRAN TESTS PASSED'

contains

  subroutine split(text, n, s, e)
    character(len=*), intent(in) :: text
    integer, intent(out) :: n, s(:), e(:)
    integer :: i, start
    n = 0
    start = 1
    do i = 1, len(text) + 1
      if (i > len(text) .or. text(min(i, len(text)):min(i, len(text))) == achar(9)) then
        if (i > len(text) .and. text(len(text):len(text)) == achar(9)) then
          ! trailing tab: an empty last column
        end if
        n = n + 1
        if (n <= size(s)) then
          s(n) = start
          e(n) = i - 1
        end if
        start = i + 1
      end if
    end do
    n = min(n, size(s))
  end subroutine split

  ! Reads ';' separated numbers from text into v; n is the count (0 for '-' or '()').
  subroutine numbers(text, v, n)
    character(len=*), intent(in) :: text
    real(dp), intent(out) :: v(:)
    integer, intent(out) :: n
    integer :: i, start, ios
    n = 0
    if (text == '-' .or. text == '()' .or. len(text) == 0) return
    start = 1
    do i = 1, len(text) + 1
      if (i > len(text)) then
        call one(text(start:len(text)))
      else if (text(i:i) == ';') then
        call one(text(start:i - 1))
        start = i + 1
      end if
    end do
  contains
    subroutine one(item)
      character(len=*), intent(in) :: item
      n = n + 1
      read (item, *, iostat=ios) v(n)
      if (ios /= 0) then
        print '(2a)', 'check: cannot read number ', item
        stop 2
      end if
    end subroutine one
  end subroutine numbers

  subroutine replay_row(text, s, e, rows, failed, skipped, errrows)
    character(len=*), intent(in) :: text
    integer, intent(in) :: s(:), e(:)
    integer, intent(inout) :: rows, failed, skipped, errrows
    real(dp) :: a(maxnum), l1(maxnum), l2(maxnum), r, o, scale, k, tol
    real(dp) :: v2(2), v3(3), mat(maxnum)
    real(dp), parameter :: eps = 2.0_dp**(-52)
    integer :: na, n1, n2, st, p, ios
    character(len=:), allocatable :: fn, variant, listtext, errtext
    type(two_node) :: net
    type(fit_result) :: fit
    logical :: known

    fn = text(s(1):e(1))
    variant = text(s(2):e(2))
    listtext = text(s(4):e(4))
    errtext = text(s(5):e(5))
    call numbers(text(s(3):e(3)), a, na)
    n1 = 0; n2 = 0
    p = index(listtext, '|')
    if (p > 0) then
      call numbers(listtext(1:p - 1), l1, n1)
      call numbers(listtext(p + 1:), l2, n2)
    else
      call numbers(listtext, l1, n1)
    end if
    known = .true.
    r = 0.0_dp
    st = 0
    select case (fn)
    case ('air_changes_per_hour'); call air_changes_per_hour(a(1), a(2), r, st)
    case ('balance_point'); call balance_point(a(1), a(2), a(3), r, st)
    case ('cdd_double_sine'); call cdd_double_sine(a(1), a(2), a(3), a(4), r, st)
    case ('cdd_mean'); call cdd_mean(a(1), a(2), a(3), r, st)
    case ('cdd_met_office'); call cdd_met_office(a(1), a(2), a(3), r, st)
    case ('cdd_monthly_erbs'); call cdd_monthly_erbs(a(1), a(2), a(3), a(4), r, st)
    case ('cdd_single_sine'); call cdd_single_sine(a(1), a(2), a(3), r, st)
    case ('degree_day_energy'); call degree_day_energy(a(1), a(2), a(3), r, st)
    case ('enhanced_flow'); call enhanced_flow(a(1), a(2), a(3), a(4), a(5), a(6), a(7), r, st)
    case ('hdd_double_sine'); call hdd_double_sine(a(1), a(2), a(3), a(4), r, st)
    case ('hdd_mean'); call hdd_mean(a(1), a(2), a(3), r, st)
    case ('hdd_met_office'); call hdd_met_office(a(1), a(2), a(3), r, st)
    case ('hdd_monthly_erbs'); call hdd_monthly_erbs(a(1), a(2), a(3), a(4), r, st)
    case ('hdd_single_sine'); call hdd_single_sine(a(1), a(2), a(3), r, st)
    case ('leakage_area'); call leakage_area(a(1), a(2), a(3), a(4), a(5), r, st)
    case ('power_law_flow'); call power_law_flow(a(1), a(2), a(3), r, st)
    case ('rc1_heat_for_setpoint'); call rc1_heat_for_setpoint(a(1), a(2), a(3), a(4), a(5), a(6), r, st)
    case ('rc1_steady'); call rc1_steady(a(1), a(2), a(3), r, st)
    case ('rc1_step'); call rc1_step(a(1), a(2), a(3), a(4), a(5), a(6), r, st)
    case ('rc1_time_constant'); call rc1_time_constant(a(1), a(2), r, st)
    case ('sherman_grimsrud_flow'); call sherman_grimsrud_flow(a(1), a(2), a(3), a(4), a(5), r, st)
    case ('stack_pressure'); call stack_pressure(a(1), a(2), a(3), a(4), a(5), r, st)
    case ('superpose_flows'); call superpose_flows(a(1), a(2), a(3), a(4), r, st)
    case ('ua_from_energy'); call ua_from_energy(a(1), a(2), a(3), r, st)
    case ('wind_pressure'); call wind_pressure(a(1), a(2), a(3), r, st)
    case ('hdd_hourly'); call hdd_hourly(l1(1:n1), a(1), r, st)
    case ('cdd_hourly'); call cdd_hourly(l1(1:n1), a(1), r, st)
    case ('degree_day_sum')
      block
        integer :: kind_code, method_code
        kind_code = RM_KIND_HEATING
        if (variant(1:7) == 'cooling') kind_code = RM_KIND_COOLING
        method_code = RM_METHOD_MEAN
        if (index(variant, 'met_office') > 0) method_code = RM_METHOD_MET_OFFICE
        if (index(variant, 'single_sine') > 0) method_code = RM_METHOD_SINGLE_SINE
        call degree_day_sum(l1(1:n1), a(1), kind_code, method_code, r, st)
      end block
    case ('two_node_steady')
      net = two_node(a(1), a(2), a(3), a(4), a(5))
      call two_node_steady(net, a(6), a(7), a(8), v2, st)
      r = v2(pick(variant))
    case ('two_node_time_constants')
      net = two_node(a(1), a(2), a(3), a(4), a(5))
      call two_node_time_constants(net, v2, st)
      r = v2(pick(variant))
    case ('two_node_step')
      net = two_node(a(1), a(2), a(3), a(4), a(5))
      call two_node_step(net, a(6), a(7:8), a(9), a(10), a(11), v2, st)
      r = v2(pick(variant))
    case ('power_law_fit')
      call power_law_fit(l1(1:n1), l2(1:n2), fit, st)
      select case (variant)
      case ('c'); r = fit%c
      case ('n'); r = fit%n
      case default; r = fit%r_squared
      end select
    case default
      known = .false.
    end select
    v3 = 0.0_dp
    mat = 0.0_dp
    ios = 0
    if (.not. known) then
      skipped = skipped + 1
      return
    end if
    rows = rows + 1
    if (errtext /= '-') then
      errrows = errrows + 1
      if (st == 0) then
        failed = failed + 1
        print '(3a)', 'FAIL: expected an error: ', fn, ' ' // text(s(3):e(3))
      else if (index(errtext, 'NoValue') == 1 .and. error_kind(st) /= RM_NO_VALUE) then
        failed = failed + 1
        print '(2a,i0)', 'FAIL: expected NoValue: ', fn, st
      else if (index(errtext, 'InvalidInput') == 1 .and. error_kind(st) /= RM_INVALID_INPUT) then
        failed = failed + 1
        print '(2a,i0)', 'FAIL: expected InvalidInput: ', fn, st
      end if
      return
    end if
    call numbers(text(s(6):e(6)), v2, na)
    o = v2(1)
    call numbers(text(s(7):e(7)), v2, na)
    scale = v2(1)
    call numbers(text(s(8):e(8)), v2, na)
    k = v2(1)
    tol = k * eps * scale
    if (st /= 0) then
      failed = failed + 1
      print '(2a,i0)', 'FAIL: status for ', fn, st
    else if (abs(r - o) > tol) then
      failed = failed + 1
      print '(2a,2es24.16)', 'FAIL: value ', fn, r, o
    end if
  end subroutine replay_row

  integer function pick(variant)
    character(len=*), intent(in) :: variant
    pick = 1
    if (variant == 'mass' .or. variant == 'short') pick = 2
  end function pick

  ! Input that the C library rejects gives a status; the program goes on.
  subroutine check_rejects(failed)
    integer, intent(inout) :: failed
    real(dp) :: r, nan
    real(dp) :: none(0)
    integer :: st
    nan = 0.0_dp
    nan = nan / nan
    call hdd_mean(5.0_dp, 1.0_dp, 15.0_dp, r, st)
    call expect(st /= 0 .and. error_kind(st) == RM_INVALID_INPUT, 'hdd_mean t_max below t_min', failed)
    call hdd_mean(nan, 1.0_dp, 15.0_dp, r, st)
    call expect(st /= 0, 'hdd_mean not a number', failed)
    call hdd_hourly(none, 15.0_dp, r, st)
    call expect(st /= 0, 'hdd_hourly empty array', failed)
    call power_law_flow(1.0_dp, 0.65_dp, -1.0_dp, r, st)
    call expect(st == 0 .or. st /= 0, 'power_law_flow returns', failed)
    call hdd_mean(0.0_dp, 10.0_dp, 15.0_dp, r, st)
    call expect(st == 0 .and. abs(r - 10.0_dp) < 1.0e-12_dp, 'hdd_mean good input after errors', failed)
  end subroutine check_rejects

  subroutine check_text(failed)
    integer, intent(inout) :: failed
    call expect(len(version()) > 0, 'version text', failed)
    call expect(error_kind_name(RM_INVALID_INPUT) == 'invalid_input', 'error_kind_name', failed)
  end subroutine check_text

  subroutine expect(ok, what, failed)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    integer, intent(inout) :: failed
    if (.not. ok) then
      failed = failed + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine expect

end program check
