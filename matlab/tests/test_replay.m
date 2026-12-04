function test_replay()
    % TEST_REPLAY Compare every native result row through public MATLAB wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_ENERGY_BASIC_RESULTS');
    assert(~isempty(path), 'RICEMATH_ENERGY_BASIC_RESULTS must name the native results file');
    rows = strsplit(strtrim(fileread(path)), '\n');
    counts = [0, 0];
    differences = {};
    ended = false;
    for index = 1:numel(rows)
        line = rows{index};
        assert(~ended, 'END must be last');
        if strncmp(line, 'END ', 4)
            assert(sum(counts), str2double(line(5:end)));
            ended = true;
            continue
        end
        fields = strsplit(line, '\t', 'collapsedelimiters', false);
        assert(numel(fields), 8);
        assert(fields{1}, 'R');
        narrow = strcmp(fields{2}, 'f32');
        assert(narrow || strcmp(fields{2}, 'f64'));
        counts(1 + narrow) = counts(1 + narrow) + 1;
        if ~replay_row(fields, narrow)
            differences{end + 1} = sprintf('line %d: %s (%s)', index, fields{3}, fields{4});
        end
    end
    fprintf('Octave replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(differences));
    for index = 1:min(10, numel(differences))
        fprintf('%s\n', differences{index});
    end
    assert(ended, 'Missing END');
    assert(isempty(differences), 'Native/MATLAB replay differences');
end

function same = replay_row(fields, narrow)
    persistent names calls;
    if isempty(names)
        names = {};
        calls = {};
    end
    slot = find(strcmp(names, fields{3}), 1);
    if isempty(slot)
        names{end + 1} = fields{3};
        calls{end + 1} = str2func(['ricemath.energybasic.', fields{3}]);
        slot = numel(names);
    end
    args = wrapper_args(fields{3}, decode_bits(fields{5}));
    if narrow
        args = cellfun(@single, args, 'UniformOutput', false);
    end
    [value, err] = calls{slot}(args{:});
    status = str2double(fields{6});
    if status == 0
        expected = decode_bits(fields{7});
        precision = 'double';
        if narrow
            precision = 'single';
        end
        same = isempty(err) && isa(value, precision) && ...
               isequal(typecast(double(value(:)), 'uint64'), ...
                       typecast(expected(:), 'uint64'));
    else
        field = fields{8};
        if strcmp(field, '-')
            field = '';
        end
        same = isempty(value) && ~isempty(err) && err.status == status && ...
               strcmp(err.field, field);
    end
end

function values = decode_bits(text)
    if isempty(text) || strcmp(text, '-')
        values = [];
        return
    end
    hex = strsplit(text, ',');
    assert(all(cellfun(@(word) numel(word) == 16, hex)));
    bits = bitor(bitshift(uint64(cellfun(@(word) hex2dec(word(1:8)), hex)), 32), ...
                 uint64(cellfun(@(word) hex2dec(word(9:16)), hex)));
    values = typecast(bits, 'double');
end

function args = wrapper_args(name, values)
    args = num2cell(values);
    switch name
        case {'two_node_steady', 'two_node_time_constants'}
            args = [{values(1:5)}, args(6:end)];
        case 'two_node_step'
            args = [{values(1:5)}, args(6), {values(7:8)}, args(9:end)];
        case 'power_law_fit'
            lengths = values(1:2);
            assert(sum(lengths), numel(values) - 2);
            args = {values(3:2 + lengths(1)), values(3 + lengths(1):end)};
        case {'hdd_hourly', 'cdd_hourly'}
            args = [{values(2:end)}, args(1)];
        case 'degree_day_sum'
            args = [{values(4:end)}, args(1:3)];
    end
end

%!test
%! % Given native R records, public wrappers reproduce every status, bit and field.
%! test_replay();

%!test
%! % Given an unset results variable, fail with the variable name and restore it.
%! previous = getenv('RICEMATH_ENERGY_BASIC_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_ENERGY_BASIC_RESULTS', '');
%!     try
%!         test_replay();
%!         error('test:missing', 'Expected missing results variable');
%!     catch fault
%!         assert(~isempty(strfind(fault.message, 'RICEMATH_ENERGY_BASIC_RESULTS')));
%!     end
%! unwind_protect_cleanup
%!     setenv('RICEMATH_ENERGY_BASIC_RESULTS', previous);
%! end_unwind_protect
