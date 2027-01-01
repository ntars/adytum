function [p, z] = pzmap(sys)
% PZMAP  Pole-zero map of a SISO system (headless plot).
%   PZMAP(SYS) plots the poles (x) and zeros (o) of the tf/ss/zpk/pid
%   descriptor SYS in the complex plane.  [P, Z] = PZMAP(SYS) returns the
%   poles and zeros as column vectors and does not plot.  When no output is
%   requested the map is drawn in the current headless figure.
if nargin < 1
    error('Adytum:InvalidArgument', 'pzmap: expected a system descriptor');
end
if ~(isstruct(sys) && isfield(sys, 'Type'))
    error('Adytum:InvalidArgument', 'pzmap: expected a system descriptor');
end
tp = sys.Type;
if strcmp(tp, 'pid')
    sys = tf(sys);
    tp = sys.Type;
end
if ~(strcmp(tp, 'tf') || strcmp(tp, 'ss') || strcmp(tp, 'zpk'))
    error('Adytum:InvalidArgument', 'pzmap: unsupported system type');
end
p = pole(sys);
z = zero(sys);
p = p(:);
z = z(:);
if nargout == 0
    figure;
    first = true;
    if ~isempty(z)
        plot(real(z), imag(z), 'o');
        hold on;
        first = false;
    end
    if ~isempty(p)
        if first
            plot(real(p), imag(p), 'x');
            hold on;
            first = false;
        else
            plot(real(p), imag(p), 'x');
        end
    end
    if first
        plot([0 0], [0 0], '-');
    end
    grid on;
    title('Pole-Zero Map');
    xlabel('Real Axis');
    ylabel('Imaginary Axis');
    hold off;
    clear p z;
end
end
