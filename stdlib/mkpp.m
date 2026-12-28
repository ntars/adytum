function pp = mkpp(breaks, coefs)
% MKPP  Piecewise polynomial structure with breaks and per-piece coefficients.
pp = struct('breaks', breaks(:)', 'coefs', coefs, 'pieces', size(coefs, 1));
end
