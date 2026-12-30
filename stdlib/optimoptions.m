function o = optimoptions(solver, varargin)
% OPTIMOPTIONS  Solver options struct (with SolverName).
%   o = optimoptions('fmincon', 'TolX', 1e-8, ...) returns optimset-style
%   options plus a SolverName field. Unknown fields raise InvalidArgument.
    if nargin < 1 || ~ischar(solver)
        error('Adytum:InvalidArgument', 'optimoptions: solver name must be char');
    end
    o = optimset(varargin{:});
    o.SolverName = solver;
    known = {'TolX', 'TolFun', 'MaxIter', 'MaxFunEvals', 'Display', 'SolverName'};
    f = fieldnames(o);
    for k = 1:numel(f)
        if ~any(strcmp(f{k}, known))
            error('Adytum:InvalidArgument', ...
                  sprintf('optimoptions: unknown option "%s"', f{k}));
        end
    end
end
