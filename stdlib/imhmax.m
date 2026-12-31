function J = imhmax(I, h, conn)
% IMHMAX  H-maxima transform (suppress shallow regional maxima).
% J = imhmax(I,h) performs grayscale geodesic dilation reconstruction of
% the marker I-h under the mask I, which suppresses regional maxima whose
% height is less than h. Optional conn (4 or 8, default 8) selects the
% neighbourhood connectivity.
if nargin < 2
  error('Adytum:InvalidArgument', 'imhmax: requires image and h');
end
if nargin < 3 || isempty(conn)
  conn = 8;
end
if h < 0
  error('Adytum:InvalidArgument', 'imhmax: h must be nonnegative');
end
J = imreconstruct(double(I) - h, double(I), conn);
if islogical(I)
  J = J > 0;
end
end
