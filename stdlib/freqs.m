function H = freqs(b, a, w)
% FREQS  Analog filter frequency response H(jw)=B(jw)/A(jw).
if nargin < 3 || isempty(w), w = linspace(0, 10, 200); end
s = 1i * w;
H = polyval(b, s) ./ polyval(a, s);
if isrow(w), H = H(:).'; end
end
