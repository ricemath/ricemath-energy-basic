function [value, err] = balance_point(t_set, gains, ua)
% BALANCE_POINT Returns the balance-point temperature, `t_set - gains / ua`.
% Usage: value = ricemath.energybasic.balance_point(t_set, gains, ua)
% Returns the balance-point temperature, `t_set - gains / ua`. Use consistent temperature, power
% and energy units; one degree day is 24 degree hours.
% Inputs: t_set, gains, ua; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('balance_point', nargout, t_set, gains, ua);
end
