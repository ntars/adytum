function S = stepinfo(sys, varargin)
% STEPINFO  Step-response characteristics (rise/settling/overshoot/peak).
[y, t] = step(sys);
y = y(:);
t = t(:);
fv = y(end);
peak = max(y);
pk = find(y == peak, 1);
tpeak = t(pk);
if fv == 0
    overshoot = 0;
    undershoot = 0;
else
    overshoot = max(0, (peak - fv) / abs(fv) * 100);
    undershoot = max(0, (-(min(y) - fv)) / abs(fv) * 100);
end
% rise time 10% to 90% of final value
lo = 0.1 * fv; hi = 0.9 * fv;
i10 = find(y >= lo, 1);
i90 = find(y >= hi, 1);
if isempty(i10) || isempty(i90)
    rt = NaN;
else
    rt = t(i90) - t(i10);
end
% settling time: last sample outside 2% band
band = 0.02 * abs(fv);
outside = find(abs(y - fv) > band, 1, 'last');
if isempty(outside) || outside == numel(t)
    st = t(end);
else
    st = t(outside + 1);
end
S = struct('RiseTime', rt, 'SettlingTime', st, 'Overshoot', overshoot, ...
    'Undershoot', undershoot, 'Peak', peak, 'PeakTime', tpeak, ...
    'SteadyStateValue', fv, 'SettlingMin', min(y), 'SettlingMax', max(y), ...
    'StepResponse', y);
end
