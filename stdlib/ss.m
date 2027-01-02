function sys = ss(A, B, C, D, Ts)
% SS  State-space descriptor struct (A/B/C/D, optional sample time Ts).
if nargin >= 5
    sys = struct('Type', 'ss', 'A', A, 'B', B, 'C', C, 'D', D, 'Ts', Ts);
else
    sys = struct('Type', 'ss', 'A', A, 'B', B, 'C', C, 'D', D);
end
end
