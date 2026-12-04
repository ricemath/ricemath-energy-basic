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
%!         for index = 1:numel(rows)
%!             fields = strsplit(rows{index}, '\t');
%!             if numel(fields) < 6 || ~strcmp(fields{1}, precision{1}) || ...
%!                 ~strcmp(fields{2}, name{1}) || ~strcmp(fields{4}, 'ok')
%!                 continue;
%!             end
%!             args = num2cell(str2double(strsplit(fields{3}, ',')));
%!             if strcmp(precision{1}, 'f32')
%!                 args = cellfun(@single, args, 'UniformOutput', false);
%!             end
%!             actual = feval(['ricemath.energybasic.', name{1}], args{:});
%!             if strcmp(precision{1}, 'f32')
%!                 assert(isa(actual, 'single'));
%!                 assert(typecast(actual, 'uint32'), uint32(hex2dec(fields{6})));
%!             else
%!                 expected = bitor(bitshift(uint64(hex2dec(fields{6}(1:8))), 32), ...
%!                                  uint64(hex2dec(fields{6}(9:16))));
%!                 assert(typecast(actual, 'uint64'), expected);
%!             end
%!             break;
%!         end
%!         assert(index < numel(rows));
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
