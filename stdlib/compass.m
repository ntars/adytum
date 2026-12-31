function h = compass(varargin)
% COMPASS  Polar vector plot from origin (U,V) or complex Z.
if numel(varargin) == 1
    Z = varargin{1};
    U = real(Z);
    V = imag(Z);
else
    U = varargin{1};
    V = varargin{2};
end
U = U(:).';
V = V(:).';
zs = zeros(size(U));
h = quiver(zs, zs, U, V);
end
