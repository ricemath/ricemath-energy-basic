function test_errors()
    % TEST_ERRORS Check both output forms for each core error kind in the fixtures.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input, both forms preserve the core field, reason and status.
%! [value, err] = ricemath.energybasic.hdd_mean(10, 5, 18);
%! assert(isempty(value));
%! assert(err.status, 513);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 't_max');
%! assert(err.reason, 'must be at least t_min');
%! assert(err.message, 'invalid input t_max: must be at least t_min');
%! assert(err.position, 1);
%! assert(~isfield(err, 'expected'));
%! try
%!     ricemath.energybasic.hdd_mean(10, 5, 18);
%!     error('test:missing', 'Expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%!     assert(fault.message, err.message);
%! end

%!test
%! % Given overflow, both forms preserve no_value and its Rust Display text.
%! [value, err] = ricemath.energybasic.rc1_time_constant(realmax, realmax);
%! assert(isempty(value));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(isempty(err.field));
%! assert(err.message, ['no value: ', err.reason]);
%! assert(~isfield(err, 'position'));
%! try
%!     ricemath.energybasic.rc1_time_constant(realmax, realmax);
%!     error('test:missing', 'Expected no value');
%! catch fault
%!     assert(fault.identifier, 'ricemath:energybasic:no_value');
%!     assert(fault.message, err.message);
%! end

%!test
%! % Given success or a later failing broadcast element, return complete outcomes.
%! [value, err] = ricemath.energybasic.hdd_mean(single(0), 10, 18);
%! assert(value, single(13));
%! assert(isempty(err));
%! [value, err] = ricemath.energybasic.hdd_mean([0, 10], [10, 5], 18);
%! assert(isempty(value));
%! assert(err.status, 513);
