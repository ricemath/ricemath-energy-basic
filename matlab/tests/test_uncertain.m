function test_uncertain()
    % TEST_UNCERTAIN Check measured scalar structs against the shared reference table.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function [result, err] = call_measured(name, values, deviations)
%!    args = cell(1, numel(values));
%!    for k = 1:numel(values)
%!        args{k} = struct('value', values(k), 'std_dev', deviations(k));
%!    end
%!    [result, err] = ricemath.energybasic.(name)(args{:});
%!endfunction

%!test
%! % Given the reference table, measured structs agree with it and keep the plain value bits.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%! checked = 0;
%! for k = 1:numel(lines)
%!     if isempty(lines{k}) || lines{k}(1) == '#'
%!         continue
%!     end
%!     fields = strsplit(lines{k}, "\t");
%!     wrapper = fullfile(root, 'matlab', 'generated', '+ricemath', '+energybasic', ...
%!                        [fields{1} '.m']);
%!     if ~exist(wrapper, 'file')
%!         continue
%!     end
%!     values = str2double(strsplit(fields{2}, ','));
%!     deviations = str2double(strsplit(fields{3}, ','));
%!     gradient = str2double(strsplit(fields{4}, ','));
%!     expected = str2double(fields{5});
%!     [result, err] = call_measured(fields{1}, values, deviations);
%!     if ~isempty(err) || numel(result.value) ~= 1 || numel(gradient) ~= numel(values)
%!         continue
%!     end
%!     plain = num2cell(values);
%!     exact = ricemath.energybasic.(fields{1})(plain{:});
%!     assert(typecast(result.value, 'uint64'), typecast(exact, 'uint64'));
%!     assert(result.std_dev, expected, 1e-9 * abs(expected) + 1e-12);
%!     assert(result.gradient, gradient, 1e-9 * max(abs(gradient)) + 1e-12);
%!     checked = checked + 1;
%! end
%! assert(checked > 30);

%!test
%! % Given mixed numbers and a zero deviation, the exact inputs add no uncertainty.
%! exact = ricemath.energybasic.hdd_single_triangle(2, 12, 4);
%! result = ricemath.energybasic.hdd_single_triangle(2, 12, struct('value', 4, 'std_dev', 0));
%! assert(result.value, exact);
%! assert(result.std_dev, 0);
%! assert(numel(result.gradient), 3);

%!test
%! % Given a struct array or a bad std_dev, the error names the reason.
%! measured = struct('value', 2, 'std_dev', 0.1);
%! try
%!     ricemath.energybasic.hdd_mean([measured, measured], 12, 8);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%!     assert(~isempty(strfind(fault.message, 'struct arrays')));
%! end
%! bad = {-1, Inf, NaN};
%! for k = 1:numel(bad)
%!     try
%!         ricemath.energybasic.hdd_mean(struct('value', 2, 'std_dev', bad{k}), 12, 8);
%!         error('test:missing', 'Expected an error');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%!         assert(~isempty(strfind(fault.message, 'std_dev')));
%!     end
%! end
%! [~, err] = ricemath.energybasic.hdd_mean(struct('value', 10, 'std_dev', 0.1), 5, 18);
%! assert(err.kind_name, 'invalid_input');

%!test
%! % Given a nominal value near a limit, the full result comes with the near_limit warning.
%! lastwarn('');
%! result = ricemath.energybasic.hdd_mean(struct('value', 2, 'std_dev', 0.1), 12, ...
%!                                        struct('value', 7, 'std_dev', 0.1));
%! [~, identifier] = lastwarn();
%! assert(identifier, 'ricemath:energybasic:near_limit');
%! assert(isfinite(result.std_dev));

%!test
%! % Given no struct, the plain call still returns a double scalar and gives no warning.
%! lastwarn('');
%! value = ricemath.energybasic.hdd_mean(2, 12, 8);
%! assert(class(value), 'double');
%! assert(isempty(lastwarn()));
