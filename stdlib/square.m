function y = square(t)
% SQUARE  Square wave with period 2*pi: 1 for sin(t) >= 0, -1 otherwise.
    s = sin(t);
    y = ones(size(s));
    y(s < 0) = -1;
end
