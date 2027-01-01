function lines = houghlines(BW, theta, rho, peaks, varargin)
% HOUGHLINES  Extract line segments from a binary image using Hough peaks.
%   LINES = HOUGHLINES(BW, THETA, RHO, PEAKS) traces the foreground
%   pixels of BW that lie within one pixel of each Hough line specified
%   by PEAKS (an N-by-2 [rho_index theta_index] matrix as returned by
%   HOUGHPEAKS, with THETA in degrees and RHO from HOUGH). Collinear
%   pixels are sorted along the line direction and split where the
%   projection gap exceeds 'FillGap' (default 5). Segments shorter than
%   'MinLength' (default 7 pixels, Euclidean endpoint distance) are
%   discarded. LINES is a struct array with fields point1 and point2
%   ([column row] 1-based pixel coordinates of the segment endpoints),
%   theta (degrees) and rho.
if nargin < 4
    error('Adytum:InvalidArgument', 'houghlines: expected (BW, theta, rho, peaks)');
end
if ~(islogical(BW) || isnumeric(BW)) || isempty(BW) || ndims(BW) ~= 2
    error('Adytum:InvalidArgument', 'houghlines: BW must be a nonempty 2-D logical or numeric array');
end
if any(~isfinite(double(BW(:))))
    error('Adytum:InvalidArgument', 'houghlines: BW must contain only finite values');
end
if ~isnumeric(theta) || isempty(theta) || ndims(theta) > 2 || ~isvector(theta)
    error('Adytum:InvalidArgument', 'houghlines: THETA must be a numeric vector');
end
if ~isnumeric(rho) || isempty(rho) || ndims(rho) > 2 || ~isvector(rho)
    error('Adytum:InvalidArgument', 'houghlines: RHO must be a numeric vector');
end
theta = double(theta(:).');
rho = double(rho(:).');
if ~isnumeric(peaks) || ndims(peaks) > 2
    error('Adytum:InvalidArgument', 'houghlines: PEAKS must be a numeric N-by-2 matrix');
end
if isempty(peaks)
    peaks = zeros(0, 2);
elseif isvector(peaks) && numel(peaks) == 2
    peaks = peaks(:).';
elseif size(peaks, 2) ~= 2
    error('Adytum:InvalidArgument', 'houghlines: PEAKS must have two columns [rho_index theta_index]');
end
if any(~isfinite(peaks(:)))
    error('Adytum:InvalidArgument', 'houghlines: PEAKS must contain only finite values');
end
fillgap = 5;
minlength = 7;
k = 1;
while k <= numel(varargin)
    if ~(ischar(varargin{k}) || isstring(varargin{k}))
        error('Adytum:InvalidArgument', 'houghlines: options must be name-value pairs');
    end
    if k + 1 > numel(varargin)
        error('Adytum:InvalidArgument', 'houghlines: option value missing');
    end
    name = lower(char(varargin{k}));
    val = varargin{k + 1};
    if strcmp(name, 'fillgap')
        if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || ~isfinite(val) || val < 0
            error('Adytum:InvalidArgument', 'houghlines: FillGap must be a nonnegative scalar');
        end
        fillgap = double(val);
    elseif strcmp(name, 'minlength')
        if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || ~isfinite(val) || val < 0
            error('Adytum:InvalidArgument', 'houghlines: MinLength must be a nonnegative scalar');
        end
        minlength = double(val);
    else
        error('Adytum:InvalidArgument', 'houghlines: unknown option');
    end
    k = k + 2;
end
p1s = {};
p2s = {};
ths = {};
rhs = {};
[rr, cc] = find(BW ~= 0);
if ~isempty(rr) && ~isempty(peaks)
    px = cc - 1;
    py = rr - 1;
    for p = 1:size(peaks, 1)
        ri = peaks(p, 1);
        ci = peaks(p, 2);
        if ri < 1 || ri > numel(rho) || ri ~= floor(ri) || ci < 1 || ci > numel(theta) || ci ~= floor(ci)
            error('Adytum:InvalidArgument', 'houghlines: PEAKS indices are out of range');
        end
        thdeg = theta(ci);
        rv = rho(ri);
        th = thdeg * pi / 180;
        cth = cos(th);
        sth = sin(th);
        d = px * cth + py * sth - rv;
        sel = find(abs(d) <= 1.0);
        if isempty(sel)
            continue;
        end
        sv = -sth * px(sel) + cth * py(sel);
        xv = px(sel);
        yv = py(sel);
        [ss, ord] = sort(sv);
        xs = xv(ord);
        ys = yv(ord);
        nsel = numel(ss);
        start = 1;
        for j = 2:nsel + 1
            if j > nsel || ss(j) - ss(j - 1) > fillgap
                a = start;
                b = j - 1;
                len = sqrt((xs(b) - xs(a)) ^ 2 + (ys(b) - ys(a)) ^ 2);
                if len >= minlength
                    p1s{end + 1} = [xs(a) + 1, ys(a) + 1];
                    p2s{end + 1} = [xs(b) + 1, ys(b) + 1];
                    ths{end + 1} = thdeg;
                    rhs{end + 1} = rv;
                end
                start = j;
            end
        end
    end
end
M = numel(ths);
if M == 0
    lines = repmat(struct('point1', [], 'point2', [], 'theta', 0, 'rho', 0), 1, 0);
else
    lines = struct('point1', p1s, 'point2', p2s, 'theta', ths, 'rho', rhs);
end
end
