function h = yline(y, varargin)
% YLINE  Horizontal line at y in the current axes.
xl = xlim;
if isempty(xl), xl = [0 1]; end
h = line(xl, [y, y], varargin{:});
end
