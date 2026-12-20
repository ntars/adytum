c = {'a', 'b', 'c'};
f = @(varargin) numel(varargin);
result = [f(c{:}), numel(c{:})];
