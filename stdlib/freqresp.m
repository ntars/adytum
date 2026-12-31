function H = freqresp(sys, w)
% FREQRESP  Frequency response H(jw) of a tf/ss/zpk descriptor.
w = w(:).';
H = zeros(1, numel(w));
if isstruct(sys) && isfield(sys, 'Type')
    tp = sys.Type;
else
    error('Adytum:InvalidArgument', 'freqresp: expected a system descriptor');
end
if strcmp(tp, 'tf')
    for k = 1:numel(w)
        s = 1i * w(k);
        H(k) = polyval(sys.Num, s) / polyval(sys.Den, s);
    end
elseif strcmp(tp, 'zpk')
    for k = 1:numel(w)
        s = 1i * w(k);
        num = sys.K;
        for j = 1:numel(sys.Z)
            num = num * (s - sys.Z(j));
        end
        den = 1;
        for j = 1:numel(sys.P)
            den = den * (s - sys.P(j));
        end
        H(k) = num / den;
    end
elseif strcmp(tp, 'ss')
    A = sys.A; B = sys.B; C = sys.C; D = sys.D;
    n = size(A, 1);
    for k = 1:numel(w)
        s = 1i * w(k);
        H(k) = C * inv(s * eye(n) - A) * B + D;
    end
else
    error('Adytum:InvalidArgument', 'freqresp: unknown system type');
end
end
