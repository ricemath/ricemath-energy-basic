function value = ricemath_energybasic_call(name, varargin)
    % RICEMATH_ENERGYBASIC_CALL Broadcast real inputs and call the scalar gateway.
    % Copyright (c) 2026 Kevin J. Rice
    precision = 'double';
    shape = [1, 1];
    for index = 1:numel(varargin)
        arg = varargin{index};
        if ~isnumeric(arg) || ~isreal(arg) || issparse(arg)
            error('ricemath:energybasic:invalid_input', 'Expected full real arrays');
        end
        if isa(arg, 'single')
            precision = 'single';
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
    for index = 1:numel(varargin)
        dims = size(varargin{index});
        dims(end + 1:numel(shape)) = 1;
        copies = ones(size(shape));
        copies(dims == 1) = shape(dims == 1);
        varargin{index} = repmat(cast(varargin{index}, precision), copies);
    end
    value = ricemath_energybasic_mex(name, varargin{:});
end
