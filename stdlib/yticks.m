function v = yticks(varargin)
% YTICKS  Set or query axes YTick ticks.
if nargin == 0
    v = get(gca, 'YTick');
else
    set(gca, 'YTick', varargin{1});
    v = varargin{1};
end
end
