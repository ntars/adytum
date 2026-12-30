function o = optimset(varargin)
% OPTIMSET  Solver options struct (TolX, TolFun, MaxIter, MaxFunEvals, Display).
o = struct('TolX', 1e-8, 'TolFun', 1e-6, 'MaxIter', [], 'MaxFunEvals', [], 'Display', 'off');
i = 1;
while i + 1 <= numel(varargin)
  name = varargin{i};
  if ischar(name) && ~isempty(name)
    o.(name) = varargin{i + 1};
  end
  i = i + 2;
end
end
