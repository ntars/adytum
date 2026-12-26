function ZI = interp2(varargin)
% INTERP2  Two-dimensional bilinear interpolation.
%   ZI = interp2(Z, XI, YI) uses X=1:size(Z,2), Y=1:size(Z,1).
%   ZI = interp2(X, Y, Z, XI, YI) uses the given grid vectors X, Y.
    if nargin == 3
        Z = varargin{1};
        XI = varargin{2};
        YI = varargin{3};
        X = 1:size(Z, 2);
        Y = 1:size(Z, 1);
    elseif nargin == 5
        X = varargin{1};
        Y = varargin{2};
        Z = varargin{3};
        XI = varargin{4};
        YI = varargin{5};
    else
        error('Adytum:InvalidArgument', 'interp2: expected 3 or 5 arguments');
    end
    X = X(:)'; Y = Y(:)';
    if numel(XI) == 1 && numel(YI) > 1
        XI = XI * ones(size(YI));
    end
    if numel(YI) == 1 && numel(XI) > 1
        YI = YI * ones(size(XI));
    end
    n = numel(X); m = numel(Y);
    ZI = zeros(size(XI));
    for k = 1:numel(XI)
        xq = XI(k); yq = YI(k);
        i = find(X <= xq, 1, 'last');
        if isempty(i), i = 1; end
        i = max(1, min(n - 1, i));
        j = find(Y <= yq, 1, 'last');
        if isempty(j), j = 1; end
        j = max(1, min(m - 1, j));
        tx = (xq - X(i)) / (X(i + 1) - X(i));
        ty = (yq - Y(j)) / (Y(j + 1) - Y(j));
        tx = min(max(tx, 0), 1);
        ty = min(max(ty, 0), 1);
        z11 = Z(j, i); z12 = Z(j, i + 1);
        z21 = Z(j + 1, i); z22 = Z(j + 1, i + 1);
        ZI(k) = (1 - tx) * (1 - ty) * z11 + tx * (1 - ty) * z12 + ...
                (1 - tx) * ty * z21 + tx * ty * z22;
    end
end
