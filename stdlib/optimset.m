function o = optimset(varargin)
% OPTIMSET  Solver options struct.
%   o = optimset('Field', value, ...) creates options with defaults
%   TolX=1e-6, TolFun=1e-6, MaxIter=400, MaxFunEvals=1000, Display='off'.
%   optimset(old, 'Field', value) updates a copy of old. Unknown fields are
%   kept and produce an Adytum:InvalidProperty warning.
    defaults = struct('TolX', 1e-6, 'TolFun', 1e-6, 'MaxIter', 400, ...
                      'MaxFunEvals', 1000, 'Display', 'off');
    o = defaults;
    i = 1;
    if numel(varargin) >= 1 && isstruct(varargin{1})
        old = varargin{1};
        f = fieldnames(old);
        for k = 1:numel(f)
            o.(f{k}) = old.(f{k});
        end
        i = 2;
    end
    known = {'TolX', 'TolFun', 'MaxIter', 'MaxFunEvals', 'Display'};
    while i + 1 <= numel(varargin)
        name = varargin{i};
        val = varargin{i + 1};
        if ischar(name) && ~isempty(name)
            if any(strcmp(name, known))
                o.(name) = val;
            else
                o.(name) = val;
                warning('Adytum:InvalidProperty', ...
                        sprintf('optimset: unknown option "%s"', name));
            end
        end
        i = i + 2;
    end
end
