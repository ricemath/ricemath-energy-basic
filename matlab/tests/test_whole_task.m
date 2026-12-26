function test_whole_task()
    % TEST_WHOLE_TASK Check complete heating record columns and input errors.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given both yearly examples, return all record fields in C declaration order.
%! means = {[0.5, 1.5, 5, 9, 14, 17, 19, 18.5, 14.5, 9.5, 4.5, 1.5], 5 * ones(12, 1)};
%! sigmas = {3 * ones(12, 1), 2 * ones(1, 12)};
%! for narrow = [false, true]
%!     for example = 1:2
%!         leap = example - 1;
%!         gains = 500 * (1 - leap);
%!         ua = 200 - 50 * leap;
%!         efficiency = 0.9 + 2.1 * leap;
%!         args = {means{example}, sigmas{example}, leap, 20, gains, ua, efficiency};
%!         if narrow
%!             args = cellfun(@single, args, 'UniformOutput', false);
%!         end
%!         [actual, err] = ricemath.energybasic.heating_energy_year(args{:});
%!         assert(isempty(err));
%!         assert(size(actual), [29, 1]);
%!         assert(isa(actual, class(args{1})));
%!         base = ricemath.energybasic.balance_point(args{4}, args{5}, args{6});
%!         days = cast([31; 28 + leap; 31; 30; 31; 30; 31; 31; 30; 31; 30; 31], class(base));
%!         dd = ricemath.energybasic.hdd_monthly_erbs(args{1}(:), args{2}(:), base, days);
%!         total = cast(0, class(base));
%!         for month = 1:12
%!             total = total + dd(month);
%!         end
%!         energy = ricemath.energybasic.degree_day_energy(args{6}, dd, args{7}) / 1000;
%!         heat = ricemath.energybasic.degree_day_energy( ...
%!             args{6}, total, cast(1, class(base))) / 1000;
%!         yearly = ricemath.energybasic.degree_day_energy(args{6}, total, args{7}) / 1000;
%!         power = heat * 1000 / cast((365 + leap) * 24, class(base));
%!         assert(actual, [base; dd; total; energy; yearly; heat; power]);
%!         result = ricemath.energybasic.heating_energy_from_degree_days(total, args{6}, args{7});
%!         assert(size(result), [2, 1]);
%!         assert(result, [heat; yearly]);
%!     end
%! end

%!test
%! % Given invalid lengths and values, both functions preserve named C errors.
%! cases = { ...
%!     {'heating_energy_year', {[], ones(1, 12), 0, 20, 0, 150, 3}, 'mean_temperatures_len'}, ...
%!     {'heating_energy_year', ...
%!      {ones(1, 12), ones(1, 11), 0, 20, 0, 150, 3}, 'daily_sigmas_len'}, ...
%!     {'heating_energy_year', ...
%!      {NaN(1, 12), ones(1, 12), 0, 20, 0, 150, 3}, 'mean_temperatures'}, ...
%!     {'heating_energy_year', {ones(1, 12), zeros(1, 12), 0, 20, 0, 150, 3}, 'daily_sigmas'}, ...
%!     {'heating_energy_from_degree_days', {Inf, 150, 3}, 'degree_days_year'}, ...
%!     {'heating_energy_from_degree_days', {10, 150, 0}, 'efficiency'}};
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
%!         assert(err.field, row{3});
%!     end
%! end
