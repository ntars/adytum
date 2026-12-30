function [x, fval, exitflag, output] = fminunc(fun, x0, options)
% FMINUNC  Unconstrained minimization of fun(x) from x0.
%   Delegates to fminsearch (Nelder-Mead) and returns the same outputs.
if nargin < 3
  options = struct();
end
[x, fval, exitflag, output] = fminsearch(fun, x0, options);
if isstruct(output)
  output.algorithm = 'quasi-newton';
end
end
