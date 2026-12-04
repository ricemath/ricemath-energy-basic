function test_shapes()
    % TEST_SHAPES Check slice bindings, output columns and deferred C exports.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given deferred exports, the skipped list names exactly this later work.
%! [status, output] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! expected = {'neutral_level', 'stack_flows', 'rc1_simulate', ...
%!             'rc1_heat_for_setpoints', 'two_node_simulate', 'temperature_bins', ...
%!             'degree_days_from_bins', 'bin_energy'};
%! assert(sort(strsplit(strtrim(output), '\n')), sort(expected));

%!test
%! % Given a mismatched slice length, preserve the core invalid_input identifier.
%! try
%!     ricemath.energybasic.power_law_fit([4, 16, 64], [4, 8]);
%!     error('test:missing', 'Expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:energybasic:invalid_input');
%! end
