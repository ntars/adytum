function [breaks, coefs, npieces, order, dim] = unmkpp(pp)
% UNMKPP  Extract the pieces of a piecewise polynomial structure.
% [breaks,coefs,npieces,order,dim] = unmkpp(pp) returns the breakpoints,
% the per-piece coefficient matrix, the number of pieces, the polynomial
% order (number of coefficients per piece), and the output dimension.
if ~isstruct(pp) || ~isfield(pp, 'breaks') || ~isfield(pp, 'coefs')
  error('Adytum:InvalidArgument', 'unmkpp: input must be a pp structure');
end
breaks = pp.breaks;
coefs = pp.coefs;
npieces = size(coefs, 1);
order = size(coefs, 2);
if isfield(pp, 'dim')
  dim = pp.dim;
else
  dim = 1;
end
end
