function test_part1()
    % TEST_PART1 Check the scalar gateway, arrays, metadata and error identifiers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given three modules, compare bits to the native Rust fixture_results run.
%! rows = strsplit(strtrim(fileread(getenv('RICEMATH_ENERGY_BASIC_RESULTS'))), '\n');
%! names = {'hdd_mean', 'rc1_step', 'power_law_flow'};
%! for name = names
%!     for precision = {'f64', 'f32'}
%!         found = false;
%!         for index = 1:numel(rows)
%!             fields = strsplit(rows{index}, '\t');
%!             if numel(fields) ~= 8 || ~strcmp(fields{2}, precision{1}) || ...
%!                 ~strcmp(fields{3}, name{1}) || ~strcmp(fields{6}, '0')
%!                 continue;
%!             end
%!             % The Rust run writes f64 bit patterns, including widened f32 results.
%!             hex = strsplit(fields{5}, ',');
%!             bits = bitor(bitshift(uint64(cellfun(@(x) hex2dec(x(1:8)), hex)), 32), ...
%!                          uint64(cellfun(@(x) hex2dec(x(9:16)), hex)));
%!             args = num2cell(typecast(bits, 'double'));
%!             expected = bitor(bitshift(uint64(hex2dec(fields{7}(1:8))), 32), ...
%!                              uint64(hex2dec(fields{7}(9:16))));
%!             if strcmp(precision{1}, 'f32')
%!                 args = cellfun(@single, args, 'UniformOutput', false);
%!             end
%!             actual = feval(['ricemath.energybasic.', name{1}], args{:});
%!             if strcmp(precision{1}, 'f32')
%!                 assert(isa(actual, 'single'));
%!                 assert(typecast(actual, 'uint32'), ...
%!                        typecast(single(typecast(expected, 'double')), 'uint32'));
%!             else
%!                 assert(typecast(actual, 'uint64'), expected);
%!             end
%!             found = true;
%!             break;
%!         end
%!         assert(found);
%!     end
%! end

%!test
%! value = ricemath.energybasic.hdd_mean([0; 2], [10, 12, 14], 18);
%! assert(size(value), [2, 3]);
%! assert(value, [13, 12, 11; 12, 11, 10]);
%! assert(size(ricemath.energybasic.hdd_mean(zeros(0, 3), 10, 18)), [0, 3]);

%!test
%! try
%!     ricemath.energybasic.hdd_mean(10, 0, 18);
%!     error('test:missing', 'Expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%! end

%!test
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.energybasic.version(), version{1});
%! [status, output] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(output), '\n');
%! assert(sort(ricemath_energybasic_mex('functions')), sort(names));
%! for name = names
%!     assert(exist(fullfile('matlab/generated/+ricemath/+energybasic', ...
%!                           [name{1}, '.m']), 'file'), 2);
%! end

%!test
%! % Given matching and incompatible shapes, preserve single and reject mismatch.
%! value = ricemath.energybasic.hdd_mean(single([0; 2]), [10, 12, 14], 18);
%! assert(isa(value, 'single'));
%! assert(size(value), [2, 3]);
%! assert(value, single([13, 12, 11; 12, 11, 10]));
%! try
%!     ricemath.energybasic.hdd_mean(zeros(2, 3), zeros(3, 2), 18);
%!     error('test:missing', 'Expected incompatible shapes');
%! catch fault
%!     assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%! end

%!test
%! % Given malformed direct calls, reject them before reading numeric elements.
%! calls = {@() ricemath_energybasic_mex('hdd_mean'), ...
%!          @() ricemath_energybasic_mex('unknown'), ...
%!          @() ricemath_energybasic_mex('hdd_mean', [1, 2], 3, 4), ...
%!          @() ricemath.energybasic.hdd_mean(1 + 1i, 3, 4), ...
%!          @() ricemath.energybasic.hdd_mean(sparse(1), 3, 4)};
%! for call = calls
%!     try
%!         call{1}();
%!         error('test:missing', 'Expected invalid input');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%!     end
%! end

%!test
%! % Given a higher dimensional broadcast, keep every axis and its values.
%! left = reshape([0, 2], [1, 1, 2]);
%! actual = ricemath.energybasic.hdd_mean(left, [10; 12], 18);
%! assert(size(actual), [2, 1, 2]);
%! assert(actual, reshape([13, 12, 12, 11], [2, 1, 2]));
