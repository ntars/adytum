function K = place(A, B, p)
% PLACE  Pole placement (SISO via Ackermann; full-state feedback).
if size(B, 2) == 1
    K = acker(A, B, p);
else
    error('Adytum:Unsupported', 'place: MIMO pole placement is not implemented');
end
end
