function J = outerjoin3(A, B, C, varargin)
% OUTERJOIN3  Outer-join three tables (left-associative outerjoin).
J = outerjoin(outerjoin(A, B, varargin{:}), C, varargin{:});
end
