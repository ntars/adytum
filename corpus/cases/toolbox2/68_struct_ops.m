s = struct('x', 1, 'y', 2); f = fieldnames(s); t = isfield(s, 'x'); result = [numel(f), double(t), getfield(s, 'y')];
