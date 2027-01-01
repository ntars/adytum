function sysc = connect(sys, K, inputs, outputs)
% CONNECT  Interconnect a state-space model using a connection matrix.
%   SYSC = CONNECT(SYS, K, INPUTS, OUTPUTS) closes the loop around the
%   state-space descriptor SYS. K is an m-by-p matrix (m inputs, p
%   outputs) where K(i,j) is the gain from output j into input i; a
%   negative value is negative feedback and zero means no connection.
%   INPUTS and OUTPUTS select the external input and output channels of
%   the interconnected model (1-based index vectors). The closed loop is
%   u = E_in*u_ext + K*(C*x + D*u), giving
%   Acl = A + B*(I-K*D)^-1*K*C, Bcl = B*(I-K*D)^-1*E_in,
%   Ccl = E_out*(C + D*(I-K*D)^-1*K*C),
%   Dcl = E_out*D*(I-K*D)^-1*E_in.
if nargin ~= 4
    error('Adytum:InvalidArgument', 'connect: expected (sys, K, inputs, outputs)');
end
if ~isstruct(sys) || ~isfield(sys, 'Type') || ~strcmp(sys.Type, 'ss')
    error('Adytum:InvalidArgument', 'connect: sys must be a state-space descriptor');
end
A = double(sys.A);
B = double(sys.B);
C = double(sys.C);
D = double(sys.D);
n = size(A, 1);
m = size(B, 2);
p = size(C, 1);
if ~isnumeric(K) || isempty(K) || ndims(K) > 2
    error('Adytum:InvalidArgument', 'connect: K must be a numeric matrix');
end
if isscalar(K)
    if m == 1 && p == 1
        K = double(K) * ones(1, 1);
    else
        error('Adytum:InvalidArgument', 'connect: K must be m-by-p for this system');
    end
else
    if size(K, 1) ~= m || size(K, 2) ~= p
        error('Adytum:InvalidArgument', 'connect: K must have size inputs-by-outputs');
    end
    K = double(K);
end
inputs = double(inputs(:).');
outputs = double(outputs(:).');
if isempty(inputs) || isempty(outputs)
    error('Adytum:InvalidArgument', 'connect: inputs and outputs must be nonempty');
end
if any(inputs < 1) || any(inputs > m) || any(inputs ~= floor(inputs))
    error('Adytum:InvalidArgument', 'connect: inputs must be valid input indices');
end
if any(outputs < 1) || any(outputs > p) || any(outputs ~= floor(outputs))
    error('Adytum:InvalidArgument', 'connect: outputs must be valid output indices');
end
if numel(unique(inputs)) ~= numel(inputs) || numel(unique(outputs)) ~= numel(outputs)
    error('Adytum:InvalidArgument', 'connect: inputs and outputs must not contain duplicates');
end
M = eye(m) - K * D;
if rcond(M) < 1e-12
    error('Adytum:SingularMatrix', 'connect: I - K*D is singular');
end
E_in = zeros(m, numel(inputs));
for k = 1:numel(inputs)
    E_in(inputs(k), k) = 1;
end
E_out = zeros(numel(outputs), p);
for k = 1:numel(outputs)
    E_out(k, outputs(k)) = 1;
end
Ux = M \ (K * C);
Uin = M \ E_in;
Acl = A + B * Ux;
Bcl = B * Uin;
Ccl = E_out * (C + D * Ux);
Dcl = E_out * (D * Uin);
sysc = struct('Type', 'ss', 'A', Acl, 'B', Bcl, 'C', Ccl, 'D', Dcl);
end
