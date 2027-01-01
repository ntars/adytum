function C = pid(Kp, Ki, Kd, Tf, varargin)
% PID  Create a PID controller descriptor (parallel form).
%   C = PID(Kp, Ki, Kd, Tf) returns a struct with Type 'pid' and fields
%   Kp, Ki, Kd, Tf representing C(s) = Kp + Ki/s + Kd*s/(Tf*s + 1) in
%   parallel form. Omitted trailing parameters default to 0 (Kp defaults
%   to 1 when PID is called with no arguments). Name-value pairs
%   'Kp','Ki','Kd','Tf' may be supplied instead of positional arguments,
%   and a trailing 'IFormula'/'DFormula' pair is accepted (only
%   'Parallel' is supported). Tf must be nonnegative.
allargs = {};
if nargin >= 1
    allargs{end + 1} = Kp;
end
if nargin >= 2
    allargs{end + 1} = Ki;
end
if nargin >= 3
    allargs{end + 1} = Kd;
end
if nargin >= 4
    allargs{end + 1} = Tf;
end
for k = 1:numel(varargin)
    allargs{end + 1} = varargin{k};
end
kp = 1;
ki = 0;
kd = 0;
tfv = 0;
iform = 'Parallel';
dform = 'Parallel';
pos = 0;
while pos < numel(allargs)
    v = allargs{pos + 1};
    if ischar(v) || isstring(v)
        break;
    end
    if isempty(v)
        pos = pos + 1;
        continue;
    end
    if ~isnumeric(v) || ~isreal(v) || numel(v) ~= 1
        error('Adytum:InvalidArgument', 'pid: gains must be real numeric scalars');
    end
    if pos == 0
        kp = double(v);
    elseif pos == 1
        ki = double(v);
    elseif pos == 2
        kd = double(v);
    elseif pos == 3
        tfv = double(v);
    else
        error('Adytum:InvalidArgument', 'pid: too many positional arguments');
    end
    pos = pos + 1;
end
rest = allargs(pos + 1:end);
while numel(rest) >= 2
    nm = rest{1};
    val = rest{2};
    if ~(ischar(nm) || isstring(nm))
        error('Adytum:InvalidArgument', 'pid: options must be name-value pairs');
    end
    key = lower(char(nm));
    if strcmp(key, 'kp')
        kp = val;
    elseif strcmp(key, 'ki')
        ki = val;
    elseif strcmp(key, 'kd')
        kd = val;
    elseif strcmp(key, 'tf')
        tfv = val;
    elseif strcmp(key, 'iformula')
        if ~(ischar(val) || isstring(val)) || ~strcmpi(char(val), 'Parallel')
            error('Adytum:InvalidArgument', 'pid: only Parallel IFormula is supported');
        end
        iform = 'Parallel';
    elseif strcmp(key, 'dformula')
        if ~(ischar(val) || isstring(val)) || ~strcmpi(char(val), 'Parallel')
            error('Adytum:InvalidArgument', 'pid: only Parallel DFormula is supported');
        end
        dform = 'Parallel';
    else
        error('Adytum:InvalidArgument', 'pid: unknown option');
    end
    rest = rest(3:end);
end
if ~isempty(rest)
    error('Adytum:InvalidArgument', 'pid: options must be name-value pairs');
end
if ~isnumeric(kp) || ~isnumeric(ki) || ~isnumeric(kd) || ~isnumeric(tfv) || ...
        numel(kp) ~= 1 || numel(ki) ~= 1 || numel(kd) ~= 1 || numel(tfv) ~= 1 || ...
        ~isreal(kp) || ~isreal(ki) || ~isreal(kd) || ~isreal(tfv)
    error('Adytum:InvalidArgument', 'pid: gains must be real numeric scalars');
end
if tfv < 0
    error('Adytum:InvalidArgument', 'pid: Tf must be nonnegative');
end
C = struct('Type', 'pid', 'Kp', double(kp), 'Ki', double(ki), ...
    'Kd', double(kd), 'Tf', double(tfv), 'IFormula', iform, 'DFormula', dform);
end
