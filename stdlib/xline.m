function h = xline(x, varargin)
% XLINE  Vertical line at x in the current axes.
yl = ylim;
if isempty(yl), yl = [0 1]; end
h = line([x, x], yl, varargin{:});
end
