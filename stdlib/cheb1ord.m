function [n, Wn] = cheb1ord(Wp, Ws, Rp, Rs, opt)
% CHEB1ORD  Chebyshev Type I filter order and cutoff frequency selection.
% [n,Wn] = cheb1ord(Wp,Ws,Rp,Rs) returns the minimum Chebyshev Type I
% order meeting passband ripple Rp dB and stopband attenuation Rs dB.
% Scalar Wp,Ws select lowpass (Wp<Ws) or highpass (Wp>Ws); two-element
% vectors select bandpass or bandstop. The cutoff Wn equals Wp. A fifth
% argument 's' selects analog frequencies in rad/s.
if nargin < 4
  error('Adytum:InvalidArgument', 'cheb1ord: requires Wp, Ws, Rp, Rs');
end
if Rp <= 0 || Rs <= 0 || Rs <= Rp
  error('Adytum:InvalidArgument', 'cheb1ord: require 0 < Rp < Rs');
end
analog = false;
if nargin >= 5 && ~isempty(opt) && (ischar(opt) || isstring(opt))
  analog = strcmpi(char(opt), 's');
end
[type, ws, info] = ord_prep(Wp, Ws, analog);
ep2 = 10^(Rp / 10) - 1;
es2 = 10^(Rs / 10) - 1;
q = sqrt(es2 / ep2);
n = ceil(acosh(q) / acosh(ws));
if n < 1
  n = 1;
end
Wp = Wp(:).';
if numel(Wp) == 1
  Wn = Wp;
else
  Wn = Wp;
end
end

function [type, ws, info] = ord_prep(Wp, Ws, analog)
Wp = Wp(:).';
Ws = Ws(:).';
if numel(Wp) == 1 && numel(Ws) == 1
  if ~analog
    op = tan(pi * Wp / 2);
    os = tan(pi * Ws / 2);
  else
    op = Wp;
    os = Ws;
  end
  if op < os
    type = 'lp';
    ws = os / op;
  elseif op > os
    type = 'hp';
    ws = op / os;
  else
    error('Adytum:InvalidArgument', 'cheb1ord: Wp and Ws must differ');
  end
  info = [op, os];
elseif numel(Wp) == 2 && numel(Ws) == 2
  if ~analog
    p = tan(pi * Wp / 2);
    s = tan(pi * Ws / 2);
  else
    p = Wp;
    s = Ws;
  end
  o0 = sqrt(p(1) * p(2));
  B = p(2) - p(1);
  if s(1) < p(1) && p(2) < s(2) && p(1) < p(2)
    type = 'bp';
    r1 = abs((s(1)^2 - o0^2) / (B * s(1)));
    r2 = abs((s(2)^2 - o0^2) / (B * s(2)));
    ws = min(r1, r2);
    info = [p(1), p(2), o0, B, s(1), s(2)];
  elseif p(1) < s(1) && s(2) < p(2) && s(1) < s(2)
    type = 'bs';
    r1 = abs(B * s(1) / (o0^2 - s(1)^2));
    r2 = abs(B * s(2) / (o0^2 - s(2)^2));
    ws = min(r1, r2);
    info = [p(1), p(2), o0, B, s(1), s(2)];
  else
    error('Adytum:InvalidArgument', 'cheb1ord: invalid band edge ordering');
  end
else
  error('Adytum:InvalidArgument', 'cheb1ord: Wp and Ws must be scalars or two-element vectors');
end
if ws <= 1
  error('Adytum:InvalidArgument', 'cheb1ord: passband and stopband specifications must be disjoint');
end
end
