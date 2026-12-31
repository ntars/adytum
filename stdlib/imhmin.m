function J = imhmin(I, h, conn)
% IMHMIN  H-minima transform (suppress shallow regional minima).
% J = imhmin(I,h) is the dual of imhmax: J = -imhmax(-I,h), suppressing
% regional minima whose depth is less than h. Optional conn (4 or 8)
% selects the neighbourhood connectivity.
if nargin < 2
  error('Adytum:InvalidArgument', 'imhmin: requires image and h');
end
if nargin < 3 || isempty(conn)
  conn = 8;
end
if h < 0
  error('Adytum:InvalidArgument', 'imhmin: h must be nonnegative');
end
J = -imhmax(-double(I), h, conn);
if islogical(I)
  J = J > 0;
end
end
