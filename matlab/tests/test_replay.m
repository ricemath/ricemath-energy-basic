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
    persistent names calls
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
    if strcmp(fields{3}, 'stack_flows') && isempty(err)
        value = [value(end); value(1:end - 1)];
    end
    status = str2double(fields{6});
    if status == 0
        precision = 'double';
        if narrow
            precision = 'single';
        end
        same = isempty(err) && isa(value, precision) && ...
               isequal(num2hex(double(value(:))), char(strsplit(fields{7}, ',')));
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
    hex = char(strsplit(text, ','));
    assert(size(hex, 2), 16);
    values = hex2num(hex).';
end

function args = wrapper_args(name, values)
    args = shaped_args(name, values);
    switch name
        case {'two_node_steady', 'two_node_time_constants'}
            args = [{values(1:5)}, args(6:end)];
        case {'two_node_step', 'two_node_simulate'}
            args = [{values(1:5)}, args(6), {values(7:8)}, args(9:end)];
        case {'iso13790_5r1c_step_cn', 'iso13790_5r1c_step_exact'}
            args = {values(1:6), values(7), values(8), values(9:13)};
        case 'iso13790_5r1c_demand_cn'
            args = {values(1:6), values(7), values(8), values(9:13), values(14)};
        case {'rc_network_steady', 'rc_network_time_constants', 'rc_network_step_exact', ...
              'rc_network_step_cn'}
            args = network_args(name, values);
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

function args = network_args(name, values)
    % Native rows hold n, capacitance, g_out, row-major g, then the call-specific inputs.
    n = values(1);
    cursor = 2 + 2 * n + n * n;
    args = {values(2:1 + n), values(2 + n:1 + 2 * n), ...
            reshape(values(2 + 2 * n:cursor - 1), n, n).'};
    rest = values(cursor:end);
    switch name
        case 'rc_network_steady'
            args = [args, {rest(1), rest(2:end)}];
        case {'rc_network_step_exact', 'rc_network_step_cn'}
            args = [args, {rest(1), rest(2:1 + n), rest(2 + n), rest(3 + n:end)}];
    end
end

function args = shaped_args(name, values)
    % Native lists have a record count followed by adjacent record elements.
    args = num2cell(values);
    switch name
        case 'degree_days_hitchin_months'
            count = 3;
            widths = 2;
            order = [4, 1, 2, 3];
        case 'ach_from_decay_series'
            count = 1;
            widths = [1, 1];
            order = [2, 3, 1];
        case 'degree_day_regression'
            count = 2;
            widths = [1, 1];
            order = [3, 4, 1, 2];
        case 'variable_base_fit'
            count = 4;
            widths = [1, 1];
            order = [5, 6, 1, 2, 3, 4];
        case 'neutral_level'
            count = 4;
            widths = 3;
            order = [5, 1, 2, 3, 4];
        case 'stack_flows'
            count = 4;
            widths = [3, 1];
            order = [5, 1, 2, 3, 4];
        case {'rc1_simulate', 'rc1_heat_for_setpoints'}
            count = 4;
            widths = [1, 1, 1];
            order = 1:6;
        case 'two_node_simulate'
            count = 8;
            widths = [1, 1, 1, 2];
            order = 1:11;
        case 'temperature_bins'
            count = 2;
            widths = [1, 1];
            order = [3, 1, 2, 4];
        case 'degree_days_from_bins'
            count = 2;
            widths = [1, 1];
            order = [3, 4, 1, 2];
        case 'bin_energy'
            count = 3;
            widths = [1, 1];
            order = [4, 5, 1, 2, 3];
        otherwise
            return
    end
    args = args(1:count);
    cursor = count + 1;
    for width = widths
        assert(cursor <= numel(values), 'Missing list length');
        len = values(cursor);
        assert(isfinite(len) && len >= 0 && len == fix(len), 'Malformed list length');
        last = cursor + len * width;
        assert(last <= numel(values), 'Truncated list');
        args{end + 1} = values(cursor + 1:last);
        cursor = last + 1;
    end
    assert(cursor == numel(values) + 1, 'Trailing list arguments');
    args = args(order);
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
