function h = xline(x, varargin)
% XLINE  Vertical line at x in the current axes.
%   xline(x, linespec) or xline(x, linespec, label).
yl = ylim;
if isempty(yl), yl = [0 1]; end
label = '';
if nargin >= 3
    if ischar(varargin{2}) || isstring(varargin{2})
        label = char(varargin{2});
    end
end
if nargin >= 2 && (ischar(varargin{1}) || isstring(varargin{1}))
    h = line([x, x], yl, char(varargin{1}), 'DisplayName', label);
else
    h = line([x, x], yl, 'DisplayName', label);
end
end
