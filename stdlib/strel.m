function se = strel(kind, r)
% STREL  Structuring element descriptor struct.
if nargin < 1
  kind = 'disk';
end
if nargin < 2
  r = 1;
end
se = struct('shape', kind, 'radius', r);
end
