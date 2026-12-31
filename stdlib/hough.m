function [H, theta, rho] = hough(BW, varargin)
% HOUGH  Hough transform for line detection in a binary image.
%   [H, THETA, RHO] = hough(BW) computes the Hough transform accumulator
%   H for the binary image BW. By default THETA is -90:89 degrees and
%   RHO is -ceil(hypot(rows,cols)):1:ceil(hypot(rows,cols)), with pixel
%   coordinates x = col-1, y = row-1 and rho = x*cosd(theta) + y*sind(theta).
%   H has size numel(RHO)-by-numel(THETA); H(i,j) counts foreground pixels
%   whose rounded rho for angle THETA(j) falls in bin RHO(i).
%   Name-value options: 'Theta' (explicit angle vector in degrees),
%   'ThetaResolution' (degrees, default 1), 'Rho' (explicit rho vector),
%   'RhoResolution' (default 1).
if nargin < 1
    error('Adytum:InvalidArgument', 'hough: BW is required');
end
if ~(islogical(BW) || isnumeric(BW)) || isempty(BW) || ndims(BW) ~= 2
    error('Adytum:InvalidArgument', 'hough: BW must be a nonempty 2-D logical or numeric array');
end
if any(~isfinite(double(BW(:))))
    error('Adytum:InvalidArgument', 'hough: BW must contain only finite values');
end
[r, c] = size(BW);
rho_max = ceil(hypot(r, c));
theta_res = 1;
rho_res = 1;
theta = [];
rho = [];
k = 1;
while k <= numel(varargin)
    if ~ischar(varargin{k})
        error('Adytum:InvalidArgument', 'hough: options must be name-value pairs');
    end
    name = varargin{k};
    if k + 1 > numel(varargin)
        error('Adytum:InvalidArgument', 'hough: option value missing');
    end
    val = varargin{k + 1};
    if strcmpi(name, 'Theta')
        if ~isnumeric(val) || isempty(val) || ndims(val) > 2 || ~isvector(val)
            error('Adytum:InvalidArgument', 'hough: Theta must be a numeric vector');
        end
        theta = double(val(:))';
    elseif strcmpi(name, 'ThetaResolution')
        if ~isnumeric(val) || numel(val) ~= 1 || ~isfinite(double(val)) || double(val) <= 0
            error('Adytum:InvalidArgument', 'hough: ThetaResolution must be positive');
        end
        theta_res = double(val);
    elseif strcmpi(name, 'Rho')
        if ~isnumeric(val) || isempty(val) || ndims(val) > 2 || ~isvector(val)
            error('Adytum:InvalidArgument', 'hough: Rho must be a numeric vector');
        end
        rho = double(val(:))';
    elseif strcmpi(name, 'RhoResolution')
        if ~isnumeric(val) || numel(val) ~= 1 || ~isfinite(double(val)) || double(val) <= 0
            error('Adytum:InvalidArgument', 'hough: RhoResolution must be positive');
        end
        rho_res = double(val);
    else
        error('Adytum:InvalidArgument', 'hough: unknown option');
    end
    k = k + 2;
end
if isempty(theta)
    theta = -90:theta_res:(90 - theta_res);
end
if isempty(rho)
    rho = -rho_max:rho_res:rho_max;
end
if isempty(theta) || isempty(rho)
    error('Adytum:InvalidArgument', 'hough: THETA and RHO must be nonempty');
end
if numel(rho) == 1
    rho_step = 1;
else
    rho_step = rho(2) - rho(1);
end
if rho_step <= 0
    error('Adytum:InvalidArgument', 'hough: RHO must be increasing');
end
nT = numel(theta);
nR = numel(rho);
H = zeros(nR, nT);
[idxr, idxc] = find(BW ~= 0);
for p = 1:numel(idxr)
    x = idxc(p) - 1;
    y = idxr(p) - 1;
    for j = 1:nT
        th = theta(j) * pi / 180;
        rv = x * cos(th) + y * sin(th);
        bin = round((rv - rho(1)) / rho_step) + 1;
        if bin >= 1 && bin <= nR
            H(bin, j) = H(bin, j) + 1;
        end
    end
end
end
