function tf = isstable(sys)
% ISSTABLE  True when all poles have negative real part.
p = pole(sys);
tf = all(real(p) < 0);
end
