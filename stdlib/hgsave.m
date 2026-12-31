function hgsave(H, filename)
% HGSAVE  Legacy alias for saving a figure.
if nargin < 2
    filename = H;
    H = gcf;
end
saveas(H, filename);
end
