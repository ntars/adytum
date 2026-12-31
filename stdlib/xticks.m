function v = xticks(varargin)
% XTICKS  Set or query axes XTick ticks.
if nargin == 0
    v = get(gca, 'XTick');
else
    set(gca, 'XTick', varargin{1});
    v = varargin{1};
end
end
