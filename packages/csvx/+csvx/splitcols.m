function c = splitcols(v)
% SPLITCOLS  Split a vector into odd and even indexed parts.
c = {v(1:2:end), v(2:2:end)};
end
