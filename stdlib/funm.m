function Y = funm(A, fun)
% FUNM  Matrix function for exp/log/sqrt (delegates to expm/logm/sqrtm).
name = func2str(fun);
if ~isempty(strfind(name, 'exp'))
    Y = expm(A);
elseif ~isempty(strfind(name, 'log'))
    Y = logm(A);
elseif ~isempty(strfind(name, 'sqrt'))
    Y = sqrtm(A);
else
    error('Adytum:Unsupported', 'funm: only exp, log and sqrt are supported');
end
end
