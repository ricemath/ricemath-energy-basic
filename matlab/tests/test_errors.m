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

%!test
%! % Given each merged wrapper, both output forms retain the C error contract.
%! cases = { ...
%!     {'bin_energy', {[], [], 1, 18, 1}}, ...
%!     {'degree_days_from_bins', {[], [], 18, 0}}, ...
%!     {'neutral_level', {[], 1.2, 9.81, 293, 273}}, ...
%!     {'rc1_heat_for_setpoints', {1, 1, 1, 20, [], []}}, ...
%!     {'rc1_simulate', {1, 1, 1, 20, [], []}}, ...
%!     {'stack_flows', {[], 1.2, 9.81, 293, 273}}, ...
%!     {'temperature_bins', {[], 0, 1, []}}, ...
%!     {'two_node_simulate', {[1, 1, 1, 1, 1], 1, [20, 20], [], [], []}}, ...
%!     {'wind_pressure_at_height', {NaN, 1, 1, 1, 1, 1}}, ...
%!     {'wind_speed_log_law', {NaN, 1, 1, 1}}, ...
%!     {'wind_speed_power_law', {NaN, 1, 1, 1}}, ...
%!     {'wind_speed_site', {NaN, 1, 1, 1, 1, 1, 1}}};
%! for item = cases
%!     row = item{1};
%!     call = str2func(['ricemath.energybasic.', row{1}]);
%!     for narrow = [false, true]
%!         args = row{2};
%!         if narrow
%!             args = cellfun(@single, args, 'UniformOutput', false);
%!         end
%!         [value, err] = call(args{:});
%!         assert(isempty(value));
%!         assert(err.kind_name, 'invalid_input');
%!         assert(mod(err.status, 256), 1);
%!         assert(~isempty(err.field));
%!         assert(err.message, ['invalid input ', err.field, ': ', err.reason]);
%!         try
%!             call(args{:});
%!             error('test:missing', 'Expected invalid input');
%!         catch fault
%!             assert(fault.identifier, ['ricemath:energybasic:', err.kind_name]);
%!             assert(fault.message, err.message);
%!         end
%!     end
%! end
