function sys = tf(num, den)
% TF  Transfer function descriptor struct (Num/Den).
if nargin == 1
    if isstruct(num) && isfield(num, 'Type') && strcmp(num.Type, 'pid')
        c = num;
        if isfield(c, 'Tf') && c.Tf > 0
            tfv = c.Tf;
            nv = [(c.Kp * tfv + c.Kd), (c.Kp + c.Ki * tfv), c.Ki];
            dv = [tfv, 1, 0];
        else
            nv = [c.Kd, c.Kp, c.Ki];
            dv = [1, 0];
            while numel(nv) > 1 && nv(1) == 0
                nv = nv(2:end);
            end
        end
        sys = struct('Type', 'tf', 'Num', nv, 'Den', dv);
        return;
    end
    sys = num;
    return;
end
sys = struct('Type', 'tf', 'Num', num, 'Den', den);
end
