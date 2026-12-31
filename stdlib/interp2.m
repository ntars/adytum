function ZI = interp2(varargin)
% INTERP2  Two-dimensional interpolation (linear or nearest).
method = 'linear';
if nargin == 3
    Z = varargin{1};
    XI = varargin{2};
    YI = varargin{3};
    X = 1:size(Z, 2);
    Y = 1:size(Z, 1);
elseif nargin == 4
    Z = varargin{1};
    XI = varargin{2};
    YI = varargin{3};
    method = char(varargin{4});
    X = 1:size(Z, 2);
    Y = 1:size(Z, 1);
elseif nargin == 5
    X = varargin{1}; Y = varargin{2}; Z = varargin{3};
    XI = varargin{4}; YI = varargin{5};
elseif nargin == 6
    X = varargin{1}; Y = varargin{2}; Z = varargin{3};
    XI = varargin{4}; YI = varargin{5};
    method = char(varargin{6});
else
    error('Adytum:InvalidArgument', 'interp2: expected 3, 4, 5 or 6 arguments');
end
if ndims(X) == 2 && ndims(Y) == 2 && size(X, 1) == size(Z, 1) && size(X, 2) == size(Z, 2) && size(Y, 1) == size(Z, 1) && size(Y, 2) == size(Z, 2)
    xv = X(1, :);
    yv = Y(:, 1)';
else
    xv = X(:)';
    yv = Y(:)';
end
if numel(XI) == 1 && numel(YI) > 1
    XI = XI * ones(size(YI));
end
if numel(YI) == 1 && numel(XI) > 1
    YI = YI * ones(size(XI));
end
n = numel(xv); m = numel(yv);
ZI = zeros(size(XI));
for k = 1:numel(XI)
    xq = XI(k); yq = YI(k);
    if xq < xv(1) || xq > xv(end) || yq < yv(1) || yq > yv(end)
        ZI(k) = NaN;
        continue;
    end
    i = find(xv <= xq, 1, 'last');
    if isempty(i), i = 1; end
    i = max(1, min(n - 1, i));
    j = find(yv <= yq, 1, 'last');
    if isempty(j), j = 1; end
    j = max(1, min(m - 1, j));
    if strcmpi(method, 'nearest')
        if xq - xv(i) >= xv(i + 1) - xq, i = i + 1; end
        if yq - yv(j) >= yv(j + 1) - yq, j = j + 1; end
        ZI(k) = Z(j, i);
        continue;
    end
    tx = (xq - xv(i)) / (xv(i + 1) - xv(i));
    ty = (yq - yv(j)) / (yv(j + 1) - yv(j));
    z11 = Z(j, i); z12 = Z(j, i + 1);
    z21 = Z(j + 1, i); z22 = Z(j + 1, i + 1);
    ZI(k) = (1 - tx) * (1 - ty) * z11 + tx * (1 - ty) * z12 + ...
            (1 - tx) * ty * z21 + tx * ty * z22;
end
end
