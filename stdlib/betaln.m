function y = betaln(a, b)
% BETALN  Logarithm of the beta function: gammaln(a)+gammaln(b)-gammaln(a+b).
y = gammaln(a) + gammaln(b) - gammaln(a + b);
end
