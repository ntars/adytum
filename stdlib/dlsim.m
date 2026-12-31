function [y, x] = dlsim(varargin)
% DLSIM  Simulate a discrete-time system response.
% [y,x] = dlsim(A,B,C,D,u,x0) simulates x(k+1)=A*x(k)+B*u(k),
% y(k)=C*x(k)+D*u(k) for input samples u (one row per sample).
% dlsim(num,den,u) and dlsim(sys,u,x0) are also accepted. With a single
% output, y is N-by-1 for a scalar output; x is the final state.
if nargin < 3
  if nargin == 2 && isstruct(varargin{1})
    sys = varargin{1};
    u = varargin{2};
    x0 = [];
    [A, B, C, D] = local_ss(sys);
  else
    error('Adytum:InvalidArgument', 'dlsim: insufficient input arguments');
  end
elseif isstruct(varargin{1}) && isfield(varargin{1}, 'Type')
  sys = varargin{1};
  u = varargin{2};
  if nargin >= 3
    x0 = varargin{3};
  else
    x0 = [];
  end
  [A, B, C, D] = local_ss(sys);
elseif nargin >= 5 && isnumeric(varargin{1}) && isnumeric(varargin{2}) && isnumeric(varargin{3}) && isnumeric(varargin{4})
  A = varargin{1}; B = varargin{2}; C = varargin{3}; D = varargin{4};
  u = varargin{5};
  if nargin >= 6
    x0 = varargin{6};
  else
    x0 = [];
  end
elseif isnumeric(varargin{1}) && isnumeric(varargin{2}) && isnumeric(varargin{3})
  [A, B, C, D] = tf2ss(varargin{1}, varargin{2});
  u = varargin{3};
  if nargin >= 4
    x0 = varargin{4};
  else
    x0 = [];
  end
else
  error('Adytum:InvalidArgument', 'dlsim: unsupported argument form');
end
if isvector(u)
  if size(u, 1) == 1
    u = u(:);
  end
  N = numel(u);
  nu = 1;
  uvec = true;
else
  N = size(u, 1);
  nu = size(u, 2);
  uvec = false;
end
n = size(A, 1);
p = size(C, 1);
if size(B, 2) ~= nu || size(D, 2) ~= nu
  error('Adytum:InvalidArgument', 'dlsim: input width does not match B and D');
end
if isempty(x0)
  x = zeros(n, 1);
else
  x = x0(:);
  if numel(x) ~= n
    error('Adytum:InvalidArgument', 'dlsim: x0 length must match number of states');
  end
end
y = zeros(N, p);
for k = 1:N
  if uvec
    uk = u(k);
  else
    uk = u(k, :)';
  end
  yk = C * x + D * uk;
  y(k, :) = yk';
  x = A * x + B * uk;
end
if p == 1
  y = y(:, 1);
end
end

function [A, B, C, D] = local_ss(sys)
if strcmp(sys.Type, 'ss')
  A = sys.A; B = sys.B; C = sys.C; D = sys.D;
  return;
elseif strcmp(sys.Type, 'tf')
  [A, B, C, D] = tf2ss(sys.Num, sys.Den);
  return;
elseif strcmp(sys.Type, 'zpk')
  [n, d] = zp2tf(sys.Z, sys.P, sys.K);
  [A, B, C, D] = tf2ss(n, d);
  return;
end
error('Adytum:InvalidArgument', 'dlsim: unknown system type');
end
