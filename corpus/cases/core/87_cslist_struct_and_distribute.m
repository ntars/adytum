s = struct('a', {1, 2, 3});
f = @(varargin) numel(varargin);
[a, b] = s.a;
result = [f(s.a), numel([s.a]), a, b];
