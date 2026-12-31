function sys = ss(A, B, C, D)
% SS  State-space descriptor struct (A/B/C/D).
sys = struct('Type', 'ss', 'A', A, 'B', B, 'C', C, 'D', D);
end
