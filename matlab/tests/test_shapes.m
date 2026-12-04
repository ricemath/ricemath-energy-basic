function test_shapes()
    % TEST_SHAPES Check slice bindings, output columns and deferred C exports.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given all C exports, the skipped list is empty.
%! [status, output] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(isempty(strtrim(output)));

%!test
%! % Given a mismatched slice length, preserve the core invalid_input identifier.
%! try
%!     ricemath.energybasic.power_law_fit([4, 16, 64], [4, 8]);
%!     error('test:missing', 'Expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%! end

%!test
%! % Rust function degree_day_regression, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[0, 5, 10], [37, 27, 17], 18, 0};
%! expected = {'3ff0000000000000 4000000000000000 3ff0000000000000', ...
%!             '3f800000 40000000 3f800000'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.degree_day_regression(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function variable_base_fit, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[0, 5, 10], [37, 27, 17], 0, 16, 20, 5};
%! expected = {'4030ccccccccccac 400b333333333540 4000000000000000 3ff0000000000000', ...
%!             '41866666 405999a0 40000000 3f800000'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.variable_base_fit(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function ach_from_decay_series, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[0, 1, 2], [9, 5, 3], 1};
%! expected = {'3fe62e42fefa39ee', ...
%!             '3f317218'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.ach_from_decay_series(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function degree_days_hitchin_months, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[5, 30, 10, 31], 18, 0.2, 0};
%! expected = {'4086e038281b47f7', ...
%!             '443701c2'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.degree_days_hitchin_months(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function two_node_steady, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[100000, 1000000, 100, 200, 20], 0, 1000, 0};
%! expected = {'4020ec4ec4ec4ec5 401ec4ec4ec4ec4f', ...
%!             '41076276 40f62762'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.two_node_steady(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function two_node_time_constants, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[100000, 1000000, 100, 200, 20]};
%! expected = {'40c790ed08b06a1b 4073ec37877c953a', ...
%!             '463c8768 439f61bc'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.two_node_time_constants(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function two_node_step, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[100000, 1000000, 100, 200, 20], 3600, [20, 21], 0, 1000, 0};
%! expected = {'402e9fd882e80344 4031af32bc857688', ...
%!             '4174fec4 418d7996'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.two_node_step(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function power_law_fit, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[4, 16, 64], [4, 8, 16]};
%! expected = {'3ffffffffffffffd 3fe0000000000001 3ff0000000000000', ...
%!             '40000000 3f000000 3f800000'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.power_law_fit(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function hdd_hourly, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[0, 12, 24], 18};
%! expected = {'3ff0000000000000', ...
%!             '3f800000'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.hdd_hourly(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function cdd_hourly, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[0, 12, 24], 18};
%! expected = {'3fd0000000000000', ...
%!             '3e800000'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.cdd_hourly(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Rust function degree_day_sum, one native C ABI run in each precision.
%! % Given valid inputs, the wrapper returns the same bits in a column.
%! args = {[0, 10, 10, 20], 18, 0, 0};
%! expected = {'4030000000000000', ...
%!             '41800000'};
%! for index = 1:2
%!     values = args;
%!     if index == 2
%!         values = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = ricemath.energybasic.degree_day_sum(values{:});
%!     assert(size(actual), [numel(actual), 1]);
%!     assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected{index}));
%! end

%!test
%! % Given empty slices, keep nonnull C storage and let Rust decide validity.
%! calls = {@() ricemath.energybasic.degree_days_hitchin_months([], 18, 0.2, 0), ...
%!          @() ricemath.energybasic.hdd_hourly([], 18), ...
%!          @() ricemath.energybasic.cdd_hourly([], 18), ...
%!          @() ricemath.energybasic.degree_day_sum([], 18, 0, 0), ...
%!          @() ricemath.energybasic.power_law_fit([], []), ...
%!          @() ricemath.energybasic.degree_day_regression([1, 2], 3, 18, 0), ...
%!          @() ricemath.energybasic.ach_from_decay_series([0, 1], 3, 0), ...
%!          @() ricemath.energybasic.variable_base_fit([0, 1], [3, 2], 0, 16, 20, NaN), ...
%!          @() ricemath.energybasic.variable_base_fit([0, 1], [3, 2], 0, 16, 20, 2.5), ...
%!          @() ricemath.energybasic.variable_base_fit([0, 1], [3, 2], 0, 16, 20, Inf), ...
%!          @() ricemath.energybasic.hdd_hourly(zeros(2), 18), ...
%!          @() ricemath.energybasic.degree_days_hitchin_months([5, 30, 10], 18, 0.2, 0), ...
%!          @() ricemath.energybasic.degree_day_sum([0, 10], 18, 0.5, 0), ...
%!          @() ricemath.energybasic.two_node_steady([1, 2], 0, 0, 0), ...
%!          @() ricemath.energybasic.two_node_step([1, 2, 3, 4, 5], 1, 2, 0, 0, 0)};
%! for call = calls
%!     try
%!         call{1}();
%!         error('test:missing', 'Expected invalid input');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%!     end
%! end

%!test
%! % Given row or column slices and mixed precision, retain values and single output.
%! actual = ricemath.energybasic.power_law_fit(single([4; 16; 64]), [4, 8, 16]);
%! assert(isa(actual, 'single'));
%! assert(size(actual), [3, 1]);
%! assert(actual, ricemath.energybasic.power_law_fit(single([4, 16, 64]), single([4, 8, 16])));

%!test
%! % Given each new C export, return the Rust bits and exact column length.
%! % Expected bits captured from one native Rust C ABI run per precision.
%! cases = { ...
%!     {'neutral_level', {[0, 1, 0.5, 10, 1, 0.5], 1.2, 9.81, 293, 273}, ...
%!      {'4013fffffffffffb', '409ffffb'}}, ...
%!     {'stack_flows', {[0, 1, 0.5, 10, 1, 0.5], 1.2, 9.81, 293, 273}, ...
%!      {'c00009139e321bd3 400009139e321bd7 400009139e321bd3', 'c000489b 4000489f 4000489b'}}, ...
%!     {'rc1_simulate', {0.1, 1000, 60, 20, [0, 5], [100, 200]}, ...
%!      {'402ef9ea633dc30e 4033c79ed914c0a8', '4177cf53 419e3cf7'}}, ...
%!     {'rc1_heat_for_setpoints', {0.1, 1000, 60, 20, [0, 5], [21, 22]}, ...
%!      {'406bc53cf752b8ae 4066c53cf752b8ae', '435e29e8 433629e8'}}, ...
%!     {'two_node_simulate', {[100000, 1000000, 100, 200, 20], 3600, [20, 21], [0, 5], [1000, 500], [0, 100]}, ...
%!      {'402e9fd882e80344 4031af32bc857688 402bd257836956e8 402f68896b8d6e32', '4174fec4 418d7996 415e92bc 417b444c'}}, ...
%!     {'temperature_bins', {[-5, 0, 9, 10, 20, 30], 0, 10, [1, 2, 3]}, ...
%!      {'4010000000000000 4008000000000000 4014000000000000', '40800000 40400000 40a00000'}}, ...
%!     {'degree_days_from_bins', {[0, 10, 20], [12, 24, 12], 18, 0}, ...
%!      {'4031000000000000', '41880000'}}, ...
%!     {'bin_energy', {[0, 10, 20], [12, 24, 12], 2, 18, 0.8}, ...
%!      {'408fe00000000000', '447f0000'}}};
%! for item = cases
%!     row = item{1};
%!     for index = 1:2
%!         args = row{2};
%!         if index == 2
%!             args = cellfun(@single, args, 'UniformOutput', false);
%!         end
%!         actual = feval(['ricemath.energybasic.', row{1}], args{:});
%!         expected = row{3}{index};
%!         assert(size(actual), [numel(strsplit(expected)), 1]);
%!         assert(strcmp(strjoin(cellstr(num2hex(actual)).', ' '), expected));
%!     end
%! end

%!test
%! % Given malformed lengths, reject triples, bins and independent simulation slices.
%! calls = {@() ricemath.energybasic.neutral_level([0, 1], 1.2, 9.81, 293, 273), ...
%!          @() ricemath.energybasic.stack_flows([0, 1], 1.2, 9.81, 293, 273), ...
%!          @() ricemath.energybasic.rc1_simulate(1, 1, 1, 20, [0, 5], 10), ...
%!          @() ricemath.energybasic.rc1_heat_for_setpoints(1, 1, 1, 20, 0, [21, 22]), ...
%!          @() ricemath.energybasic.two_node_simulate([1, 2, 3, 4, 5], 1, [20, 21], ...
%!                                                        [0, 5], [0, 0], 0), ...
%!          @() ricemath.energybasic.temperature_bins([0, 1], 0, 1, []), ...
%!          @() ricemath.energybasic.degree_days_from_bins([0, 10], 24, 18, 0), ...
%!          @() ricemath.energybasic.bin_energy([0, 10], 24, 2, 18, 0.8)};
%! for call = calls
%!     try
%!         call{1}();
%!         error('test:missing', 'Expected invalid input');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%!     end
%! end

%!test
%! % Given mutable bin counts, return a column copy without changing the caller.
%! hours = [1, 2, 3];
%! actual = ricemath.energybasic.temperature_bins([-5; 0; 10; 30], 0, 10, hours);
%! assert(hours, [1, 2, 3]);
%! assert(actual, [3; 3; 4]);
