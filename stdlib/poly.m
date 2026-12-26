function p = poly(r)
% POLY  Polynomial with the given roots (or characteristic polynomial).
    if size(r, 1) > 1 && size(r, 2) > 1
        % Characteristic polynomial of a square matrix.
        r = eig(r);
    end
    r = r(:);
    p = 1;
    for k = 1:numel(r)
        p = conv(p, [1, -r(k)]);
    end
end
