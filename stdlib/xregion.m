function h = xregion(x1, x2, varargin)
% XREGION  Shade a vertical region between two x bounds (headless).
%   H = XREGION(X1, X2) fills the vertical band X1 <= x <= X2 across the
%   current axes y-limits while preserving existing plotted content.
%   H = XREGION([X1 X2]) accepts the bounds as a two-element vector.
%   Options: 'FaceColor' (color name or RGB triplet, default [0.8 0.8 0.8])
%   and 'FaceAlpha' (0..1, default 1, stored on the handle).  H is a struct
%   with Type 'constantregion', Value, YLimits, FaceColor, FaceAlpha and
%   Figure.
if nargin < 1
    error('Adytum:InvalidArgument', 'xregion: requires x bounds');
end
rest = {};
if isnumeric(x1) && numel(x1) == 2 && (nargin == 1 || ischar(x2) || isstring(x2) || isstruct(x2))
    bounds = double(x1(:).');
    if nargin >= 2
        rest = {x2, varargin{:}};
    end
elseif isnumeric(x1) && numel(x1) == 1
    if nargin < 2 || ~isnumeric(x2) || numel(x2) ~= 1
        error('Adytum:InvalidArgument', 'xregion: requires two scalar x bounds');
    end
    bounds = [double(x1), double(x2)];
    rest = varargin;
else
    error('Adytum:InvalidArgument', 'xregion: requires x1 and x2 scalars or a two-element vector');
end
if any(~isfinite(bounds)) || bounds(1) >= bounds(2)
    error('Adytum:InvalidArgument', 'xregion: bounds must be finite with x1 < x2');
end
facecolor = [0.8 0.8 0.8];
facealpha = 1;
pos = 1;
while pos <= numel(rest)
    key = rest{pos};
    if ~(ischar(key) || isstring(key))
        error('Adytum:InvalidArgument', 'xregion: options must be name-value pairs');
    end
    if pos + 1 > numel(rest)
        error('Adytum:InvalidArgument', 'xregion: option value missing');
    end
    key = lower(char(key));
    val = rest{pos + 1};
    if strcmp(key, 'facecolor')
        if ischar(val) || isstring(val)
            facecolor = char(val);
        elseif isnumeric(val) && numel(val) == 3 && isvector(val) && isreal(val)
            if any(~isfinite(val)) || any(val < 0) || any(val > 1)
                error('Adytum:InvalidArgument', 'xregion: FaceColor RGB must lie in [0,1]');
            end
            facecolor = double(val(:).');
        else
            error('Adytum:InvalidArgument', 'xregion: invalid FaceColor');
        end
    elseif strcmp(key, 'facealpha')
        if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || ~isfinite(val) || val < 0 || val > 1
            error('Adytum:InvalidArgument', 'xregion: FaceAlpha must lie in [0,1]');
        end
        facealpha = double(val);
    else
        error('Adytum:InvalidArgument', 'xregion: unknown option ''%s''', char(key));
    end
    pos = pos + 2;
end
yl = ylim();
if numel(yl) < 2
    yl = [0 1];
end
yl = double(yl(1:2));
if yl(1) == yl(2)
    yl = [yl(1) - 0.5, yl(1) + 0.5];
end
hold on;
patch([bounds(1), bounds(2), bounds(2), bounds(1)], ...
    [yl(1), yl(1), yl(2), yl(2)], ...
    'FaceColor', facecolor, 'EdgeColor', 'none');
hold off;
fig = gcf;
h = struct('Type', 'constantregion', 'Value', bounds, 'YLimits', yl, ...
    'FaceColor', facecolor, 'FaceAlpha', facealpha, 'Figure', fig);
end
