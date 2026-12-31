function [num, den] = tfdata(sys)
% TFDATA  Extract numerator and denominator from a tf descriptor.
num = sys.Num; den = sys.Den;
end
