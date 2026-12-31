function h = fill3(X, Y, Z, C, varargin)
% FILL3  Filled 3-D polygon (2-D projection via patch + 3-D outline).
if nargin < 4
    C = 'b';
end
if ischar(C) || (isnumeric(C) && numel(C) == 3 && size(C, 1) == 1 && size(C, 2) == 3)
    col = C;
else
    col = 'b';
end
h = patch(X(:), Y(:), col);
hold on;
plot3(X(:), Y(:), Z(:), 'Color', 'k');
hold off;
end
