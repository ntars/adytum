function sys = zpk(z, p, k)
% ZPK  Zero-pole-gain descriptor struct.
sys = struct('Type', 'zpk', 'Z', z, 'P', p, 'K', k);
end
