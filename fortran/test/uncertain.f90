! Tests the measured generics of ricemath_energybasic_uncertain.
! Usage: uncertain <path of tests/data/uncertain_reference.tsv>
! The reference rows come from the repository file; no expected value is typed here.
program uncertain
  use, intrinsic :: iso_c_binding, only: c_double
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf, ieee_is_nan
  use, intrinsic :: iso_fortran_env, only: int32, int64
  use ricemath_energybasic
  use ricemath_energybasic_uncertain
  use uncertain_dispatch
  implicit none
  integer, parameter :: dp = c_double
  integer :: failed
  failed = 0
  call check_reference(failed)
  call check_correlation(failed)
  call check_errors(failed)
  call check_seam(failed)
  call check_f32_and_plain(failed)
  if (failed > 0) then
    print '(a,i0)', 'FORTRAN UNCERTAIN TESTS FAILED: ', failed
    stop 1
  end if
  print '(a)', 'FORTRAN UNCERTAIN TESTS PASSED'

contains

  subroutine fail(text, failed)
    character(len=*), intent(in) :: text
    integer, intent(inout) :: failed
    print '(2a)', 'FAIL: ', text
    failed = failed + 1
  end subroutine fail

  ! True when the two numbers have the same bits.
  logical function same(a, b)
    real(dp), intent(in) :: a, b
    same = transfer(a, 0_int64) == transfer(b, 0_int64)
  end function same

  logical function near(a, b)
    real(dp), intent(in) :: a, b
    near = abs(a - b) <= 1.0e-12_dp + 1.0e-9_dp * abs(b)
  end function near

  ! Reads a comma list of numbers.
  subroutine numbers(text, v, n)
    character(len=*), intent(in) :: text
    real(dp), intent(out) :: v(:)
    integer, intent(out) :: n
    integer :: i
    n = 1
    do i = 1, len_trim(text)
      if (text(i:i) == ',') n = n + 1
    end do
    read (text, *) v(1:n)
  end subroutine numbers

  subroutine check_reference(failed)
    integer, intent(inout) :: failed
    character(len=4096) :: path, line
    character(len=64) :: name
    character(len=32) :: field
    integer :: unit, ios, t(5), tn, i, n, k, rows, status, pstatus, base
    real(dp) :: v(8), s(8), g(8), plain(3), want
    type(measured_result) :: r(3)
    call get_command_argument(1, path)
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open the reference file', failed)
      return
    end if
    rows = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      tn = 0
      do i = 1, len_trim(line)
        if (line(i:i) == achar(9)) then
          tn = tn + 1
          t(tn) = i
        end if
      end do
      name = line(1:t(1) - 1)
      call numbers(line(t(1) + 1:t(2) - 1), v, n)
      call numbers(line(t(2) + 1:t(3) - 1), s, n)
      call numbers(line(t(3) + 1:t(4) - 1), g, k)
      read (line(t(4) + 1:), *) want
      base = 1
      if (name(1:19) == 'iso13790_gain_split') then
        if (index(name, '_surface') > 0) base = 2
        if (index(name, '_mass') > 0) base = 3
        name = 'iso13790_gain_split'
      end if
      call run_case(trim(name), v(1:n), s(1:n), plain, r, status, pstatus, field)
      rows = rows + 1
      if (status /= 0 .or. pstatus /= 0) then
        call fail('reference row gives an error: ' // trim(name), failed)
        cycle
      end if
      if (.not. same(r(base)%value, plain(base))) call fail('nominal bits differ: ' // trim(name), failed)
      if (.not. near(r(base)%std_dev, want)) call fail('std_dev differs: ' // trim(name), failed)
      do i = 1, n
        if (.not. near(r(base)%gradient(i), g(i))) call fail('gradient differs: ' // trim(name), failed)
      end do
    end do
    close (unit)
    if (rows < 100) call fail('too few reference rows', failed)
  end subroutine check_reference

  subroutine check_correlation(failed)
    integer, intent(inout) :: failed
    real(dp) :: v(3), s(3), c(3, 3), plain(3), var
    type(measured_result) :: r(3), r2(3)
    integer :: status, pstatus, i, j
    character(len=32) :: field
    v = [21.0_dp, 600.0_dp, 200.0_dp]
    s = [0.0021_dp, 0.06_dp, 0.02_dp]
    c = 0.0_dp
    do i = 1, 3
      c(i, i) = 1.0_dp
    end do
    call run_case('balance_point', v, s, plain, r, status, pstatus, field)
    call run_case('balance_point', v, s, plain, r2, status, pstatus, field, c)
    if (.not. same(r(1)%std_dev, r2(1)%std_dev)) call fail('omitted corr is not the identity', failed)
    c(1, 3) = 0.5_dp
    c(3, 1) = 0.5_dp
    c(2, 3) = -0.25_dp
    c(3, 2) = -0.25_dp
    call run_case('balance_point', v, s, plain, r2, status, pstatus, field, c)
    var = 0.0_dp
    do i = 1, 3
      do j = 1, 3
        var = var + r(1)%gradient(i) * r(1)%gradient(j) * c(i, j) * s(i) * s(j)
      end do
    end do
    if (status /= 0 .or. .not. near(r2(1)%std_dev, sqrt(var))) &
        call fail('correlated variance differs', failed)
    s(2) = 0.0_dp
    call run_case('balance_point', v, s, plain, r2, status, pstatus, field, c)
    var = 0.0_dp
    do i = 1, 3
      do j = 1, 3
        var = var + r(1)%gradient(i) * r(1)%gradient(j) * c(i, j) * s(i) * s(j)
      end do
    end do
    if (.not. near(r2(1)%std_dev, sqrt(var))) call fail('exact and uncertain mix differs', failed)
    s = 0.0_dp
    call run_case('balance_point', v, s, plain, r2, status, pstatus, field, c)
    if (status /= 0 .or. r2(1)%std_dev > 0.0_dp) call fail('exact inputs give a deviation', failed)
    call run_case('balance_point', v, s, plain, r2, status, pstatus, field, c(1:2, 1:2))
    if (status /= RM_INVALID_INPUT .or. trim(field) /= 'corr') call fail('bad corr shape', failed)
  end subroutine check_correlation

  subroutine check_errors(failed)
    integer, intent(inout) :: failed
    real(dp) :: v(3), s(3), plain(3), w(7), ws(7)
    type(measured_result) :: r(3)
    integer :: status, pstatus
    character(len=32) :: field
    v = [21.0_dp, 600.0_dp, 200.0_dp]
    s = [0.0021_dp, 0.06_dp, 0.02_dp]
    s(2) = -1.0_dp
    call run_case('balance_point', v, s, plain, r, status, pstatus, field)
    print *, 'DBG', status, '[', trim(field), ']'
    if (iand(status, 255) /= RM_INVALID_INPUT .or. trim(field) /= 'std_dev') call fail('negative std_dev', failed)
    s(2) = ieee_value(1.0_dp, ieee_positive_inf)
    call run_case('balance_point', v, s, plain, r, status, pstatus, field)
    if (iand(status, 255) /= RM_INVALID_INPUT .or. trim(field) /= 'std_dev') call fail('infinite std_dev', failed)
    s(2) = ieee_value(1.0_dp, ieee_quiet_nan)
    call run_case('balance_point', v, s, plain, r, status, pstatus, field)
    if (iand(status, 255) /= RM_INVALID_INPUT .or. trim(field) /= 'std_dev') call fail('NaN std_dev', failed)
    ! A nominal error keeps the plain error.
    call run_case('hdd_mean', [10.0_dp, 5.0_dp, 15.0_dp], [0.1_dp, 0.1_dp, 0.1_dp], plain, r, &
        status, pstatus, field)
    print *, 'DBG2', status, pstatus, '[', trim(field), ']'
    if (pstatus == 0 .or. status /= pstatus .or. trim(field) /= 't_max') call fail('nominal error', failed)
    ! An interval of two deviations that leaves the range is a note on a successful result.
    w = [100.0_dp, 200.0_dp, 0.99_dp, 80.0_dp, 100.0_dp, 10.0_dp, 3.45_dp]
    ws = 0.0_dp
    ws(3) = 0.01_dp
    call run_case('iso13790_gain_split', w, ws, plain, r, status, pstatus, field)
    if (status /= 0 .or. r(1)%note_kind /= RM_NOTE_NEAR_LIMIT .or. r(1)%note_input /= 3) &
        call fail('near_limit note', failed)
    print *, 'DBG3 ', note_text(r(1)%note), r(1)%note
    if (index(note_text(r(1)%note), 'air_fraction') == 0) call fail('note text names the input', failed)
    if (.not. allocated(r(1)%gradient)) call fail('near_limit keeps the gradient', failed)
  end subroutine check_errors

  ! Seams: the nominal base is on the seam of the triangle method; the result is a success
  ! with a note, or a result without a note whose gradient is complete.
  subroutine check_seam(failed)
    integer, intent(inout) :: failed
    real(dp) :: plain(3)
    type(measured_result) :: r(3)
    integer :: status, pstatus, k
    character(len=32) :: field
    do k = 0, 2
      call run_case('hdd_single_triangle', [10.0_dp, 20.0_dp, 10.0_dp + 5.0_dp * real(k, dp)], &
          [0.5_dp, 0.5_dp, 0.5_dp], plain, r, status, pstatus, field)
      if (status /= 0) then
        call fail('seam call gives an error', failed)
      else if (r(1)%note_kind == RM_NOTE_UNAVAILABLE) then
        if (.not. ieee_is_nan(r(1)%std_dev)) call fail('unavailable output carries a number', failed)
        if (len(note_text(r(1)%note)) == 0) call fail('unavailable has no reason', failed)
      else if (.not. allocated(r(1)%gradient)) then
        call fail('seam gradient missing', failed)
      else if (size(r(1)%gradient) /= 3) then
        call fail('seam gradient size', failed)
      end if
    end do
  end subroutine check_seam

  subroutine check_f32_and_plain(failed)
    integer, intent(inout) :: failed
    real(c_double) :: p
    real :: pf
    type(measured_result) :: r
    type(measured_result_f32) :: rf
    integer :: status
    ! Plain calls keep their forms through the same names.
    call hdd_mean(5.0_dp, 15.0_dp, 12.0_dp, p, status)
    if (status /= 0) call fail('plain call', failed)
    call hdd_mean(measured(5.0_dp, 0.1_dp), measured(15.0_dp, 0.1_dp), measured(12.0_dp, 0.1_dp), r, status)
    if (status /= 0 .or. (.not. same(r%value, p))) call fail('measured nominal equals plain', failed)
    call hdd_mean_f32(5.0, 15.0, 12.0, pf, status)
    call hdd_mean_f32(measured_f32(5.0, 0.1), measured_f32(15.0, 0.1), measured_f32(12.0, 0.1), rf, status)
    if (status /= 0 .or. transfer(rf%value, 0_int32) /= transfer(pf, 0_int32)) &
        call fail('f32 form', failed)
    if (size(rf%gradient) /= 3) call fail('f32 gradient', failed)
  end subroutine check_f32_and_plain

end program uncertain
