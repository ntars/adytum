function B = imfilter(A, h, varargin)
% IMFILTER  Correlate image A with kernel h (same size), with padding options.
pad = 'zero';
for k = 1:numel(varargin)
    if ischar(varargin{k}) || isstring(varargin{k})
        key = lower(char(varargin{k}));
        if any(strcmp(key, {'replicate', 'circular', 'symmetric', 'same'}))
            if ~strcmp(key, 'same')
                pad = key;
            end
        end
    end
end
[ma, na] = size(A);
[mb, nb] = size(h);
r0 = floor(mb / 2);
c0 = floor(nb / 2);
B = zeros(ma, na);
for r = 1:ma
    for c = 1:na
        acc = 0;
        for k = 1:mb
            for l = 1:nb
                rr = r + (k - 1 - r0);
                cc = c + (l - 1 - c0);
                if strcmp(pad, 'replicate')
                    rr = min(max(rr, 1), ma);
                    cc = min(max(cc, 1), na);
                elseif strcmp(pad, 'circular')
                    rr = mod(rr - 1, ma) + 1;
                    cc = mod(cc - 1, na) + 1;
                elseif strcmp(pad, 'symmetric')
                    if rr < 1, rr = 1 - rr; end
                    if rr > ma, rr = 2 * ma - rr + 1; end
                    if cc < 1, cc = 1 - cc; end
                    if cc > na, cc = 2 * na - cc + 1; end
                end
                if rr >= 1 && rr <= ma && cc >= 1 && cc <= na
                    acc = acc + A(rr, cc) * h(k, l);
                end
            end
        end
        B(r, c) = acc;
    end
end
end
