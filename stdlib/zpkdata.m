function [z, p, k] = zpkdata(sys)
% ZPKDATA  Extract zeros, poles, gain from a zpk descriptor.
z = sys.Z; p = sys.P; k = sys.K;
end
