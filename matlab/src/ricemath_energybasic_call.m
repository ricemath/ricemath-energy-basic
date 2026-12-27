function [value, err] = ricemath_energybasic_call(name, outputs, varargin)
    % RICEMATH_ENERGYBASIC_CALL Broadcast real inputs and call the checked gateway.
    % Copyright (c) 2026 Kevin J. Rice
    precision = 'double';
    shape = [1, 1];
    slices = {'degree_day_regression', 'variable_base_fit', 'ach_from_decay_series', ...
              'degree_days_hitchin_months', 'two_node_steady', 'two_node_time_constants', ...
              'two_node_step', 'power_law_fit', 'hdd_hourly', 'cdd_hourly', 'degree_day_sum', ...
              'neutral_level', 'stack_flows', 'rc1_simulate', 'rc1_heat_for_setpoints', ...
              'two_node_simulate', 'temperature_bins', 'degree_days_from_bins', 'bin_energy', ...
              'iso13790_5r1c_step_cn', 'iso13790_5r1c_step_exact', 'iso13790_5r1c_demand_cn', ...
              'iso13790_gain_split', 'rc_network_steady', 'rc_network_time_constants', ...
              'rc_network_step_exact', 'rc_network_step_cn', ...
              'heating_energy_year', 'heating_energy_from_degree_days'};
    special = any(strcmp(name, slices));
    measured = false;
    for index = 1:numel(varargin)
        arg = varargin{index};
        if ~isnumeric(arg) || ~isreal(arg) || issparse(arg)
            if isstruct(arg) && ~special
                measured = true;
                continue
            end
            error('ricemath:energybasic:invalid_input', 'Expected full real arrays');
        end
        if isa(arg, 'single')
            precision = 'single';
        end
        if special
            continue
        end
        dims = size(arg);
        shape(end + 1:numel(dims)) = 1;
        dims(end + 1:numel(shape)) = 1;
        if any(shape ~= dims & shape ~= 1 & dims ~= 1)
            error('ricemath:energybasic:invalid_input', 'Incompatible array shapes');
        end
        change = shape == 1;
        shape(change) = dims(change);
    end
    varargin = prepare(varargin, special, measured, precision, shape);
    [value, err] = ricemath_energybasic_mex(name, varargin{:});
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ', err.field, ': ', err.reason];
        elseif strcmp(err.kind_name, 'no_value')
            err.message = ['no value: ', err.reason];
        else
            err.message = err.reason;
        end
        if outputs < 2
            error(['ricemath:energybasic:', err.kind_name], '%s', err.message);
        end
    end
end

function args = prepare(args, special, measured, precision, shape)
    % PREPARE Cast the arguments, and broadcast them unless they are slices or measured.
    for index = 1:numel(args)
        if measured
            if isnumeric(args{index})
                args{index} = double(args{index});
            end
            continue
        end
        if special
            args{index} = cast(args{index}, precision);
            continue
        end
        dims = size(args{index});
        dims(end + 1:numel(shape)) = 1;
        copies = ones(size(shape));
        copies(dims == 1) = shape(dims == 1);
        args{index} = repmat(cast(args{index}, precision), copies);
    end
end
