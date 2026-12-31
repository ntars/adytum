function [A, B, C, D] = ssdata(sys)
% SSDATA  Extract state-space matrices from an ss descriptor.
A = sys.A; B = sys.B; C = sys.C; D = sys.D;
end
