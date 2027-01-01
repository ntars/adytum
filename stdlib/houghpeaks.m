function peaks = houghpeaks(H, numpeaks, varargin)
% HOUGHPEAKS  Identify peak bins in a Hough transform accumulator.
%   PEAKS = HOUGHPEAKS(H, NUMPEAKS) returns an N-by-2 matrix of [row col]
%   indices of the strongest bins of the accumulator H, suppressing a
%   neighborhood around each selected peak. NUMPEAKS defaults to 1.
%   Name-value options: 'Threshold' (minimum accumulator value, default
%   0.5*max(H(:))) and 'NHoodSize' (two-element vector of positive odd
%   suppression sizes, default 2*ceil(size(H)/50)+1). Only positive bins
%   at or above the threshold are selected. An empty 0-by-2 matrix is
%   returned when no bin qualifies.
if nargin < 1
    error('Adytum:InvalidArgument', 'houghpeaks: H is required');
end
if ~isnumeric(H) || isempty(H) || ndims(H) ~= 2
    error('Adytum:InvalidArgument', 'houghpeaks: H must be a nonempty numeric 2-D matrix');
end
if any(~isfinite(double(H(:))))
    error('Adytum:InvalidArgument', 'houghpeaks: H must contain only finite values');
end
if nargin < 2 || isempty(numpeaks)
    numpeaks = 1;
end
if ~isnumeric(numpeaks) || numel(numpeaks) ~= 1 || ~isreal(numpeaks) || numpeaks < 1 || numpeaks ~= floor(numpeaks)
    error('Adytum:InvalidArgument', 'houghpeaks: NUMPEAKS must be a positive integer');
end
numpeaks = double(numpeaks);
threshold = 0.5 * max(double(H(:)));
nh = 2 * ceil(size(H) / 50) + 1;
k = 1;
while k <= numel(varargin)
    if ~(ischar(varargin{k}) || isstring(varargin{k}))
        error('Adytum:InvalidArgument', 'houghpeaks: options must be name-value pairs');
    end
    if k + 1 > numel(varargin)
        error('Adytum:InvalidArgument', 'houghpeaks: option value missing');
    end
    name = lower(char(varargin{k}));
    val = varargin{k + 1};
    if strcmp(name, 'threshold')
        if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || ~isfinite(val)
            error('Adytum:InvalidArgument', 'houghpeaks: Threshold must be a finite scalar');
        end
        threshold = double(val);
    elseif strcmp(name, 'nhoodsize')
        if ~isnumeric(val) || numel(val) ~= 2 || any(~isreal(val)) || any(val < 1) || any(val ~= floor(val)) || any(mod(val, 2) ~= 1)
            error('Adytum:InvalidArgument', 'houghpeaks: NHoodSize must contain positive odd integers');
        end
        nh = double(val(:).');
    else
        error('Adytum:InvalidArgument', 'houghpeaks: unknown option');
    end
    k = k + 2;
end
work = double(H);
[nr, nc] = size(work);
peaks = zeros(0, 2);
for p = 1:numpeaks
    [mx, idx] = max(work(:));
    if isempty(mx) || mx < threshold || mx <= 0
        break;
    end
    r = mod(idx - 1, nr) + 1;
    c = floor((idx - 1) / nr) + 1;
    peaks(end + 1, :) = [r c];
    hr = (nh(1) - 1) / 2;
    hc = (nh(2) - 1) / 2;
    r1 = max(1, r - hr);
    r2 = min(nr, r + hr);
    c1 = max(1, c - hc);
    c2 = min(nc, c + hc);
    work(r1:r2, c1:c2) = -Inf;
end
end
