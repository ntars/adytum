function out = imadjust(img, inrange, outrange)
% IMADJUST  Linear intensity adjustment from inrange to outrange.
if nargin < 2 || isempty(inrange)
  inrange = [min(img(:)) max(img(:))];
end
if nargin < 3 || isempty(outrange)
  outrange = [0 1];
end
t = (img - inrange(1)) / (inrange(2) - inrange(1));
t = min(max(t, 0), 1);
out = outrange(1) + t * (outrange(2) - outrange(1));
end
